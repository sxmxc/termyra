//! Arrange hard-to-reach states behind the preview feature. Production code
//! computes every menu, roll, equipment proposal and settlement.
use game_rules::{CharacterId, adventure::*, combat::*, creation::Draft, encounter::FIRST_ALLY};
use serde_json::{Value, json};
use termyra_server::characters::{Inspection, Status, play::*};
fn founder() -> CharacterId {
    CharacterId(1.try_into().unwrap())
}
fn directory(g: &Game, b: &Book) -> Value {
    let mut page = project_company(g, b, founder(), "1", 0).unwrap();
    while page.more {
        let next = project_company(g, b, founder(), "1", page.rows.len() as u8).unwrap();
        page.more = next.more;
        page.rows.extend(next.rows)
    }
    assert!(page.valid());
    json!(page)
}
fn pack(g: &Game, b: &Book, shop: bool, m: Option<&Member>) -> Value {
    // Validate each wire page before assembling the client view.
    let mut page = project_bag(g, b, "1", 0, shop, m).unwrap();
    assert!(page.valid());
    while page.more {
        let next = project_bag(g, b, "1", page.rows.len(), shop, m).unwrap();
        assert!(next.valid());
        assert_eq!(next.revision, page.revision);
        page.more = next.more;
        page.rows.extend(next.rows)
    }
    json!(page)
}
fn run(g: &mut Game) -> &mut Expedition {
    let Context::Dungeon(r) = &mut g.context else {
        panic!()
    };
    r
}
fn scene(g: &Game, b: &Book, e: &[Event], hard: bool) -> Value {
    let s = project(b, g, 1, e, hard).unwrap();
    assert!(s.valid());
    let value = json!(s);
    assert!(value.to_string().len() <= protocol::MAX_SERVER_MESSAGE_BYTES);
    value
}
fn main() {
    let creation = game_content::load("content").unwrap();
    let d = creation.data();
    let b = game_content::load_play("content", d).unwrap();
    let class = b.classes.iter().find(|c| c.id == "warrior").unwrap();
    let build = d.recommend("human", &class.id, None).unwrap();
    let (actor, grants) = d.resolve(&build).unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    let mut g = (1..1000)
        .find_map(|seed| {
            let mut g = Game::new(hero.clone(), seed, &b);
            g.initialize_company(&b, founder()).unwrap();
            let c = &g.company.as_ref().unwrap().candidates;
            (c[1].hero.class == "cleric" && c[0].hero.class == "warrior").then_some(g)
        })
        .unwrap();
    let mut out = json!({});
    g.gold = 92;
    g.initialize_inventory(
        &b,
        &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
    )
    .unwrap();
    field_examples(&mut out, &b, &g, &build);
    let stock = |id: &str| b.market.listings.iter().position(|v| v.item == id).unwrap() as u32;
    for (id, count, price) in [("graveblade", 1, 32), ("rowan", 3, 6)] {
        g.apply(
            &b,
            Command::Inventory(InventoryAction::Trade(Trade::Buy, stock(id), count, price)),
        )
        .unwrap();
    }
    out["solo"] = scene(&g, &b, &[], false);
    out["free"] = directory(&g, &b);
    let first = g.company.as_ref().unwrap().candidates[0].clone();
    for n in 1..=4 {
        let t = g.company.as_ref().unwrap();
        g.apply(
            &b,
            Command::Company(CompanyAction::Hire(
                t.candidates[0].key(),
                t.fee(&b).unwrap(),
            )),
        )
        .unwrap();
        out[format!("home{n}")] = scene(&g, &b, &[], false);
        out[format!("roster{n}")] = directory(&g, &b);
    }
    for (index, key) in [(0, "member"), (1, "candidate")] {
        let t = g.company.as_ref().unwrap();
        let m = if index == 0 { &t.members[0] } else { &first };
        let mut copy = g.clone();
        copy.hero = m.hero.clone();
        copy.inventory = m.kit.clone();
        let build = m.build.clone();
        let (actor, grants) = d.resolve(&build).unwrap();
        let s = Inspection {
            id: founder(),
            status: Status::Active,
            draft: Draft {
                name: m.name.clone(),
                pronouns: None,
                build,
            },
            level: 1,
            actor,
            inventory: vec![],
            grants,
        };
        out[key] = json!(report(&s, d, &b, Some(&copy)).unwrap());
    }
    out["gear"] = pack(&g, &b, false, Some(&g.company.as_ref().unwrap().members[0]));
    let mut leveling = g.clone();
    leveling.xp = 360;
    for lv in 2..=4 {
        leveling
            .apply(
                &b,
                Command::Company(CompanyAction::Advance(0, lv, Default::default())),
            )
            .unwrap();
    }
    out["level"] = scene(&leveling, &b, &[], false);
    out["paths"] = directory(&leveling, &b);
    out["path_preview"] = json!(
        b.progression
            .project(
                &leveling.hero,
                &leveling.inventory,
                leveling.xp,
                &b,
                5,
                Default::default()
            )
            .unwrap()
            .1
    );
    let mut veteran = leveling;
    veteran.xp = 4000;
    veteran.gold = 326;
    let member = &mut veteran.company.as_mut().unwrap().members[0];
    member.xp = 4000;
    let key = member.key();
    for lv in 2..=5 {
        veteran
            .apply(
                &b,
                Command::Company(CompanyAction::Advance(key, lv, Default::default())),
            )
            .unwrap();
    }
    for lv in [5, 20] {
        veteran
            .apply(
                &b,
                Command::Company(CompanyAction::Advance(0, lv, Default::default())),
            )
            .unwrap();
    }
    let pending = &veteran.company.as_ref().unwrap().members[0];
    out["member_preview"] = json!(
        b.progression
            .project(
                &pending.hero,
                &pending.kit,
                pending.xp,
                &b,
                b.progression.earned(pending.xp),
                Default::default()
            )
            .unwrap()
            .1
    );
    out["catchup"] = directory(&veteran, &b);
    veteran
        .apply(
            &b,
            Command::Inventory(InventoryAction::Trade(Trade::Buy, stock("derrick"), 1, 260)),
        )
        .unwrap();
    out["harness"] = pack(&veteran, &b, false, None);
    let snapshot = Inspection {
        id: founder(),
        status: Status::Active,
        draft: Draft {
            name: "Rowan Vale".into(),
            pronouns: None,
            build,
        },
        level: 1,
        actor,
        inventory: vec![],
        grants,
    };
    let advanced = report(&snapshot, d, &b, Some(&veteran)).unwrap();
    assert!(advanced.valid() && advanced.attributes[0].1 == 20);
    out["advanced"] = json!(advanced);
    veteran.apply(&b, Command::Depart(0)).unwrap();
    let r = run(&mut veteran);
    let step = r
        .passages(0)
        .into_iter()
        .find(|v| r.can_walk(v.dir))
        .unwrap()
        .dir;
    let at = r.rooms[0].at.step(step);
    r.groups.retain(|g| r.rooms[g.location].at != at);
    veteran.apply(&b, Command::Walk(step)).unwrap();
    veteran.apply(&b, Command::Abandon).unwrap();
    out["mythic"] = scene(&veteran, &b, &[], false);
    g.apply(&b, Command::Depart(0)).unwrap();
    out["entry"] = scene(&g, &b, &[], false);
    let mut treatment = g.clone();
    treatment.inventory.grant(&b, "brine", 1, false).unwrap();
    let team = treatment.company.as_mut().unwrap();
    let id = team.company.active()[0];
    let ally = team.members.iter_mut().find(|m| m.id == id).unwrap();
    ally.hero.health.condition = Some((1, -1));
    out["treatment"] = pack(&treatment, &b, false, None);
    let mut trapped = g.clone();
    let r = run(&mut trapped);
    let family = r.spec.definition(&b).unwrap();
    let chest = family
        .objects
        .iter()
        .find(|d| d.cache == Some(Verb::Open))
        .unwrap();
    let hazard = &family.exploration.traps[0];
    let slot = r.rooms[0].objects.len() as u8;
    r.rooms[0].objects.push(Object {
        id: chest.id.clone(),
        hazard: Some(hazard.id.clone()),
        ..Default::default()
    });
    let events = trapped
        .apply(&b, Command::Interact(slot, Verb::Open))
        .unwrap();
    out["trap"] = scene(&trapped, &b, &events, false);
    let mut scout = g.clone();
    let r = run(&mut scout);
    let family = r.spec.definition(&b).unwrap();
    let chest = family
        .objects
        .iter()
        .find(|v| v.cache == Some(Verb::Open))
        .unwrap();
    r.rooms[0].objects = vec![Object {
        id: chest.id.clone(),
        hazard: Some(family.exploration.traps[0].id.clone()),
        ..Default::default()
    }];
    let events = scout.apply(&b, Command::Interact(0, Verb::Search)).unwrap();
    out["assist"] = scene(&scout, &b, &events, false);
    let r = run(&mut g);
    let dir = r
        .passages(0)
        .into_iter()
        .find(|v| r.can_walk(v.dir))
        .unwrap()
        .dir;
    let at = r.rooms[0].at.step(dir);
    // This settlement preview uses the family guardian alternative.
    let game_rules::adventure::Destination::Generated(offer) = &mut r.spec else {
        unreachable!()
    };
    let id = offer.definition(&b).unwrap().inhabitants[0].clone();
    let q = offer.quest.as_mut().unwrap();
    q.all = vec![game_rules::adventure::Condition::Defeated(id.clone())];
    q.any.clear();
    q.task = "Defeat the guardian.".into();

    r.place_group(&b, r.rooms.iter().position(|v| v.at == at).unwrap(), &id)
        .unwrap();
    let events = g.apply(&b, Command::Walk(dir)).unwrap();
    out["battle"] = scene(&g, &b, &events, false);
    for _ in 0..8 {
        let fight = run(&mut g).encounter.as_ref().unwrap();
        if fight.actor() == FIRST_ALLY + 1 {
            break;
        }
        let cmd = Command::Decide(Decision {
            encounter: fight.room,
            skill: Skill::Defend,
            targets: [0, 0],
        });
        g.apply(&b, cmd).unwrap();
    }
    let fight = run(&mut g).encounter.as_ref().unwrap();
    assert_eq!(fight.actor(), FIRST_ALLY + 1);
    let room = fight.room;
    g.company.as_mut().unwrap().members[0].hero.hp = 2;
    out["heal"] = scene(&g, &b, &[], false);
    let mut defeated = g.clone();
    g.company.as_mut().unwrap().members[0].hero.hp = 0;
    let fight = run(&mut g).encounter.as_mut().unwrap();
    fight.allies[0].down = true;
    fight.pending.retain(|id| *id != FIRST_ALLY);
    // Put the next healthy party member immediately after the rescuer so
    // the rescued adventurer can be reviewed before hostile retaliation.
    fight.pending.retain(|&id| id != 0);
    fight.pending.insert(1, 0);
    out["down"] = scene(&g, &b, &[], false);
    let events = g
        .apply(
            &b,
            Command::Decide(Decision {
                encounter: room,
                skill: Skill::Aid,
                targets: [FIRST_ALLY, 1],
            }),
        )
        .unwrap();
    out["aid"] = scene(&g, &b, &events, false);
    for _ in 0..80 {
        let fight = run(&mut g).encounter.as_ref().unwrap();
        let target = fight.living().next().unwrap().id;
        let previous = scene(&g, &b, &[], false);
        let events = g
            .apply(
                &b,
                Command::Decide(Decision {
                    encounter: room,
                    skill: Skill::Weapon,
                    targets: [target, 0],
                }),
            )
            .unwrap();
        if run(&mut g).encounter.is_none() {
            out["before"] = previous;
            out["victory"] = scene(&g, &b, &events, false);
            break;
        }
    }
    let room = run(&mut g).position;
    g.inventory.stacks.push(Stack {
        unique: None,
        roll: None,
        key: 300,
        item: "silver".into(),
        count: 2,
        found: true,
        worn: None,
        room: Some(room),
    });
    out["loot"] = pack(&g, &b, false, None);
    g.apply(&b, Command::Take).unwrap();
    out["return"] = scene(&g, &b, &[], false);
    out["haul"] = pack(&g, &b, false, None);
    let events = g.apply(&b, Command::Extract).unwrap();
    out["settled"] = scene(&g, &b, &events, false);
    out["paid"] = pack(&g, &b, false, None);
    out["growth"] = directory(&g, &b);
    let key = g
        .inventory
        .usable(&b)
        .find(|(s, _, _)| s.item == "rowan")
        .unwrap()
        .0
        .key;
    g.apply(
        &b,
        Command::Inventory(InventoryAction::Trade(Trade::Deposit, key, 1, 0)),
    )
    .unwrap();
    out["trade"] = scene(&g, &b, &[], false);
    out["market"] = pack(&g, &b, true, None);
    for _ in 0..200 {
        let fight = run(&mut defeated).encounter.as_ref().unwrap();
        let cmd = Command::Decide(Decision {
            encounter: fight.room,
            skill: Skill::Defend,
            targets: [0, 0],
        });
        if fight.wiped() {
            break;
        }
        defeated.apply(&b, cmd).unwrap();
    }
    assert!(run(&mut defeated).encounter.as_ref().unwrap().wiped());
    run(&mut defeated).saves = [2, 2];
    out["wipe"] = scene(&defeated, &b, &[], true);
    for hard in [false, true] {
        let mut copy = defeated.clone();
        let mut events = copy.apply_in_realm(&b, Command::DeathSave, hard).unwrap();
        if hard && copy.context != Context::Fallen {
            run(&mut defeated).saves = [0, 0];
            for _ in 0..100 {
                let mut trial = defeated.clone();
                run(&mut trial).saves = [2, 0];
                for _ in 0..3 {
                    events = trial.apply_in_realm(&b, Command::DeathSave, true).unwrap();
                    if trial.context == Context::Fallen {
                        break;
                    }
                }
                if trial.context == Context::Fallen {
                    copy = trial;
                    break;
                }
                defeated.apply(&b, Command::DeathSave).unwrap();
                run(&mut defeated).saves = [0, 0];
            }
        }
        if hard {
            assert_eq!(copy.context, Context::Fallen)
        } else {
            assert_eq!(copy.context, Context::Home);
        }
        out[if hard { "memorial" } else { "rescue" }] = scene(&copy, &b, &events, hard);
    }
    println!("{out}");
}

