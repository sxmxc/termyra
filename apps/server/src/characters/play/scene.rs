//! Only discovered facts cross this boundary.
use super::*;
use engine::combat::{Action, Strike};
use engine::resolution::Edge;
use protocol::play::{
    ChoiceView, Contract, DungeonBoard, PlayState, Service as PublicService, Tavern,
};
pub(super) fn command(action: Move) -> Command {
    use Move::*;
    match action {
        Parley => Command::Parley,
        Lead(id) => Command::Lead(id),
        Company(op) => Command::Company(op),
        Inventory(op) => Command::Inventory(op),
        Interact(i, v) => Command::Interact(i, domain(v)),
        Depart(id) => Command::Depart(id),
        North => Command::Walk(Direction::North),
        South => Command::Walk(Direction::South),
        East => Command::Walk(Direction::East),
        West => Command::Walk(Direction::West),
        Decide(d) => Command::Decide(d),
        Attack => Command::Fight(Action::Attack),
        Ability => Command::Fight(Action::Ability),
        Defend => Command::Fight(Action::Defend),
        Take => Command::Take,
        TakeGold => Command::TakeGold,
        Drink => Command::Drink,
        Extract => Command::Extract,
        Abandon => Command::Abandon,
        Rest => Command::Rest,
        DeathSave => Command::DeathSave,
    }
}
fn strike(who: &str, s: &Strike) -> String {
    let result = if s.roll.kept == 20 {
        "critical"
    } else if s.roll.hits() {
        "hit"
    } else {
        "miss"
    };
    format!(
        "{who} · {} {:+} vs {} · {result} · {} damage",
        s.roll.kept, s.roll.bonus, s.roll.target, s.damage
    )
}
pub(super) fn history(events: &[Event], hard: bool) -> Vec<String> {
    let mut log = vec![];
    for event in events {
        match event {
            Event::HealthChanged(name, old, new) => {
                if old.sick != new.sick {
                    log.push(format!(
                        "{name} {}",
                        if new.sick {
                            "contracts Fever. Attack rolls -1."
                        } else {
                            "recovers from Fever."
                        }
                    ));
                }
                if old.exhausted != new.exhausted {
                    log.push(format!(
                        "{name} {}",
                        if new.exhausted {
                            "is exhausted. Checks -1."
                        } else {
                            "recovers from exhaustion."
                        }
                    ));
                }
                if old.wounds != new.wounds {
                    log.push(if new.wounds == 0 {
                        format!("{name} heals all wounds.")
                    } else {
                        format!(
                            "{name} / {} wound{}. Saves -{}.",
                            new.wounds,
                            if new.wounds == 1 { "" } else { "s" },
                            new.wounds.min(2)
                        )
                    });
                }
            }
            Event::LostMember(name) => log.push(format!("{name} died of wounds. Loans returned.")),
            Event::Abandoned(xp) => log.push(format!("Abandoned / +{xp} XP. Field loot lost.")),
            Event::Accord(text) => log.push(text.clone()),
            Event::Leading(name) => log.push(format!("{name} takes the lead.")),
            Event::Company(_) => log.push("Company updated.".into()),
            Event::Inventory(_) => log.push("Inventory updated.".into()),
            Event::Victory(_) => {
                log.push("Victory. Type loot to inspect, take all to collect what fits.".into())
            }
            Event::Combat(result, _) => match result {
                Some(wire::BattleResult::Escaped) => {
                    log.push("Escaped to safety. The expedition continues.".into())
                }
                Some(wire::BattleResult::Victory) => {
                    log.push("Victory. Type loot to inspect, take all to collect what fits.".into())
                }
                _ => {}
            },
            Event::Interaction(out) => {
                if let Some((leader, helper)) = &out.participants {
                    log.push(match helper {
                        Some(name) => format!("{leader} leads. {name} assists (advantage)."),
                        None => format!("{leader} leads."),
                    });
                }
                log.push(out.text.clone());
            }
            Event::Arrived {
                opening,
                save,
                revisit,
                noticed,
            } => {
                if *revisit {
                    log.push("You retrace your steps.".into())
                }
                if *noticed {
                    log.push("You notice a trap before touching the mechanism.".into())
                }
                if let Some(roll) = save {
                    log.push(format!(
                        "Falling stone · DEX {} {:+} vs 10 · {}",
                        roll.kept,
                        roll.bonus,
                        if roll.kept + roll.bonus >= 10 {
                            "avoided"
                        } else {
                            "1 damage"
                        }
                    ))
                }
                if let Some(hit) = opening {
                    log.push(strike("Enemy", hit))
                }
            }
            Event::Fought(turn) => {
                log.push(
                    turn.player
                        .as_ref()
                        .map_or_else(|| "You defend.".into(), |s| strike("You", s)),
                );
                if turn.healed > 0 {
                    log.push(format!("Recovered {} HP.", turn.healed))
                }
                if let Some(hit) = &turn.enemy {
                    log.push(strike("Enemy", hit))
                } else {
                    log.push("Enemy defeated.".into())
                }
            }
            Event::Returned {
                gold,
                xp,
                completed,
            } => log.push(format!(
                "{} · +{gold} gold · +{xp} XP",
                if *completed { "Complete" } else { "Extracted" }
            )),
            Event::Pocketed(key) => log.push(format!("You pocket the {key:?} key.")),
            Event::Packed {
                gold,
                units,
                remaining,
            } => log.push(format!(
                "Packed {units} item(s) and {gold} gold.{}",
                if *remaining {
                    " Too heavy for more. Use loot to review."
                } else {
                    ""
                }
            )),
            Event::Taken(n, tonic) => log.push(format!(
                "Packed {n} gold{}.",
                if tonic.is_some() { " and a tonic" } else { "" }
            )),
            Event::Restored(hp, n) => log.push(format!("Recovered {hp} HP and {n} resource.")),
            Event::Drank(n) => log.push(format!("Recovered {n} HP.")),
            Event::Rested => {}
            Event::Downed => log.push(
                "Incapacitated. Three saves stabilize you. Three failures mean death.".into(),
            ),
            Event::Saved { roll, result, .. } => log.push(format!(
                "Death save {} vs 10 · {}",
                roll.kept,
                match result {
                    Some(Fate::Died) if hard => "Permanent death",
                    Some(Fate::Died) => "Revived at the tavern. Expedition spoils lost.",
                    Some(Fate::Stabilized) => "Rescued. Expedition spoils lost.",
                    None if roll.kept >= 10 => "Success",
                    None => "Failure",
                }
            )),
            Event::Departed => log.push("Find and defeat the keeper.".into()),
        }
    }
    log
}
fn party(game: &Game) -> Vec<wire::PartyMember> {
    let Some(team) = &game.company else {
        return vec![];
    };
    if team.company.active().is_empty() {
        return vec![];
    }
    let member = |id, name: String, back, h: &Hero| {
        wire::PartyMember(id, name, h.class.clone(), back, h.hp, h.max_hp, h.points)
    };
    std::iter::once(member(0, "Player".into(), team.founder_back, &game.hero))
        .chain(team.active().enumerate().map(|(i, m)| {
            member(
                engine::encounter::FIRST_ALLY + i as u16,
                m.name.clone(),
                m.back,
                &m.hero,
            )
        }))
        .collect()
}
pub fn project(
    book: &Book,
    game: &Game,
    revision: i64,
    events: &[Event],
    hard: bool,
) -> Result<Scene, Error> {
    use Move::*;
    let hero = game.acting_companion().map_or(&game.hero, |m| &m.hero);
    let class = book
        .classes
        .iter()
        .find(|c| c.id == hero.class)
        .ok_or(Error::Unavailable)?;
    let mut details = vec![];
    let mut choices = vec![];
    details.push(format!("Tonics {}", game.pack.len()));
    let mut offer = |action, label: String| choices.push(ChoiceView { action, label });
    let (location, description, state) = match &game.context {
        Context::Fallen => (
            "Memorial".into(),
            "Your expedition has ended. Return to the roster.".into(),
            PlayState::Memorial,
        ),
        Context::Home => {
            let home = book
                .locations
                .iter()
                .find(|l| l.id == game.home)
                .ok_or(Error::Unavailable)?;
            let boss = book
                .enemies
                .iter()
                .find(|e| e.id == book.release.boss)
                .ok_or(Error::Unavailable)?;
            let mut families = Vec::new();
            let mut destinations = vec![];
            let mut contracts = vec![];
            for e in game.board().ok_or(Error::Unavailable)? {
                let destination = if let Some(f) = e.spec.definition(book) {
                    let index = if let Some(index) = families.iter().position(|id| *id == &f.id) {
                        index
                    } else {
                        families.push(&f.id);
                        destinations.push(wire::Destination {
                            family: f.title.clone(),
                            objective: if e.spec.case(book).is_some() {
                                e.spec.alternatives(book).ok_or(Error::Unavailable)?
                            } else {
                                match f.alternative {
                                    Some(Alternative::Survey) => {
                                        "Map all but one and return or slay".into()
                                    }
                                    Some(Alternative::Patrol) => "Clear patrols or slay".into(),
                                    None => f.objective.clone(),
                                }
                            },
                            boss: book
                                .enemies
                                .iter()
                                .find(|v| v.id == f.boss)
                                .ok_or(Error::Unavailable)?
                                .name
                                .clone(),
                            warning: if let Some(side) = &f.relief {
                                let standing = game
                                    .inventory
                                    .as_ref()
                                    .and_then(|i| i.favors.get(&f.id))
                                    .copied()
                                    .unwrap_or(0);
                                format!(
                                    "{} / {} favor {standing} / aid +{} XP",
                                    f.warnings(),
                                    side.group,
                                    side.bonus
                                )
                            } else {
                                f.warnings()
                            },
                        });
                        destinations.len() - 1
                    };
                    Some(u8::try_from(index).map_err(|_| Error::Unavailable)?)
                } else {
                    None
                };
                let rooms = book
                    .release
                    .sizes
                    .iter()
                    .find(|[a, b]| (*a..=*b).contains(&e.spec.size))
                    .map_or(e.spec.size, |[a, b]| (a + b) / 2);
                contracts.push(Contract {
                    referral: e.spec.followup,
                    destination,
                    name: if let Some(task) = e.spec.task(book) {
                        if e.spec.followup {
                            format!("Referral: {task}")
                        } else {
                            task
                        }
                    } else if destination.is_some() {
                        e.spec.name.clone()
                    } else {
                        String::new()
                    },
                    id: e.id,
                    rooms,
                    threat: e.spec.threat,
                    bounty: e.spec.bounty,
                });
            }
            let mut services: Vec<_> = home
                .services()
                .iter()
                .map(|s| match s {
                    Service::Board => PublicService::Board,
                    Service::Rest => PublicService::Rest,
                    Service::Sheet => PublicService::Sheet,
                    Service::Inventory => PublicService::Inventory,
                })
                .collect();
            if game.company.is_some() {
                services.push(PublicService::Company)
            }
            if book.market.is_some() {
                services.push(PublicService::Merchant)
            }
            let description = game
                .board()
                .and_then(|entries| entries.iter().find(|e| e.spec.followup))
                .map_or_else(
                    || home.description.clone(),
                    |e| {
                        let hint = if book.release.version >= 8 {
                            "Talk for proof. "
                        } else {
                            ""
                        };
                        format!(
                            "Ally referral to {}. {hint}No keeper. Orla takes 1 g off specials.",
                            e.spec.name
                        )
                    },
                );
            (
                home.name.clone(),
                description,
                PlayState::Tavern(Tavern {
                    load: [
                        game.load(book).map_err(|_| Error::Unavailable)?,
                        game.capacity(),
                    ],
                    suggested_tier: ((hero.level - 1) / 4
                        + game
                            .company
                            .as_ref()
                            .map_or(0, |t| t.active().count() as u8 / 2))
                    .min(if book.release.version >= 5 { 5 } else { 3 }),
                    party: party(game),
                    services,
                    board: DungeonBoard {
                        destinations,
                        theme: book.release.theme.clone(),
                        boss: boss.name.clone(),
                        // Authored possibilities only. No layout or encounter draws.
                        inhabitants: book
                            .release
                            .inhabitants
                            .iter()
                            .filter_map(|id| book.enemies.iter().find(|e| e.id == *id))
                            .take(3)
                            .map(|e| e.name.clone())
                            .collect(),
                        contracts,
                    },
                    hardcore: hard,
                    rest_seconds: Game::REST_SECONDS,
                    rest_gold: 0,
                    rest_points: Hero::rest_points(class),
                    rested: matches!(events.first(), Some(Event::Rested)),
                }),
            )
        }
        Context::Dungeon(run) => {
            let room = run.rooms.get(run.position).ok_or(Error::Unavailable)?;
            let mut exploration = known(book, run, events)?;
            exploration.party = party(game);
            exploration.force = game
                .preview_force(book)
                .map(|(slot, hp, effect)| wire::ForcePreview { slot, hp, effect });
            if let Some(t) = &game.company
                && !exploration.party.is_empty()
            {
                exploration.members = t.active().map(Member::key).collect();
                exploration.scouts =
                    std::iter::once((&game.hero, game.inventory.as_ref().map(|i| &i.origin)))
                        .chain(t.active().map(|m| (&m.hero, Some(&m.kit.origin))))
                        .map(|(h, origin)| {
                            [
                                ("perception", 4),
                                ("investigation", 3),
                                ("athletics", 0),
                                ("sleight_of_hand", 1),
                            ]
                            .map(|(k, i)| {
                                origin.map_or_else(
                                    || h.check_bonus(k, h.attributes[i]),
                                    |o| o.check(h, k, h.attributes[i], run.trail.len()),
                                )
                            })
                        })
                        .collect()
            }
            if hero.hp == 0 || run.battle.is_some() {
                exploration.objects.clear()
            }
            let lead_full = exploration
                .party
                .iter()
                .find(|m| m.0 == run.lead)
                .map_or(hero.hp == hero.max_hp, |m| m.4 == m.5);
            if lead_full {
                for o in &mut exploration.objects {
                    o.actions.retain(|v| *v != wire::Verb::Pray)
                }
            }
            let (name, description) = if let Some(f) = run.spec.definition(book) {
                let r = f
                    .rooms
                    .iter()
                    .find(|r| r.id == room.archetype)
                    .ok_or(Error::Unavailable)?;
                if f.accord.is_some() {
                    let floor = if room.lower { "B2" } else { "B1" };
                    let mut desc = r.description.clone();
                    for p in run.passages(run.position) {
                        if p.barrier == Barrier::Open
                            && run
                                .rooms
                                .iter()
                                .any(|v| v.at == room.at.step(p.dir) && v.lower != room.lower)
                        {
                            desc.push_str(&format!(" Stairs {:?}.", p.dir));
                        }
                    }
                    (format!("{floor} {}", r.name), desc)
                } else {
                    (r.name.clone(), r.description.clone())
                }
            } else {
                let text = |pool: &[Fragment], id: &str| {
                    pool.iter()
                        .find(|r| r.id == id)
                        .map(|r| r.text.clone())
                        .ok_or(Error::Unavailable)
                };
                (
                    text(&book.rooms, &room.archetype)?,
                    text(&book.features, &room.feature)?,
                )
            };
            let description = if let Some(foe) = room
                .cleared
                .as_ref()
                .and_then(|id| book.enemies.iter().find(|e| e.id == *id))
            {
                format!("{} lies defeated. {description}", foe.name)
            } else if run.accord
                && run
                    .spec
                    .definition(book)
                    .is_some_and(|f| room.archetype == f.lair)
            {
                "The keeper has gone. The seal of the accord hangs above the door.".into()
            } else {
                description
            };
            let description = if let Some(f) = run.spec.definition(book)
                && let Some(side) = &f.relief
                && room.objects.iter().any(|o| {
                    f.objects
                        .iter()
                        .any(|d| d.id == o.id && d.kind == Kind::Clue)
                }) {
                if run.helped(f) {
                    format!("{} safe. Complete for +{} XP.", side.group, side.bonus)
                } else if run.relief_failed(f) {
                    format!("{description} Aid failed. No relief bonus.")
                } else {
                    let verb = f
                        .objects
                        .iter()
                        .find(|d| d.kind == Kind::Clue)
                        .and_then(|d| d.technique.as_ref())
                        .ok_or(Error::Unavailable)?
                        .verb;
                    let greeting = if game
                        .inventory
                        .as_ref()
                        .is_some_and(|i| i.favors.contains_key(&f.id))
                    {
                        "Friends call out!"
                    } else {
                        "A cry for help!"
                    };
                    format!(
                        "{description} {greeting} {verb:?} to aid {} (+{} XP on completion).",
                        side.group, side.bonus
                    )
                }
            } else {
                description
            };
            if let Some(b) = &run.encounter {
                (
                    name,
                    exploration.dungeon,
                    PlayState::Combat(Box::new(combat(book, game, run, b, class, hero, hard)?)),
                )
            } else {
                details.push(format!(
                    "{} · {} gold carried · {}",
                    exploration.dungeon, run.gold, exploration.objective
                ));
                let mut battle = None;
                if hero.hp == 0 {
                    details.push(format!(
                        "{} saves · {} failures",
                        run.saves[1], run.saves[0]
                    ));
                    offer(DeathSave, "Roll death save".into());
                } else if let Some(b) = &run.battle {
                    let e = book
                        .enemies
                        .iter()
                        .find(|e| e.id == b.enemy)
                        .ok_or(Error::Unavailable)?;
                    battle = Some(Box::new(protocol::play::Battle {
                        enemy: e.name.clone(),
                        hp: b.hp as u16,
                        maximum: e.hp as u16,
                        defense: e.ac as u16,
                        round: b.round,
                        charged: b.charging(e),
                        enemy_first: b.enemy_first,
                        initiative: b.initiative,
                        ability: class.ability.clone(),
                        cost: class.cost,
                        effect: format!(
                            "{} {:+} damage · heal {}",
                            class.damage, hero.ability_modifier, class.healing
                        ),
                    }));
                    offer(
                        Attack,
                        format!(
                            "Attack · {:?} {:+} · {}%",
                            hero.weapon,
                            hero.weapon_modifier,
                            Edge::default().attack_chance(hero.attack_bonus(), e.ac) / 100
                        ),
                    );
                    if hero.points >= class.cost {
                        let healing = if class.healing > 0 {
                            format!(" · heal {}", class.healing)
                        } else {
                            String::new()
                        };
                        details.push(format!(
                            "{} · {} {:+} damage{healing}",
                            class.ability, class.damage, hero.ability_modifier
                        ));
                        offer(
                            Ability,
                            format!(
                                "{} · {}% · costs {}",
                                class.ability,
                                Edge::default().attack_chance(hero.ability_bonus(), e.ac) / 100,
                                class.cost
                            ),
                        )
                    }
                    offer(Defend, "Defend · hinder attacks".into());
                    if b.quick_spent {
                        details.push("Quick action spent · main action ready".into())
                    } else if let Some(t) = game.available_tonic(book) {
                        offer(
                            Drink,
                            format!("Quick · Drink {} · +{} HP", t.name, t.healing),
                        )
                    }
                } else {
                    for (action, direction) in [
                        (North, Direction::North),
                        (South, Direction::South),
                        (East, Direction::East),
                        (West, Direction::West),
                    ] {
                        if run.can_walk(direction)
                            && let Some(next) =
                                run.rooms.iter().find(|r| r.at == room.at.step(direction))
                        {
                            offer(
                                action,
                                format!(
                                    "{action:?} · {}",
                                    if next.visited {
                                        "visited"
                                    } else {
                                        "unexplored"
                                    }
                                ),
                            )
                        }
                    }
                    if room.gold > 0 {
                        offer(TakeGold, format!("Take {} gold", room.gold))
                    }
                    let loose = game
                        .inventory
                        .as_ref()
                        .is_some_and(|i| i.stacks.iter().any(|x| x.room == Some(run.position)));
                    if loose {
                        offer(
                            Take,
                            if room.gold > 0 {
                                format!("Take {} gold + items / loot to inspect", room.gold)
                            } else {
                                "Loose items / loot to inspect".into()
                            },
                        )
                    } else if let Some(t) = book
                        .tonics
                        .iter()
                        .find(|t| room.tonic.as_ref() == Some(&t.id))
                        && game.load(book).is_ok_and(|n| n < game.capacity())
                    {
                        offer(Take, format!("Take {} gold + {}", room.gold, t.name))
                    } else if room.gold > 0 {
                        offer(Take, format!("Take {} gold", room.gold))
                    }
                    if !loose
                        && book.release.version >= 3
                        && exploration
                            .objects
                            .iter()
                            .any(|o| o.actions.contains(&wire::Verb::Take))
                        && room.gold == 0
                        && (room.tonic.is_none()
                            || game.load(book).is_ok_and(|n| n >= game.capacity()))
                    {
                        offer(Take, "Take key".into())
                    }
                    if let Some(t) = game.available_tonic(book) {
                        offer(
                            Drink,
                            format!(
                                "Drink {} · +{} HP +{} {:?}",
                                t.name,
                                t.healing,
                                t.recovery(hero, class),
                                class.resource
                            ),
                        )
                    }
                    if game.inventory.is_some() && run.rooms.iter().skip(1).any(|r| r.visited) {
                        offer(Abandon, "Abandon and lose field loot".into())
                    }
                    if run.can_parley(book) {
                        offer(Parley, "Parley · spare keeper, forgo boss loot".into())
                    }
                    if run.complete() {
                        offer(Extract, "Complete and return".into())
                    } else if run.position == 0 && run.rooms.iter().skip(1).any(|r| r.visited) {
                        offer(Extract, "Withdraw · forfeit bounty".into())
                    }
                }
                (
                    name,
                    description,
                    PlayState::Expedition {
                        exploration: Box::new(exploration),
                        details,
                        choices,
                        battle,
                        map: run
                            .rooms
                            .iter()
                            .filter(|r| r.visited || r.at == room.at)
                            .map(|r| [r.at.0 - room.at.0, r.at.1 - room.at.1])
                            .collect(),
                    },
                )
            }
        }
    };
    let mut log = history(events, hard);
    if events.iter().any(|e| {
        matches!(
            e,
            Event::Returned {
                completed: true,
                ..
            }
        )
    }) && let Some(story) = game
        .inventory
        .as_ref()
        .and_then(|i| i.receipt.as_ref())
        .and_then(|r| r.story.as_ref())
    {
        // Show the settled outcome, even after the board has changed.
        log.push(if story.len() <= 200 {
            story.clone()
        } else {
            "See the field journal for the settled route and job outcome.".into()
        });
    }
    if matches!(events.first(), Some(Event::Departed))
        && let Context::Dungeon(r) = &game.context
        && let Some(case) = r.spec.case(book)
    {
        let detail = Director::new(book).situation(&r.spec).map_or_else(
            || "Examine dangers and resolve job.".into(),
            |s| {
                let hint = if r.spec.followup {
                    "Talk to witness for proof"
                } else {
                    s.hint()
                };
                format!("Complication: {}. {hint}.", s.cause.name)
            },
        );
        log[0] = format!(
            "{} / {}. {detail} Tab lists actions.",
            case.title,
            r.spec.task(book).ok_or(Error::Unavailable)?
        );
    } else if matches!(events.first(), Some(Event::Departed))
        && let Context::Dungeon(r) = &game.context
        && r.spec.definition(book).is_some_and(|f| f.accord.is_some())
    {
        log[0] = if book.release.version >= 6 {
            "Read the writ or aid witnesses upstairs. Parley at the lower altar or fight the keeper.".into()
        } else {
            "Find the writ upstairs and parley at the lower altar, or fight the keeper.".into()
        };
    }
    if let [Event::Arrived { revisit, .. }, ..] = events {
        if *revisit {
            log[0] = format!("Back at {location}.")
        } else {
            log.insert(0, format!("You enter {location}."))
        }
    }
    let ending = |b: &engine::encounter::Encounter, result, records| -> Result<_, Error> {
        let foes = b
            .foes
            .iter()
            .map(|f| {
                let e = book
                    .enemies
                    .iter()
                    .find(|e| e.id == f.kind)
                    .ok_or(Error::Unavailable)?;
                Ok(wire::FinalFoe(f.id, f.hp, f.ac(e), f.effects.0.clone()))
            })
            .collect::<Result<_, Error>>()?;
        Ok(wire::Ending::Battle {
            result,
            round: b.round,
            foes,
            effects: b.effects.0.clone(),
            records,
        })
    };
    let result = match (events.first(), &game.context) {
        (Some(Event::Victory(b)), _) => Some(ending(
            b,
            wire::BattleResult::Victory,
            b.log.iter().copied().collect(),
        )?),
        (
            Some(Event::Combat(Some(wire::BattleResult::Escaped), records)),
            Context::Dungeon(run),
        ) => Some(ending(
            run.escaped.last().ok_or(Error::Unavailable)?,
            wire::BattleResult::Escaped,
            records.clone(),
        )?),
        (
            Some(Event::Saved {
                roll,
                result: Some(_),
                saves,
            }),
            _,
        ) if saves.contains(&3) => Some(wire::Ending::Save {
            roll: roll.kept,
            saves: *saves,
        }),
        _ => None,
    };
    let mut ailments = vec![];
    let mut show = |name: &str, h: &Hero| {
        if !h.health.clear() {
            ailments.push(
                if hard
                    && name != "Player"
                    && book
                        .progression
                        .as_ref()
                        .is_some_and(|p| h.health.wounds >= p.fatal_wounds)
                {
                    format!("{name} / fatal wounds, dies on return")
                } else {
                    format!("{name} / {}", h.health.description())
                },
            )
        }
    };
    show("Player", &game.hero);
    if let Some(t) = &game.company {
        for m in t.active() {
            show(&m.name, &m.hero)
        }
    }
    let mut scene = Scene {
        ailments,
        fatal: if hard {
            book.progression.as_ref().map(|p| p.fatal_wounds)
        } else {
            None
        },
        level: game.hero.level,
        next: book.progression.as_ref().and_then(|p| p.next(&game.hero)),
        earned: if let Context::Dungeon(run) = &game.context {
            run.earned
        } else {
            0
        },
        result,
        revision: revision.to_string(),
        location,
        description,
        hp: hero.hp.try_into().map_err(|_| Error::Unavailable)?,
        max_hp: hero.max_hp.try_into().map_err(|_| Error::Unavailable)?,
        armor: hero.ac.try_into().map_err(|_| Error::Unavailable)?,
        resource: format!("{:?}", class.resource),
        points: hero.points,
        capacity: class.capacity,
        gold: game.gold.to_string(),
        xp: game.xp.to_string(),
        state,
        tonics: game.pack.len().try_into().map_err(|_| Error::Unavailable)?,
        log,
    };
    // Bound the recent window using actual encoded lengths, reserving the
    // same envelope margin as the transaction guard.
    let len = json(&scene)?.len();
    let mut excess = len.saturating_sub(protocol::LIMIT - 100);
    let records = match &mut scene.state {
        PlayState::Combat(b) => Some(&mut b.records),
        _ => match &mut scene.result {
            Some(wire::Ending::Battle { records, .. }) => Some(records),
            _ => None,
        },
    };
    if let Some(v) = records {
        let mut skip = 0;
        for r in v.iter() {
            if excess == 0 {
                break;
            }
            excess = excess.saturating_sub(json(r)?.len());
            skip += 1
        }
        v.drain(..skip);
    }
    Ok(scene)
}

