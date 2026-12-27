//! Isolate generated interaction decisions from travel and encounter timing.
//! Each fixture starts on a production board and moves directly to the test subject.
use Verb::*;
use game_rules::{adventure::*, combat::Hero};

fn setup() -> (Book, Hero) {
    let registry = termyra_content::load("../../content").unwrap();
    let data = registry.data();
    let b = termyra_content::load_play("../../content", data).unwrap();
    let class = &b.classes[0];
    let (actor, grants) = data
        .resolve(&data.recommend(&data.races[0].id, &class.id, None).unwrap())
        .unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    (b, hero)
}

fn visits<'a>(book: &'a Book, hero: &'a Hero, job: &'a str) -> impl Iterator<Item = Game> + 'a {
    (0..4096).filter_map(move |seed| {
        let mut game = Game::new(hero.clone(), seed, book);
        let id = game
            .board()?
            .iter()
            .find(|o| {
                o.spec
                    .quest
                    .as_ref()
                    .is_some_and(|q| q.id == job && q.additional.is_none())
            })?
            .id;
        game.apply(book, Command::Depart(id)).unwrap();
        let Context::Dungeon(r) = &mut game.context else {
            panic!()
        };
        r.groups.clear();
        Some(game)
    })
}

fn run(game: &Game) -> &Expedition {
    let Context::Dungeon(r) = &game.context else {
        panic!()
    };
    r
}

fn focus(game: &mut Game, key: &str) -> u8 {
    let Context::Dungeon(r) = &mut game.context else {
        panic!()
    };
    let (room, slot) = r
        .rooms
        .iter()
        .enumerate()
        .find_map(|(i, r)| {
            Some((
                i,
                r.objects
                    .iter()
                    .position(|o| o.state.as_ref().is_some_and(|s| s.key == key))?,
            ))
        })
        .unwrap();
    r.position = room;
    slot as u8
}
fn source(game: &mut Game, key: &str) -> Option<u8> {
    let n = focus(game, key);
    let r = run(game);
    r.rooms[r.position].objects[usize::from(n)]
        .state
        .as_ref()?
        .source
}
fn interact(g: &mut Game, b: &Book, n: u8, v: Verb) -> Outcome {
    let events = g.apply(b, Command::Interact(n, v)).unwrap();
    let Event::Interaction(result) = &events[0] else {
        panic!()
    };
    result.clone()
}

#[test]
fn forced_alternative_does_not_cancel_an_independent_success() {
    let (book, hero) = setup();
    for mut game in visits(&book, &hero, "payday") {
        if source(&mut game, "shipment").is_some() {
            continue;
        }
        let Some(block) = source(&mut game, "workers") else {
            continue;
        };
        let workers = focus(&mut game, "workers");
        interact(&mut game, &book, workers, Talk);
        assert!(!run(&game).quest_complete());
        let mut forced = game.clone();
        assert!(
            forced
                .preview_force(&book, block.into())
                .unwrap()
                .1
                .contains("referral")
        );
        assert_eq!(interact(&mut forced, &book, block, Force).gold, 0);
        assert!(run(&forced).quest_complete());
        let mut recovered = forced.clone();
        let goods = focus(&mut recovered, "shipment");
        assert_eq!(interact(&mut recovered, &book, goods, Take).gold, 2);
        assert_eq!(interact(&mut recovered, &book, goods, Examine).gold, 0);
        assert_eq!(run(&recovered).possessions(&book).count(), 1);

        let papers = focus(&mut game, "shipment");
        assert!(interact(&mut game, &book, papers, Take).gold > 0);
        assert!(run(&game).quest_complete());
        let mut assisted = game.clone();
        focus(&mut assisted, "workers");
        let before = assisted.clone();
        let (hp, preview) = assisted.preview_force(&book, block.into()).unwrap();
        assert_eq!(before, assisted);
        assert!(!preview.contains("referral") && !preview.contains("prize"));
        assert_eq!(interact(&mut assisted, &book, block, Force).gold, 0);
        assert_eq!(hp, assisted.hero.hp);
        assert!(run(&assisted).quest_complete());
        for visit in [&mut game, &mut assisted, &mut forced] {
            let saved = serde_json::to_vec(visit).unwrap();
            *visit = serde_json::from_slice(&saved).unwrap();
            visit.apply(&book, Command::Extract).unwrap();
        }
        let receipt = game.record.receipt.as_ref().unwrap();
        if !receipt.summary.contains("referral") {
            continue;
        }
        let extra = assisted.record.receipt.as_ref().unwrap();
        assert_eq!(receipt.bounty, extra.bounty);
        assert_eq!(receipt.gold, extra.gold);
        assert_eq!(receipt.story, extra.story);
        assert_eq!(game.board(), assisted.board());
        let required = forced.record.receipt.unwrap();
        assert_eq!(required.bounty, receipt.bounty);
        assert!(!required.summary.contains("referral"));
        return;
    }
    panic!("no qualifying matched visits");
}

