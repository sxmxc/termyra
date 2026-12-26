// Executed inside the previous release's expedition integration tests.
#[test]
fn write_v14_upgrade_case() {
    let (book, hero) = setup();
    let mut snapshots = vec![];
    for n in 1_u64..=9 {
        'seed: for seed in 0..512 {
            let mut game = Game::new(hero.clone(), seed, &book);
            game.initialize_company(&book, engine::CharacterId(n.try_into().unwrap()))
                .unwrap();
            let mut events = vec![];
            let mut start = None;
            match n {
                1 => {}
                2 => events = game.apply(&book, Command::Depart(0)).unwrap(),
                9 => {
                    // Give the prior generator a referral. Its far room
                    // retains the lair description after the guardian leaves.
                    let mut state = serde_json::to_value(&game).unwrap();
                    state["board"]["entries"][0]["spec"]["followup"] = true.into();
                    game = serde_json::from_value(state).unwrap();
                    if !game.valid_world(&book) {
                        continue;
                    }
                    events = game.apply(&book, Command::Depart(0)).unwrap();
                    let run = dungeon(&game);
                    let f = run.spec.definition(&book).unwrap();
                    assert!(
                        run.rooms
                            .iter()
                            .any(|r| r.archetype == f.lair && r.enemy.is_none())
                    );
                }
                3 | 4 => {
                    game.apply(&book, Command::Depart(0)).unwrap();
                    enter_guard(&mut game, &book);
                    if n == 4 {
                        let action = Command::Decide(Decision {
                            encounter: dungeon(&game).encounter.as_ref().unwrap().room,
                            skill: Skill::Flee,
                            targets: [0, 0],
                        });
                        let Ok(outcome) = game.apply(&book, action) else {
                            continue;
                        };
                        if !matches!(outcome[0], Event::Combat(Some(BattleResult::Escaped), _)) {
                            continue;
                        }
                        events = outcome;
                    }
                }
                5 => {
                    let id = book
                        .adventures
                        .iter()
                        .find(|a| a.available(&game, &book))
                        .unwrap()
                        .id;
                    events = game.apply(&book, Command::Story(id)).unwrap();
                }
                6 => {
                    game.story.quests.insert(31, None);
                    let id = game
                        .postings(&book)
                        .into_iter()
                        .find(|o| o.spec.source == Some(5))
                        .unwrap()
                        .id;
                    events = game.apply(&book, Command::Depart(id)).unwrap();
                }
                _ => {
                    game.apply(&book, Command::Depart(0)).unwrap();
                    let r = dungeon(&game);
                    let f = r.spec.definition(&book).unwrap();
                    if n == 7 && f.accord.is_none() {
                        continue;
                    }
                    let site = |kind| {
                        r.rooms.iter().find_map(|room| {
                            room.objects
                                .iter()
                                .position(|o| {
                                    f.objects.iter().any(|d| d.id == o.id && d.kind == kind)
                                })
                                .map(|slot| (room.at, slot as u8))
                        })
                    };
                    let target = if n == 7 { Kind::Shrine } else { Kind::Gate };
                    let (Some(writ), Some(destination)) = (site(Kind::BookPage), site(target))
                    else {
                        continue;
                    };
                    start = Some(game.clone());
                    for (at, slot) in [writ, destination] {
                        let run = dungeon(&game);
                        for direction in route(&run.rooms, run.rooms[run.position].at, at) {
                            game.apply(&book, Command::Walk(direction)).unwrap();
                            if dungeon(&game).encounter.is_some() {
                                continue 'seed;
                            }
                        }
                        if (at, slot) == writ {
                            game.apply(&book, Command::Interact(slot, Verb::Read))
                                .unwrap();
                            game.apply(&book, Command::Interact(slot, Verb::Take))
                                .unwrap();
                        }
                    }
                    let action = if n == 7 {
                        Command::Parley
                    } else {
                        Command::Interact(destination.1, Verb::Unlock)
                    };
                    let Ok(result) = game.apply(&book, action) else {
                        continue;
                    };
                    events = result;
                }
            }
            assert!(game.valid_world(&book));
            snapshots.push(serde_json::json!([
                game,
                events,
                n,
                start.as_ref().unwrap_or(&game)
            ]));
            break;
        }
    }
    assert_eq!(snapshots.len(), 9);
    std::fs::write(
        "v14.json",
        serde_json::to_vec(&serde_json::json!([book, snapshots])).unwrap(),
    )
    .unwrap();
}