use protocol::play::{self as wire, Exploration, Link, Visible};
macro_rules! verbs {
 ($($v:ident),*)=>{
 fn domain(v:wire::Verb)->Verb{match v{$(wire::Verb::$v=>Verb::$v),*}}
 fn public(v:Verb)->wire::Verb{match v{$(Verb::$v=>wire::Verb::$v),*}}
 }
}
verbs!(
    Investigate,
    Consecrate,
    Talk,
    Help,
    Threaten,
    Persuade,
    Secure,
    Resolve,
    Silence,
    Vent,
    Interpret,
    Sneak,
    Brace,
    Examine,
    Read,
    Search,
    Open,
    Close,
    Pick,
    Unlock,
    Force,
    Disarm,
    Move,
    Pull,
    Pray,
    Take,
    Loot
);

fn known(book: &Book, run: &Expedition, events: &[Event]) -> Result<Exploration, Error> {
    let here = &run.rooms[run.position];
    let relative = |p: Place| [p.0 - here.at.0, p.1 - here.at.1];
    let mut links = vec![];
    let family = run.spec.definition(book);
    let mut rooms = vec![];
    let mut markers = vec![];
    for (i, r) in run.rooms.iter().enumerate().filter(|(_, r)| r.visited) {
        let a = relative(r.at);
        let name = family
            .and_then(|f| {
                f.rooms
                    .iter()
                    .find(|v| v.id == r.archetype)
                    .map(|v| &v.name)
            })
            .or_else(|| {
                book.rooms
                    .iter()
                    .find(|v| v.id == r.archetype)
                    .map(|v| &v.text)
            })
            .ok_or(Error::Unavailable)?;
        let hint = family.and_then(|f| {
            r.objects.iter().find_map(|o| {
                let d = f.objects.iter().find(|d| d.id == o.id)?;
                if o.detected && o.hazard.is_some() {
                    return o.hazard.clone();
                }
                if o.locked {
                    return Some(format!("Locked {}", d.name));
                }
                (!o.collected && !o.open && d.kind != Kind::Gate).then(|| d.name.clone())
            })
        });
        rooms.push((name.clone(), hint));
        let marker = if i == 0 {
            Some('E')
        } else if family.map_or(i + 1 == run.rooms.len(), |f| r.archetype == f.lair) {
            Some('B')
        } else if r.objects.iter().any(|o| o.detected && o.hazard.is_some()) {
            Some('!')
        } else if r.gold > 0
            || r.tonic.is_some()
            || r.objects.iter().any(|o| {
                o.open
                    && !o.collected
                    && run.spec.definition(book).is_some_and(|f| {
                        f.objects.iter().any(|d| {
                            d.id == o.id
                                && matches!(d.kind, Kind::Chest | Kind::Rubble | Kind::BookPage)
                        })
                    })
            })
        {
            Some('$')
        } else {
            None
        };
        if let Some(c) = marker {
            markers.push((a, c))
        }
        for p in run.passages(i) {
            let link = match p.barrier {
                Barrier::Hidden => continue,
                Barrier::Locked => Link::Locked,
                Barrier::Open => Link::Open,
                Barrier::Secret => Link::Secret,
            };
            let b = relative(r.at.step(p.dir));
            if !links.contains(&(b, a, link)) {
                links.push((a, b, link))
            }
        }
    }
    let mut objects = vec![];
    for o in &here.objects {
        let f = family.ok_or(Error::Unavailable)?;
        let d = f
            .objects
            .iter()
            .find(|d| d.id == o.id)
            .ok_or(Error::Unavailable)?;
        let mut aliases = d.aliases.clone();
        let mut state = if o.locked {
            aliases.push("lock".into());
            "locked"
        } else if o.collected {
            if d.kind == Kind::Chest && o.open {
                "open · empty"
            } else {
                "empty"
            }
        } else if o.open {
            match d.kind {
                Kind::BookPage => {
                    aliases.push("key".into());
                    let key = match o.key.unwrap_or(Key::Brass) {
                        Key::Brass => "brass key",
                        Key::Iron => "iron key",
                    };
                    aliases.push(key.into());
                    key
                }
                Kind::Clue if f.exploration.is_some() => "spent",
                Kind::Clue | Kind::Rubble => {
                    aliases.push("compartment".into());
                    "compartment"
                }
                Kind::Chest => "open",
                _ => "spent",
            }
        } else if matches!(d.kind, Kind::Gate) {
            "unlocked"
        } else if d.kind == Kind::Chest {
            "closed"
        } else if o.examined {
            "examined"
        } else {
            "visible"
        }
        .to_owned();
        if o.detected
            && let Some(h) = &o.hazard
        {
            aliases.push("trap".into());
            state.push_str(&format!(" · {h}"))
        }
        let available = o.available(d, f, &run.keys);
        if let Some(check) = &d.technique
            && available.contains(&check.verb)
        {
            state.push_str(&format!(
                " · {} DC {}",
                check.skill.replace('_', " "),
                check.dc
            ));
        }
        objects.push(Visible {
            key: o.locked.then(|| {
                format!(
                    "{:?} key",
                    o.requires.unwrap_or(if d.kind == Kind::Gate {
                        Key::Brass
                    } else {
                        Key::Iron
                    })
                )
            }),
            name: d.name.clone(),
            aliases,
            state,
            detail: o.examined.then(|| d.detail.clone()),
            actions: available.into_iter().map(public).collect(),
        });
    }
    if let Some(c) = run.contact(book) {
        objects.push(Visible {
            name: c.name,
            aliases: vec![c.alias],
            key: None,
            state: c.state,
            detail: c.detail,
            actions: c.actions.into_iter().map(public).collect(),
        });
    }
    let boss = book
        .enemies
        .iter()
        .find(|e| e.id == run.spec.boss(book))
        .ok_or(Error::Unavailable)?;
    let outcome = events.iter().find_map(|e| {
        if let Event::Interaction(o) = e {
            Some(wire::ResultView {
                verb: public(o.verb),
                discovery: o.discovery,
                gold: o.gold,
                damage: o.damage,
                check: o.check.as_ref().map(|(skill, training, r)| wire::Check {
                    skill: if let Some(other) = r.second {
                        format!(
                            "{} (assist {} / {})",
                            skill.replace('_', " "),
                            r.first,
                            other
                        )
                    } else {
                        skill.replace('_', " ")
                    },
                    die: r.kept,
                    modifier: r.bonus,
                    skill_bonus: *training,
                    target: r.target,
                    success: r.kept + r.bonus >= r.target,
                }),
            })
        } else {
            None
        }
    });
    Ok(Exploration {
        recent: vec![],
        withdrawal: !run.complete(),
        terms: run.spec.case(book).and_then(|_| {
            if run.spec.followup {
                Some(
                    if book.release.version >= 8
                        && run.field.as_ref().is_some_and(Field::awaiting_talk)
                    {
                        "Referral: talk to witness for proof. Job only, no keeper."
                    } else {
                        "Job only, no keeper."
                    }
                    .into(),
                )
            } else {
                Some(format!("{} keeper", run.spec.alternatives(book)?))
            }
        }),
        force: None,
        members: vec![],
        scouts: vec![],
        lead: run.lead,
        party: vec![],
        rooms,
        dungeon: if let Some(case) = run.spec.case(book) {
            case.title.clone()
        } else if run.spec.name.is_empty() {
            book.release.theme.clone()
        } else {
            run.spec.name.clone()
        },
        objective: if let Some(label) = run.assignment(book) {
            label
        } else if !run.boss_defeated
            && let Some(goal) = run.alternative
        {
            match goal {
                Alternative::Survey if run.complete() => {
                    "Survey ready · type return to settle".into()
                }
                Alternative::Survey if run.rooms.iter().filter(|r| !r.visited).count() <= 1 => {
                    "Survey mapped · walk back to E, then type return".into()
                }
                Alternative::Survey if run.trail.len() + 2 == run.rooms.len() => {
                    "One more room · unknown exits may lead to the keeper".into()
                }
                Alternative::Patrol if run.complete() => "Patrol cleared · extract".into(),
                Alternative::Survey => format!(
                    "Map {}/{} then return or slay keeper",
                    run.trail.len(),
                    run.rooms.len() - 1
                ),
                Alternative::Patrol => format!(
                    "Patrols left {} or slay keeper",
                    run.rooms
                        .iter()
                        .filter(|r| r.enemy.is_some())
                        .count()
                        .saturating_sub(1)
                ),
            }
        } else if run.accord {
            "Accord sealed · return for bounty".into()
        } else if run.can_parley(book) {
            "parley to spare keeper (no boss loot)".into()
        } else if !run.complete()
            && let Some(f) = family
            && f.accord.is_some()
        {
            let ready = run.writ_read(f) || book.release.version >= 6 && run.helped(f);
            let (kind, goal) = if ready {
                (Kind::Shrine, "B2 altar")
            } else {
                (Kind::BookPage, "B1 writ")
            };
            match run.signpost(f, kind) {
                Some(dir) => format!("Signs to {goal}: {dir:?} / or fight keeper"),
                None if !ready && !here.lower => "Read writ here or fight keeper".into(),
                None => format!("Find {goal} or fight keeper"),
            }
        } else if run.complete() {
            "Boss slain · return for bounty".into()
        } else {
            format!(
                "{} {}",
                run.spec
                    .definition(book)
                    .map_or("Defeat", |f| f.objective.as_str()),
                boss.name
            )
        },
        carried: run.gold,
        keys: run.keys.iter().map(|k| format!("{k:?} key")).collect(),
        objects,
        links,
        markers,
        outcome,
    })
}