#[test]
fn presenting_support_does_not_remove_the_persuasion_roll() {
    let (book, hero) = setup();
    let mut game = visits(&book, &hero, "rota")
        .find_map(|mut g| source(&mut g, "contract").is_none().then_some(g))
        .unwrap();
    let deed = focus(&mut game, "contract");
    interact(&mut game, &book, deed, Read);
    let first = focus(&mut game, "first");
    interact(&mut game, &book, first, Talk);
    let view = run(&game).observe_entity(&book, first.into()).unwrap();
    assert!(view.actions.contains(&Persuade) && view.actions.contains(&Present));
    let description = interact(&mut game, &book, first, Examine);
    let mut supported = game.clone();
    let roll = interact(&mut game, &book, first, Persuade).check.unwrap().2;
    assert!(
        description
            .followup
            .iter()
            .any(|s| s.contains(&format!("DC {}.", roll.target)))
    );
    assert!(
        interact(&mut supported, &book, first, Present)
            .check
            .is_none()
    );
}

#[test]
fn freeing_uses_the_linked_obstacle_for_both_preview_and_resolution() {
    let (mut book, hero) = setup();
    // A custom obstruction description is optional and grants no actions.
    for entity in &mut book.entities {
        entity.blocked.clear();
    }
    let (mut game, obstacle) = visits(&book, &hero, "missing_shift")
        .find_map(|mut g| {
            let slot = source(&mut g, "workers")?;
            Some((g, slot))
        })
        .unwrap();
    let subject = focus(&mut game, "workers");
    interact(&mut game, &book, subject, Talk);
    for supported in [false, true] {
        let mut g = game.clone();
        let Context::Dungeon(r) = &mut g.context else {
            panic!()
        };
        // Put support on only one of the pair to expose any instance mix-up.
        let slot = if supported { obstacle } else { subject };
        r.rooms[r.position].objects[usize::from(slot)]
            .state
            .as_mut()
            .unwrap()
            .support = Some(Condition::Contacted("workers".into()));
        let preview = interact(&mut g, &book, subject, Examine);
        let result = interact(&mut g, &book, subject, Free);
        if supported {
            assert!(result.check.is_none());
            assert!(preview.followup.iter().any(|s| s.contains("No roll")));
        } else {
            let dc = result.check.unwrap().2.target;
            assert!(
                preview
                    .followup
                    .iter()
                    .any(|s| s.contains(&format!("DC {dc}.")))
            );
        }
    }
}

#[test]
fn failed_investigation_only_promises_existing_recovery() {
    let (book, hero) = setup();
    let mut game = visits(&book, &hero, "water")
        .find_map(|mut game| {
            let post = focus(&mut game, "trace");
            (!interact(&mut game, &book, post, Investigate).discovery).then_some(game)
        })
        .unwrap();
    let post = focus(&mut game, "trace");
    let why = |g: &Game| {
        run(g)
            .observe_entity(&book, post.into())
            .unwrap()
            .unavailable
            .into_iter()
            .find(|(v, _)| *v == Investigate)
            .unwrap()
            .1
    };
    let mut alone = game.clone();
    let Context::Dungeon(r) = &mut alone.context else {
        panic!()
    };
    for o in r.rooms.iter_mut().flat_map(|r| &mut r.objects) {
        if let Some(s) = o.state.as_mut() {
            s.knows = None;
        }
    }
    assert!(why(&alone).contains("No further attempt"));
    assert!(why(&game).contains("witness"));
    let snapshot = game.clone();
    assert!(
        game.apply(&book, Command::Interact(post, Investigate))
            .is_err()
    );
    assert_eq!(game, snapshot);
    let witness = focus(&mut game, "miner");
    interact(&mut game, &book, witness, Talk);
    let learned = Condition::Learned("trace".into());
    assert!(!learned.holds(run(&game)));
    focus(&mut game, "trace");
    assert!(
        interact(&mut game, &book, post, Investigate)
            .check
            .is_none()
    );
    assert!(learned.holds(run(&game)) && run(&game).quest_complete());
}

