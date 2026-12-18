use engine::{adventure::*, combat::*, creation::Draft};
use std::collections::{BTreeSet, VecDeque};
const ROOT: &str = "../../content";

fn setup() -> (Book, Hero) {
    let creation = game_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = game_content::load_play(ROOT, data).unwrap();
    let race = &data.races[0].id;
    let class = &book.classes[0];
    let player = data
        .review(Draft {
            name: "Sable".into(),
            pronouns: None,
            build: data.recommend(race, &class.id, None).unwrap(),
        })
        .unwrap();
    let hero = Hero::initialize(
        player.actor(),
        player.grants(),
        player.level(),
        class,
        &book.gear,
    )
    .unwrap();
    (book, hero)
}
fn dungeon(game: &Game) -> &Expedition {
    let Context::Dungeon(run) = &game.context else {
        panic!("expected active expedition")
    };
    run
}
fn rejected(game: &mut Game, book: &Book, cmd: Command) {
    let before = game.clone();
    assert!(game.apply(book, cmd).is_err());
    assert_eq!(*game, before)
}
fn route(rooms: &[Room], from: Place, to: Place) -> Vec<Direction> {
    use Direction::*;
    let mut queue = VecDeque::from([(from, vec![])]);
    let mut seen = BTreeSet::from([from]);
    while let Some((at, steps)) = queue.pop_front() {
        if at == to {
            return steps;
        }
        for d in [North, South, East, West] {
            let p = at.step(d);
            if rooms
                .iter()
                .find(|r| r.at == at)
                .unwrap()
                .links
                .as_ref()
                .unwrap()
                .iter()
                .any(|l| l.dir == d && l.barrier == Barrier::Open)
                && seen.insert(p)
            {
                let mut path = steps.clone();
                path.push(d);
                queue.push_back((p, path))
            }
        }
    }
    panic!("unreachable")
}
#[test]
fn generate_and_reconstruct() {
    let (book, hero) = setup();
    let mut layouts = BTreeSet::new();
    for seed in 0..256 {
        let mut game = Game::new("inn".into(), hero.clone(), seed, &book);
        game.apply(&book, Command::Depart((seed % 4) as u32))
            .unwrap();
        let run = dungeon(&game);
        let places: Vec<_> = run.rooms.iter().map(|r| r.at).collect();
        assert_eq!(construct(&book, &run.spec, &places).unwrap(), run.rooms);
        assert_eq!(
            run.rooms
                .iter()
                .filter(|r| r.enemy.as_deref() == Some(run.spec.boss(&book)))
                .count(),
            1
        );
        let n = places.len();
        assert_eq!(
            run.rooms[0]
                .links
                .as_ref()
                .unwrap()
                .iter()
                .filter(|l| l.barrier == Barrier::Hidden)
                .count(),
            1
        );
        assert_eq!(
            run.rooms[1]
                .links
                .as_ref()
                .unwrap()
                .iter()
                .filter(|l| l.barrier == Barrier::Locked)
                .count(),
            1
        );
        for (i, p) in places.iter().enumerate() {
            for link in run.passages(i) {
                let j = places.iter().position(|x| *x == p.step(link.dir)).unwrap();
                assert!(
                    run.passages(j)
                        .iter()
                        .any(|r| places[j].step(r.dir) == *p && r.barrier == link.barrier)
                );
            }
            if i == n - 3 || i == n - 2 {
                assert_eq!(run.passages(i).len(), 1);
                continue;
            }
            route(&run.rooms, places[0], *p);
        }
        let mut invalid = places.clone();
        invalid[1] = places[0];
        assert!(construct(&book, &run.spec, &invalid).is_err());
        invalid[1] = Place(8, 8);
        assert!(construct(&book, &run.spec, &invalid).is_err());
        layouts.insert(places);
    }
    assert!(layouts.len() > 100);
}
#[test]
fn every_kit_enters_combat() {
    let creation = game_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = game_content::load_play(ROOT, data).unwrap();
    for c in &data.classes {
        let class = book.classes.iter().find(|d| d.id == c.id).unwrap();
        for kit in &c.starting_packages {
            let mut build = data.recommend(&data.races[0].id, &c.id, None).unwrap();
            build.package = kit.clone();
            let player = data
                .review(Draft {
                    name: "Sable".into(),
                    pronouns: None,
                    build,
                })
                .unwrap();
            let hero =
                Hero::initialize(player.actor(), player.grants(), 1, class, &book.gear).unwrap();
            assert_eq!(
                hero.hp,
                class.hit_die as i16 + engine::modifier(player.actor().attributes[2])
            );
            let mut game = Game::new("inn".into(), hero, 13, &book);
            game.hero.points = class.capacity;
            game.apply(&book, Command::Rest).unwrap();
            assert_eq!(
                game.hero.points,
                match class.resource {
                    Resource::Rage | Resource::Conviction => 0,
                    _ => class.capacity,
                }
            );
            game.apply(&book, Command::Depart(0)).unwrap();
            let rooms = &dungeon(&game).rooms;
            let dir = route(rooms, rooms[0].at, rooms[1].at)[0];
            game.apply(&book, Command::Walk(dir)).unwrap();
            assert!(game.hero.hp > 0, "{kit} opening {:?}", game.hero);
            assert!(dungeon(&game).battle.is_some());
            if game.hero.points < class.cost {
                rejected(&mut game, &book, Command::Fight(Action::Ability));
                game.apply(&book, Command::Fight(Action::Defend)).unwrap();
            }
            game.apply(&book, Command::Fight(Action::Ability)).unwrap();
        }
    }
}
#[test]
fn manual_turns_resume_and_settle_once() {
    let (book, hero) = setup();
    let mut wins = 0;
    let mut deaths = 0;
    let mut rescues = 0;
    for seed in 0..64 {
        let mut game = Game::new("inn".into(), hero.clone(), seed, &book);
        rejected(&mut game, &book, Command::Depart(4));
        game.apply(&book, Command::Depart(0)).unwrap();
        rejected(&mut game, &book, Command::Extract);
        let rooms = &dungeon(&game).rooms;
        let mut path = route(rooms, rooms[0].at, rooms[1].at);
        path.extend(route(rooms, rooms[1].at, rooms.last().unwrap().at));
        for dir in path {
            game.apply(&book, Command::Walk(dir)).unwrap();
            while game.hero.hp > 0 && dungeon(&game).battle.is_some() {
                rejected(&mut game, &book, Command::Extract);
                rejected(&mut game, &book, Command::Take);
                let mut resumed: Game =
                    serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
                let battle = dungeon(&game).battle.as_ref().unwrap();
                let enemy = book.enemies.iter().find(|e| e.id == battle.enemy).unwrap();
                let action = if battle.charging(enemy) {
                    Action::Defend
                } else if game.hero.points > 0 {
                    Action::Ability
                } else {
                    Action::Attack
                };
                let cmd = Command::Fight(action);
                let events = game.apply(&book, cmd).unwrap();
                assert_eq!(events, resumed.apply(&book, cmd).unwrap());
                assert_eq!(game, resumed);
                if action == Action::Defend {
                    assert!(matches!(
                        &events[0],
                        Event::Fought(Turn {
                            enemy: Some(Strike { damage: 0, .. }),
                            ..
                        })
                    ));
                }
            }
            if game.hero.hp == 0 {
                break;
            }
            if dungeon(&game).rooms[dungeon(&game).position].gold > 0 {
                game.apply(&book, Command::Take).unwrap();
                rejected(&mut game, &book, Command::Take);
            }
        }
        if game.hero.hp == 0 {
            rejected(&mut game, &book, Command::Fight(Action::Attack));
            for _ in 0..5 {
                game.apply(&book, Command::DeathSave).unwrap();
                if !matches!(game.context, Context::Dungeon(_)) {
                    break;
                }
            }
            match game.context {
                Context::Fallen => {
                    deaths += 1;
                    rejected(&mut game, &book, Command::Rest)
                }
                Context::Home => rescues += 1,
                _ => panic!(),
            }
            assert_eq!(game.gold, 0);
        } else {
            assert!(dungeon(&game).boss_defeated);
            game.apply(&book, Command::Extract).unwrap();
            assert!(game.gold > 10 && game.xp == 50);
            rejected(&mut game, &book, Command::Extract);
            game.apply(&book, Command::Rest).unwrap();
            game.apply(&book, Command::Depart(game.board().unwrap()[1].id))
                .unwrap();
            wins += 1;
        }
    }
    assert!(
        wins > 0 && deaths > 0 && rescues > 0,
        "{wins} {deaths} {rescues}"
    );
}

