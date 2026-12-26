use super::*;
use std::collections::{BTreeSet, VecDeque};

// Omniscient destination choice. Only ordinary walking and offered actions mutate the game.
fn walk(d: &Expedition, to: usize) -> Option<Command> {
    let mut seen = BTreeSet::from([d.position]);
    let mut queue = VecDeque::from([(d.position, None)]);
    while let Some((at, first)) = queue.pop_front() {
        if at == to {
            return first.map(Command::Walk);
        }
        for p in d.passages(at) {
            if p.barrier != Barrier::Open {
                continue;
            }
            let next = d.rooms[at].at.step(p.dir);
            let i = d.rooms.iter().position(|r| r.at == next)?;
            if seen.insert(i) {
                queue.push_back((i, first.or(Some(p.dir))))
            }
        }
    }
    None
}

fn choose(d: &Expedition, b: &Book, force: bool) -> Option<Command> {
    use Verb::*;
    if d.quest_complete() {
        return Some(Command::Extract);
    }
    use engine::adventure::Condition as GoalFact;
    let spec = d.spec.generated()?;
    let Some(quest) = spec.quest.as_ref() else {
        if !force {
            for (slot, o) in d.rooms[d.position].objects.iter().enumerate() {
                if o.state.is_none() {
                    continue;
                }
                let actions = d.actions(b, slot)?;
                if let Some(v) = [
                    Talk,
                    Read,
                    Disarm,
                    Calm,
                    Move,
                    Persuade,
                    Present,
                    Investigate,
                    Take,
                ]
                .into_iter()
                .find(|v| actions.contains(v))
                {
                    return Some(Command::Interact(slot as u8, v));
                }
            }
        }
        let limit = if force { 3 } else { d.rooms.len() };
        if d.trail.len() < limit {
            let next = d
                .rooms
                .iter()
                .enumerate()
                .filter(|(_, r)| !r.visited)
                .filter_map(|(i, r)| {
                    Some((
                        (!r.objects.iter().any(|o| o.state.is_some()), i),
                        walk(d, i)?,
                    ))
                })
                .min_by_key(|(key, _)| *key);
            if let Some((_, cmd)) = next {
                return Some(cmd);
            }
        }
        return if d.position == 0 {
            Some(Command::Extract)
        } else {
            walk(d, 0)
        };
    };
    let mut alternatives: Vec<_> = quest.any.iter().collect();
    if !force {
        alternatives.reverse()
    }
    let unmet = quest.all.iter().filter(|c| !c.holds(d)).chain(
        alternatives
            .into_iter()
            .filter(|_| !quest.any.iter().any(|c| c.holds(d))),
    );
    for c in unmet {
        let Some(key) = c.key() else {
            if let GoalFact::Survey(n) = c {
                if d.rooms.iter().filter(|r| !r.visited).count() <= usize::from(*n) {
                    return walk(d, 0);
                }
                if let Some(step) = d
                    .rooms
                    .iter()
                    .enumerate()
                    .filter(|(i, r)| {
                        !r.visited
                            && !d
                                .groups
                                .iter()
                                .any(|g| g.location == *i && g.guardian && g.present())
                    })
                    .find_map(|(i, _)| walk(d, i))
                {
                    return Some(step);
                }
                // Remaining branches can be behind a hidden passage or gate.
                for (i, r) in d.rooms.iter().enumerate().filter(|(_, r)| r.visited) {
                    for (n, o) in r.objects.iter().enumerate() {
                        if o.open || o.passage_to.is_none_or(|j| d.rooms[j].visited) {
                            continue;
                        }
                        if d.position != i {
                            return walk(d, i);
                        }
                        let actions = d.actions(b, n)?;
                        if let Some(v) = [Pull, Unlock, Open, Pick, Force]
                            .into_iter()
                            .find(|v| actions.contains(v))
                        {
                            return Some(Command::Interact(n as u8, v));
                        }
                    }
                }
            }
            if matches!(c, GoalFact::Peace(_)) {
                if d.can_parley(b) {
                    return Some(Command::Parley);
                }
                let p = spec.definition(b)?.parley.as_ref()?;
                let ready = d.has_support(p);
                for (i, r) in d.rooms.iter().enumerate() {
                    for (n, o) in r.objects.iter().enumerate() {
                        if ready && o.id == p.place
                            || !ready
                                && p.accepts.contains(&o.id)
                                && o.tried.is_empty()
                                && spec.definition(b)?.objects.iter().any(|def| {
                                    def.id == o.id
                                        && matches!(def.kind, Kind::BookPage | Kind::Chest)
                                })
                        {
                            if i != d.position {
                                return walk(d, i);
                            }
                            if let Some(v) = d
                                .actions(b, n)?
                                .into_iter()
                                .find(|v| matches!(v, Read | Open))
                            {
                                return Some(Command::Interact(n as u8, v));
                            }
                        }
                    }
                }
            }
            let group = d
                .groups
                .iter()
                .enumerate()
                .filter(|(_, g)| match c {
                    GoalFact::Defeated(id) => g.lead == *id,
                    GoalFact::Cleared => !g.guardian && g.present(),
                    _ => false,
                })
                .min_by_key(|(_, g)| g.home);
            if let Some((index, g)) =
                group.filter(|(_, g)| g.present() && g.attitude != Attitude::Friendly)
            {
                return if g.location == d.position {
                    Some(Command::Engage(index))
                } else {
                    walk(d, g.location)
                };
            }
            continue;
        };
        let locate = |key: &str| {
            d.rooms.iter().enumerate().find_map(|(i, r)| {
                Some((
                    i,
                    r.objects
                        .iter()
                        .position(|o| o.state.as_ref().is_some_and(|s| s.key == key))?,
                ))
            })
        };
        let (mut to, mut slot) = locate(key)?;
        let target = &d.rooms[to].objects[slot];
        let state = target.state.as_ref()?;
        if matches!(c, GoalFact::Helped(_))
            && target.tried.contains(&Calm)
            && state.support.is_none()
        {
            continue;
        }
        if let Some(support) = state.support.as_ref().filter(|s| !s.holds(d))
            && (!force || !target.tried.is_empty())
        {
            (to, slot) = locate(support.key()?)?;
        } else if matches!(c, GoalFact::Learned(_))
            && (!force || target.tried.contains(&Investigate))
            && let Some(other) = d.rooms.iter().enumerate().find_map(|(i, r)| {
                Some((
                    i,
                    r.objects.iter().position(|o| {
                        o.state
                            .as_ref()
                            .is_some_and(|s| s.knows.as_deref() == Some(key))
                            && !o.tried.contains(&Talk)
                    })?,
                ))
            })
        {
            (to, slot) = other;
        }
        if d.position != to {
            return walk(d, to);
        }
        let mut offered = vec![];
        for i in std::iter::once(slot).chain(
            d.rooms[to].objects[slot]
                .state
                .as_ref()?
                .source
                .map(usize::from),
        ) {
            for v in d.actions(b, i)? {
                offered.push((i as u8, v))
            }
        }
        let order = if force {
            [
                Force,
                Threaten,
                Take,
                Investigate,
                Talk,
                Persuade,
                Disarm,
                Free,
                Move,
                Pick,
                Unlock,
                Open,
                Read,
                Present,
                Calm,
                Examine,
            ]
        } else {
            [
                Talk,
                Read,
                Present,
                Take,
                Investigate,
                Free,
                Move,
                Disarm,
                Persuade,
                Unlock,
                Pick,
                Open,
                Force,
                Threaten,
                Calm,
                Examine,
            ]
        };
        for v in order {
            if let Some(&(slot, _)) = offered.iter().find(|(_, verb)| *verb == v) {
                return Some(Command::Interact(slot, v));
            }
        }
    }
    None
}