#[test]
fn testimony_backs_investigation_without_granting_other_capabilities() {
    let (mut book, hero) = setup();
    let post = book.entities.iter_mut().find(|d| d.id == "post").unwrap();
    post.persuade.clone_from(&post.investigate);
    post.dialogue = vec!["Who goes there?".into()];
    post.after = vec!["The voice falls silent.".into()];
    let mut game = visits(&book, &hero, "water").next().unwrap();
    let witness = focus(&mut game, "miner");
    interact(&mut game, &book, witness, Talk);
    let slot = focus(&mut game, "trace");
    interact(&mut game, &book, slot, Talk);
    let actions = run(&game).actions(&book, slot.into()).unwrap();
    assert!(actions.contains(&Persuade));
    assert!(!actions.contains(&Present));
    let before = game.clone();
    assert!(game.apply(&book, Command::Interact(slot, Present)).is_err());
    assert_eq!(game, before);
    assert!(
        interact(&mut game, &book, slot, Investigate)
            .check
            .is_none()
    );
}

#[test]
fn inhabited_regions_can_omit_currency_and_supplies() {
    let (mut book, _) = setup();
    let family = &mut book.families[0];
    family.exploration.stock_inhabited = false;
    for feature in &mut family.objects {
        feature.gold = false;
    }
    let region = Region {
        family: &book.families[0],
        forces: Some(book.forces()),
        sites: &[],
        entities: &[],
    };
    let mut occupied = false;
    for seed in 0..32 {
        let visit = region.generate(seed, 12, 1, 2).unwrap();
        occupied |= !visit.groups.is_empty();
        assert!(
            visit
                .rooms
                .iter()
                .all(|room| room.gold == 0 && room.objects.iter().all(|o| o.reward == 0))
        );
    }
    assert!(occupied);
}

#[test]
fn a_saved_posting_keeps_issued_prose_but_cannot_change_terms() {
    let (book, hero) = setup();
    let (mut saved, index) = (0..4096)
        .find_map(|seed| {
            let game = Game::new(hero.clone(), seed, &book);
            let i = game
                .board()?
                .iter()
                .position(|o| o.spec.quest.as_ref().is_some_and(|q| q.id == "payday"))?;
            Some((serde_json::to_value(game).unwrap(), i))
        })
        .unwrap();
    let valid = |snapshot: &serde_json::Value| {
        serde_json::from_value::<Game>(snapshot.clone())
            .unwrap()
            .valid_world(&book)
    };
    saved["board"]["entries"][index]["spec"]["quest"]["task"] = "Original text.".into();
    assert!(valid(&saved));
    for (field, value) in [
        ("all", serde_json::json!([{"Examined":"shipment"}])),
        ("any", serde_json::json!([])),
        ("skill", "engineering".into()),
        ("id", "brin".into()),
    ] {
        let mut changed = saved.clone();
        changed["board"]["entries"][index]["spec"]["quest"][field] = value;
        assert!(!valid(&changed), "{field}");
    }
}

#[test]
fn bonus_tracks_the_successful_method_on_the_linked_lock() {
    let (book, hero) = setup();
    let mut outcomes = [false; 2];
    for mut game in visits(&book, &hero, "infirmary") {
        let Some(lock) = source(&mut game, "shipment") else {
            continue;
        };
        let item = focus(&mut game, "shipment");
        let Context::Dungeon(r) = &mut game.context else {
            unreachable!()
        };
        let chest = &mut r.rooms[r.position].objects[usize::from(lock)];
        if !chest.locked() {
            continue;
        }
        chest.hazard = None;
        let key = chest.requires.clone().unwrap();
        let copy = chest.clone();
        // Keep the original slots fixed when introducing a repeated definition.
        r.rooms[r.position].objects.push(copy);
        interact(&mut game, &book, lock, Force);
        let r = run(&game);
        let failed = r.rooms[r.position].objects[usize::from(lock)].locked();
        if failed {
            let Context::Dungeon(r) = &mut game.context else {
                unreachable!()
            };
            r.keys.push(key);
            interact(&mut game, &book, lock, Unlock);
        }
        interact(&mut game, &book, lock, Open);
        let mut game: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
        let before = game.inventory.clone();
        let result = interact(&mut game, &book, item, Take);
        assert!(run(&game).quest_complete());
        assert_eq!(result.gold > 0, failed);
        assert_eq!(game.inventory != before, failed);
        let r = run(&game);
        assert!(r.rooms[r.position].objects.last().unwrap().locked());
        outcomes[usize::from(failed)] = true;
        if outcomes == [true, true] {
            return;
        }
    }
    panic!("missing successful or failed lock attempt");
}

