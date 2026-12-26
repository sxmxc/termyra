//! Only discovered facts cross this boundary.
use super::*;

use protocol::play::{ChoiceView, DungeonBoard, Journey, PlayState, Tavern};
pub(super) fn command(action: Move) -> Command {
    use Move::*;
    match action {
        Wait => Command::Wait,
        Engage(i) => Command::Engage(usize::from(i)),
        Retreat(h) => Command::Retreat(match h {
            wire::Heading::North => Direction::North,
            wire::Heading::South => Direction::South,
            wire::Heading::East => Direction::East,
            wire::Heading::West => Direction::West,
        }),
        Talk(id) => Command::Talk(id),
        Reply(id) => Command::Reply(id),
        Leave => Command::Leave,
        Parley => Command::Parley,
        Lead(id) => Command::Lead(id),
        Company(op) => Command::Company(op),
        Inventory(op) => Command::Inventory(op),
        Interact(i, v) => Command::Interact(i, v),
        Story(id) => Command::Story(id),
        Depart(id) => Command::Depart(id),
        North => Command::Walk(Direction::North),
        South => Command::Walk(Direction::South),
        East => Command::Walk(Direction::East),
        West => Command::Walk(Direction::West),
        Decide(d) => Command::Decide(d),
        Take => Command::Take,
        TakeGold => Command::TakeGold,
        Drink => Command::Drink,
        Extract => Command::Extract,
        Abandon => Command::Abandon,
        Arrive => Command::Arrive,
        Rest => Command::Rest,
        DeathSave => Command::DeathSave,
    }
}
pub(super) fn history(events: &[Event], hard: bool, book: &Book) -> Vec<String> {
    let mut log = vec![];
    for event in events {
        match event {
            Event::Dialogue(_) | Event::Open(_) => {}
            Event::HealthChanged(name, old, new) => {
                if old.condition != new.condition {
                    if let Some(c) = old.active(book) {
                        log.push(format!("{name} recovers from {}.", c.name));
                    }
                    if let Some(c) = new.active(book) {
                        log.push(format!(
                            "{name} journeys {}. Attack rolls {:+}.",
                            c.name, c.attack
                        ));
                    }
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
            Event::Victory(_) => log.push("Victory.".into()),
            Event::Combat(result, _) => match result {
                Some(wire::BattleResult::Escaped) => {
                    log.push("Escaped to safety. The expedition continues.".into())
                }
                Some(wire::BattleResult::Victory) => log.push("Victory.".into()),
                _ => {}
            },
            Event::Interaction(out) => {
                if let Some((leader, Some(helper))) = &out.participants {
                    log.push(format!("{leader} leads. {helper} assists (advantage)."));
                }
                log.push(out.text.clone());
                log.extend(out.followup.iter().cloned());
            }
            Event::Arrived { .. } => {}
            Event::Returned {
                gold,
                xp,
                completed,
                explored,
            } => log.push(format!(
                "{} · +{gold} g · +{xp} XP",
                if *explored {
                    "Returned from exploration"
                } else if *completed {
                    "Complete"
                } else {
                    "Withdrew · no bounty"
                }
            )),
            Event::Pocketed(key) => log.push(format!("You pocket the {key} key.")),
            Event::Packed {
                gold,
                items,
                units,
                remaining,
            } => {
                if items.is_empty() && *units > 0 {
                    log.push(format!("Collected {units} items."))
                }
                let mut line = String::new();
                for (name, n) in items {
                    let item = format!("{n} × {name}");
                    if line.len() + item.len() > 184 {
                        log.push(format!("You collect {line}."));
                        line.clear()
                    }
                    if !line.is_empty() {
                        line.push_str(", ")
                    }
                    line.push_str(&item)
                }
                if !line.is_empty() {
                    log.push(format!("You collect {line}."))
                }
                if *gold > 0 {
                    log.push(format!("Took {gold} gold."))
                }
                if *remaining {
                    log.push("Pack full. Type loot to inspect what remains.".into())
                }
            }
            Event::Taken(n, tonic) => {
                if *n > 0 {
                    log.push(format!("Took {n} gold."))
                }
                if tonic.is_some() {
                    log.push("Took a tonic.".into())
                }
            }
            Event::Restored(hp, n) => {
                if *hp > 0 {
                    log.push(format!("Recovered {hp} HP."));
                }
                log.push(format!("Recovered {n} class points."));
            }
            Event::Drank(n) if *n > 0 => log.push(format!("Recovered {n} HP.")),
            Event::Drank(_) => {}
            Event::Rested => {}
            Event::Downed => log.push(
                "Incapacitated. Three saves stabilize you. Three failures mean death.".into(),
            ),
            Event::Saved { roll, result, .. } => log.push(format!(
                "Death save · {}",
                match result {
                    Some(Fate::Died) if hard => "Permanent death",
                    Some(Fate::Died) => "Revived at the tavern. Expedition spoils lost.",
                    Some(Fate::Stabilized) => "Rescued. Expedition spoils lost.",
                    None if roll.kept >= 10 => "Success",
                    None => "Failure",
                }
            )),
            Event::Departed | Event::Waited => {}
        }
    }
    log
}
fn party(game: &Game, book: &Book) -> Result<Vec<wire::PartyMember>, Error> {
    let Some(team) = &game.company else {
        return Ok(vec![]);
    };
    if team.company.active().is_empty() {
        return Ok(vec![]);
    }
    let member = |id, name: String, back, h: &Hero| {
        let class = book
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::Unavailable)?;
        Ok(wire::PartyMember(
            id,
            name,
            h.class.clone(),
            back,
            h.hp,
            h.max_hp,
            h.points,
            class.resource.clone(),
        ))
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
// Compare the same perceived group across a command. A fresh read,
// arrival or victory must still describe every visible threat.
pub(super) fn sightings(book: &Book, game: &Game) -> Vec<(usize, String)> {
    let Context::Dungeon(run) = &game.context else {
        return vec![];
    };
    let mut visible = Vec::new();
    for (i, g) in run.groups.iter().enumerate() {
        if !g.present() || Some(i) == run.engaged || !game.can_observe(book, g.location) {
            continue;
        }
        let Some(who) = run
            .survivor(i)
            .and_then(|id| book.enemies.iter().find(|e| e.id == id))
        else {
            continue;
        };
        let where_at = run
            .passages(run.position)
            .iter()
            .find(|p| run.rooms[run.position].at.step(p.dir) == run.rooms[g.location].at)
            .map(|p| p.dir)
            .map_or("Here".to_owned(), |d| format!("{d:?}"));
        let count = g.roster().iter().filter(|f| f.hp > 0).count();
        let state = if run.distracted(book, i) {
            "fighting"
        } else if g.attitude == Attitude::Hostile && g.location == run.position {
            "about to attack · move now or fight"
        } else if g.attention.is_some() && !run.can_close(book, g) {
            "alert"
        } else if g.attention.is_some_and(|a| a.pursuing) {
            "in pursuit"
        } else if g.attention.is_some() {
            "investigating"
        } else {
            match g.attitude {
                Attitude::Neutral => "wary",
                Attitude::Friendly => "friendly",
                Attitude::Hostile => "hostile",
            }
        };
        visible.push((i, format!("{where_at} · {} ({count}) · {state}.", who.name)))
    }
    visible
}

pub fn project(
    book: &Book,
    game: &Game,
    revision: i64,
    events: &[Event],
    hard: bool,
) -> Result<Scene, Error> {
    project_after(book, game, revision, events, hard, Some(&[]))
}

pub(super) fn project_after(
    book: &Book,
    game: &Game,
    revision: i64,
    events: &[Event],
    hard: bool,
    previous: Option<&[(usize, String)]>,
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
    let story = story_view(game, book, events);
    let mut resolved = Vec::new();
    let (location, description, state) = match &game.context {
        Context::Fallen => (
            "Memorial".into(),
            "Your expedition has ended. Return to the roster.".into(),
            PlayState::Memorial,
        ),
        Context::Home => {
            let home = &book.tavern;
            let mut destinations = vec![];
            let mut journeys = vec![];
            for e in game
                .board()
                .ok_or(Error::Unavailable)?
                .iter()
                .filter(|e| e.spec.has_quest())
                .chain(&game.postings(book))
                .chain(&game.destinations(book))
            {
                let quest = e.spec.quest.as_ref();
                let guardian = quest.is_some_and(|q| q.goal == Goal::Explore);
                let referral = quest.is_some_and(|q| q.followup);
                let task = if quest.is_some() {
                    let task = e.spec.task(book).ok_or(Error::Unavailable)?;
                    let employer = e
                        .spec
                        .employer(book)
                        .and_then(|e| e.npc)
                        .and_then(|id| book.npcs.iter().find(|p| p.id == id));
                    match employer {
                        Some(p) => format!("{} · {task} · {}", p.name, e.spec.name),
                        None => format!("{task} · {}", e.spec.name),
                    }
                } else {
                    e.spec.name.clone()
                };
                let destination = {
                    let f = e.spec.definition(book).ok_or(Error::Unavailable)?;
                    let index = destinations.len();
                    destinations.push(wire::Destination {
                        family_id: Some(f.id.clone()),
                        family: f.title.clone(),
                        objective: if e.spec.has_quest() {
                            e.spec.brief(book).ok_or(Error::Unavailable)?
                        } else {
                            "Explore at will. Return through the entrance to keep your finds."
                                .into()
                        },
                        boss: guardian
                            .then(|| {
                                book.enemies
                                    .iter()
                                    .find(|v| v.id == f.boss)
                                    .map(|e| e.name.clone())
                            })
                            .flatten(),
                        warning: if let Some(side) = f.relief.as_ref().filter(|_| guardian) {
                            let standing = game.record.favors.get(&f.id).copied().unwrap_or(0);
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

                    u8::try_from(index).map_err(|_| Error::Unavailable)?
                };
                let rooms = book
                    .release
                    .sizes
                    .iter()
                    .find(|[a, b]| (*a..=*b).contains(&e.spec.size))
                    .map_or(e.spec.size, |[a, b]| (a + b) / 2);
                journeys.push(Journey {
                    story: false,
                    explore: !e.spec.has_quest(),
                    referral,
                    destination,
                    name: if referral {
                        format!("Referral: {task}")
                    } else {
                        task
                    },
                    id: e.id,
                    rooms,
                    level: e.spec.level,
                    threat: e.spec.threat,
                    bounty: quest.map_or(0, |q| q.bounty),
                });
            }
            for a in book.adventures.iter().filter(|a| a.available(game, book)) {
                let destination =
                    u8::try_from(destinations.len()).map_err(|_| Error::Unavailable)?;
                destinations.push(wire::Destination {
                    family_id: None,
                    family: "Story".into(),
                    objective: a.description.clone(),
                    boss: None,
                    warning: a.objective.clone(),
                });
                journeys.push(Journey {
                    story: true,
                    explore: false,
                    referral: false,
                    destination,
                    name: a.name.clone(),
                    id: a.id,
                    rooms: a.rooms.len() as u8,
                    level: a.level,
                    threat: a.threat,
                    bounty: a.bounty,
                });
            }
            let services = game.services();
            let description = game
                .board()
                .and_then(|entries| {
                    entries
                        .iter()
                        .find(|e| e.spec.quest.as_ref().is_some_and(|q| q.followup))
                })
                .map_or_else(
                    || {
                        ConditionalText::select(&home.descriptions, game)
                            .unwrap_or(&home.description)
                            .to_owned()
                    },
                    |e| {
                        format!(
                            "Ally referral to {}. No guardian. {} takes {} g off specials.",
                            e.spec.name, book.market.name, book.market.referral_gold
                        )
                    },
                );
            (
                home.name.clone(),
                description,
                PlayState::Tavern(Tavern {
                    pending: std::iter::once((0, "Player", &game.hero, game.xp))
                        .chain(
                            game.company
                                .iter()
                                .flat_map(|t| &t.members)
                                .map(|m| (m.key(), m.name.as_str(), &m.hero, m.xp)),
                        )
                        .filter_map(|(member, name, h, xp)| {
                            let earned = book.progression.earned(xp);
                            (earned > h.level).then(|| wire::Pending {
                                member,
                                name: name.to_owned(),
                                class: h.path.as_ref().unwrap_or(&h.class).replace('_', " "),
                                from: h.level,
                                earned,
                                opportunities: book.progression.pending_gains(h, earned, book),
                            })
                        })
                        .collect(),
                    load: [
                        game.load(book).map_err(|_| Error::Unavailable)?,
                        game.capacity(),
                    ],
                    suggested_tier: {
                        let target = 1 + u8::from(
                            Director::new(book).company_percent(hero.level, game.company.as_ref())
                                >= book.director.company_threshold,
                        );
                        journeys
                            .iter()
                            .map(|c| c.threat)
                            .min_by_key(|n| n.abs_diff(target))
                            .ok_or(Error::Unavailable)?
                    },
                    party: party(game, book)?,
                    services,
                    board: DungeonBoard {
                        destinations,
                        journeys,
                    },
                    hardcore: hard,
                    rest_seconds: Game::REST_SECONDS,
                    rest_gold: 0,
                    rest_points: hero.rest_points(class),
                    rested: matches!(events.first(), Some(Event::Rested)),
                }),
            )
        }
        Context::Dungeon(run) => {
            let room = run.rooms.get(run.position).ok_or(Error::Unavailable)?;
            let mut exploration =
                known(book, run, game.route(book).is_some(), events, &run.opened)?;
            exploration.links.retain(|(from, to, _)| {
                [from, to]
                    .into_iter()
                    .all(|v| game.accessible(book, Place(room.at.0 + v[0], room.at.1 + v[1])))
            });
            for w in game.field_actions(book) {
                let (state, done) = w.observation(&game.story);
                let mut actions = vec![Verb::Examine];
                let mut unavailable = vec![];
                if done {
                    // An outcome belongs to the original turn and explicit examination.
                    resolved.push(exploration.objects.len());
                } else if game.gold >= u64::from(w.cost) {
                    actions.push(w.verb)
                } else {
                    unavailable.push((w.verb, format!("Need {} gold.", w.cost)))
                }
                exploration.objects.push(Visible {
                    person: None,
                    name: w.name.clone(),
                    state: if done {
                        format!("{} · Examine to recall what happened.", w.name)
                    } else {
                        state.to_owned()
                    },
                    detail: done.then(|| state.to_owned()),
                    aliases: vec![],
                    actions,
                    unavailable,
                    read: false,
                    document: None,
                    key: None,
                });
            }
            for (id, label, description) in &story.people {
                let person = book
                    .npcs
                    .iter()
                    .find(|p| p.id == *id)
                    .ok_or(Error::Unavailable)?;
                let linked = person.entity.as_ref().and_then(|k| {
                    room.objects
                        .iter()
                        .position(|o| o.state.is_some() && o.id == *k)
                });
                let disclosed = person.introduction.is_none() || game.story.met.contains(id);
                let name = if disclosed { &person.name } else { label };
                let state = format!("{name} is here.");
                let aliases: Vec<_> = (disclosed && person.title.is_some())
                    .then(|| person.name.clone())
                    .into_iter()
                    .collect();
                if let Some(slot) = linked {
                    let o = exploration
                        .objects
                        .get_mut(slot)
                        .ok_or(Error::Unavailable)?;
                    o.person = Some(*id);
                    o.name = label.clone();
                    if disclosed {
                        o.aliases.extend(aliases);
                    } else {
                        o.aliases.clear();
                    }
                    // Keep the world's actions and testimony independent of the greeting.
                    o.state = state;
                    o.unavailable.retain(|(v, _)| *v != Verb::Talk);
                    if o.actions.contains(&Verb::Talk) {
                        offer(
                            Move::Interact(slot as u8, Verb::Talk),
                            format!("Ask {label}"),
                        );
                    } else {
                        o.actions.push(Verb::Talk);
                    }
                } else {
                    exploration.objects.push(Visible {
                        person: Some(*id),
                        name: label.clone(),
                        state,
                        detail: Some(description.clone()),
                        aliases,
                        actions: vec![Verb::Talk],
                        unavailable: vec![],
                        read: false,
                        document: None,
                        key: None,
                    });
                }
            }
            exploration.party = party(game, book)?;
            exploration.risks = (0..exploration.objects.len())
                .filter_map(|slot| {
                    let (hp, effect) = game.preview_force(book, slot)?;
                    Some(wire::ForcePreview {
                        slot: slot as u8,
                        hp,
                        effect,
                    })
                })
                .collect();
            if let Some(t) = &game.company
                && !exploration.party.is_empty()
            {
                exploration.members = t.active().map(Member::key).collect();
                let skill = |v| book.guide.field_skill(v).ok_or(Error::Unavailable);
                let checks = [
                    skill(Verb::Search)?,
                    skill(Verb::Investigate)?,
                    skill(Verb::Move)?,
                    skill(Verb::Pick)?,
                ];
                exploration.scouts = std::iter::once(&game.hero)
                    .chain(t.active().map(|m| &m.hero))
                    .map(|h| {
                        checks.map(|(k, i)| h.origin.check(h, k, h.attributes[i], run.trail.len()))
                    })
                    .collect()
            }
            if hero.hp == 0 {
                exploration.risks.clear();
                exploration.objects.clear()
            }
            let lead_full = exploration
                .party
                .iter()
                .find(|m| m.0 == run.lead)
                .map_or(hero.hp == hero.max_hp, |m| m.4 == m.5);
            if lead_full {
                for o in &mut exploration.objects {
                    if o.actions.contains(&wire::Verb::Pray) {
                        o.actions.retain(|v| *v != wire::Verb::Pray);
                        o.unavailable
                            .push((wire::Verb::Pray, "Already at full health.".into()))
                    }
                }
            }
            let (name, description) = if let Some(a) = run.spec.adventure(book) {
                let chamber = a
                    .rooms
                    .iter()
                    .find(|c| c.id == room.archetype)
                    .ok_or(Error::Unavailable)?;
                let desc = ConditionalText::select(&chamber.descriptions, game)
                    .unwrap_or(&chamber.description);
                (chamber.name.clone(), desc.to_owned())
            } else {
                let f = run.spec.definition(book).ok_or(Error::Unavailable)?;
                let r = f
                    .rooms
                    .iter()
                    .find(|r| r.id == room.archetype)
                    .ok_or(Error::Unavailable)?;
                if f.lower_floor {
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
            };
            let description = if let Some(foe) = run
                .groups
                .iter()
                .find(|g| {
                    g.location == run.position
                        && matches!(
                            g.resolution,
                            GroupResolution::Victory | GroupResolution::Defeated
                        )
                })
                .and_then(|g| book.enemies.iter().find(|e| e.id == g.lead))
            {
                format!("{} lies defeated. {description}", foe.name)
            } else if run.accord()
                && run
                    .spec
                    .definition(book)
                    .is_some_and(|f| room.archetype == f.lair)
            {
                format!("The way is clear. {description}")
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
                    "{} · {} gold carried",
                    exploration.dungeon, run.gold
                ));

                let loose = game
                    .inventory
                    .stacks
                    .iter()
                    .any(|x| x.room == Some(run.position));
                let description = if loose || room.tonic.is_some() || room.gold > 0 {
                    let what = match (room.gold, loose || room.tonic.is_some()) {
                        (0, _) => "Belongings lie on the ground.".to_owned(),
                        (g, true) => format!("{g} gold and other belongings lie here."),
                        (g, false) => format!("{g} gold lies here."),
                    };
                    format!("{description} {what}")
                } else {
                    description
                };
                if hero.hp == 0 {
                    details.push(format!(
                        "{} saves · {} failures",
                        run.saves[1], run.saves[0]
                    ));
                    offer(DeathSave, "Roll death save".into());
                } else {
                    for (action, direction) in [
                        (North, Direction::North),
                        (South, Direction::South),
                        (East, Direction::East),
                        (West, Direction::West),
                    ] {
                        if game.can_enter(book, direction)
                            && let Some(next) =
                                run.rooms.iter().find(|r| r.at == room.at.step(direction))
                        {
                            offer(
                                action.clone(),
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
                    let open = run.spec.definition(book).is_some_and(|f| {
                        room.objects.iter().any(|o| {
                            f.objects
                                .iter()
                                .any(|d| d.id == o.id && o.safe_loot(d, &run.keys))
                        })
                    });
                    if open {
                        offer(
                            Take,
                            "Take loose supplies and open containers’ contents".into(),
                        )
                    } else if loose {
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
                        offer(
                            Take,
                            if room.gold == 0 {
                                format!("Take {}", t.name)
                            } else {
                                format!("Take {} gold + {}", room.gold, t.name)
                            },
                        )
                    } else if room.gold > 0 {
                        offer(Take, format!("Take {} gold", room.gold))
                    }
                    if !open
                        && !loose
                        && exploration.objects.iter().any(|o| {
                            o.actions.contains(&wire::Verb::Take)
                                && o.aliases.iter().any(|a| a == "key")
                        })
                        && room.gold == 0
                        && (room.tonic.is_none()
                            || game.load(book).is_ok_and(|n| n >= game.capacity()))
                    {
                        offer(Take, "Take key".into())
                    }
                    if let Some(t) = game.available_tonic(book) {
                        offer(
                            Drink,
                            format!("Drink {} · {}", t.name, t.description(&book.guide)),
                        )
                    }
                    if run.rooms.iter().skip(1).any(|r| r.visited) {
                        offer(Abandon, "Abandon and lose field loot".into())
                    }
                    if run.spec.generated().is_some() {
                        offer(Wait, "Wait and listen".into());
                        for (i, name) in &exploration.engage {
                            offer(Engage(*i), format!("Attack {name}"))
                        }
                    }
                    if run.can_parley(book) {
                        offer(
                            Parley,
                            "Parley · spare the guardian and forgo the loot".into(),
                        )
                    }
                    if game.route(book).is_some() {
                        offer(Extract, format!("Return for {} gold", run.spec.bounty()))
                    } else if run.position == 0 && run.rooms.iter().skip(1).any(|r| r.visited) {
                        offer(
                            Extract,
                            if run.spec.generated().is_some_and(|s| !s.has_quest()) {
                                "Return home with your finds".into()
                            } else {
                                format!("Withdraw · forfeit {} gold bounty", run.spec.bounty())
                            },
                        )
                    }
                }
                (
                    name,
                    description,
                    PlayState::Expedition {
                        exploration: Box::new(exploration),
                        details,
                        choices,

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
    let mut log = history(events, hard, book);
    if events
        .iter()
        .any(|e| matches!(e, Event::Returned { .. } | Event::Abandoned(_)))
        && let Some(story) = game.record.receipt.as_ref().map(|r| &r.story)
    {
        log.extend(story.iter().take(10).cloned());
        if book
            .progression
            .next(&game.hero)
            .is_some_and(|xp| game.xp >= u64::from(xp))
        {
            log.push("Level up available [L]".into());
        }
    }
    let arrival = events.iter().find_map(|e| match e {
        Event::Departed
        | Event::Victory(_)
        | Event::Combat(Some(wire::BattleResult::Victory), _) => Some(false),
        Event::Arrived { revisit, .. } => Some(*revisit),
        _ => None,
    });
    if let PlayState::Expedition {
        exploration,
        choices,
        ..
    } = &state
    {
        if previous.is_none() && arrival != Some(false) {
            // A read after dialogue may have no public history. Rebuild the
            // scene from the committed position without replaying any input.
            log.insert(0, format!("Resumed at {location}."));
            log.insert(1, description.clone());
        } else if let Some(revisit) = arrival {
            if revisit {
                log.insert(0, format!("Back at {location}."));
            } else {
                let entry = format!("{location}. {description}");
                if entry.len() <= 200 {
                    log.push(entry)
                } else {
                    log.extend([format!("You enter {location}."), description.clone()])
                }
            }
            let mut paragraph = String::new();
            for (index, object) in exploration.objects.iter().enumerate() {
                if resolved.contains(&index) {
                    continue;
                }
                if !paragraph.is_empty() && paragraph.len() + object.state.len() + 2 > 200 {
                    log.push(std::mem::take(&mut paragraph))
                }
                if !paragraph.is_empty() {
                    paragraph.push_str("\n\n")
                }
                paragraph.push_str(&object.state)
            }
            if !paragraph.is_empty() {
                log.push(paragraph)
            }
        }
        if previous.is_none() {
            if let Some(next) = choices
                .iter()
                .find(|c| matches!(c.action, Move::Extract | Move::DeathSave))
            {
                log.push(next.label.clone());
            } else if story.dialogue.is_none() {
                log.push(exploration.objective.clone());
            }
        }
    }
    if let Context::Dungeon(run) = &game.context {
        let name = |i: usize| {
            run.survivor(i)
                .and_then(|kind| book.enemies.iter().find(|e| e.id == kind))
                .map(|e| e.name.as_str())
        };
        let direction = |i: usize| {
            run.passages(run.position)
                .iter()
                .find(|p| run.rooms[run.position].at.step(p.dir) == run.rooms[i].at)
                .map(|p| p.dir)
        };
        for activity in &run.activity {
            match *activity {
                Activity::Escaped(_) => (),
                Activity::NoMovement => {
                    log.push("You catch no movement beyond the open passages.".into())
                }
                Activity::Heard(d) => log.push(format!("You hear movement to the {d:?}.")),
                Activity::Fighting(a, z) => log.push(match (name(a), name(z)) {
                    (Some(a), Some(z)) => format!("{a} and {z} clash."),
                    (Some(winner), None) | (None, Some(winner)) => {
                        format!("{winner} survives the clash. The opposing group falls.")
                    }
                    (None, None) => "Both groups fall in the clash.".into(),
                }),
                Activity::Moved { group, from, to } => {
                    if let Some(who) = name(group) {
                        if to == run.position {
                            log.push(format!("{who} arrives."))
                        } else if let Some(d) = direction(to).filter(|_| game.can_observe(book, to))
                        {
                            log.push(format!("{who} moves {d:?}."))
                        } else if game.can_observe(book, from) {
                            log.push(format!("{who} leaves your sight."))
                        }
                    }
                }
                Activity::Spotted(i) => {
                    if let Some(who) = name(i)
                        && let Some(d) = direction(run.groups[i].location)
                    {
                        log.push(format!("You spot {who} to the {d:?}."))
                    }
                }
                Activity::Alert(i) => {
                    if let Some(who) = name(i) {
                        log.push(format!("{who} takes notice."))
                    }
                }
            }
        }
        for observation in sightings(book, game) {
            if arrival.is_some() || previous.is_none_or(|prior| !prior.contains(&observation)) {
                log.push(observation.1);
            }
        }
    }
    let ending = |b: &engine::encounter::Encounter, result, records| -> Result<_, Error> {
        let foes = b
            .foes
            .iter()
            .map(|f| wire::FinalFoe(f.id, f.hp, f.ac(), f.effects.0.clone()))
            .collect();
        Ok(wire::Ending::Battle {
            result,
            round: b.round,
            foes,
            effects: b.current_effects().0.clone(),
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
            run.activity
                .iter()
                .find_map(|a| match a {
                    Activity::Escaped(i) => run.groups.get(*i)?.suspended.as_deref(),
                    _ => None,
                })
                .ok_or(Error::Unavailable)?,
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
    let mut show = |name: &str, h: &Hero, companion: bool| {
        if !h.health.clear() {
            ailments.push(
                if hard && companion && h.health.wounds >= book.progression.fatal_wounds {
                    format!("{name} / fatal wounds, dies on return")
                } else {
                    format!("{name} / {}", h.health.description(book))
                },
            )
        }
    };
    show("Player", &game.hero, false);
    if let Some(t) = &game.company {
        for m in t.active() {
            show(&m.name, &m.hero, true)
        }
    }
    let scene = Scene {
        thresholds: book.progression.thresholds(),
        story,
        ailments,
        fatal: if hard {
            Some(book.progression.fatal_wounds)
        } else {
            None
        },
        level: game.hero.level,
        next: book.progression.next(&game.hero),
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
        resource: class.resource.clone(),
        points: hero.points,
        capacity: hero.capacity(class),
        gold: game.gold.to_string(),
        xp: game.xp.to_string(),
        state,
        tonics: game.pack.len().try_into().map_err(|_| Error::Unavailable)?,
        log,
    };
    Ok(scene)
}

use protocol::play::{self as wire, Exploration, Link, Verb, Visible};
fn known(
    book: &Book,
    run: &Expedition,
    complete: bool,
    events: &[Event],
    opened: &[(usize, u8)],
) -> Result<Exploration, Error> {
    let here = &run.rooms[run.position];
    let relative = |p: Place| [p.0 - here.at.0, p.1 - here.at.1];
    let mut links = vec![];
    let family = run.spec.definition(book);
    let mut rooms = vec![];
    let mut markers = vec![];
    for (i, r) in run.rooms.iter().enumerate().filter(|(_, r)| r.visited) {
        let a = relative(r.at);
        let (name, _) = run
            .spec
            .room(book, &r.archetype)
            .ok_or(Error::Unavailable)?;
        let hint = family.and_then(|f| {
            r.objects.iter().find_map(|o| {
                let d = f.objects.iter().find(|d| d.id == o.id)?;
                if o.detected && o.hazard.is_some() {
                    return f
                        .exploration
                        .traps
                        .iter()
                        .find(|h| Some(&h.id) == o.hazard.as_ref())
                        .map(|h| h.name.clone());
                }
                if o.locked {
                    return Some(format!("Locked {}", d.name));
                }
                (!o.collected && !o.open && d.kind != Kind::Gate).then(|| d.name.clone())
            })
        });
        rooms.push((name.to_owned(), hint));
        let marker = if i == 0 {
            Some('E')
        } else if run.groups.iter().any(|g| g.guardian && g.location == i) {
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
                Barrier::Closed => Link::Closed,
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
    for (slot, o) in here.objects.iter().enumerate() {
        if o.state.is_some() {
            let d = book.entity(&o.id).ok_or(Error::Unavailable)?;
            let view = run.observe_entity(book, slot).ok_or(Error::Unavailable)?;
            objects.push(Visible {
                person: None,
                key: None,
                name: d.name.clone(),
                aliases: d.aliases.clone(),
                state: view.state,
                detail: view.detail,
                actions: view.actions,
                read: o.tried.contains(&Verb::Read),
                document: o.state.as_ref().and_then(|s| s.reference),
                unavailable: view.unavailable,
            });
            continue;
        }
        let f = family.ok_or(Error::Unavailable)?;
        let d = f
            .objects
            .iter()
            .find(|d| d.id == o.id)
            .ok_or(Error::Unavailable)?;
        let mut aliases = d.aliases.clone();
        let available = run.actions(book, slot).ok_or(Error::Unavailable)?;
        let technique = d.technique.as_ref().filter(|t| o.tried.contains(&t.verb));
        let mut state = if o.locked {
            aliases.push("lock".into());
            format!("The {} is locked.", d.name.to_lowercase())
        } else if o.collected {
            match d.kind {
                Kind::Chest => format!(
                    "The {} is {} and empty.",
                    d.name.to_lowercase(),
                    if o.open { "open" } else { "closed" }
                ),
                Kind::BookPage => format!("The {} no longer holds a key.", d.name.to_lowercase()),
                _ => format!("The cache by the {} is empty.", d.name.to_lowercase()),
            }
        } else if o.open {
            match d.kind {
                Kind::BookPage => {
                    let key =
                        format!("{} key", o.key.as_ref().ok_or(Error::Unavailable)?).to_lowercase();
                    aliases.extend(["key".into(), key.clone()]);
                    format!("The {key} lies beside the {}.", d.name.to_lowercase())
                }
                Kind::Clue if d.reveal || d.noise > 0 => {
                    format!("You’ve already used the {}.", d.name.to_lowercase())
                }
                Kind::Clue => {
                    technique.map_or_else(|| format!("{} used.", d.name), |t| t.success.clone())
                }
                Kind::Chest if o.reward == 0 => {
                    format!("The {} stands open.", d.name.to_lowercase())
                }
                Kind::Rubble | Kind::Chest => {
                    if d.kind == Kind::Rubble {
                        aliases.push("compartment".into())
                    }
                    format!("The {} reveals {} gold.", d.name.to_lowercase(), o.reward)
                }
                Kind::Lever => format!(
                    "The {} rests at the end of its travel.",
                    d.name.to_lowercase()
                ),
                Kind::Shrine => format!("The glow has faded from the {}.", d.name.to_lowercase()),
                Kind::Gate => format!("The {} stands open.", d.name.to_lowercase()),
            }
        } else if technique.is_some() && (d.reveal || d.noise > 0) {
            format!(
                "The {} won’t respond to another attempt.",
                d.name.to_lowercase()
            )
        } else if d.noise > 0 {
            format!("{} Sounding it could draw attention.", d.observation)
        } else if d.kind == Kind::Gate {
            format!("The {} is closed but unlocked.", d.name.to_lowercase())
        } else {
            d.observation.clone()
        };
        if !o.open
            && !o.collected
            && !d.reveal
            && d.noise == 0
            && matches!(d.kind, Kind::Chest | Kind::Rubble | Kind::Clue)
            && (here.lower || o.requires.is_some())
            && !opened.contains(&(run.position, slot as u8))
        {
            state.push_str(" Better odds of rare salvage here.");
        }
        if o.detected
            && let Some(h) = family
                .and_then(|f| {
                    f.exploration
                        .traps
                        .iter()
                        .find(|h| Some(&h.id) == o.hazard.as_ref())
                })
                .map(|h| &h.name)
        {
            aliases.extend(["trap".into(), "trigger".into(), h.clone()]);
            state.push_str(&format!(" You spot a trigger ({h})."))
        }
        objects.push(Visible {
            person: None,
            key: o
                .requires
                .as_ref()
                .filter(|_| o.locked)
                .map(|k| format!("{k} key")),
            name: d.name.clone(),
            aliases,
            state,
            detail: if d.kind == Kind::BookPage {
                o.open.then(|| d.detail.clone())
            } else if o.tried.contains(&Verb::Read) {
                d.inscription.clone()
            } else {
                (o.examined && !o.open && !o.collected).then(|| o.detail(d))
            },
            read: o.tried.contains(&Verb::Read),
            document: None,
            unavailable: o
                .tried
                .iter()
                .filter(|v| {
                    !matches!(v, Verb::Examine | Verb::Open | Verb::Close) && !available.contains(v)
                })
                .map(|&v| {
                    (
                        v,
                        if v == Verb::Read {
                            d.inscription.clone().unwrap_or_else(|| d.detail.clone())
                        } else if o.open || o.collected {
                            "Already done.".into()
                        } else {
                            "Attempt spent.".into()
                        },
                    )
                })
                .collect(),
            actions: available,
        });
    }
    let boss = book
        .enemies
        .iter()
        .find(|e| Some(e.id.as_str()) == run.spec.boss(book));
    let outcome = events.iter().find_map(|e| {
        if let Event::Interaction(o) = e {
            Some(wire::ResultView {
                verb: o.verb,
                discovery: o.discovery,
                gold: o.gold,
                damage: o.damage,
                check: o.check.as_ref().map(|(skill, training, r)| wire::Check {
                    skill: skill.replace('_', " "),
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
    let (completion_xp, bonus_xp) = run
        .settlement_xp(book, complete)
        .map_err(|_| Error::Unavailable)?;
    Ok(Exploration {
        explore: run.spec.generated().is_some_and(|s| !s.has_quest()),
        engage: run
            .groups
            .iter()
            .enumerate()
            .filter(|(_, g)| {
                g.present() && g.location == run.position && g.attitude != Attitude::Friendly
            })
            .filter_map(|(i, _)| {
                let kind = run.survivor(i)?;
                Some((
                    i as u8,
                    book.enemies.iter().find(|e| e.id == kind)?.name.clone(),
                ))
            })
            .collect(),
        recent: vec![],
        withdrawal: !complete && !run.spec.generated().is_some_and(|s| !s.has_quest()),
        terms: run.terms(book),
        risks: vec![],
        completion_xp,
        bonus_xp,
        members: vec![],
        scouts: vec![],
        lead: run.lead,
        party: vec![],
        rooms,
        dungeon: if let Some(case) = run.spec.generated().and_then(|c| c.incident(book)) {
            format!(
                "{} · {}",
                run.spec.name(book).ok_or(Error::Unavailable)?,
                case.title
            )
        } else {
            run.spec.name(book).ok_or(Error::Unavailable)?.to_owned()
        },
        objective: if run.spec.generated().is_some_and(|s| !s.has_quest()) {
            "Explore freely · return at the entrance".into()
        } else if let Some(label) = run.assignment(book, complete) {
            label
        } else if !run.guardian_defeated()
            && let Some(goal) = run.alternative
        {
            match goal {
                Alternative::Survey if complete => {
                    format!("Survey ready · {} gold due", run.spec.bounty())
                }
                Alternative::Survey if run.rooms.iter().filter(|r| !r.visited).count() <= 1 => {
                    format!(
                        "Survey ready · walk back to E, then {} gold due",
                        run.spec.bounty()
                    )
                }
                Alternative::Survey if run.trail.len() + 2 == run.rooms.len() => {
                    "One more room · unknown exits may lead to the guardian".into()
                }
                Alternative::Patrol if complete => {
                    format!("Patrol cleared · {} gold due", run.spec.bounty())
                }
                Alternative::Survey => format!(
                    "Map {}/{} then return or slay guardian",
                    run.trail.len(),
                    run.rooms.len() - 1
                ),
                Alternative::Patrol
                    if run
                        .groups
                        .iter()
                        .any(|g| !g.guardian && g.resolution == GroupResolution::Defeated) =>
                {
                    "A rival ended a patrol. Defeat the guardian instead.".into()
                }
                Alternative::Patrol => format!(
                    "Patrols left {} or slay guardian",
                    run.groups
                        .iter()
                        .filter(|g| !g.guardian && g.present())
                        .count()
                ),
            }
        } else if run.accord() {
            "Accord sealed · return for bounty".into()
        } else if complete {
            "guardian slain · return for bounty".into()
        } else {
            format!(
                "{} {}{}",
                run.spec
                    .definition(book)
                    .map_or("Defeat", |f| f.objective.as_str()),
                boss.ok_or(Error::Unavailable)?.name,
                if run.accord_hint(book).is_some() {
                    " · type objective for terms"
                } else {
                    ""
                }
            )
        },
        carried: run.gold,
        keys: run.keys.iter().map(|k| format!("{k} key")).collect(),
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
        let d = &book.director;
        foes.push(wire::Opponent {
            species: e.id.clone(),
            ranged: e.reach == engine::combat::Reach::Any,
            mend: e.mend.unwrap_or(d.mend),
            cover: d.cover,
            brace: d.brace,
            armored: d.armored,
            frenzy: d.frenzy,
            frenzy_percent: d.frenzy_percent,
            burn_hp: book.progression.burn_hp,
            burn_turns: book.progression.burn_turns,
            id: f.id,
            name,
            hp: f.hp,
            max: f.maximum,
            level: f.level,
            rank: e.rank,
            role: e.role,
            variant: f.variant,
            ac: f.ac(),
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
            if let Some((chance, range)) = a.preview(b, h, f, &run.knowledge) {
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
            strength: a.strength,
            regrowth_hp: book.progression.regrowth_hp,
            tonic: match a.skill {
                wire::Skill::Drink(n) => Some(
                    book.tonics
                        .get(usize::from(n))
                        .ok_or(Error::Unavailable)?
                        .description(&book.guide),
                ),
                _ => None,
            },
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
                format!(
                    "{} / cure {}",
                    a.name,
                    h.health.active(book).ok_or(Error::Unavailable)?.name
                )
            } else if a.restore > 0 {
                format!("{} +{} {}", a.name, a.restore, class.resource)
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
        .and_then(|r| run.spec.room(book, &r.archetype))
        .ok_or(Error::Unavailable)?;
    let party = party(game, book)?;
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
        boss: run.engaged.is_some_and(|i| run.groups[i].guardian),
        retreats: {
            let mut options = run.passages(run.position);
            let exit = run.rooms.get(b.exit).ok_or(Error::Unavailable)?.at;
            options.sort_by_key(|p| run.rooms[run.position].at.step(p.dir) != exit);
            options
                .into_iter()
                .filter_map(|p| {
                    if !game.can_enter(book, p.dir) {
                        return None;
                    }
                    let (i, r) = run.rooms.iter().enumerate().find(|(_, r)| {
                        r.visited && r.at == run.rooms[run.position].at.step(p.dir)
                    })?;
                    let name = run.spec.room(book, &r.archetype)?.0;
                    let h = match p.dir {
                        Direction::North => wire::Heading::North,
                        Direction::South => wire::Heading::South,
                        Direction::East => wire::Heading::East,
                        Direction::West => wire::Heading::West,
                    };
                    Some((
                        h,
                        if game.can_observe(book, i) && run.enemy(i).is_some() {
                            format!("{name} (occupied)")
                        } else {
                            name.to_owned()
                        },
                    ))
                })
                .collect()
        },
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
            .current_effects()
            .0
            .iter()
            .copied()
            .chain(h.health.effects(h.hp))
            .collect(),
        actions,
        records: b.log.iter().copied().collect(),
        escape: (exit.0.to_owned(), bonus, dc, chance),
        saves: (h.hp == 0).then_some(run.saves),
    })
}

fn story_view(game: &Game, book: &Book, events: &[Event]) -> protocol::play::StoryView {
    let mut view = protocol::play::StoryView::default();
    if game.context != Context::Home && !game.field_management() {
        return view;
    }
    if game.context == Context::Home {
        view.opening = game.story.opening;
        view.prologue = game
            .homecoming(book)
            .or_else(|| book.guide.opening(&game.hero));
    }
    view.service = events.iter().find_map(|e| {
        if let Event::Open(s) = e {
            Some(*s)
        } else {
            None
        }
    });
    let name = |p: &dialogue::Person| match &p.title {
        Some(t) => format!("{} · {t}", p.name),
        None => p.name.clone(),
    };
    for p in book.npcs.iter().filter(|p| game.present(book, p)) {
        let label = if game.story.met.contains(&p.id) {
            name(p)
        } else {
            p.introduction.clone().unwrap_or_else(|| name(p))
        };
        if !p.when.unconditional() {
            view.visitors.push(p.id);
        }
        view.people.push((p.id, label, p.description.clone()));
    }
    if let Some(exchange) = game.conversation(book) {
        view.dialogue = Some(protocol::play::Dialogue {
            person: exchange.person.id,
            speaker: name(exchange.person),
            lines: exchange.lines,
            responses: exchange.choices,
            roll: events.iter().find_map(|e| match e {
                Event::Dialogue(Some(r)) => {
                    Some((r.kept, r.bonus, r.target, r.kept + r.bonus >= r.target))
                }
                _ => None,
            }),
        })
    }
    use protocol::play::JournalEntry;
    for p in book.npcs.iter().filter(|p| game.story.met.contains(&p.id)) {
        let notes = p
            .journal
            .iter()
            .filter(|n| n.when.allows(game))
            .filter_map(|n| {
                use dialogue::NoteSource::*;
                match &n.source {
                    Discovery(id) if game.story.discoveries.contains(id) => book
                        .discoveries()
                        .find(|d| d.id == *id)
                        .map(|d| d.text.clone()),
                    Outcome(id, end) if game.story.quests.get(id) == Some(&Some(*end)) => book
                        .quests
                        .iter()
                        .find(|q| q.id == *id)?
                        .outcomes
                        .iter()
                        .find(|o| o.id == *end)
                        .map(|o| o.text.clone()),
                    Text(s) => Some(s.clone()),
                    _ => None,
                }
            })
            .collect();
        view.journal.push(JournalEntry::Person {
            id: p.id,
            name: name(p),
            description: p.description.clone(),
            notes,
        });
    }
    for e in &book.enemies {
        if let Some(known) = game.story.enemies.get(&e.id) {
            view.journal.push(JournalEntry::Creature {
                species: e.id.clone(),
                name: e.name.clone(),
                role: e.role,
                ranged: e.reach == engine::combat::Reach::Any,
                known: known.clone(),
            });
        }
    }
    let mut contacts = std::collections::BTreeMap::new();
    if game.context == Context::Home {
        for (id, label, _) in &view.people {
            if let Some(person) = book.npcs.iter().find(|p| p.id == *id) {
                for quest in game.campaign_business(book, person) {
                    contacts.entry(quest).or_insert(label);
                }
            }
        }
    }
    let known = |d: &&quest::Discovery| game.story.discoveries.contains(&d.id);
    // Traverse campaigns in chapter order, then independent undertakings.
    let campaigns = book
        .campaigns
        .iter()
        .filter(|c| c.when.unconditional())
        .chain(book.campaigns.iter().filter(|c| !c.when.unconditional()));
    let ordered = campaigns
        .flat_map(|c| c.chapters.iter().flat_map(|ch| &ch.quests))
        .filter_map(|id| book.quests.iter().find(|q| q.id == *id))
        .chain(book.quests.iter().filter(|q| book.chapter(q.id).is_none()));
    for q in ordered {
        let assignment = book.adventures.iter().find(|a| {
            a.assignment == Some(q.id)
                || (a.assignment.is_none()
                    && a.when
                        .all
                        .iter()
                        .chain(&a.when.any)
                        .any(|f| *f == quest::Fact::Active(q.id)))
        });
        let on_board =
            assignment.filter(|a| game.context == Context::Home && a.available(game, book));
        let campaign = book.chapter(q.id).map(|(c, _)| c).filter(|campaign| {
            campaign
                .chapters
                .iter()
                .flat_map(|ch| &ch.quests)
                .any(|id| game.story.quests.contains_key(id))
        });
        let contact = contacts.get(&q.id);
        let status = game.story.quests.get(&q.id);
        // A decision may be recorded before an expedition settles. Keep
        // unfinished work on Active even if that choice is now in Completed.
        if let Some(campaign) = campaign {
            if status.is_none()
                && let Some(label) = contact
            {
                view.journal.push(JournalEntry::Quest {
                    title: format!("Speak with {label}"),
                    chapter: Some((campaign.title.clone(), book.tavern.name.clone())),
                    purpose: Some("Open People to hear what’s on offer.".into()),
                    resolution: None,
                    discoveries: vec![],
                });
            } else if status != Some(&None)
                && let Some(a) = on_board
            {
                view.journal.push(JournalEntry::Quest {
                    title: a.name.clone(),
                    chapter: Some((campaign.title.clone(), "Adventure board · Story".into())),
                    purpose: Some(if status.is_some() {
                        "Your decision stands. Return to finish the expedition.".into()
                    } else {
                        a.objective.clone()
                    }),
                    resolution: None,
                    discoveries: vec![],
                });
            }
        }
        let Some(outcome) = status else {
            view.journal.extend(
                q.discoveries
                    .iter()
                    .filter(known)
                    .map(|d| JournalEntry::Discovery(d.text.clone())),
            );
            continue;
        };
        let discoveries = q
            .discoveries
            .iter()
            .chain(
                assignment
                    .filter(|a| a.assignment.is_some())
                    .into_iter()
                    .flat_map(|a| &a.discoveries),
            )
            .filter(known)
            .map(|d| d.text.clone())
            .collect();
        view.journal.push(JournalEntry::Quest {
            title: q.title.clone(),
            chapter: book
                .chapter(q.id)
                .map(|(c, ch)| (c.title.clone(), ch.title.clone())),
            purpose: if outcome.is_some() {
                assignment.map(|a| a.objective.clone())
            } else if let Some(label) = contact {
                Some(format!("{} · Speak with {label}.", book.tavern.name))
            } else if let Some(a) = on_board {
                Some(format!("Adventure board · Story · {}", a.name))
            } else {
                assignment.filter(|a| {
                    matches!(&game.context, Context::Dungeon(run) if run.spec.adventure(book).is_some_and(|here| here.id == a.id))
                }).map(|a| a.objective.clone())
            },
            resolution: q
                .outcomes
                .iter()
                .find(|v| Some(v.id) == *outcome)
                .map(|v| v.text.clone()),
            discoveries,
        });
    }
    for a in &book.adventures {
        if !a
            .assignment
            .is_some_and(|id| game.story.quests.contains_key(&id))
        {
            view.journal.extend(
                a.discoveries
                    .iter()
                    .filter(known)
                    .map(|d| JournalEntry::Discovery(d.text.clone())),
            );
        }
    }
    view.journal.extend(
        game.record
            .memorials
            .iter()
            .cloned()
            .map(JournalEntry::Memorial),
    );
    view.journal.extend(
        game.record
            .receipt
            .iter()
            .chain(&game.record.previous)
            .map(|r| JournalEntry::Expedition(r.summary.clone())),
    );
    view
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::creation::Draft;
    fn expedition_fixture() -> (Book, Hero) {
        let creation = game_content::load("../../content").unwrap();
        let data = creation.data();
        let book = game_content::load_play("../../content", data).unwrap();
        let class = book.classes.iter().find(|c| c.id == "warrior").unwrap();
        let build = data.recommend("human", &class.id, None).unwrap();
        let (actor, grants) = data.resolve(&build).unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
        (book, hero)
    }

    #[test]
    fn earned_techniques_match_the_members_discipline() {
        let (book, hero) = expedition_fixture();
        let mut game = Game::new(hero, 0, &book);
        game.hero.level = 2;
        game.xp = u64::from(book.progression.thresholds()[2]);
        let scene = project(&book, &game, 1, &[], false).unwrap();
        assert!(scene.valid());
        let PlayState::Tavern(t) = scene.state else {
            panic!()
        };
        let class = book
            .classes
            .iter()
            .find(|c| c.id == game.hero.class)
            .unwrap();
        let learned = class.skills.iter().find(|s| s.unlock == Some(3)).unwrap();
        assert_eq!(
            t.pending[0].opportunities,
            format!("Learn {}", learned.name)
        );
        assert_eq!(game.hero.level, 2);
    }

    #[test]
    fn unavailable_routes_do_not_disclose_inhabitants() {
        let (book, hero) = expedition_fixture();
        let mut base = Game::new(hero, 0, &book);
        base.story.finished.insert(401);
        base.story.quests.insert(61, Some(1));
        let events = base.apply(&book, Command::Story(601)).unwrap();
        let observations = |game: &Game, events: &[Event]| {
            let scene = project(&book, game, 1, events, false).unwrap();
            assert!(scene.valid());
            scene
                .log
                .into_iter()
                .filter(|line| line.ends_with("· hostile."))
                .collect::<Vec<_>>()
        };
        assert!(observations(&base, &events).is_empty());
        for (slot, verb, side) in [
            (0, Verb::Brace, Some("East")),
            (1, Verb::Help, Some("South")),
            (2, Verb::Pull, None),
        ] {
            let mut game = base.clone();
            let events = game.apply(&book, Command::Interact(slot, verb)).unwrap();
            let sightings = observations(&game, &events);
            assert_eq!(sightings.len(), usize::from(side.is_some()));
            if let Some(direction) = side {
                assert!(sightings[0].starts_with(direction));
            }
        }
    }

    #[test]
    fn destination_and_rewards_match_the_selected_expedition() {
        let (book, hero) = expedition_fixture();
        let game = Game::new(hero, 31, &book);
        let home = project(&book, &game, 0, &[], false).unwrap();
        let PlayState::Tavern(tavern) = home.state else {
            panic!()
        };
        let mut explored = false;
        let mut quest = false;
        for entry in tavern.board.journeys.iter().filter(|e| !e.story) {
            let mut playing = game.clone();
            let events = playing.apply(&book, Command::Depart(entry.id)).unwrap();
            let scene = project(&book, &playing, 1, &events, false).unwrap();
            let Context::Dungeon(run) = &playing.context else {
                panic!()
            };
            let PlayState::Expedition { exploration, .. } = scene.state else {
                panic!()
            };
            let spec = run.spec.generated().unwrap();
            assert!(entry.name.contains(&spec.name) && exploration.dungeon.contains(&spec.name));
            let place = &tavern.board.destinations[usize::from(entry.destination)];
            if let Some(case) = spec.incident(&book) {
                quest = true;
                assert!(exploration.dungeon.contains(&case.title));
            } else {
                assert!(entry.explore && exploration.explore && !exploration.withdrawal);
                assert_eq!(
                    (
                        entry.bounty,
                        exploration.completion_xp,
                        exploration.bonus_xp
                    ),
                    (0, 0, 0)
                );
                assert!(exploration.terms.is_none());
                if !explored
                    && let Some(step) = run.passages(0).iter().find(|p| p.barrier == Barrier::Open)
                {
                    let destination = spec.name.clone();
                    let entrance = run.rooms[0].at;
                    playing.apply(&book, Command::Walk(step.dir)).unwrap();
                    if let Context::Dungeon(r) = &playing.context
                        && r.encounter.is_none()
                    {
                        let back = r
                            .passages(r.position)
                            .into_iter()
                            .find(|p| r.rooms[r.position].at.step(p.dir) == entrance)
                            .unwrap();
                        playing.apply(&book, Command::Walk(back.dir)).unwrap();
                        let events = playing.apply(&book, Command::Extract).unwrap();
                        let page =
                            super::super::inventory::bag(&playing, &book, "4", 0, false).unwrap();
                        assert!(page.valid());
                        assert!(page.journal[0].contains(&destination));
                        assert!(page.journal[0].contains("Returned"));
                        assert!(
                            history(&events, false, &book)[0]
                                .starts_with("Returned from exploration")
                        );
                        explored = true;
                    }
                }
            }
            if place.boss.is_none() {
                assert!(!place.warning.contains("favor") && !place.warning.contains("XP"));
            }
        }
        assert!(explored && quest);
        let events = [Event::Returned {
            completed: false,
            explored: true,
            gold: 8,
            xp: 5,
        }];
        assert_eq!(
            history(&events, false, &book),
            ["Returned from exploration · +8 g · +5 XP"]
        );
    }

    #[test]
    fn attack_and_observations_use_the_surviving_foe() {
        let (book, hero) = expedition_fixture();
        let (mut game, index) = (0..100)
            .find_map(|seed| {
                let mut game = Game::new(hero.clone(), seed, &book);
                let id = game.board()?.iter().max_by_key(|e| e.spec.threat)?.id;
                game.apply(&book, Command::Depart(id)).ok()?;
                let Context::Dungeon(run) = &mut game.context else {
                    return None;
                };
                let index = run
                    .groups
                    .iter()
                    .position(|g| g.members.iter().any(|f| f.kind != g.lead))?;
                if run.groups.len() < 2 {
                    return None;
                }
                let group = &mut run.groups[index];
                group.location = run.position;
                group.attitude = Attitude::Hostile;
                for foe in &mut group.members {
                    if foe.kind == group.lead {
                        foe.hp = 0;
                    }
                }
                Some((game, index))
            })
            .unwrap();
        let Context::Dungeon(run) = &mut game.context else {
            panic!()
        };
        let kind = run.survivor(index).unwrap();
        assert_ne!(kind, run.groups[index].lead);
        let name = book
            .enemies
            .iter()
            .find(|e| e.id == kind)
            .unwrap()
            .name
            .clone();
        run.activity = vec![Activity::Moved {
            group: index,
            from: run.groups[index].home,
            to: run.position,
        }];
        let scene = project(&book, &game, 1, &[Event::Waited], false).unwrap();
        let PlayState::Expedition {
            exploration,
            choices,
            ..
        } = scene.state
        else {
            panic!()
        };
        let previous = sightings(&book, &game);
        let repeated =
            project_after(&book, &game, 2, &[Event::Waited], false, Some(&previous)).unwrap();
        assert!(
            !repeated
                .log
                .iter()
                .any(|line| line.starts_with(&format!("Here · {name} (")))
        );
        assert!(scene.log.contains(&format!("{name} arrives.")));
        assert!(
            scene
                .log
                .iter()
                .any(|line| line.starts_with(&format!("Here · {name} (")))
        );
        assert!(exploration.engage.contains(&(index as u8, name.clone())));
        assert!(choices.iter().any(|c| c.label == format!("Attack {name}")));

        let other = usize::from(index == 0);
        for (loser, expected) in [
            (
                other,
                format!("{name} survives the clash. The opposing group falls."),
            ),
            (index, "Both groups fall in the clash.".into()),
        ] {
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            let group = &mut run.groups[loser];
            group.location = run.position;
            group.members.clear();
            group.resolution = GroupResolution::Defeated;
            run.activity = vec![Activity::Fighting(index, other)];
            let scene = project(&book, &game, 2, &[Event::Waited], false).unwrap();
            assert!(scene.log.contains(&expected));
        }
    }

    #[test]
    fn revisiting_field_work_keeps_results_for_examination() {
        use Direction::*;
        let creation = game_content::load("../../content").unwrap();
        let data = creation.data();
        let mut book = game_content::load_play("../../content", data).unwrap();
        // A first hint larger than the paragraph grouping target must stand
        // alone without emitting an empty (invalid) scene log entry.
        let culvert = book.adventures.iter_mut().find(|a| a.id == 101).unwrap();
        let action = culvert
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.work)
            .find(|w| w.id == "bait")
            .unwrap();
        action.hint = "Look along the arch. ".repeat(10) + &action.hint;
        let class = &book.classes[0];
        let build = data.recommend("human", &class.id, None).unwrap();
        let (actor, grants) = data.resolve(&build).unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
        let mut game = Game::new(hero, 0, &book);
        let play = |game: &mut Game, cmd| {
            let events = game.apply(&book, cmd).unwrap();
            let view = project(&book, game, 1, &events, false).unwrap();
            assert!(view.valid());
            view.log.join("\n")
        };
        play(&mut game, Command::Story(101));
        let arrival = play(&mut game, Command::Walk(East));
        let work = game.field_actions(&book).next().unwrap();
        assert!(arrival.contains(&work.hint));
        assert!(play(&mut game, Command::Interact(0, work.verb)).contains(&work.result));
        play(&mut game, Command::Walk(South));
        let joint = game.field_actions(&book).next().unwrap();
        assert!(play(&mut game, Command::Interact(0, joint.verb)).contains(&joint.result));
        play(&mut game, Command::Walk(East));
        let ledge = play(&mut game, Command::Walk(East));
        let options: Vec<_> = game.field_actions(&book).collect();
        assert!(options.len() >= 2);
        for option in &options {
            assert!(ledge.lines().any(|line| line == option.hint));
        }
        play(&mut game, Command::Interact(0, options[0].verb));
        play(&mut game, Command::Walk(West));
        assert!(!play(&mut game, Command::Walk(West)).contains(&joint.result));
        let revisit = play(&mut game, Command::Walk(North));
        assert!(!revisit.contains(&work.result));
        assert!(play(&mut game, Command::Interact(0, Verb::Examine)).contains(&work.result));
    }

    #[test]
    fn journal_reveals_only_known_links_and_committed_outcome() {
        use protocol::play::JournalEntry;
        let creation = game_content::load("../../content").unwrap();
        let data = creation.data();
        let book = game_content::load_play("../../content", data).unwrap();
        let class = &book.classes[0];
        let build = data.recommend("human", &class.id, None).unwrap();
        let (actor, grants) = data.resolve(&build).unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
        let mut game = Game::new(hero, 0, &book);
        let q = book
            .quests
            .iter()
            .find(|q| !q.discoveries.is_empty() && !q.outcomes.is_empty())
            .unwrap();
        game.story.quests.clear();
        game.story.discoveries.clear();
        assert!(story_view(&game, &book, &[]).journal.is_empty());
        let mut other = game.clone();
        other.story.met.insert(11);
        let notes = |g: &Game| {
            story_view(g, &book, &[])
                .journal
                .into_iter()
                .find_map(|e| {
                    if let JournalEntry::Person { id: 11, notes, .. } = e {
                        Some(notes)
                    } else {
                        None
                    }
                })
                .unwrap()
        };
        assert_eq!(notes(&other).len(), 1);
        other.story.discoveries.insert(107);
        assert_eq!(notes(&other).len(), 2);
        assert!(notes(&other)[1].contains("scrape"));
        other.story.discoveries.insert(100);
        let person = book.npcs.iter().find(|p| p.id == 11).unwrap();
        assert!(!other.present(&book, person));
        assert_eq!(notes(&other).len(), 3);
        for end in &book.quests.iter().find(|q| q.id == 40).unwrap().outcomes {
            other.story.quests.insert(40, Some(end.id));
            let learned = notes(&other);
            assert_eq!(learned.len(), 4);
            assert_eq!(learned[3], end.text);
        }
        assert!(story_view(&game, &book, &[]).journal.is_empty());
        game.story.discoveries.insert(q.discoveries[0].id);
        assert!(
            matches!(story_view(&game,&book,&[]).journal.as_slice(),[JournalEntry::Discovery(text)] if text==&q.discoveries[0].text)
        );
        for outcome in std::iter::once(None).chain(q.outcomes.iter().map(Some)) {
            game.story.quests.insert(q.id, outcome.map(|o| o.id));
            let journal = story_view(&game, &book, &[]).journal;
            assert!(
                matches!(journal.as_slice(), [JournalEntry::Quest{title, resolution, discoveries,..}]
                if title==&q.title && resolution.as_ref()==outcome.map(|o|&o.text) && discoveries==&[q.discoveries[0].text.clone()])
            );
        }
    }

    #[test]
    fn resolved_decision_leaves_one_lead_until_settlement_and_one_copy_of_each_discovery() {
        use wire::JournalEntry;
        let (book, hero) = expedition_fixture();
        let mut game = Game::new(hero, 0, &book);
        game.story.finished.insert(100);
        game.story.quests.extend([(12, Some(2)), (40, Some(1))]);
        let ward = book.adventures.iter().find(|a| a.id == 100).unwrap();
        let discovery = &ward.discoveries[0];
        game.story.discoveries.insert(discovery.id);
        let journal = story_view(&game, &book, &[]).journal;
        let mentions = journal
            .iter()
            .map(|e| match e {
                JournalEntry::Discovery(t) => usize::from(*t == discovery.text),
                JournalEntry::Quest { discoveries, .. } => {
                    discoveries.iter().filter(|t| **t == discovery.text).count()
                }
                _ => 0,
            })
            .sum::<usize>();
        assert_eq!(mentions, 1);
        let duct = book.adventures.iter().find(|a| a.id == 401).unwrap();
        let pending = |entry: &JournalEntry| matches!(entry, JournalEntry::Quest{title,resolution:None,..} if title == &duct.name);
        assert_eq!(journal.iter().filter(|e| pending(e)).count(), 1);
        game.story.finished.insert(401);
        assert!(!story_view(&game, &book, &[]).journal.iter().any(pending));
    }

    #[test]
    fn cart_handoff_uses_available_conversation_then_the_board() {
        let (book, hero) = expedition_fixture();
        let mut game = Game::new(hero, 0, &book);
        game.story.finished.extend([100, 401, 402, 403]);
        game.story
            .quests
            .extend([(12, Some(2)), (40, Some(1)), (1404, Some(1))]);
        let active = |game: &Game| {
            story_view(game, &book, &[])
                .journal
                .into_iter()
                .filter_map(|entry| match entry {
                    wire::JournalEntry::Quest {
                        title,
                        purpose,
                        resolution: None,
                        ..
                    } => Some((title, purpose)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert!(
            !active(&game)
                .iter()
                .any(|(title, _)| title.contains("Linn"))
        );
        game.story.finished.insert(404);
        let before = serde_json::to_value(&game).unwrap();
        let leads = active(&game);
        assert!(leads.iter().any(|(title, _)| title.contains("Linn")));
        assert!(
            !leads
                .iter()
                .any(|(title, _)| title.contains("flooded court"))
        );
        assert_eq!(before, serde_json::to_value(&game).unwrap());
        game.apply(&book, Command::Talk(40)).unwrap();
        game.apply(&book, Command::Reply("visit_court".into()))
            .unwrap();
        game.apply(&book, Command::Leave).unwrap();
        let leads = active(&game);
        assert!(
            !leads
                .iter()
                .any(|(title, _)| title.contains("Speak with Linn"))
        );
        assert!(
            leads
                .iter()
                .any(|(_, purpose)| purpose.as_ref().is_some_and(|s| s.contains("Washing day")))
        );
    }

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
            let mut game = Game::new(hero, 13, &book);
            game.pack = vec!["brine".into(), "rowan".into()];
            game.apply(&book, Command::Depart(3)).unwrap();
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            let e = book.enemies.iter().find(|e| e.id == "widow").unwrap();
            let mut b =
                Encounter::begin(1, 0, e, 3, &mut game.hero, &book, &mut Stream::new(2)).unwrap();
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
            run.place_group(&book, 1, &e.id).unwrap();
            run.engaged = Some(run.groups.len() - 1);
            run.groups.last_mut().unwrap().members.clear();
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
            assert_eq!(view.records.len(), 48);
            let bytes = serde_json::to_vec(&CharacterReply::Playing {
                request: u32::MAX,
                scene: Box::new(scene),
            })
            .unwrap();
            assert!(bytes.len() <= protocol::MAX_SERVER_MESSAGE_BYTES);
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
                    size <= protocol::MAX_SERVER_MESSAGE_BYTES,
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
                assert!(
                    view.valid()
                        && json(&view).unwrap().len() <= protocol::MAX_SERVER_MESSAGE_BYTES
                );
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
        let boss = run.spec.boss(book).unwrap().to_string();
        run.place_group(
            book,
            run.rooms.iter().position(|r| r.at == at).unwrap(),
            &boss,
        )
        .unwrap();
        game.apply(book, Command::Walk(dir)).unwrap();
        let Context::Dungeon(run) = &mut game.context else {
            panic!()
        };
        let b = run.encounter.as_mut().unwrap();
        assert_eq!(b.allies.len(), 3);
        for actor in party(&game, book).unwrap() {
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            let b = run.encounter.as_mut().unwrap();
            let class = book.classes.iter().find(|c| c.id == actor.2).unwrap();
            for index in std::iter::once(0).chain(class.skills.iter().map(|s| s.id)) {
                // Match the engine's retained history when arranging a full party.
                if b.log.len() == 48 {
                    b.log.pop_front();
                }
                b.sequence += 1;
                b.log
                    .push_back(Record(1, actor.0, 1, Fact::Used(Skill::Ability(index))));
            }
        }
        let view = project(book, &game, i64::MAX, &[], false).unwrap();
        let bytes = json(&view).unwrap().len();
        assert!(
            view.valid() && bytes <= protocol::MAX_SERVER_MESSAGE_BYTES,
            "company battle {bytes}"
        );
    }

    #[test]
    fn linked_witness_keeps_a_separate_account_until_heard() {
        let creation = game_content::load("../../content").unwrap();
        let data = creation.data();
        let mut book = game_content::load_play("../../content", data).unwrap();
        let class = &book.classes[0];
        let build = data.recommend("human", &class.id, None).unwrap();
        let (actor, grants) = data.resolve(&build).unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
        let mut game = (0..128)
            .find_map(|seed| {
                let mut game = Game::new(hero.clone(), seed, &book);
                let id = game
                    .board()?
                    .iter()
                    .find(|o| {
                        o.spec
                            .quest
                            .as_ref()
                            .is_some_and(|q| q.goal == Goal::Investigate)
                    })?
                    .id;
                game.apply(&book, Command::Depart(id)).unwrap();
                Some(game)
            })
            .unwrap();
        let Context::Dungeon(run) = &mut game.context else {
            unreachable!()
        };
        let (room, slot) = run
            .rooms
            .iter()
            .enumerate()
            .find_map(|(i, r)| {
                r.objects
                    .iter()
                    .position(|o| o.state.as_ref().is_some_and(|s| s.knows))
                    .map(|slot| (i, slot))
            })
            .unwrap();
        run.position = room;
        run.rooms[room].visited = true;
        book.npcs = serde_json::from_value(serde_json::json!([{"id":1,"entity":run.rooms[room].objects[slot].id,"name":"Ada Grey","title":"Guide",
                "introduction":"A traveller","description":"Wet sleeves.","dialogue":"witness"}])).unwrap();
        book.dialogue = vec![
            game_content::load_dialogue(
                "with: witness\nstart: [hello]\nnodes: {hello: {say: Hello., next: end}}",
            )
            .unwrap(),
        ];
        let ask = Move::Interact(slot as u8, Verb::Talk);
        for (met, heard) in [(false, false), (true, false), (true, true)] {
            let view = project(&book, &game, 1, &[], false).unwrap();
            assert!(view.valid());
            let PlayState::Expedition {
                exploration,
                choices,
                ..
            } = view.state
            else {
                panic!()
            };
            let o = &exploration.objects[slot];
            assert_eq!(o.person, Some(1));
            assert_eq!(
                o.name,
                if met {
                    "Ada Grey · Guide"
                } else {
                    "A traveller"
                }
            );
            assert_eq!(o.aliases.iter().any(|a| a == "Ada Grey"), met);
            assert_eq!(choices.iter().any(|c| c.action == ask), !heard);
            if !met {
                game.apply(&book, Command::Talk(1)).unwrap();
                game.apply(&book, Command::Leave).unwrap();
            } else if !heard {
                game.apply(&book, command(ask.clone())).unwrap();
            }
        }
    }

    #[test]
    fn exploration_disclosure_and_wire_budget() {
        let creation = game_content::load("../../content").unwrap();
        let data = creation.data();
        let mut book = game_content::load_play("../../content", data).unwrap();
        book.release.board_tiers = vec![3; Release::MAX_OFFERS as usize];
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
            let mut game = Game::new(hero.clone(), seed, &book);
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
            assert!(size <= protocol::MAX_SERVER_MESSAGE_BYTES, "board {size}");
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
            let narration = entry.log.join(" ");
            assert!(narration.contains(&entry.description));
            for object in &exploration.objects {
                assert!(narration.contains(&object.state));
                assert!(!object.state.contains(" DC "));
            }
            assert!(!narration.contains("Try:"));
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
                let objective = |r: &Expedition| {
                    known(&book, r, r.quest_complete(), &[], &[])
                        .unwrap()
                        .objective
                };
                assert!(!objective(&survey).contains("guardian"));
                survey.rooms[n - 2].visited = true;
                survey.trail.push(n - 2);
                assert!(!survey.quest_complete());
                assert!(!objective(&survey).contains("walk back to E"));
                survey.position = 0;
                assert!(!survey.quest_complete());
                let engine::adventure::Destination::Generated(c) = &mut survey.spec else {
                    panic!()
                };
                c.quest.as_mut().unwrap().goal = Goal::Explore;
                assert!(survey.quest_complete());
                assert!(objective(&survey).contains(&format!("{} gold due", survey.spec.bounty())));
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
        assert!(largest <= protocol::MAX_SERVER_MESSAGE_BYTES);
    }
}