fn optional(g: &Game, b: &Book) -> Option<Command> {
    use Verb::*;
    let d = run(g);
    let here = &d.rooms[d.position];
    if g.hero.hp * 2 < g.hero.max_hp && g.available_tonic(b).is_some() {
        return Some(Command::Drink);
    }
    if g.hero.hp * 3 < g.hero.max_hp || g.load(b).ok()? >= g.capacity() {
        return None;
    }
    let f = d.spec.definition(b)?;
    for (i, o) in here.objects.iter().enumerate() {
        if o.state.is_some() || o.collected {
            continue;
        }
        let def = f.objects.iter().find(|def| def.id == o.id)?;
        if !matches!(
            def.kind,
            Kind::Chest | Kind::BookPage | Kind::Clue | Kind::Rubble
        ) {
            continue;
        }
        let actions = d.actions(b, i)?;
        for v in [
            Disarm, Unlock, Read, Take, Loot, Open, Pick, Move, Search, Force,
        ] {
            if actions.contains(&v) {
                return Some(Command::Interact(i as u8, v));
            }
        }
    }
    d.rooms
        .iter()
        .enumerate()
        .filter(|(_, r)| !r.visited)
        .filter_map(|(i, r)| {
            let value = r.objects.iter().any(|o| {
                f.objects.iter().any(|v| {
                    v.id == o.id && matches!(v.kind, Kind::Chest | Kind::Rubble | Kind::Clue)
                })
            });
            Some(((value, r.lower, i), walk(d, i)?))
        })
        .max_by_key(|(rank, _)| *rank)
        .map(|(_, cmd)| cmd)
}

