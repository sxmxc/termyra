//! Read both releases and ownership at one snapshot. Never initialize a game on inspection.
use super::*;
use engine::{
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
        self.member_report(None, world, id, session, revision).await
    }
    pub async fn member_report(
        &self,
        member: Option<u64>,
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
        let row: Option<(i64, String, Option<String>)> = sqlx::query_as(
            "SELECT revision,state::text,CASE WHEN release<>$4 THEN definitions::text END
 FROM play_states s JOIN play_releases r ON r.realm=s.realm AND r.digest=s.release
 WHERE s.realm=$1 AND owner=$2 AND character_id=$3",
        )
        .bind(&world.realm)
        .bind(self.owner)
        .bind(key)
        .bind(&world.digest)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        let (rev, mut game, mut old) = match row {
            Some((rev, state, old)) => (
                Some(rev.to_string()),
                Some(decode::<Game>(&state)?),
                old.as_deref().map(decode::<Book>).transpose()?,
            ),
            None => (None, None, None),
        };
        if revision.is_some() && revision != rev.as_deref() {
            return Err(Error::Unavailable);
        }
        let defs = if snapshot.current_release {
            Some(self.store.catalog())
        } else {
            snapshot.release.as_ref()
        };
        extend_catalogue(old.as_mut())?;
        if let Some(g) = &mut game {
            g.initialize_inventory(
                old.as_ref().unwrap_or(&world.book),
                &snapshot.inventory,
                &snapshot.actor,
            )
            .map_err(|_| Error::Unavailable)?;
        }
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
                        if run.encounter.is_none() && run.battle.is_none());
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
                .filter(|t| t.company.founder() == id)
                .and_then(|t| {
                    t.members
                        .iter()
                        .chain(&t.candidates)
                        .find(|m| m.key() == key)
                })
                .ok_or(Error::Unavailable)?;
            snapshot.draft.build = if let Some(build) = &m.build {
                build.clone()
            } else {
                let catalog = defs.ok_or(Error::Unavailable)?;
                let race = catalog
                    .races
                    .iter()
                    .find(|r| r.display_name == m.race)
                    .ok_or(Error::Unavailable)?;
                catalog
                    .recommend(&race.id, &m.hero.class, Some(&m.background))
                    .map_err(|_| Error::Unavailable)?
            };
            snapshot.draft.name.clone_from(&m.name);
            snapshot.draft.pronouns = None;
            snapshot.actor = m.actor.clone();
            snapshot.level = 1;
            g.inventory = Some(m.kit.clone());
            player = Some(std::mem::replace(&mut g.hero, m.hero.clone()));
            g.xp = m.xp;
            if acting.is_none() {
                g.pack.clear();
            }
        }
        let mut data = subject_report(
            &snapshot,
            defs,
            old.as_ref().unwrap_or(&world.book),
            game.as_ref(),
            player.as_ref(),
        )?;
        data.revision = rev;
        Ok(data)
    }
}

