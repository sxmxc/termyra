use super::*;
use std::collections::BTreeSet;

pub fn strike(g: &Game, b: &Book, area: bool) -> Option<(Command, u8, bool)> {
    let battle = run(g).encounter.as_ref()?;
    if battle.wiped() {
        return None;
    }
    let target = battle.living().min_by_key(|v| v.hp)?;
    let h = g.acting_companion().map_or(&g.hero, |m| &m.hero);
    let rules = b.classes.iter().find(|c| c.id == h.class)?;
    let choices = Choice::list(h, rules, b, &[]).ok()?;
    let a = choices
        .iter()
        .filter(|a| {
            (a.aim == Aim::One || area && a.aim == Aim::All && battle.living().count() > 1)
                && a.dice.is_some()
                && a.reason(battle, h).is_none()
                && !(target.kind == "echo" && a.element == Some(Element::Void))
        })
        .max_by_key(|a| (a.aim == Aim::All, a.ordinary_damage().unwrap()[1]))?;
    let all = a.aim == Aim::All;
    Some((
        Command::Decide(Decision {
            encounter: battle.room,
            skill: a.skill,
            targets: if all { [0, 0] } else { [target.id, 0] },
        }),
        a.cost,
        all,
    ))
}

// Isolate contact from travel and prior attrition. Never used for adventure traces.
fn contact(mut g: Game, b: &Book, keeper: bool) -> Option<Game> {
    let Context::Dungeon(r) = &mut g.context else {
        return None;
    };
    let dir = r.passages(0).into_iter().find(|p| r.can_walk(p.dir))?.dir;
    let at = r.rooms[0].at.step(dir);
    let boss = r.spec.boss(b)?;
    let lead = r
        .rooms
        .iter()
        .filter_map(|room| room.enemy.as_ref())
        .find(|id| (id.as_str() == boss) == keeper)?
        .clone();
    r.rooms.iter_mut().find(|v| v.at == at)?.enemy = Some(lead);
    g.apply(b, Command::Walk(dir)).ok()?;
    run(&g).encounter.as_ref()?;
    Some(g)
}
pub fn compare(g: &Game, b: &Book, key: &Value, out: &mut Output) {
    for keeper in [false, true] {
        let start = contact(g.clone(), b, keeper);
        for area in [false, true] {
            let mut row = key.clone();
            row["keeper"] = json!(keeper);
            row["area"] = json!(area);
            if let Some(start) = &start {
                fight(start.clone(), b, area, &mut row)
            } else {
                row["status"] = json!("no contact")
            }
            out.save(row)
        }
    }
}
fn fight(mut g: Game, b: &Book, area: bool, row: &mut Value) {
    let initial = run(&g).encounter.as_ref().unwrap().clone();
    row["start"] = json!(initial);
    let mut records: Vec<_> = initial.log.iter().copied().collect();
    let mut decisions = vec![];
    let mut cost = 0u32;
    let mut casts = 0;
    let mut status = "timeout".to_string();
    for _ in 0..200 {
        if run(&g).encounter.as_ref().unwrap().wiped() {
            status = "defeat".into();
            break;
        }
        let Some((cmd, n, all)) = strike(&g, b, area) else {
            status = "blocked".into();
            break;
        };
        match g.apply(b, cmd) {
            Err(e) => {
                status = format!("rejected {e:?}");
                break;
            }
            Ok(events) => {
                decisions.push(cmd);
                cost += u32::from(n);
                casts += usize::from(all);
                match &events[0] {
                    Event::Victory(end) => {
                        records.extend(end.log.iter().copied());
                        status = "win".into();
                        break;
                    }
                    Event::Combat(result, log) => {
                        records.extend_from_slice(log);
                        if *result == Some(BattleResult::Downed) {
                            status = "defeat".into();
                            break;
                        }
                    }
                    other => panic!("unexpected {other:?}"),
                }
            }
        }
    }
    let mut acted = BTreeSet::new();
    let mut before = 0;
    let mut enemy = 0;
    let mut damage = [0i32; 2];
    let mut healing = [0i32; 2];
    for &Record(_, source, target, fact) in &records {
        let side = usize::from(initial.is_ally(target));
        match fact {
            Fact::Intent(_) => {
                acted.insert(source);
                enemy += 1
            }
            Fact::Defeated if side == 0 && !acted.contains(&target) => before += 1,
            Fact::Hit(_, _, _, _, n) | Fact::Damage(n) => damage[side] += i32::from(n),
            Fact::Heal(n) => healing[side] += i32::from(n),
            _ => {}
        }
    }
    row["status"] = json!(status);
    row["stats"] = json!({"rounds":records.last().map(|r|r.0),"player":decisions.len(),"enemy":enemy,"before":before,"damage":damage,"healing":healing,"cost":cost,"casts":casts});
    row["decisions"] = json!(decisions);
    row["records"] = json!(records);
}
