//! Read both releases and ownership at one snapshot. Never initialize a game on inspection.
use super::*;
use game_rules::{
    ATTRIBUTES,
    combat::{Discipline, Equipment, Skill},
    encounter::Choice,
    modifier,
};
use protocol::{inspection::*, play::OptionView};

impl Roster<'_> {
    pub async fn character(
        &self,
        world: &World,
        id: CharacterId,
        session: Option<&Session<'_>>,
        revision: Option<&str>,
    ) -> Result<Report, Error> {
        self.member_report(None, None, world, id, session, revision)
            .await
    }
    pub async fn member_report(
        &self,
        member: Option<u64>,
        plan: Option<protocol::inspection::Review>,
        world: &World,
        id: CharacterId,
        session: Option<&Session<'_>>,
        revision: Option<&str>,
    ) -> Result<Report, Error> {
        let key = i64::try_from(id.0.get()).map_err(|_| Error::Unavailable)?;
        if self.store.realm != world.realm || session.is_some() != revision.is_some() {
            return Err(Error::Unavailable);
        }
        let mut tx = self.store.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
            .execute(&mut *tx)
            .await?;
        if let Some(s) = session {
            if s.id != key
                || s.roster.owner != self.owner
                || s.roster.store.realm != self.store.realm
            {
                return Err(Error::Unavailable);
            }
            s.lock(&mut tx).await?;
        }
        let mut snapshot = self.snapshot(id, &mut tx).await?;
        let row = Save::load(&mut tx, &world.realm, self.owner, key).await?;
        tx.commit().await?;
        let (rev, mut game) = match row {
            Some(row) => (Some(row.revision.to_string()), Some(world.resume(&row)?)),
            None => (None, None),
        };
        if revision.is_some() && revision != rev.as_deref() {
            return Err(Error::Unavailable);
        }
        let defs = self.store.catalog();
        let acting = game
            .as_ref()
            .and_then(Game::acting_companion)
            .map(Member::key);
        let mut player = None;
        if let Some(key) = member.or_else(|| session.and(acting)) {
            let g = game
                .as_mut()
                .filter(|g| {
                    let exploring = matches!(&g.context,Context::Dungeon(run)
                        if run.encounter.is_none());
                    let deployed = g
                        .company
                        .as_ref()
                        .is_some_and(|t| t.active().any(|m| m.key() == key));
                    session.is_some()
                        && (matches!(g.context, Context::Home)
                            || acting == Some(key)
                            || exploring && deployed)
                })
                .ok_or(Error::Unavailable)?;
            let m = g
                .company
                .as_ref()
                .filter(|t| t.founder == id)
                .and_then(|t| {
                    t.members
                        .iter()
                        .chain(&t.candidates)
                        .find(|m| m.key() == key)
                })
                .ok_or(Error::Unavailable)?;
            snapshot.draft.build = m.build.clone();
            snapshot.draft.name.clone_from(&m.name);
            snapshot.draft.pronouns = None;
            snapshot.actor = m.actor.clone();
            snapshot.level = 1;
            let mut kit = m.kit.clone();
            if acting == Some(key) {
                kit.stacks.extend(
                    g.inventory
                        .usable(&world.book)
                        .map(|(stack, _, _)| stack.clone()),
                );
            }
            g.inventory = kit;
            player = Some(std::mem::replace(&mut g.hero, m.hero.clone()));
            g.xp = m.xp;
        }
        let mut data =
            subject_report(&snapshot, defs, &world.book, game.as_ref(), player.as_ref())?;
        if session.is_some()
            && let Some(g) = game.as_ref().filter(|g| g.context == Context::Home)
        {
            let policy = &world.book.progression;
            let review = plan.unwrap_or_default();
            let mut plan = review.base;
            if plan.retrain && !g.story.tutor {
                return Err(Error::Unavailable);
            }
            let target = if plan.retrain {
                g.hero.level
            } else {
                policy.earned(g.xp)
            };
            if target > g.hero.level || plan.retrain && (2..=target).any(|l| policy.decision(l)) {
                if let Some((level, choice)) = review.edit {
                    (plan, data.replaced) = policy
                        .revise(&g.hero, &world.book, g.xp, plan, level, choice)
                        .map_err(|_| Error::Unavailable)?;
                }
                data.advancement = Some(
                    policy
                        .project(&g.hero, &g.inventory, g.xp, &world.book, target, plan)
                        .map_err(|_| Error::Unavailable)?
                        .1,
                );
            }
        }
        data.revision = rev;
        Ok(data)
    }
}

