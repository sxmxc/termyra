use super::*;
use game_rules::combat::Condition;
use std::collections::BTreeSet;

fn tactical(g: &Game, b: &Book) -> Option<(Command, u8, bool)> {
    let d = run(g);
    let battle = d.encounter.as_ref()?;
    let h = g.acting_companion().map_or(&g.hero, |m| &m.hero);
    let rules = b.classes.iter().find(|c| c.id == h.class)?;
    let choices = battle.choices(h, rules, b, &Default::default()).ok()?;
    let decide = |a: &Choice, targets| {
        (
            Command::Decide(Decision {
                encounter: battle.room,
                skill: a.skill,
                targets,
            }),
            a.cost,
            a.aim == Aim::All,
        )
    };
    for a in &choices {
        if h.points < a.cost || a.quick && battle.quick_spent {
            continue;
        }
        if let Some((id, _)) = battle
            .ally_choices(a, &g.hero, g.company.as_ref())
            .into_iter()
            .find(|(_, n)| *n >= 4 || a.skill == Skill::Aid)
        {
            return Some(decide(a, [id, 1]));
        }
    }
    let foe = battle.living().max_by_key(|f| {
        (
            f.intent.channel(),
            f.effects.get(Condition::Mark) > 0,
            -f.hp,
        )
    })?;
    if foe.intent == Intent::Crush
        && foe.target == battle.actor()
        && h.hp * 2 < h.max_hp
        && battle.round % 2 == 1
    {
        return Some(decide(
            choices.iter().find(|a| a.skill == Skill::Defend)?,
            [0, 0],
        ));
    }
    let a = choices
        .iter()
        .filter(|a| {
            matches!(a.aim, Aim::One | Aim::All)
                && a.dice.is_some()
                && a.reason(battle, h).is_none()
        })
        .max_by_key(|a| {
            let score = battle
                .living()
                .filter(|f| a.aim == Aim::All || f.id == foe.id)
                .map(|f| {
                    let (chance, range) = a.preview(battle, h, f, &d.knowledge).unwrap();
                    i32::from(chance) * i32::from((range[0] + range[1]).min(2 * f.hp))
                })
                .sum::<i32>();
            (
                foe.intent.channel() && a.effect == game_rules::combat::Effect::Interrupt,
                score,
            )
        })?;
    Some(decide(
        a,
        if a.aim == Aim::All {
            [0, 0]
        } else {
            [foe.id, 0]
        },
    ))
}

fn totals(g: &Game) -> (i32, i32) {
    std::iter::once(&g.hero)
        .chain(g.company.iter().flat_map(|t| t.active()).map(|m| &m.hero))
        .fold((0, 0), |(hp, p), h| {
            (hp + i32::from(h.hp), p + i32::from(h.points))
        })
}

pub fn strike(g: &Game, b: &Book, area: bool) -> Option<(Command, u8, bool)> {
    let battle = run(g).encounter.as_ref()?;
    if battle.wiped() {
        return None;
    }
    let target = battle.living().min_by_key(|v| v.hp)?;
    let h = g.acting_companion().map_or(&g.hero, |m| &m.hero);
    let rules = b.classes.iter().find(|c| c.id == h.class)?;
    let choices = battle.choices(h, rules, b, &Default::default()).ok()?;
    let a = choices
        .iter()
        .filter(|a| {
            (a.aim == Aim::One || area && a.aim == Aim::All && battle.living().count() > 1)
                && a.dice.is_some()
                && a.reason(battle, h).is_none()
                && !b
                    .enemies
                    .iter()
                    .any(|e| e.id == target.kind && e.immune.is_some() && e.immune == a.element)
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
fn contact(mut g: Game, b: &Book, elite: bool) -> Option<Game> {
    let Context::Dungeon(r) = &mut g.context else {
        return None;
    };
    let dir = r
        .passages(r.position)
        .into_iter()
        .find(|p| r.can_walk(p.dir))?
        .dir;
    let at = r.rooms[r.position].at.step(dir);
    let lead = if elite {
        r.spec
            .definition(b)?
            .inhabitants
            .iter()
            .find(|id| {
                b.enemies
                    .iter()
                    .any(|e| &e.id == *id && e.rank == Rank::Elite)
            })?
            .clone()
    } else {
        r.groups.first()?.lead.clone()
    };
    let i = r.rooms.iter().position(|v| v.at == at)?;
    r.groups.clear();
    r.place_group(b, i, &lead).ok()?;
    r.groups[0].population = None;
    r.groups[0].attitude = Attitude::Hostile;
    g.apply(b, Command::Walk(dir)).ok()?;
    run(&g).encounter.as_ref()?;
    Some(g)
}
pub fn compare(g: &Game, b: &Book, key: &Value, out: &mut Output) {
    for elite in [false, true] {
        let start = contact(g.clone(), b, elite);
        for strategy in ["focused", "area", "tactical"] {
            for synergy in [false, true] {
                let mut row = key.clone();
                row["elite"] = json!(elite);
                row["area"] = json!(strategy == "area");
                row["strategy"] = json!(strategy);
                row["profile"] = json!(if synergy { "synergy" } else { "starting" });
                let Some(mut state) = start.clone() else {
                    row["status"] = json!("no contact");
                    out.save(row);
                    continue;
                };
                if synergy {
                    // Arrange resolved bonuses directly, independent of loot luck.
                    state.hero.triggers = vec![
                        (Trigger::BreakMark, 4),
                        (Trigger::Brace, 3),
                        (Trigger::Rescue, 3),
                        (Trigger::Disrupt, 1),
                    ];
                }
                let mut first = row.clone();
                let end = fight(state, b, strategy, &mut first);
                let won = first["status"] == "win";
                out.save(first);
                if !elite
                    && won
                    && let Some(second) = contact(end, b, true)
                {
                    row["strategy"] = json!(format!("{strategy}-followup"));
                    row["elite"] = json!(true);
                    fight(second, b, strategy, &mut row);
                    out.save(row);
                }
            }
        }
    }
}
fn fight(mut g: Game, b: &Book, strategy: &str, row: &mut Value) -> Game {
    let (hp, points) = totals(&g);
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
        let Some((cmd, n, all)) = (if strategy == "tactical" {
            tactical(&g, b)
        } else {
            strike(&g, b, strategy == "area")
        }) else {
            status = "blocked".into();
            break;
        };
        match g.apply(b, cmd.clone()) {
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
    row["stats"]["interrupts"] = json!(
        records
            .iter()
            .filter(|r| matches!(r.3, Fact::Interrupted))
            .count()
    );
    row["stats"]["defends"] = json!(
        records
            .iter()
            .filter(|r| matches!(r.3, Fact::Used(Skill::Defend)))
            .count()
    );
    row["decisions"] = json!(decisions);
    let (after, remaining) = totals(&g);
    row["stats"]["netHpLoss"] = json!(hp - after);
    row["stats"]["remaining"] = json!(remaining);
    row["stats"]["recovered"] = json!(
        records
            .iter()
            .filter_map(|r| if let Fact::Points(n) = r.3 {
                Some(i32::from(n.max(0)))
            } else {
                None
            })
            .sum::<i32>()
    );
    row["stats"]["activations"] = json!(
        records
            .iter()
            .filter(|r| matches!(r.3, Fact::Gear(..)))
            .count()
    );
    row["stats"]["startPoints"] = json!(points);
    row["records"] = json!(records);
    g
}