#[test]
fn mismatched_movement_cannot_spend_a_first_observation() {
    let (book, hero) = setup();
    let game = visits(&book, &hero, "infirmary").next().unwrap();
    let mut run = run(&game).clone();
    let dir = run
        .passages(0)
        .into_iter()
        .find(|p| p.barrier.passable())
        .unwrap()
        .dir;
    let before = run.clone();
    let f = run.spec.definition(&book).unwrap();
    let other = book.families.iter().find(|a| a.id != f.id).unwrap();
    for context in [None, Some(other)] {
        assert!(run.walk(dir, 100, context).is_err());
        assert_eq!(run, before);
    }
    assert!(!run.walk(dir, 100, Some(f)).unwrap());
}

#[test]
fn only_the_route_that_uses_forced_evidence_loses_the_prize() {
    let (mut book, hero) = setup();
    let request = book.requests.iter_mut().find(|r| r.id == "rota").unwrap();
    request.all = vec![Condition::Friendly("first".into())];
    request.any.clear();
    for mut game in visits(&book, &hero, "rota") {
        let Some(lock) = source(&mut game, "contract") else {
            continue;
        };
        let deed = focus(&mut game, "contract");
        let Context::Dungeon(r) = &mut game.context else {
            unreachable!()
        };
        let chest = &mut r.rooms[r.position].objects[usize::from(lock)];
        if !chest.locked() {
            continue;
        }
        chest.hazard = None;
        interact(&mut game, &book, lock, Force);
        let r = run(&game);
        if r.rooms[r.position].objects[usize::from(lock)].locked() {
            continue;
        }
        interact(&mut game, &book, lock, Open);
        interact(&mut game, &book, deed, Read);
        let first = focus(&mut game, "first");
        interact(&mut game, &book, first, Talk);
        let mut independent = game.clone();
        assert_eq!(interact(&mut game, &book, first, Present).gold, 0);
        let restored: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
        assert!(run(&restored).quest_complete());
        let result = interact(&mut independent, &book, first, Persuade);
        if run(&independent).quest_complete() {
            assert_eq!(result.gold, 2);
            return;
        }
    }
    panic!("no successful paired persuasion roll");
}

#[test]
fn empty_equipment_pool_still_pays_the_earned_bonus() {
    let (mut book, hero) = setup();
    let mut game = visits(&book, &hero, "infirmary")
        .find_map(|mut g| source(&mut g, "shipment").is_none().then_some(g))
        .unwrap();
    for table in &mut book.treasures {
        table.common.clear();
        table.uncommon.clear();
        table.rare.clear();
    }
    let item = focus(&mut game, "shipment");
    let before = game.inventory.clone();
    assert_eq!(interact(&mut game, &book, item, Take).gold, 2);
    assert_eq!(game.inventory, before);
    assert!(run(&game).quest_complete());
}

#[test]
fn a_combined_posting_needs_both_results_across_reload() {
    let (book, hero) = setup();
    for seed in 0..2048 {
        let mut g = Game::new(hero.clone(), seed, &book);
        let Some(id) =
            g.board()
                .unwrap()
                .iter()
                .find(|o| {
                    o.spec.quest.as_ref().is_some_and(|q| {
                        q.id == "auction" && q.additional.as_deref() == Some("bells")
                    })
                })
                .map(|o| o.id)
        else {
            continue;
        };
        assert!(g.valid_world(&book));
        let mut tampered = serde_json::to_value(&g).unwrap();
        let entries = tampered["board"]["entries"].as_array_mut().unwrap();
        let entry = entries.iter_mut().find(|entry| entry["id"] == id).unwrap();
        entry["spec"]["quest"]["additional"] = serde_json::Value::Null;
        assert!(
            !serde_json::from_value::<Game>(tampered)
                .unwrap()
                .valid_world(&book)
        );
        g.apply(&book, Command::Depart(id)).unwrap();
        if source(&mut g, "shipment").is_some() {
            continue;
        }
        let Context::Dungeon(d) = &mut g.context else {
            unreachable!()
        };
        d.groups.clear();
        let article = focus(&mut g, "shipment");
        assert_eq!(interact(&mut g, &book, article, Take).gold, 0);
        assert!(!g.complete(&book));
        let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        let hazard = focus(&mut g, "risk");
        interact(&mut g, &book, hazard, Force);
        assert!(g.complete(&book));
        let due = run(&g).spec.bounty();
        g.apply(&book, Command::Extract).unwrap();
        assert_eq!(g.record.receipt.as_ref().unwrap().bounty, due);
        return;
    }
    panic!("missing combined posting");
}