#[test]
fn quick_tonic_survives_reconnect_without_an_extra_turn() {
    let (book, mut hero) = setup();
    hero.hp = hero.max_hp;
    let mut game = Game::new("inn".into(), hero, 13, &book);
    let tonic = book.tonics.iter().min_by_key(|t| t.healing).unwrap();
    game.pack = vec![tonic.id.clone(); 2];
    game.apply(&book, Command::Depart(0)).unwrap();
    let rooms = &dungeon(&game).rooms;
    let dir = route(rooms, rooms[0].at, rooms[1].at)[0];
    game.apply(&book, Command::Walk(dir)).unwrap();
    game.hero.hp = 1;
    let time = game.seconds;
    let mut old = serde_json::to_value(&game).unwrap();
    old["version"] = 1.into();
    old.as_object_mut().unwrap().remove("board");
    old["context"]["Dungeon"]["battle"]
        .as_object_mut()
        .unwrap()
        .remove("quick_spent");
    let mut resumed: Game = serde_json::from_value(old).unwrap();
    assert_eq!(game, resumed);
    resumed.apply(&book, Command::Drink).unwrap();
    assert_eq!(resumed.hero.hp, 1 + i16::from(tonic.healing));
    assert_eq!(resumed.pack.len(), 1);
    assert_eq!(resumed.seconds, time);
    assert_eq!(dungeon(&resumed).battle.as_ref().unwrap().round, 1);
    let mut saved: Game = serde_json::from_slice(&serde_json::to_vec(&resumed).unwrap()).unwrap();
    rejected(&mut saved, &book, Command::Drink);
    saved.apply(&book, Command::Fight(Action::Defend)).unwrap();
    assert!(!dungeon(&saved).battle.as_ref().unwrap().quick_spent);
    assert_eq!(saved.seconds, time + 6);
}

