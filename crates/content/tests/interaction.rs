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
    let hero = Hero::initialize(&actor, &grants, 1, class, &b.gear).unwrap();
    (b, hero)
}

fn visits<'a>(book: &'a Book, hero: &'a Hero, job: &'a str) -> impl Iterator<Item = Game> + 'a {
    (0..4096).filter_map(move |seed| {
        let mut game = Game::new(hero.clone(), seed, book);
        let id = game
            .board()?
            .iter()
            .find(|o| o.spec.quest.as_ref().is_some_and(|q| q.id == job))?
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
        tonics: &[],
    };
    let mut occupied = false;
    for seed in 0..32 {
        let visit = region.generate(seed, 12, 1, 2).unwrap();
        occupied |= !visit.groups.is_empty();
        assert!(visit.rooms.iter().all(|room| room.gold == 0
            && room.tonic.is_none()
            && room.objects.iter().all(|o| o.reward == 0)));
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