#[cfg(any(test, feature = "preview"))]
pub fn report(
    s: &Inspection,
    d: &Definitions,
    book: &Book,
    game: Option<&Game>,
) -> Result<Report, Error> {
    subject_report(s, d, book, game, None)
}
fn subject_report(
    s: &Inspection,
    d: &Definitions,
    book: &Book,
    game: Option<&Game>,
    player: Option<&Hero>,
) -> Result<Report, Error> {
    let build = &s.draft.build;
    let class = book
        .classes
        .iter()
        .find(|c| c.id == build.class)
        .ok_or(Error::Unavailable)?;
    let mut initial;
    let mut starting = None;
    let hero = if let Some(g) = game {
        if g.version != Game::SAVE_VERSION
            || g.release != book.release.version
            || g.hero.class != class.id
        {
            return Err(Error::Unavailable);
        }
        &g.hero
    } else {
        initial = Hero::initialize(&s.actor, &s.grants, s.level, class, book)
            .map_err(|_| Error::Unavailable)?;
        {
            let kit = Inventory::starting(book, &s.inventory, &initial)
                .map_err(|_| Error::Unavailable)?;
            kit.apply(book, &mut initial)
                .map_err(|_| Error::Unavailable)?;
            starting = Some(kit);
        }
        &initial
    };
    let scores = hero.attributes;
    let race = d
        .races
        .iter()
        .find(|x| x.id == build.race)
        .ok_or(Error::Unavailable)?;
    let bg = d
        .backgrounds
        .iter()
        .find(|x| x.id == build.background)
        .ok_or(Error::Unavailable)?;
    let mut class_name = d
        .classes
        .iter()
        .find(|x| x.id == build.class)
        .ok_or(Error::Unavailable)?
        .display_name
        .clone();
    if let Some(path) = &hero.path {
        class_name.push_str(&format!(" / {path}"));
    }
    let package = d
        .packages
        .iter()
        .find(|x| x.id == build.package)
        .ok_or(Error::Unavailable)?
        .display_name
        .clone();
    let mut r = Report {
        replaced: vec![],
        class_id: build.class.clone(),
        advancement: None,
        id: s.id.0.to_string(),
        revision: None,
        name: s.draft.name.clone(),
        pronouns: s.draft.pronouns.clone(),
        level: hero.level,
        race: race.display_name.clone(),
        class: class_name,
        background: bg.display_name.clone(),
        package,
        attributes: std::array::from_fn(|i| {
            Score(
                build.allocation.purchased[i],
                scores[i],
                modifier(scores[i]),
                hero.save_bonus(class, ATTRIBUTES[i], scores[i]),
                s.actor.attributes[i].saturating_sub(build.allocation.purchased[i]),
                class.saves.contains(&ATTRIBUTES[i]),
            )
        }),
        boosts: vec![],
        skills: vec![],
        items: vec![],
        knowledge: Some(bg.starting_knowledge.clone()),
        pending: vec![],
        traits: vec![],
        combat: None,
    };
    {
        for (text, source) in book
            .guide
            .training(build)
            .into_iter()
            .zip([&r.race, &r.background])
        {
            if let Some(text) = text {
                r.pending.push((text, source.clone()));
            }
        }
        for t in d.traits.iter().filter(|x| build.traits.contains(&x.id)) {
            let (benefit, drawback) = book
                .guide
                .trait_text
                .get(&t.id)
                .cloned()
                .ok_or(Error::Unavailable)?;
            r.traits.push((t.display_name.clone(), benefit, drawback));
        }
        for k in &d.skills {
            let grant = s.actor.training.iter().find(|x| x.skill == k.id);
            r.skills.push(Training(
                k.id.clone(),
                k.display_name.clone(),
                k.attribute as u8,
                hero.skills.get(&k.id).copied().unwrap_or(0),
                hero.check_bonus(&k.id, scores[k.attribute as usize]),
                grant.map(|g| format!("{:?}", g.source)),
                grant.is_some_and(|g| g.selected),
                {
                    use protocol::inspection::TrainingRank as R;
                    match hero.training.get(&k.id) {
                        Some(game_rules::Rank::Expert) => R::Expert,
                        Some(game_rules::Rank::Master) => R::Master,
                        Some(game_rules::Rank::Trained) => R::Trained,
                        _ => R::Untrained,
                    }
                },
            ));
        }
        r.skills.sort_by(|a, b| a.1.cmp(&b.1));
    }
    let inventory = game
        .map(|g| &g.inventory)
        .or(starting.as_ref())
        .ok_or(Error::Unavailable)?;
    {
        let inv = inventory;
        let base = inv.base_skills(book).map_err(|_| Error::Unavailable)?;
        for (n, skill) in r.skills.iter().enumerate() {
            let gear = base.get(&skill.0).copied().unwrap_or_default();
            let gear = gear
                + inv
                    .stacks
                    .iter()
                    .filter(|s| s.worn.is_some())
                    .map(|s| s.skill_bonus(&skill.0))
                    .max()
                    .unwrap_or(0);
            let trained = hero
                .training
                .get(&skill.0)
                .map_or(0, |rank| rank.bonus(hero.proficiency));
            let path = skill.3 - trained - i16::from(gear);
            if path > 0 || gear > 0 {
                r.boosts.push((
                    n as u8,
                    path.try_into().map_err(|_| Error::Unavailable)?,
                    gear,
                ));
            }
        }
    }
    let mut weapon_stat = 0;
    for x in inventory.stacks.iter().filter(|x| x.room.is_none()) {
        let worn = x.worn.is_some();
        let id = &x.item;
        let state = if x.found { "Found" } else { "Secured" };
        let slot = x.worn.map_or_else(String::new, |slot| format!(" {slot:?}"));
        let mut source = format!("{state} x{} #{}{slot}", x.count, x.key);
        let gear = book
            .gear
            .iter()
            .find(|v| worn && v.id == *id)
            .map(|v| match v.effect {
                Equipment::Weapon { style, .. } => {
                    weapon_stat = style.attribute(scores) as u8;
                    Gear::Weapon(format!("{style:?}"))
                }
                Equipment::Light(n) => Gear::Armor(
                    "Light".into(),
                    n,
                    v.effect.armor_dex(modifier(hero.dexterity)),
                ),
                Equipment::Medium(n) => Gear::Armor(
                    "Medium".into(),
                    n,
                    v.effect.armor_dex(modifier(hero.dexterity)),
                ),
                Equipment::Heavy(n) => Gear::Armor("Heavy".into(), n, 0),
                Equipment::Shield(n) => Gear::Shield(n),
            });
        let good = book.good(id).map_err(|_| Error::Unavailable)?;
        if worn {
            if let Some(roll) = &x.roll {
                source.push_str(&format!(" / {}", roll.details(good, hero, book)));
            }
            let properties = inventory::properties(book, good);
            if !properties.is_empty() {
                source.push_str(&format!(" / {properties}"));
            }
        }
        let needs = good
            .requires
            .iter()
            .map(|key| {
                d.proficiencies
                    .iter()
                    .find(|p| p.id == *key)
                    .map(|p| p.display_name.clone())
                    .ok_or(Error::Unavailable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let entry = Item(
            x.title(good),
            source,
            needs,
            gear.or_else(|| worn.then_some(Gear::Accessory))
                .or_else(|| {
                    good.usage
                        .as_ref()
                        .map(|u| Gear::Usable(u.description(&book.guide), x.count))
                }),
        );
        r.items.push(entry);
    }
    if let Some(g) = game
        && let Context::Dungeon(run) = &g.context
    {
        r.items.extend(
            run.possessions(book)
                .map(|d| Item(d.name.clone(), "Expedition".into(), vec![], None)),
        );
        for key in &run.keys {
            r.items.push(Item(
                format!("{key:?} key"),
                "Expedition".into(),
                vec![],
                Some(Gear::Key),
            ))
        }
    }
    let origin = book.guide.background(build);
    let travel = game
        .and_then(|g| match &g.context {
            Context::Dungeon(r) => Some(r.trail.len()),
            _ => None,
        })
        .unwrap_or_default();
    let mut stats = statistics(hero, class, book, game, weapon_stat, player)?;
    stats.supplies = inventory::supplies(inventory, book)?;
    stats.initiative = modifier(scores[1]) + origin.initiative();
    let mut armor = 10 + modifier(scores[1]);
    let mut shield = 0;
    for item in &r.items {
        match &item.3 {
            Some(Gear::Armor(_, base, dex)) => armor = base + dex,
            Some(Gear::Shield(n)) => shield = *n,
            _ => {}
        }
    }
    stats.adjustments = [
        stats.ac - armor - shield,
        hero.weapon_modifier - modifier(scores[weapon_stat as usize]),
        stats.ability_attack - hero.accuracy() - modifier(scores[class.attribute as usize]),
    ];
    stats.situational = r
        .skills
        .iter()
        .enumerate()
        .filter_map(|(i, k)| {
            let extra = origin.adjustment(&k.0, travel);
            (extra != 0).then_some((i as u8, extra))
        })
        .collect();
    r.combat = Some(stats);
    if r.items.len() > 64 {
        let total = r.items.len();
        r.items
            .retain(|i| i.3.is_some() && !matches!(i.3, Some(Gear::Usable(..))));
        let n = total - r.items.len();
        if n > 0 {
            r.items.push(Item(
                format!("{n} carried stacks"),
                "Open inventory for details".into(),
                vec![],
                None,
            ))
        }
    }
    Ok(r)
}
fn statistics(
    h: &Hero,
    c: &Discipline,
    book: &Book,
    game: Option<&Game>,
    weapon_stat: u8,
    player: Option<&Hero>,
) -> Result<Statistics, Error> {
    let run = game.and_then(|g| match &g.context {
        Context::Dungeon(r) => Some(r),
        _ => None,
    });
    let battle = run.and_then(|r| r.encounter.as_deref());
    let founder;
    let battle = match battle {
        Some(b) if b.actor() != 0 && player.is_none() => {
            founder = b.founder_view().map_err(|_| Error::Unavailable)?;
            Some(&founder)
        }
        other => other,
    };
    let location = match game {
        Some(g) => scene::project(book, g, 0, &[], false)?.location,
        None => "Before first play".into(),
    };
    let mut actions = vec![];
    let empty = Inventory::default();
    let choices = match battle {
        Some(b) => b.choices(h, c, book, &empty),
        None => Choice::list(h, c, book, &empty),
    }
    .map_err(|_| Error::Unavailable)?;
    for a in choices {
        let dice = match a.skill {
            Skill::Weapon => format!("1d{}", h.weapon as u8),
            Skill::Ability(n) => c
                .skills
                .iter()
                .find(|x| x.id == n)
                .and_then(|x| x.effective(h).ok()?.damage.clone())
                .unwrap_or_default(),
            _ => continue,
        };
        let damage = a
            .ordinary_damage()
            .map(|bounds| (dice, a.damage_modifier(), bounds));
        actions.push(Technique(
            OptionView {
                strength: a.strength,
                regrowth_hp: book.progression.regrowth_hp,
                item_effect: None,
                rider: a.rider,
                skill: a.skill,
                reason: a.availability(battle, h).filter(|reason| {
                    *reason != protocol::play::Reason::Full
                        || !battle.is_some_and(|b| {
                            !b.ally_choices(
                                &a,
                                player.unwrap_or(h),
                                game.and_then(|g| g.company.as_ref()),
                            )
                            .is_empty()
                        })
                }),
                aim: a.aim,
                quick: a.quick,
                cost: a.cost,
                element: a.element,
                stock: 0,
                effect: a.effect,
                heal: a.healing,
                name: a.name,
                previews: vec![],
            },
            damage,
            a.dice.as_ref().map(|_| h.accuracy() + a.modifier),
        ));
    }
    Ok(Statistics {
        gain: c.gain,
        reset_after_battle: c.reset_after_battle,
        fatal_wounds: book.progression.fatal_wounds,
        condition: h.health.active(book).map(|v| {
            let mut text = format!("{} Rest at the tavern.", v.description);
            for t in book
                .goods
                .iter()
                .filter(|t| t.usage.as_ref().is_some_and(|u| u.cures(h)))
            {
                text.push_str(&format!(" Or use {}.", t.name));
            }
            (v.name.clone(), v.attack, text)
        }),
        initiative: 0,
        formation: battle.map_or(0, |b| b.formation_modifier(h)),
        adjustments: [0; 3],
        situational: vec![],
        passive: 10 + book.guide.perception(h).map_err(|_| Error::Unavailable)?,
        health: if let Some(g) = game.filter(|g| matches!(g.context, Context::Fallen)) {
            let count = g.company.as_ref().map_or(0, |t| t.members.len());
            Some(format!("Deceased / {count} companions archived"))
        } else {
            (!h.health.clear()).then(|| h.health.description(book))
        },
        release: book.release.version,
        location,
        dungeon: run.and_then(|r| r.spec.name(book).map(str::to_owned)),
        carried: run.map(|r| r.gold.into()),
        gold: game.map_or(0, |g| g.gold),
        xp: game.map_or(0, |g| g.xp),
        hp: h.hp,
        max_hp: h.max_hp,
        resource: c.resource.clone(),
        points: h.points,
        capacity: h.capacity(c),
        supplies: 0,
        ac: h.ac,
        proficiency: h.proficiency,
        attack: h.attack_bonus() + battle.map_or(0, |b| b.formation_modifier(h)),
        weapon_stat,
        ability_attack: h.accuracy()
            + h.technique_modifier(c.skills.first().and_then(|s| s.element)),
        ability_stat: c.attribute as u8,
        menu: if c.menu.is_empty() {
            "Ability".into()
        } else {
            c.menu.clone()
        },
        actions,
        effects: battle
            .into_iter()
            .flat_map(|b| b.current_effects().values())
            .chain(
                h.health
                    .effects(h.hp)
                    .filter(|_| !game.is_some_and(|g| matches!(g.context, Context::Fallen))),
            )
            .collect(),
        fighting: battle.is_some(),
        reclaimed: battle.is_some_and(|b| b.reclaimed()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::roster::CharacterReply;

    #[test]
    fn sheet_catalogue_and_budget() {
        let data = game_content::load("../../content").unwrap();
        let d = data.data();
        let book = game_content::load_play("../../content", d).unwrap();
        let mut largest = 0;
        let mut abilities = std::collections::BTreeSet::new();
        for class in &book.classes {
            for package in &d
                .classes
                .iter()
                .find(|x| x.id == class.id)
                .unwrap()
                .starting_packages
            {
                let mut build = d.recommend("tiefling", &class.id, None).unwrap();
                build.package = package.clone();
                build.traits = vec!["iron_memory".into(), "restless".into()];
                let (actor, grants) = d.resolve(&build).unwrap();
                let hero = Hero::initialize(&actor, &grants, 1, class, &book).unwrap();
                let s = Inspection {
                    id: CharacterId((i64::MAX as u64).try_into().unwrap()),
                    status: Status::Active,
                    draft: Draft {
                        name: "A".repeat(24),
                        pronouns: Some("a".repeat(48)),
                        build,
                    },
                    level: 1,
                    actor,
                    inventory: grants.iter().map(|g| g.item.clone()).collect(),
                    grants,
                };
                let mut game = Game::new(hero, 2, &book);
                game.initialize_inventory(&book, &s.inventory).unwrap();
                game.apply(&book, Command::Depart(3)).unwrap();
                game.hero.points = 0;
                for item in book.goods.iter().filter(|d| d.usage.is_some()) {
                    game.inventory.grant(&book, &item.id, 2, false).unwrap();
                }
                for action in class
                    .skills
                    .iter()
                    .filter(|a| a.unlock == Some(book.progression.path_levels[0]))
                {
                    let mut veteran = game.clone();
                    veteran.hero.level = 20;
                    veteran.hero.proficiency = 6;
                    veteran.hero.path.clone_from(&action.path);
                    let kit = Inventory::starting(&book, &s.inventory, &veteran.hero).unwrap();
                    kit.apply(&book, &mut veteran.hero).unwrap();
                    veteran.inventory = kit;
                    let mut sheet = report(&s, d, &book, Some(&veteran)).unwrap();
                    sheet.revision = Some(i64::MAX.to_string());
                    assert!(sheet.valid());
                    let size = serde_json::to_vec(&CharacterReply::Character {
                        request: u32::MAX,
                        data: Box::new(sheet),
                    })
                    .unwrap()
                    .len();
                    assert!(
                        size <= protocol::MAX_SERVER_MESSAGE_BYTES,
                        "{} {:?} {size}",
                        class.id,
                        action.path
                    );
                }
                let mut r = report(&s, d, &book, Some(&game)).unwrap();
                assert!(r.valid());
                r.revision = Some(i64::MAX.to_string());
                let c = r.combat.as_mut().unwrap();
                assert_eq!(c.ac, game.hero.ac);
                assert_eq!(c.initiative, r.attributes[1].2 + 1);
                let mut hurt = game.clone();
                hurt.hero.health = Health {
                    condition: Some((1, -1)),
                    exhausted: true,
                    wounds: 3,
                };
                let sick = report(&s, d, &book, Some(&hurt)).unwrap();
                let stats = sick.combat.unwrap();
                assert_eq!(stats.attack, c.attack - 1);
                assert_eq!(stats.ability_attack, c.ability_attack - 1);
                assert_eq!(stats.passive, c.passive - 1);
                assert_eq!(stats.effects.len(), 2);
                assert_eq!(stats.condition.unwrap().0, "Fever");
                for (before, after) in r.attributes.iter().zip(sick.attributes) {
                    assert_eq!(after.3, before.3 - 2);
                }
                assert_eq!(c.attack, game.hero.attack_bonus());
                assert_eq!(c.actions.len(), 5);
                for a in &c.actions[1..] {
                    abilities.insert(a.0.name.clone());
                    if a.0.cost > 0 {
                        assert_eq!(a.0.reason, Some(protocol::play::Reason::Depleted));
                    }
                }
                for skill in &r.skills {
                    assert_eq!(skill.4, skill.3 + r.attributes[skill.2 as usize].2);
                    assert_eq!(
                        skill.3,
                        game.hero.skills.get(&skill.0).copied().unwrap_or_default()
                    )
                }
                c.effects = vec![
                    (protocol::play::Condition::Burn, 2),
                    (protocol::play::Condition::Weaken, 1),
                ];
                let bytes = serde_json::to_vec(&CharacterReply::Character {
                    request: u32::MAX,
                    data: Box::new(r),
                })
                .unwrap();
                largest = largest.max(bytes.len());
                assert!(
                    bytes.len() <= protocol::MAX_SERVER_MESSAGE_BYTES,
                    "{} {}",
                    class.id,
                    bytes.len()
                );
            }
        }
        assert_eq!(abilities.len(), 36);
        println!("Largest sampled inspection {largest} bytes");
    }
}