#[test]
fn private_board_compatibility_and_non_mutating_reads() {
    let (mut book, hero) = setup();
    let original = Game::new("tin_bell".into(), hero.clone(), 42, &book);
    let mut old = serde_json::to_value(&original).unwrap();
    old["version"] = 1.into();
    old.as_object_mut().unwrap().remove("board");
    old["context"] = serde_json::json!({"Tavern":original.board().unwrap().iter().map(|e|&e.spec).collect::<Vec<_>>()});
    book.release.board_tiers = None;
    let mut game: Game = serde_json::from_value(old).unwrap();
    assert_eq!(game, original);
    assert_eq!(game, Game::new("tin_bell".into(), hero.clone(), 42, &book));
    for _ in 0..5 {
        assert_eq!(game.board(), original.board());
    }
    assert_eq!(game, original);
    game.apply(&book, Command::Rest).unwrap();
    assert_eq!(game.board(), original.board());
    assert_eq!(game.seconds, u64::from(Game::REST_SECONDS));
    rejected(&mut game, &book, Command::Depart(99));
    book.release.board_tiers = Some(vec![2, 0, 1, 0, 3, 2]);
    let game = Game::new("tin_bell".into(), hero, 91, &book);
    let last = game.board().unwrap()[5].clone();
    let mut saved = serde_json::to_value(game).unwrap();
    saved["board"]["entries"].as_array_mut().unwrap().reverse();
    let mut game: Game = serde_json::from_value(saved).unwrap();
    game.apply(&book, Command::Depart(last.id)).unwrap();
    assert_eq!(dungeon(&game).spec, last.spec);
    assert!(game.board().is_none());
    rejected(&mut game, &book, Command::Depart(last.id));
}

