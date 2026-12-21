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
    if d.complete() {
        return Some(Command::Extract);
    }
    if d.spec.goal == Goal::Explore {
        if !force && d.alternative == Some(Alternative::Survey) {
            if d.rooms.iter().filter(|r| !r.visited).count() <= 1 {
                return walk(d, 0);
            }
            for (i, r) in d.rooms.iter().enumerate() {
                if !r.visited
                    && r.enemy.as_deref() != d.spec.boss(b)
                    && let Some(cmd) = walk(d, i)
                {
                    return Some(cmd);
                }
            }
        }
        let boss = d.spec.boss(b)?;
        let patrol = !force && d.alternative == Some(Alternative::Patrol);
        let to = d
            .rooms
            .iter()
            .position(|r| r.enemy.as_deref().is_some_and(|e| (e != boss) == patrol))?;
        return walk(d, to);
    }
    let target = |o: &Object| {
        o.state
            .as_ref()
            .is_some_and(|s| d.spec.targets.contains(&s.key))
    };
    let witness =
        |o: &Object| o.state.as_ref().is_some_and(|s| s.knows) && !o.tried.contains(&Talk);
    let needs_report = d.spec.goal == Goal::Investigate
        && !d
            .rooms
            .iter()
            .flat_map(|r| &r.objects)
            .any(|o| o.state.as_ref().is_some_and(|s| s.knows) && o.tried.contains(&Talk));
    let asked = d
        .rooms
        .iter()
        .flat_map(|r| &r.objects)
        .any(|o| target(o) && o.tried.contains(&Investigate));
    if needs_report
        && (!force || asked)
        && let Some(i) = d.rooms.iter().position(|r| r.objects.iter().any(witness))
    {
        if d.position != i {
            return walk(d, i);
        }
        let slot = d.rooms[i].objects.iter().position(witness)?;
        if d.actions(b, slot)?.contains(&Talk) {
            return Some(Command::Interact(slot as u8, Talk));
        }
    }
    let to = d.rooms.iter().position(|r| r.objects.iter().any(target))?;
    if d.position != to {
        return walk(d, to);
    }
    let objects = &d.rooms[to].objects;
    let mut offered = vec![];
    for (i, o) in objects.iter().enumerate() {
        if target(o)
            || objects.iter().filter(|v| target(v)).any(|v| {
                let s = v.state.as_ref().unwrap();
                [s.source, s.reference].contains(&Some(i as u8))
            })
        {
            for v in d.actions(b, i)? {
                offered.push((i as u8, v))
            }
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
        ]
    };
    for v in order {
        if let Some(&(slot, _)) = offered.iter().find(|(_, verb)| *verb == v) {
            return Some(Command::Interact(slot, v));
        }
    }
    None
}

pub fn play(mut g: Game, b: &Book, force: bool) -> Value {
    let mut steps = vec![];
    let mut failed = 0;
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
        let cmd = if let Some(enc) = &d.encounter {
            if enc.wiped() {
                result["status"] = json!("defeat");
                break;
            }
            battle::strike(&g, b, false).map(|v| v.0)
        } else {
            choose(d, b, force)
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
            result["ending"] = json!(d.ending(b));
        }
        match g.apply(b, cmd) {
            Err(e) => {
                step["error"] = json!(format!("{e:?}"));
                steps.push(step);
                result["status"] = json!("rejected");
                break;
            }
            Ok(events) => {
                for e in &events {
                    if let Event::Interaction(o) = e
                        && o.check
                            .as_ref()
                            .is_some_and(|(_, _, r)| r.kept + r.bonus < r.target)
                    {
                        failed += 1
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
                    break;
                }
            }
        }
    }
    result["final_hp"] = json!(g.hero.hp);
    result["final_points"] = json!(g.hero.points);
    result["steps"] = json!(steps);
    result["failed_checks"] = json!(failed);
    result
}
