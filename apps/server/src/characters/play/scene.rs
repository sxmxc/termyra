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
        Interact(i, v) => Command::Interact(i, domain(v)),
        Depart(id) => Command::Depart(id),
        North => Command::Walk(Direction::North),
        South => Command::Walk(Direction::South),
        East => Command::Walk(Direction::East),
        West => Command::Walk(Direction::West),
        Attack => Command::Fight(Action::Attack),
        Ability => Command::Fight(Action::Ability),
        Defend => Command::Fight(Action::Defend),
        Take => Command::Take,
        Drink => Command::Drink,
        Extract => Command::Extract,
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
fn history(events: &[Event], hard: bool) -> Vec<String> {
    let mut log = vec![];
    for event in events {
        match event {
            Event::Interaction(out) => log.push(out.text.clone()),
            Event::Arrived { opening, save } => {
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
            Event::Taken(n, tonic) => log.push(format!(
                "Packed {n} gold{}.",
                if tonic.is_some() { " and a tonic" } else { "" }
            )),
            Event::Drank(n) => log.push(format!("Recovered {n} HP.")),
            Event::Rested => {}
            Event::Downed => log.push(
                "Incapacitated. Three saves stabilize you. Three failures mean death.".into(),
            ),
            Event::Saved { roll, result } => log.push(format!(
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
pub(super) fn project(
    book: &Book,
    game: &Game,
    revision: i64,
    events: &[Event],
    hard: bool,
) -> Result<Scene, Error> {
    use Move::*;
    let hero = &game.hero;
    let class = book
        .classes
        .iter()
        .find(|c| c.id == hero.class)
        .ok_or(Error::Unavailable)?;
    let mut details = vec![];
    let mut choices = vec![];
    details.push(format!("Tonics {}/8", game.pack.len()));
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
            let contracts = game
                .board()
                .ok_or(Error::Unavailable)?
                .iter()
                .map(|e| Contract {
                    destination: e
                        .spec
                        .definition(book)
                        .map(|f| protocol::play::Destination {
                            name: e.spec.name.clone(),
                            family: f.title.clone(),
                            boss: book
                                .enemies
                                .iter()
                                .find(|v| v.id == f.boss)
                                .map(|v| v.name.clone())
                                .unwrap_or_default(),
                            warning: f.hazards.join(" / "),
                        }),
                    id: e.id,
                    rooms: e.spec.size,
                    threat: e.spec.threat,
                    bounty: e.spec.bounty,
                })
                .collect();
            let services = home
                .services()
                .iter()
                .map(|s| match s {
                    Service::Board => PublicService::Board,
                    Service::Rest => PublicService::Rest,
                    Service::Sheet => PublicService::Sheet,
                    Service::Inventory => PublicService::Inventory,
                })
                .collect();
            (
                home.name.clone(),
                home.description.clone(),
                PlayState::Tavern(Tavern {
                    services,
                    board: DungeonBoard {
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
                    rested: matches!(events, [Event::Rested]),
                }),
            )
        }
        Context::Dungeon(run) => {
            let room = run.rooms.get(run.position).ok_or(Error::Unavailable)?;
            let exploration = known(book, run, events)?;
            let (name, description) = if let Some(f) = run.spec.definition(book) {
                let r = f
                    .rooms
                    .iter()
                    .find(|r| r.id == room.archetype)
                    .ok_or(Error::Unavailable)?;
                (r.name.clone(), r.description.clone())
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
                if let Some(t) = book
                    .tonics
                    .iter()
                    .find(|t| room.tonic.as_ref() == Some(&t.id))
                    && game.pack.len() < 8
                {
                    offer(Take, format!("Take {} gold + {}", room.gold, t.name))
                } else if room.gold > 0 {
                    offer(Take, format!("Take {} gold", room.gold))
                }
                if let Some(t) = game.available_tonic(book) {
                    offer(Drink, format!("Drink {} · +{} HP", t.name, t.healing))
                }
                if run.boss_defeated {
                    offer(Extract, "Complete and return".into())
                } else if run.position == 0 && run.rooms.iter().skip(1).any(|r| r.visited) {
                    offer(Extract, "Extract · forfeit bounty".into())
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
    };
    Ok(Scene {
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
        log: history(events, hard),
    })
}

use protocol::play::{self as wire, Exploration, Link, Visible};
macro_rules! verbs {
 ($($v:ident),*)=>{
 fn domain(v:wire::Verb)->Verb{match v{$(wire::Verb::$v=>Verb::$v),*}}
 fn public(v:Verb)->wire::Verb{match v{$(Verb::$v=>wire::Verb::$v),*}}
 }
}
verbs!(
    Examine, Read, Search, Open, Close, Pick, Unlock, Force, Disarm, Move, Pull, Pray, Take, Loot
);

fn known(book: &Book, run: &Expedition, events: &[Event]) -> Result<Exploration, Error> {
    let here = &run.rooms[run.position];
    let relative = |p: Place| [p.0 - here.at.0, p.1 - here.at.1];
    let mut links = vec![];
    let mut markers = vec![];
    for (i, r) in run.rooms.iter().enumerate().filter(|(_, r)| r.visited) {
        let a = relative(r.at);
        let marker = if i == 0 {
            Some('E')
        } else if i + 1 == run.rooms.len() {
            Some('B')
        } else if r.objects.iter().any(|o| o.detected && o.hazard.is_some()) {
            Some('!')
        } else if r.gold > 0
            || r.tonic.is_some()
            || r.objects.iter().any(|o| o.open && !o.collected)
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
        let d = run
            .spec
            .definition(book)
            .and_then(|f| f.objects.iter().find(|d| d.id == o.id))
            .ok_or(Error::Unavailable)?;
        let mut aliases = d.aliases.clone();
        let mut state = if o.locked {
            aliases.push("lock".into());
            "locked"
        } else if o.collected {
            "empty"
        } else if o.open {
            match d.kind {
                Kind::BookPage => {
                    aliases.push("key".into());
                    aliases.push("brass key".into());
                    "brass key"
                }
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
        objects.push(Visible {
            name: d.name.clone(),
            aliases,
            state,
            detail: o.examined.then(|| d.detail.clone()),
            actions: o
                .actions(d.kind, &run.keys)
                .into_iter()
                .map(public)
                .collect(),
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
                    skill: skill.replace('_', " "),
                    die: r.kept,
                    modifier: r.bonus - training,
                    training: *training,
                    target: r.target,
                    success: r.kept + r.bonus >= r.target,
                }),
            })
        } else {
            None
        }
    });
    Ok(Exploration {
        dungeon: if run.spec.name.is_empty() {
            book.release.theme.clone()
        } else {
            run.spec.name.clone()
        },
        objective: if run.boss_defeated {
            "Boss slain · return for bounty".into()
        } else {
            format!("Defeat {}", boss.name)
        },
        carried: run.gold,
        keys: run.keys.iter().map(|k| format!("{k:?} key")).collect(),
        objects,
        links,
        markers,
        outcome,
    })
}