fn remote_key(d: &Expedition, b: &Book, key: &Key) -> Option<Command> {
    if d.keys.contains(key) {
        return None;
    }
    for (i, room) in d.rooms.iter().enumerate() {
        for (n, o) in room.objects.iter().enumerate() {
            if o.key.as_ref() == Some(key) && !o.collected {
                if i != d.position {
                    return walk(d, i);
                }
                let actions = d.actions(b, n)?;
                return [Verb::Read, Verb::Take, Verb::Loot, Verb::Open]
                    .into_iter()
                    .find(|v| actions.contains(v))
                    .map(|v| Command::Interact(n as u8, v));
            }
        }
    }
    None
}
pub fn play(mut g: Game, b: &Book, force: bool, explore: bool) -> Value {
    let obligation = run(&g)
        .spec
        .generated()
        .and_then(|c| c.quest.as_ref()?.source)
        .and_then(|id| b.postings().find(|(n, _)| *n == id)?.1.finish);
    let gold = g.gold;
    let xp = g.xp;
    let mut fights = None;
    let mut metrics = json!({});
    let mut key_trip = None;
    let mut field_gear = None;
    let mut gear_uses = 0;
    let mut steps = vec![];
    let mut failed = 0;
    let independent = !run(&g).spec.generated().unwrap().has_quest();
    let mut result = json!({"force":force,"status":"limit"});
    for _ in 0..200 {
        let d = run(&g);
        let at = d.position;
        let room = &d.rooms[at];
        let family = d.spec.definition(b).unwrap();
        let location = family
            .rooms
            .iter()
            .find(|r| r.id == room.archetype)
            .unwrap();
        if d.quest_complete() {
            fights.get_or_insert(d.battles);
        }
        metrics["encounters"] = json!(d.battles);
        metrics["unresolvedGroups"] = json!(d.groups.iter().filter(|g| g.present()).count());
        metrics["visited"] = json!(d.trail.len());
        metrics["optionalFights"] = json!(d.battles - fights.unwrap_or(d.battles));
        metrics["containers"] = json!(d.opened.len());
        metrics["supplies"] = json!(d.used);
        let cmd = if g.hero.hp == 0 && d.encounter.as_ref().is_none_or(|e| e.wiped()) {
            Some(Command::DeathSave)
        } else if let Some(battle) = &d.encounter {
            if field_gear.is_some()
                && battle.actor() == 0
                && battle.round == 1
                && !battle.quick_spent
                && g.hero.trigger(Trigger::Brace) > 0
                && battle.living().any(|f| f.target == 0)
            {
                Some(Command::Decide(Decision {
                    encounter: battle.room,
                    skill: Skill::Defend,
                    targets: [0; 2],
                }))
            } else {
                battle::strike(&g, b, false).map(|v| v.0)
            }
        } else if (room.gold > 0
            || room
                .objects
                .iter()
                .any(|o| o.open && !o.collected && o.state.is_none())
            || g.inventory.stacks.iter().any(|s| s.room == Some(at)))
            && g.clone().apply(b, Command::Take).is_ok()
        {
            Some(Command::Take)
        } else if independent && explore {
            optional(&g, b).or_else(|| choose(d, b, force))
        } else if explore && fights.is_some() {
            let equip = g.inventory.stacks.iter().find(|s| {
                field_gear.is_none()
                    && s.found
                    && s.worn.is_none()
                    && s.room.is_none()
                    && s.roll
                        .as_ref()
                        .is_some_and(|w| w.triggers().next().is_some())
                    && g.comparison(b, InventoryAction::Equip(s.key, false))
                        .is_ok()
            });
            if let Some(s) = equip {
                field_gear = Some(s.title(b.good(&s.item).unwrap()));
                Some(Command::Inventory(InventoryAction::Equip(s.key, false)))
            } else {
                // A delivered survey only counts at the entrance. Leaving to
                // explore must not send us straight back on the next step.
                optional(&g, b).or_else(|| choose(d, b, force))
            }
        } else {
            if key_trip.is_none()
                && room
                    .objects
                    .iter()
                    .any(|o| o.locked && o.tried.contains(&Verb::Pick))
            {
                key_trip = room.objects.iter().find_map(|o| {
                    o.requires
                        .clone()
                        .filter(|k| o.locked && !d.keys.contains(k))
                });
            }
            key_trip = key_trip.filter(|k| !d.keys.contains(k));
            key_trip
                .as_ref()
                .and_then(|key| remote_key(d, b, key))
                .or_else(|| choose(d, b, force))
        };
        let Some(cmd) = cmd else {
            result["status"] = json!("blocked");
            break;
        };
        let mut step = json!({"at":at,"command":cmd,"room":location.description});
        step["hp"] = json!(g.hero.hp);
        step["points"] = json!(g.hero.points);
        if let Command::Interact(i, _) = cmd {
            let slot = usize::from(i);
            let o = &room.objects[slot];
            step["name"] = json!(b.entity(&o.id).map(|v| &v.name).or_else(|| {
                family
                    .objects
                    .iter()
                    .find(|v| v.id == o.id)
                    .map(|v| &v.name)
            }));
            step["actions"] = json!(d.actions(b, slot));
            if let Some(view) = d.observe_entity(b, slot) {
                step["observation"] = json!(view.state);
                step["unavailable"] = json!(view.unavailable);
            }
        }
        if matches!(cmd, Command::Extract) {
            result["ending"] = json!(d.terms(b));
        }
        match g.apply(b, cmd.clone()) {
            Err(e) => {
                step["error"] = json!(format!("{e:?}"));
                steps.push(step);
                result["status"] = json!("rejected");
                break;
            }
            Ok(events) => {
                for e in &events {
                    let gear = |r: &&Record| matches!(r.3, Fact::Gear(..));
                    gear_uses += match e {
                        Event::Combat(_, records) => records.iter().filter(gear).count(),
                        Event::Victory(end) => end.log.iter().filter(gear).count(),
                        _ => 0,
                    };
                    if let Event::Interaction(o) = e
                        && o.check
                            .as_ref()
                            .is_some_and(|(_, _, r)| r.kept + r.bonus < r.target)
                    {
                        failed += 1
                    }
                    if let Event::Returned { explored: true, .. } = e {
                        result["status"] = json!("returned");
                    }
                    if let Event::Returned {
                        completed: true, ..
                    } = e
                    {
                        result["status"] = json!("completed");
                        result["next"] = json!(g.board());
                    }
                }
                step["events"] = json!(events);
                steps.push(step);
                if g.context == Context::Home {
                    if matches!(cmd, Command::DeathSave) {
                        result["status"] = json!("defeat");
                    }
                    break;
                }
            }
        }
    }
    if let Some((quest, ending)) = obligation {
        assert_eq!(
            g.story.quests[&quest],
            (result["status"] == "completed").then_some(ending)
        );
    }
    if let Some(receipt) = &g.record.receipt {
        let equipment: Vec<_> = receipt
            .finds
            .iter()
            .filter_map(|s| {
                let roll = s.roll.as_ref()?;
                Some(json!({
                    "item": s.item,
                    "title": s.title(b.good(&s.item).unwrap()),
                    "quality": roll.quality,
                    "effects": roll.triggers().collect::<Vec<_>>()
                }))
            })
            .collect();
        metrics["collected"] = json!(equipment.len());
        metrics["retained"] = json!(if receipt.lost { 0 } else { equipment.len() });
        metrics["lost"] = json!(if receipt.lost { equipment.len() } else { 0 });
        metrics["conditional"] = json!(
            equipment
                .iter()
                .filter(|v| !v["effects"].as_array().unwrap().is_empty())
                .count()
        );
        result["equipment"] = json!(equipment);
    }
    result["fieldGear"] = json!(field_gear);
    metrics["gearUses"] = json!(gear_uses);
    metrics["gold"] = json!(g.gold - gold);
    metrics["xp"] = json!(g.xp - xp);
    metrics["wounds"] = json!(g.hero.health.wounds);
    metrics["defeat"] = json!(u8::from(result["status"] == "defeat"));
    let party = || {
        std::iter::once(&g.hero).chain(g.company.iter().flat_map(|t| t.active()).map(|m| &m.hero))
    };
    metrics["companyHp"] = json!(party().map(|h| i32::from(h.hp)).sum::<i32>());
    metrics["companyPoints"] = json!(party().map(|h| u32::from(h.points)).sum::<u32>());
    metrics["companyWounds"] = json!(party().map(|h| u32::from(h.health.wounds)).sum::<u32>());
    result["metrics"] = metrics;
    result["strategy"] = json!(if independent {
        if explore {
            "scavenge"
        } else if force {
            "short visit"
        } else {
            "intervene"
        }
    } else if explore {
        "explore"
    } else if force {
        "force"
    } else {
        "contract"
    });
    result["final_hp"] = json!(g.hero.hp);
    result["final_points"] = json!(g.hero.points);
    result["steps"] = json!(steps);
    result["failed_checks"] = json!(failed);
    result
}