fn combat(
    book: &Book,
    game: &Game,
    run: &Expedition,
    b: &engine::encounter::Encounter,
    class: &engine::combat::Discipline,
    h: &Hero,
    hard: bool,
) -> Result<wire::Combat, Error> {
    let mut assists = vec![];
    let mut foes = vec![];
    let mut actions = vec![];
    let choices = b
        .choices(h, class, book, &game.pack)
        .map_err(|_| Error::Unavailable)?;
    let definition = |kind: &str| {
        book.enemies
            .iter()
            .find(|e| e.id == kind)
            .ok_or(Error::Unavailable)
    };
    for f in &b.foes {
        let e = definition(&f.kind)?;
        let mut name = e.name.clone();
        if b.foes.iter().filter(|v| v.kind == f.kind).count() > 1 {
            name.push_str(&format!(" #{}", f.id))
        }
        foes.push(wire::Opponent {
            id: f.id,
            name,
            hp: f.hp,
            max: b.maximum(f, e),
            ac: f.ac(e),
            intent: f.intent,
            target: f.target,
            initiative: f.initiative,
            effects: f.effects.0.clone(),
            known: run
                .knowledge
                .iter()
                .filter(|k| k.0 == f.kind)
                .map(|k| (k.1, k.2))
                .collect(),
        })
    }
    for a in choices {
        let mut previews = vec![];
        for f in b.living() {
            if let Some((chance, range)) = a.preview(b, h, f, definition(&f.kind)?, &run.knowledge)
            {
                previews.push((f.id, chance, range))
            }
        }
        let targets = b.ally_choices(&a, &game.hero, game.company.as_ref());
        let mut reason = a.reason(b, h);
        if !targets.is_empty() {
            assists.push((a.skill, targets));
            if reason == Some(wire::Reason::Full) {
                reason = None
            }
        }
        actions.push(wire::OptionView {
            rider: a.rider,
            skill: a.skill,
            reason,
            aim: a.aim,
            quick: a.quick,
            cost: a.cost,
            element: a.element,
            stock: a.stock,
            effect: a.effect,
            heal: a.healing.min((h.max_hp - h.hp) as u8),
            name: if a.remedy {
                format!("{} / cure Fever", a.name)
            } else if a.restore > 0 {
                format!("{} +{} {:?}", a.name, a.restore, class.resource)
            } else {
                a.name
            },
            previews,
        })
    }
    let (bonus, dc, chance) = b.escape();
    let exit = run
        .rooms
        .get(b.exit)
        .and_then(|r| {
            run.spec
                .definition(book)?
                .rooms
                .iter()
                .find(|x| x.id == r.archetype)
        })
        .ok_or(Error::Unavailable)?;
    let party = party(game);
    let mut casts = vec![];
    let mut conditions = vec![];
    for member in &party {
        if member.0 == b.actor() {
            continue;
        }
        let subject = if member.0 == 0 {
            &game.hero
        } else {
            &game
                .company
                .as_ref()
                .and_then(|t| {
                    t.active().nth(usize::from(
                        member.0.checked_sub(engine::encounter::FIRST_ALLY)?,
                    ))
                })
                .ok_or(Error::Unavailable)?
                .hero
        };
        let mut effects = b.effects_for(member.0).ok_or(Error::Unavailable)?.0.clone();
        effects.extend(subject.health.effects(subject.hp));
        if !effects.is_empty() {
            conditions.push((member.0, effects));
        }
        let c = book
            .classes
            .iter()
            .find(|c| c.id == member.2)
            .ok_or(Error::Unavailable)?;
        for (index, label) in
            std::iter::once((0, &c.ability)).chain(c.skills.iter().map(|a| (a.id, &a.name)))
        {
            if b.log
                .iter()
                .any(|r| r.1 == member.0 && r.3 == wire::Fact::Used(wire::Skill::Ability(index)))
            {
                casts.push((member.0, index, label.clone()))
            }
        }
    }
    Ok(wire::Combat {
        casts,
        conditions,
        party,
        assists,
        encounter: b.room,
        round: b.round,
        boss: b.cap == 4,
        menu: class.menu.clone(),
        quick: !b.quick_spent,
        order: b.pending.iter().copied().collect(),
        next: b.order(b.round.saturating_add(1)).into(),
        delayed: b
            .living()
            .filter(|f| f.delayed == b.round.checked_add(1))
            .map(|f| f.id)
            .collect(),
        serial: b.sequence,
        consumed: book
            .tonics
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                let skill = wire::Skill::Drink(i as u8);
                b.log
                    .iter()
                    .any(|r| r.3 == wire::Fact::Used(skill))
                    .then(|| (i as u8, t.name.clone()))
            })
            .collect(),
        hardcore: hard,
        retired: b
            .retired
            .iter()
            .map(|(id, kind)| Ok((*id, format!("{} #{id}", definition(kind)?.name))))
            .collect::<Result<_, Error>>()?,
        foes,
        effects: b
            .effects
            .0
            .iter()
            .copied()
            .chain(h.health.effects(h.hp))
            .collect(),
        actions,
        records: b.log.iter().copied().collect(),
        escape: (exit.name.clone(), bonus, dc, chance),
        saves: (h.hp == 0).then_some(run.saves),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::creation::Draft;
    #[test]
    fn combat_wire_budget() {
        use engine::{combat::*, encounter::Encounter, resolution::Stream};
        use protocol::roster::CharacterReply;
        let data = game_content::load("../../content").unwrap();
        let book = game_content::load_play("../../content", data.data()).unwrap();
        let mut largest = 0;
        for class in &book.classes {
            let player = data
                .data()
                .review(Draft {
                    name: "Sable".into(),
                    pronouns: None,
                    build: data.data().recommend("human", &class.id, None).unwrap(),
                })
                .unwrap();
            let hero =
                Hero::initialize(player.actor(), player.grants(), 1, class, &book.gear).unwrap();
            let mut game = Game::new(book.release.starting_location.clone(), hero, 13, &book);
            game.pack = vec!["brine".into(), "rowan".into()];
            game.apply(&book, Command::Depart(3)).unwrap();
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            let e = book.enemies.iter().find(|e| e.id == "widow").unwrap();
            let mut b =
                Encounter::begin(1, 0, e, 3, true, &mut game.hero, &book, &mut Stream::new(2))
                    .unwrap();
            // Stress the fourth slot and bounded history independently of how
            // many rounds a particular starting kit can survive.
            let mut echo = b.foes[1].clone();
            echo.id = 4;
            echo.kind = "echo".into();
            echo.hp = 3;
            echo.intent = Intent::Sing;
            echo.ready = b.round + 1;
            b.foes.push(echo);
            b.foes[0].delayed = Some(b.round + 1);
            b.retired.push((7, "moth".into()));
            b.effects.0 = vec![(Condition::Burn, 2), (Condition::Weaken, 1)];
            for f in &b.foes {
                run.knowledge
                    .push((f.kind.clone(), Element::Radiant, Affinity::Weak));
            }
            b.log =
                std::iter::repeat_n(Record(10, 4, 0, Fact::Hit(20, 2, 12, true, 6)), 48).collect();
            run.position = 1;
            run.rooms[1].visited = true;
            run.encounter = Some(Box::new(b));
            let scene = project(&book, &game, i64::MAX, &[], false).unwrap();
            assert!(scene.valid());
            let PlayState::Combat(view) = &scene.state else {
                panic!()
            };
            assert_eq!(view.foes.len(), 4);
            assert!(!view.order.contains(&4) && view.next.contains(&4));
            assert_eq!(view.next.last(), Some(&1));
            assert_eq!(view.delayed, [1]);
            assert_eq!(view.retired[0].1, "Shroud Moth #7");
            assert!(view.records.len() >= 8);
            let bytes = serde_json::to_vec(&CharacterReply::Playing {
                request: u32::MAX,
                scene: Box::new(scene),
            })
            .unwrap();
            assert!(bytes.len() <= protocol::LIMIT);
            assert!(serde_json::from_slice::<CharacterReply>(&bytes).is_ok());
            largest = largest.max(bytes.len());
            // A veteran has two more class actions and two path actions.
            // Project every path against the same full room and history.
            for skill in class.skills.iter().filter(|s| s.unlock == Some(5)) {
                let mut veteran = game.clone();
                veteran.hero.level = 20;
                veteran.hero.proficiency = 6;
                veteran.hero.path.clone_from(&skill.path);
                veteran.pack.push("ember".into());
                let view = project(&book, &veteran, i64::MAX, &[], false).unwrap();
                assert!(view.valid());
                let PlayState::Combat(ref combat) = view.state else {
                    panic!()
                };
                assert_eq!(
                    combat.actions.iter().filter(|a| a.rider.is_some()).count(),
                    2
                );
                let size = json(&view).unwrap().len();
                assert!(
                    size <= protocol::LIMIT - 100,
                    "{} {:?} {size}",
                    class.id,
                    skill.path
                );
            }
            // Resolve against the actual engine and check the public boundary,
            // including the delta on top of an already full history.
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            run.rooms[1].enemy = Some(e.id.clone());
            let b = run.encounter.as_mut().unwrap();
            b.effects.0.clear();
            for foe in &mut b.foes {
                foe.hp = i16::from(foe.id == 1)
            }
            b.pending = [0, 1].into();
            game.hero.hp = game.hero.max_hp;
            let mut won = false;
            let mut attempt = game;
            for _ in 0..8 {
                let events = attempt
                    .apply(
                        &book,
                        Command::Decide(Decision {
                            encounter: 1,
                            skill: Skill::Weapon,
                            targets: [1, 0],
                        }),
                    )
                    .unwrap();
                if !matches!(events.first(), Some(Event::Victory(_))) {
                    continue;
                }
                let view = project(&book, &attempt, i64::MAX, &events, false).unwrap();
                assert!(view.valid() && json(&view).unwrap().len() <= protocol::LIMIT - 100);
                let Some(wire::Ending::Battle { foes, records, .. }) = &view.result else {
                    panic!()
                };
                assert!(foes.iter().all(|f| f.1 == 0));
                assert_eq!(records[0].3, Fact::Used(Skill::Weapon));
                assert!(records.iter().any(|r| r.3 == Fact::Defeated));
                assert_eq!(view.points, attempt.hero.points);
                won = true;
                break;
            }
            assert!(won);
        }
        println!("Largest four-foe playing envelope {largest} bytes");
    }

    fn party_combat_budget(book: &Book, mut game: Game) {
        use engine::combat::{Fact, Record, Skill};
        let Context::Dungeon(run) = &mut game.context else {
            panic!()
        };
        let dir = run
            .passages(0)
            .into_iter()
            .find(|p| run.can_walk(p.dir))
            .unwrap()
            .dir;
        let at = run.rooms[0].at.step(dir);
        let boss = run.spec.boss(book).to_string();
        run.rooms.iter_mut().find(|r| r.at == at).unwrap().enemy = Some(boss);
        game.apply(book, Command::Walk(dir)).unwrap();
        let Context::Dungeon(run) = &mut game.context else {
            panic!()
        };
        let b = run.encounter.as_mut().unwrap();
        assert_eq!(b.allies.len(), 3);
        for actor in party(&game) {
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            let b = run.encounter.as_mut().unwrap();
            let class = book.classes.iter().find(|c| c.id == actor.2).unwrap();
            for index in std::iter::once(0).chain(class.skills.iter().map(|s| s.id)) {
                b.log
                    .push_back(Record(1, actor.0, 1, Fact::Used(Skill::Ability(index))));
            }
        }
        let view = project(book, &game, i64::MAX, &[], false).unwrap();
        let bytes = json(&view).unwrap().len();
        assert!(
            view.valid() && bytes <= protocol::LIMIT - 100,
            "company battle {bytes}"
        );
    }

    #[test]
    fn exploration_disclosure_and_wire_budget() {
        let creation = game_content::load("../../content").unwrap();
        let data = creation.data();
        let mut book = game_content::load_play("../../content", data).unwrap();
        book.release.board_tiers = Some(vec![3; Release::MAX_OFFERS as usize]);
        let class = &book.classes[0];
        let player = data
            .review(Draft {
                name: "Sable".into(),
                pronouns: None,
                build: data.recommend(&data.races[0].id, &class.id, None).unwrap(),
            })
            .unwrap();
        let hero = Hero::initialize(player.actor(), player.grants(), 1, class, &book.gear).unwrap();
        let mut largest = 0;
        for seed in 0..32 {
            let mut game = Game::new(
                book.release.starting_location.clone(),
                hero.clone(),
                seed,
                &book,
            );
            if seed % 2 == 1 {
                game.initialize_company(&book, engine::CharacterId(1.try_into().unwrap()))
                    .unwrap();
                game.gold = 30;
                for _ in 0..3 {
                    let team = game.company.as_ref().unwrap();
                    game.apply(
                        &book,
                        Command::Company(wire::CompanyAction::Hire(
                            team.candidates[0].key(),
                            team.fee(&book).unwrap(),
                        )),
                    )
                    .unwrap();
                }
            }
            let home = project(&book, &game, 0, &[], false).unwrap();
            assert!(home.valid());
            let size = serde_json::to_vec(&home).unwrap().len();
            assert!(size <= protocol::LIMIT - 100, "board {size}");
            let id = game
                .board()
                .unwrap()
                .iter()
                .max_by_key(|e| e.spec.size)
                .unwrap()
                .id;
            game.apply(&book, Command::Depart(id)).unwrap();
            let entry = project(&book, &game, 1, &[Event::Departed], false).unwrap();
            let PlayState::Expedition {
                exploration, map, ..
            } = entry.state
            else {
                panic!()
            };
            if seed % 2 == 1 {
                party_combat_budget(&book, game.clone());
            }
            assert_eq!(map, vec![[0, 0]]);
            assert!(!exploration.links.is_empty());
            assert_eq!(exploration.rooms.len(), 1);
            assert_eq!(exploration.markers, vec![([0, 0], 'E')]);
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            assert_eq!(
                exploration.links.len(),
                run.passages(0)
                    .iter()
                    .filter(|p| p.barrier != Barrier::Hidden)
                    .count()
            );
            for r in &mut run.rooms {
                r.visited = true;
                for o in &mut r.objects {
                    o.examined = true;
                    o.detected = true
                }
            }
            let n = run.rooms.len();
            if seed == 0 {
                let mut survey = run.clone();
                survey.alternative = Some(Alternative::Survey);
                survey.position = 1;
                survey.rooms[n - 1].visited = false;
                survey.rooms[n - 2].visited = false;
                survey.trail = (0..n - 2).collect();
                let objective = |r: &Expedition| known(&book, r, &[]).unwrap().objective;
                assert!(objective(&survey).contains("keeper"));
                survey.rooms[n - 2].visited = true;
                survey.trail.push(n - 2);
                assert!(!survey.complete());
                assert!(objective(&survey).contains("walk back to E"));
                survey.position = 0;
                assert!(survey.complete());
                assert!(objective(&survey).contains("type return to settle"));
            }
            for i in 0..n {
                let Context::Dungeon(run) = &mut game.context else {
                    panic!()
                };
                run.position = i;
                let view = project(&book, &game, i64::MAX, &[], false).unwrap();
                assert!(view.valid());
                largest = largest.max(serde_json::to_vec(&view).unwrap().len());
            }
        }
        println!("Largest discovered scene {largest} bytes");
        assert!(largest <= protocol::LIMIT - 100);
    }
}