#[cfg(any(test, feature = "preview"))]
pub fn report(
    s: &Inspection,
    d: Option<&Definitions>,
    book: &Book,
    game: Option<&Game>,
) -> Result<Report, Error> {
    subject_report(s, d, book, game, None)
}
fn subject_report(
    s: &Inspection,
    d: Option<&Definitions>,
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
        if g.version != 2 || g.release != book.release.version || g.hero.class != class.id {
            return Err(Error::Unavailable);
        }
        &g.hero
    } else {
        initial = Hero::initialize(&s.actor, &s.grants, s.level, class, &book.gear)
            .map_err(|_| Error::Unavailable)?;
        if book.release.version >= 10 && !s.inventory.is_empty() {
            let kit = Inventory::starting(book, &s.inventory, &s.actor, false, initial.proficiency)
                .map_err(|_| Error::Unavailable)?;
            kit.apply(book, &mut initial)
                .map_err(|_| Error::Unavailable)?;
            starting = Some(kit);
        }
        &initial
    };
    let scores = if hero.attributes == [0; 6] {
        s.actor.attributes
    } else {
        hero.attributes
    };
    let mut r = Report {
        id: s.id.0.to_string(),
        revision: None,
        name: s.draft.name.clone(),
        pronouns: s.draft.pronouns.clone(),
        level: hero.level,
        race: "Race unknown".into(),
        class: "Class N/A".into(),
        background: "Unknown background".into(),
        package: "Unknown package".into(),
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
        knowledge: None,
        pending: vec![],
        traits: vec![],
        combat: None,
    };
    if let Some(d) = d {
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
        r.race = race.display_name.clone();
        r.class = d
            .classes
            .iter()
            .find(|x| x.id == build.class)
            .ok_or(Error::Unavailable)?
            .display_name
            .clone();
        if let Some(path) = &hero.path {
            r.class.push_str(&format!(" / {path}"));
        }
        r.background = bg.display_name.clone();
        r.package = d
            .packages
            .iter()
            .find(|x| x.id == build.package)
            .ok_or(Error::Unavailable)?
            .display_name
            .clone();
        r.knowledge = Some(bg.starting_knowledge.clone());
        if let Some(guide) = &book.guide {
            for (text, source) in guide
                .training(build)
                .into_iter()
                .zip([&r.race, &r.background])
            {
                if let Some(text) = text {
                    r.pending.push((text, source.clone()));
                }
            }
        }
        for t in d.traits.iter().filter(|x| build.traits.contains(&x.id)) {
            let (benefit, drawback) = book
                .guide
                .as_ref()
                .and_then(|g| g.trait_text.get(&t.id))
                .cloned()
                .unwrap_or_else(|| {
                    (
                        "Dormant in this release".into(),
                        "Dormant in this release".into(),
                    )
                });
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
            ));
        }
        r.skills.sort_by(|a, b| a.1.cmp(&b.1));
    }
    let inventory = game
        .and_then(|g| g.inventory.as_ref())
        .or(starting.as_ref());
    if let Some(inv) = inventory {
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
            let trained = s
                .actor
                .training
                .iter()
                .find(|x| x.skill == skill.0)
                .map_or(0, |x| i16::from(x.rank.bonus() / 2) * hero.proficiency);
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
    let mut owned = s.inventory.clone();
    let mut weapon_stat = 0;
    let mut ids = vec![];
    if let Some(i) = inventory {
        owned.clear();
        for x in i.stacks.iter().filter(|x| x.room.is_none()) {
            let state = if x.found { "Found" } else { "Secured" };
            let slot = x
                .worn
                .map_or_else(String::new, |slot| format!(" {slot:?} worn"));
            ids.push((
                x.item.clone(),
                format!("{state} x{} #{}{slot}", x.count, x.key),
                true,
                x.worn.is_some(),
            ));
        }
    } else {
        for grant in &s.grants {
            let present = owned
                .iter()
                .position(|id| *id == grant.item)
                .map(|n| owned.remove(n))
                .is_some();
            ids.push((
                grant.item.clone(),
                format!("{:?}", grant.source),
                present,
                present,
            ));
        }
    }
    let mut stacks = inventory
        .into_iter()
        .flat_map(|i| &i.stacks)
        .filter(|s| s.room.is_none());
    for (id, source, present, worn) in ids {
        let gear = book
            .gear
            .iter()
            .find(|v| worn && v.id == id)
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
        let mut entry = item(d, &id, source, present, gear);
        if let Ok(g) = book.good(&id) {
            entry.0 = stacks.next().map_or_else(|| g.name.clone(), |s| s.title(g));
            if worn {
                let properties = inventory::properties(book, g);
                if !properties.is_empty() {
                    entry.1 = entry.1.replace(" worn", &format!(" / {properties} worn"));
                }
            }
        }
        r.items.push(entry);
    }
    for id in owned {
        r.items.push(item(d, &id, "Inventory".into(), true, None))
    }
    if let Some(g) = game {
        if let Context::Dungeon(run) = &g.context {
            for key in &run.keys {
                r.items.push(Item(
                    format!("{key:?} key"),
                    "Expedition".into(),
                    vec![],
                    true,
                    Some(Gear::Key),
                ))
            }
        }
        for (i, id) in g.pack.iter().enumerate() {
            if g.pack[..i].contains(id) {
                continue;
            }
            let count = g.pack.iter().filter(|v| *v == id).count() as u8;
            let tonic = book
                .tonics
                .iter()
                .find(|x| x.id == *id)
                .ok_or(Error::Unavailable)?;
            r.items.push(Item(
                tonic.name.clone(),
                "Pack".into(),
                vec![],
                true,
                Some(Gear::Tonic(tonic.healing, count)),
            ));
        }
    }
    let origin = book
        .guide
        .as_ref()
        .map(|g| g.background(build))
        .unwrap_or_default();
    let travel = game
        .and_then(|g| match &g.context {
            Context::Dungeon(r) => Some(r.trail.len()),
            _ => None,
        })
        .unwrap_or_default();
    let mut stats = statistics(hero, class, book, game, weapon_stat, player)?;
    stats.initiative = modifier(scores[1]) + origin.initiative();
    let mut armor = 10 + modifier(scores[1]);
    let mut shield = 0;
    for item in &r.items {
        match &item.4 {
            Some(Gear::Armor(_, base, dex)) => armor = base + dex,
            Some(Gear::Shield(n)) => shield = *n,
            _ => {}
        }
    }
    stats.adjustments = [
        stats.ac - armor - shield,
        hero.weapon_modifier - modifier(scores[weapon_stat as usize]),
        hero.ability_modifier - modifier(scores[class.attribute as usize]),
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
    if inventory.is_some()
        && (r.items.len() > 64
            || serde_json::to_vec(&r)
                .map_err(|_| Error::Unavailable)?
                .len()
                > 3850)
    {
        let total = r.items.len();
        r.items.retain(|i| i.4.is_some() || i.1.ends_with(" worn"));
        let n = total - r.items.len();
        if n > 0 {
            r.items.push(Item(
                format!("{n} carried stacks"),
                "Open inventory for details".into(),
                vec![],
                true,
                None,
            ))
        }
    }
    Ok(r)
}
fn item(
    d: Option<&Definitions>,
    id: &str,
    source: String,
    owned: bool,
    gear: Option<Gear>,
) -> Item {
    let def = d.and_then(|d| d.items.iter().find(|i| i.id == id));
    let needs = def
        .into_iter()
        .flat_map(|i| &i.required_proficiencies)
        .map(|key| {
            d.and_then(|d| d.proficiencies.iter().find(|p| p.id == *key))
                .map_or_else(|| "Unknown proficiency".into(), |p| p.display_name.clone())
        })
        .collect();
    Item(
        def.map_or_else(|| "Unknown item".into(), |i| i.display_name.clone()),
        source,
        needs,
        owned,
        gear,
    )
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
    let choices = match battle {
        Some(b) => b.choices(h, c, book, &[]),
        None => Choice::list(h, c, book, &[]),
    }
    .map_err(|_| Error::Unavailable)?;
    for a in choices {
        let dice = match a.skill {
            Skill::Weapon => format!("1d{}", h.weapon as u8),
            Skill::Ability(0) => c.damage.clone(),
            Skill::Ability(n) => c
                .skills
                .iter()
                .find(|x| x.id == n)
                .and_then(|x| x.damage.clone())
                .unwrap_or_default(),
            _ => continue,
        };
        let damage = a
            .ordinary_damage(book.release.version < 4)
            .map(|bounds| (dice, a.modifier, bounds));
        actions.push(Technique(
            OptionView {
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
        ));
    }
    Ok(Statistics {
        initiative: 0,
        adjustments: [0; 3],
        situational: vec![],
        passive: 10 + h.check_bonus("perception", h.attributes[4]),
        health: if let Some(g) = game.filter(|g| matches!(g.context, Context::Fallen)) {
            let count = g.company.as_ref().map_or(0, |t| t.members.len());
            Some(format!("Deceased / {count} companions archived"))
        } else {
            (!h.health.clear()).then(|| h.health.description())
        },
        release: book.release.version,
        location,
        dungeon: run.map(|r| {
            if r.spec.name.is_empty() {
                book.release.theme.clone()
            } else {
                r.spec.name.clone()
            }
        }),
        carried: run.map(|r| r.gold.into()),
        gold: game.map_or(0, |g| g.gold),
        xp: game.map_or(0, |g| g.xp),
        hp: h.hp,
        max_hp: h.max_hp,
        resource: format!("{:?}", c.resource),
        points: h.points,
        capacity: c.capacity,
        tonics: game.map_or(0, |g| g.pack.len() as u8),
        ac: h.ac,
        proficiency: h.proficiency,
        attack: h.attack_bonus()
            - 2 * i16::from(!h.ranged && battle.is_some_and(|b| b.rear_melee())),
        weapon_stat,
        ability_attack: h.ability_bonus(),
        ability_stat: c.attribute as u8,
        menu: if c.menu.is_empty() {
            "Ability".into()
        } else {
            c.menu.clone()
        },
        actions,
        effects: battle
            .into_iter()
            .flat_map(|b| b.effects.0.iter().copied())
            .chain(
                h.health
                    .effects(h.hp)
                    .filter(|_| !game.is_some_and(|g| matches!(g.context, Context::Fallen))),
            )
            .collect(),
        fighting: battle.is_some() || run.is_some_and(|r| r.battle.is_some()),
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
                let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
                let mut s = Inspection {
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
                    release: None,
                    current_release: true,
                };
                let mut game = Game::new(book.release.starting_location.clone(), hero, 2, &book);
                game.apply(&book, Command::Depart(3)).unwrap();
                game.hero.points = 0;
                game.pack = (0..8)
                    .map(|i| book.tonics[i % book.tonics.len()].id.clone())
                    .collect();
                for action in class.skills.iter().filter(|a| a.unlock == Some(5)) {
                    let mut veteran = game.clone();
                    veteran.hero.level = 20;
                    veteran.hero.proficiency = 6;
                    veteran.hero.path.clone_from(&action.path);
                    let mut sheet = report(&s, Some(d), &book, Some(&veteran)).unwrap();
                    sheet.revision = Some(i64::MAX.to_string());
                    assert!(sheet.valid());
                    let size = serde_json::to_vec(&CharacterReply::Character {
                        request: u32::MAX,
                        data: Box::new(sheet),
                    })
                    .unwrap()
                    .len();
                    assert!(
                        size <= protocol::LIMIT,
                        "{} {:?} {size}",
                        class.id,
                        action.path
                    );
                }
                let mut r = report(&s, Some(d), &book, Some(&game)).unwrap();
                assert!(r.valid());
                r.revision = Some(i64::MAX.to_string());
                let c = r.combat.as_mut().unwrap();
                assert_eq!(c.ac, game.hero.ac);
                assert_eq!(c.initiative, r.attributes[1].2 + 1);
                let mut hurt = game.clone();
                hurt.hero.health = Health {
                    sick: true,
                    exhausted: true,
                    wounds: 3,
                };
                let sick = report(&s, Some(d), &book, Some(&hurt)).unwrap();
                let stats = sick.combat.unwrap();
                assert_eq!(stats.attack, c.attack - 1);
                assert_eq!(stats.ability_attack, c.ability_attack - 1);
                assert_eq!(stats.passive, c.passive - 1);
                assert_eq!(stats.effects.len(), 3);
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
                    assert_eq!(skill.5.is_some(), skill.3 > 0)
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
                    bytes.len() <= protocol::LIMIT,
                    "{} {}",
                    class.id,
                    bytes.len()
                );
                s.inventory.clear();
                let old = report(&s, Some(d), &book, Some(&game)).unwrap();
                assert!(
                    old.items
                        .iter()
                        .take(s.grants.len())
                        .all(|i| !i.3 && i.4.is_none())
                );
                s.grants.clear();
                let legacy = report(&s, None, &book, None).unwrap();
                assert!(legacy.valid() && legacy.items.is_empty());
                assert_eq!(
                    legacy.combat.unwrap().actions[0].1.as_ref().unwrap().0,
                    "1d4"
                );
            }
        }
        assert_eq!(abilities.len(), 36);
        println!("Largest sampled inspection {largest} bytes");
    }
}