#[test]
fn discover_backtrack_and_unlock_once() {
    use Verb::*;
    let (book, hero) = setup();
    let mut coverage = BTreeSet::new();
    for seed in 0..128 {
        let mut game = Game::new("inn".into(), hero.clone(), seed, &book);
        let offers = game.board().unwrap();
        assert_eq!(
            offers
                .iter()
                .map(|e| &e.spec.name)
                .collect::<BTreeSet<_>>()
                .len(),
            4
        );
        let id = (seed % 4) as u32;
        game.apply(&book, Command::Depart(id)).unwrap();
        let run = dungeon(&game);
        let spec = &run.spec;
        coverage.insert((
            spec.family.clone(),
            spec.threat,
            match spec.size {
                5..=8 => 0,
                9..=14 => 1,
                15..=22 => 2,
                _ => panic!(),
            },
        ));
        if seed < 4 {
            println!(
                "Seed {seed} / {id} · {} · {} rooms · threat {} · {} · {}g",
                spec.name,
                spec.size,
                spec.threat,
                spec.boss(&book),
                spec.bounty
            )
        }
        let hidden = run
            .passages(0)
            .into_iter()
            .find(|p| p.barrier == Barrier::Hidden)
            .unwrap()
            .dir;
        rejected(&mut game, &book, Command::Walk(hidden));
        rejected(&mut game, &book, Command::Interact(0, Take));
        for verb in [Examine, Read, Take] {
            game.apply(&book, Command::Interact(0, verb)).unwrap();
            rejected(&mut game, &book, Command::Interact(0, verb));
        }
        let mut resumed: Game =
            serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
        let search = Command::Interact(1, Search);
        assert_eq!(
            game.apply(&book, search).unwrap(),
            resumed.apply(&book, search).unwrap()
        );
        assert_eq!(game, resumed);
        rejected(&mut game, &book, search);
        if !dungeon(&game).can_walk(hidden) {
            game.apply(&book, Command::Interact(1, Pull)).unwrap();
        }
        game.apply(&book, Command::Walk(hidden)).unwrap();
        for verb in [Open, Loot, Close, Open] {
            game.apply(&book, Command::Interact(0, verb)).unwrap();
        }
        rejected(&mut game, &book, Command::Interact(0, Loot));
        let back = dungeon(&game).passages(dungeon(&game).position)[0].dir;
        game.apply(&book, Command::Walk(back)).unwrap();
        assert_eq!(dungeon(&game).position, 0);
        let guard = dungeon(&game)
            .passages(0)
            .into_iter()
            .find(|p| p.barrier == Barrier::Open)
            .unwrap()
            .dir;
        game.apply(&book, Command::Walk(guard)).unwrap();
        rejected(&mut game, &book, Command::Interact(0, Unlock));
        while dungeon(&game).battle.is_some() && game.hero.hp > 0 {
            game.apply(&book, Command::Fight(Action::Attack)).unwrap();
        }
        if game.hero.hp > 0 {
            let gate = dungeon(&game)
                .passages(1)
                .into_iter()
                .find(|p| p.barrier == Barrier::Locked)
                .unwrap()
                .dir;
            rejected(&mut game, &book, Command::Walk(gate));
            for slot in 0..2 {
                game.apply(&book, Command::Interact(slot, Unlock)).unwrap();
            }
            game.apply(&book, Command::Interact(1, Examine)).unwrap();
            game.apply(&book, Command::Interact(1, Disarm)).unwrap();
            rejected(&mut game, &book, Command::Interact(1, Disarm));
            if game.hero.hp > 0 {
                game.apply(&book, Command::Walk(gate)).unwrap();
            }
        }
    }
    assert_eq!(coverage.len(), 36);
}

#[test]
fn pinned_legacy_dungeon_preserves_adjacency_and_draws() {
    let (mut book, hero) = setup();
    book.release.version = 1;
    let mut old = serde_json::to_value(book).unwrap();
    old.as_object_mut().unwrap().remove("families");
    old["release"].as_object_mut().unwrap().remove("sizes");
    let book: Book = serde_json::from_value(old).unwrap();
    let mut game = Game::new("tin_bell".into(), hero, 72, &book);
    game.apply(&book, Command::Depart(0)).unwrap();
    let mut save = serde_json::to_value(&game).unwrap();
    let run = &mut save["context"]["Dungeon"];
    for key in ["name", "family"] {
        run["spec"].as_object_mut().unwrap().remove(key);
    }
    run.as_object_mut().unwrap().remove("keys");
    for room in run["rooms"].as_array_mut().unwrap() {
        for key in ["links", "objects", "clue"] {
            room.as_object_mut().unwrap().remove(key);
        }
    }
    for key in ["skills", "attributes"] {
        save["hero"].as_object_mut().unwrap().remove(key);
    }
    let mut resumed: Game = serde_json::from_value(save).unwrap();
    assert_eq!(dungeon(&game).rooms, dungeon(&resumed).rooms);
    let dir = dungeon(&game).passages(0)[0].dir;
    assert_eq!(
        game.apply(&book, Command::Walk(dir)).unwrap(),
        resumed.apply(&book, Command::Walk(dir)).unwrap()
    );
    assert_eq!(game.context, resumed.context);
}

#[test]
fn hidden_traps_have_no_completion_or_action_side_channel() {
    let safe = Object::default();
    let trapped = Object {
        hazard: Some("Needles".into()),
        ..Default::default()
    };
    assert_eq!(
        trapped.actions(Kind::Chest, &[]),
        safe.actions(Kind::Chest, &[])
    );
    assert!(!trapped.actions(Kind::Chest, &[]).contains(&Verb::Disarm));
}
