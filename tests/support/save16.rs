// Compiled only in the archived Alpha.2 workspace.
#[test]
fn write_v16_upgrade_case() {
    let (book, hero) = setup();
    let mut snapshots = vec![];
    for n in 1_u64..=9 {
        'seed: for seed in 0..512 {
            let mut game = Game::new(hero.clone(), seed, &book);
            game.initialize_company(&book, engine::CharacterId(n.try_into().unwrap()))
                .unwrap();
            let mut start = None;
            let events = match n {
                1 => game.apply(&book, Command::Talk(2)).unwrap(),
                2 => {
                    let Some(id) = game
                        .board()
                        .unwrap()
                        .iter()
                        .find(|e| {
                            e.spec
                                .quest
                                .as_ref()
                                .is_some_and(|q| q.goal == Goal::Negotiate)
                        })
                        .map(|e| e.id)
                    else {
                        continue;
                    };
                    game.apply(&book, Command::Depart(id)).unwrap()
                }
                3 | 4 => {
                    let mut events = game.apply(&book, Command::Depart(0)).unwrap();
                    let Context::Dungeon(run) = &mut game.context else {
                        unreachable!()
                    };
                    let Some(index) = run.groups.iter().position(|g| !g.guardian) else {
                        continue;
                    };
                    if n == 3 {
                        run.groups[index].location = 0;
                        run.groups[index].attitude = Attitude::Hostile;
                        start = Some(game.clone());
                        events.extend(game.apply(&book, Command::Engage(index)).unwrap());
                    } else {
                        enter_guard(&mut game, &book);
                        start = Some(game.clone());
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
                    events
                }
                5 => {
                    let id = book
                        .adventures
                        .iter()
                        .find(|a| a.available(&game, &book))
                        .unwrap()
                        .id;
                    game.apply(&book, Command::Story(id)).unwrap()
                }
                6 => {
                    game.story.quests.insert(31, None);
                    let id = game
                        .postings(&book)
                        .into_iter()
                        .find(|o| o.spec.quest.as_ref().is_some_and(|q| q.source == Some(5)))
                        .unwrap()
                        .id;
                    game.apply(&book, Command::Depart(id)).unwrap()
                }
                7 | 8 => {
                    let Some(id) = game
                        .board()
                        .unwrap()
                        .iter()
                        .find(|e| {
                            e.spec
                                .quest
                                .as_ref()
                                .is_some_and(|q| q.goal == Goal::Investigate)
                        })
                        .map(|e| e.id)
                    else {
                        continue;
                    };
                    game.apply(&book, Command::Depart(id)).unwrap();
                    start = Some(game.clone());
                    let mut events = vec![];
                    for verb in [Verb::Talk, Verb::Investigate] {
                        let r = dungeon(&game);
                        let (at, slot) = r
                            .rooms
                            .iter()
                            .find_map(|room| {
                                room.objects
                                    .iter()
                                    .position(|o| {
                                        o.state.as_ref().is_some_and(|s| {
                                            if verb == Verb::Talk {
                                                s.knows
                                            } else {
                                                s.proven.is_some()
                                            }
                                        })
                                    })
                                    .map(|n| (room.at, n))
                            })
                            .unwrap();
                        for step in route(r, r.rooms[r.position].at, at) {
                            game.apply(&book, Command::Walk(step)).unwrap();
                            if dungeon(&game).encounter.is_some() {
                                continue 'seed;
                            }
                        }
                        events = game
                            .apply(&book, Command::Interact(slot as u8, verb))
                            .unwrap();
                    }
                    assert!(dungeon(&game).quest_complete());
                    if n == 8 {
                        start = None;
                        game.apply(&book, Command::Extract).unwrap()
                    } else {
                        events
                    }
                }
                _ => {
                    let offer = game.destinations(&book)[0].id;
                    game.apply(&book, Command::Depart(offer)).unwrap();
                    start = Some(game.clone());
                    let r = dungeon(&game);
                    let Some(dir) = r
                        .passages(0)
                        .into_iter()
                        .find(|e| e.barrier == Barrier::Open)
                        .map(|e| e.dir)
                    else {
                        continue;
                    };
                    game.apply(&book, Command::Walk(dir)).unwrap();
                    if dungeon(&game).encounter.is_some() {
                        continue;
                    }
                    let r = dungeon(&game);
                    let mut events = vec![];
                    for dir in route(r, r.rooms[r.position].at, r.rooms[0].at) {
                        events = game.apply(&book, Command::Walk(dir)).unwrap();
                        if dungeon(&game).encounter.is_some() {
                            continue 'seed;
                        }
                    }
                    events
                }
            };
            if !game.valid_world(&book) {
                continue;
            }
            snapshots.push(serde_json::json!([
                game,
                events,
                n,
                start.as_ref().unwrap_or(&game)
            ]));
            break;
        }
        assert_eq!(snapshots.len(), n as usize);
    }
    std::fs::write(
        "v16.json",
        serde_json::to_vec(&serde_json::json!([book, snapshots])).unwrap(),
    )
    .unwrap();
}