fn field_examples(out: &mut Value, b: &Book, base: &Game, build: &game_rules::creation::Build) {
    let mut found = [false; 3];
    for seed in 0..4096 {
        if found == [true; 3] {
            return;
        }
        let mut g = Game::new(base.hero.clone(), seed, b);
        g.inventory = base.inventory.clone();
        g.hero.origin = b.guide.background(build);
        g.initialize_company(b, founder()).unwrap();
        g.apply(b, Command::Depart(0)).unwrap();
        let r = run(&mut g);
        let offer = r.spec.generated().unwrap().quest.as_ref().unwrap();
        let Some((i, n, state)) =
            r.rooms
                .iter()
                .enumerate()
                .filter(|(i, _)| r.enemy(*i).is_none())
                .find_map(|(i, room)| {
                    room.objects.iter().enumerate().find_map(|(slot, o)| {
                        let state = o.state.as_ref()?;
                        match state {
                            _ if state.knows.is_some() && !found[0] => {}
                            _ if state.disabled.is_some()
                                && !found[1]
                                && offer.conditions().any(|c| c.key() == Some(&state.key))
                                && b.entity(&o.id)?.treats.is_some() => {}
                            _ if state.cleared.is_some()
                                && !found[2]
                                && offer.conditions().any(|c| {
                                    matches!(c, game_rules::adventure::Condition::Accessible(_))
                                })
                                && room.objects.iter().filter_map(|o| o.state.as_ref()).any(
                                    |s| {
                                        offer.conditions().any(|c| c.key() == Some(&s.key))
                                            && s.source == Some(slot as u8)
                                    },
                                ) => {}
                            _ => return None,
                        }
                        Some((i, slot as u8, state.clone()))
                    })
                })
        else {
            continue;
        };
        r.position = i;
        r.rooms[i].visited = true;
        let e = g
            .apply(
                b,
                Command::Interact(
                    n,
                    if state.knows.is_some() {
                        Verb::Talk
                    } else {
                        Verb::Examine
                    },
                ),
            )
            .unwrap();
        let discovery = scene(&g, b, &e, false);
        if state.knows.is_some() {
            out["witness"] = discovery;
            found[0] = true;
            continue;
        }
        if state.disabled.is_some() {
            out["danger"] = discovery;
            found[1] = true;
            continue;
        }
        // Talk to the people behind this obstacle before clearing the route.
        let Some(subject) = run(&mut g).rooms[i]
            .objects
            .iter()
            .position(|o| o.state.as_ref().is_some_and(|s| s.source == Some(n)))
        else {
            continue;
        };
        if g.apply(b, Command::Interact(subject as u8, Verb::Talk))
            .is_err()
        {
            continue;
        }
        let e = g.apply(b, Command::Interact(n, Verb::Move)).unwrap();
        if !run(&mut g).quest_complete() {
            continue;
        }
        if g.apply(b, Command::Take).is_err() {
            continue;
        }
        let Some(s) = g.inventory.stacks.iter().rev().find(|s| {
            s.roll.as_ref().is_some_and(|r| r.quality != "Common")
                && s.room.is_none()
                && g.comparison(b, InventoryAction::Equip(s.key, false))
                    .is_ok()
        }) else {
            continue;
        };
        if !found[2] {
            out["find_key"] = json!(s.key);
            out["obstacle"] = discovery;
            out["rescue_site"] = scene(&g, b, &e, false);
            out["finds"] = pack(&g, b, false, None);
            let e = g.apply(b, Command::Extract).unwrap();
            out["field_return"] = scene(&g, b, &e, false);
            out["field_record"] = pack(&g, b, false, None);
            found[2] = true;
        }
        if found == [true; 3] {
            return;
        }
    }
    panic!("missing field gallery examples {found:?}")
}
