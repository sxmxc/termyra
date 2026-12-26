use engine::{adventure::*, combat::*, creation::Draft};
use std::collections::BTreeSet;
const ROOT: &str = "../../content";

fn setup() -> (Book, Hero) {
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(ROOT, data).unwrap();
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

fn run(g: &Game) -> &Expedition {
    let Context::Dungeon(run) = &g.context else {
        panic!("missing expedition")
    };
    run
}

#[test]
fn every_destination_is_replayable_without_a_quest() {
    let (book, hero) = setup();
    for family in &book.families {
        let mut shapes = BTreeSet::new();
        let mut quiet = false;
        let mut populated = false;
        let mut changed_routes = false;
        let mut changed_warning = false;
        let mut changed_access = false;
        // Compare decisions without using names, coordinates or prose.
        let choices = |r: &Expedition| {
            (
                r.neighbors(0).len() > 1,
                r.groups.iter().any(|g| r.visible(0, g.location)),
                r.paths.iter().any(|p| p.barrier == Barrier::Locked),
            )
        };
        for seed in 0..80 {
            let mut game = Game::new(hero.clone(), seed, &book);
            let board = game.board().unwrap().to_vec();
            let site = game
                .destinations(&book)
                .into_iter()
                .find(|e| e.spec.family == family.id)
                .unwrap();
            assert!(!site.spec.has_quest());
            assert_eq!(site.spec.bounty, 0);
            game.apply(&book, Command::Depart(site.id)).unwrap();
            assert!(game.valid_world(&book), "{} {seed}", family.id);
            let r = run(&game);
            let first = r.spec.generated().unwrap().seed;
            let initial = choices(r);
            quiet |= r.groups.is_empty();
            populated |= !r.groups.is_empty();
            shapes.insert((r.rooms.len(), r.paths.len(), r.groups.len()));
            assert!(game.route(&book).is_none());
            let mut resumed: Game =
                serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
            assert!(resumed.apply(&book, Command::Engage(90)).is_err());
            assert_eq!(resumed, game);
            let first_step = run(&game)
                .passages(0)
                .into_iter()
                .find(|p| p.barrier == Barrier::Open)
                .unwrap();
            for cmd in [
                Command::Wait,
                Command::Walk(first_step.dir),
                Command::Abandon,
            ] {
                if run(&game).encounter.is_some() {
                    break;
                }
                resumed.apply(&book, cmd.clone()).unwrap();
                game.apply(&book, cmd).unwrap();
                assert_eq!(game, resumed);
            }
            if game.context != Context::Home {
                continue;
            }
            assert_eq!(game.board().unwrap(), board);
            assert_eq!(game.record.receipt.as_ref().unwrap().bounty, 0);
            game.apply(&book, Command::Depart(site.id)).unwrap();
            assert_ne!(run(&game).spec.generated().unwrap().seed, first);
            let again = choices(run(&game));
            changed_routes |= initial.0 != again.0;
            changed_warning |= initial.1 != again.1;
            changed_access |= initial.2 != again.2;
        }
        assert!(quiet && populated && shapes.len() >= 8, "{}", family.id);
        assert!(
            changed_routes,
            "{} never changed entry branching",
            family.id
        );
        assert!(
            changed_warning,
            "{} never changed nearby activity",
            family.id
        );
        if family.exploration.gate > 0 {
            assert!(changed_access, "{} never changed gate access", family.id);
        }
    }
}

#[test]
fn one_position_two_choices_and_no_credit_for_rival_victory() {
    use Direction::*;
    let (mut b, mut h) = setup();
    h.level = 6;
    let f = b.families.iter_mut().find(|f| f.id == "mine").unwrap();
    // Hold ground at a blind end. No special command is needed to draw the patrol.
    let p = f
        .populations
        .iter_mut()
        .find(|p| p.leads.iter().any(|id| id == "rat"))
        .unwrap();
    p.radius = 0;
    let mut g = (0..100)
        .find_map(|seed| {
            let mut g = Game::new(h.clone(), seed, &b);
            let e = g
                .destinations(&b)
                .into_iter()
                .find(|e| e.spec.family == "mine" && e.spec.size >= 7)?;
            g.apply(&b, Command::Depart(e.id)).unwrap();
            Some(g)
        })
        .unwrap();
    let Context::Dungeon(r) = &mut g.context else {
        unreachable!()
    };
    r.position = 2;
    r.groups.clear();
    for (i, room) in r.rooms.iter_mut().enumerate() {
        room.at = if i == 6 {
            Place(4, 1)
        } else {
            Place(i as i16, 0)
        };
        room.objects.clear();
        room.visited = true;
    }
    r.paths = [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [4, 6]]
        .map(|ends| Connection {
            ends,
            barrier: Barrier::Open,
            visible: ends[1] != 6,
            audible: true,
        })
        .to_vec();
    r.place_group(&b, 1, "driller").unwrap();
    r.place_group(&b, 5, "rat").unwrap();
    g.apply(&b, Command::Wait).unwrap();
    assert!(run(&g).groups[0].attention.unwrap().pursuing);
    let mut stay = g.clone();
    stay.apply(&b, Command::Wait).unwrap();
    assert_eq!(run(&stay).groups[0].location, 2);
    stay.apply(&b, Command::Wait).unwrap();
    assert_eq!(run(&stay).engaged, Some(0));
    for dir in [East, East, South] {
        g.apply(&b, Command::Walk(dir)).unwrap();
    }
    assert_eq!(run(&g).groups[0].location, 4);
    assert!(!run(&g).secured(1));
    let mut resumed: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    let earned = run(&g).earned;
    for _ in 0..100 {
        for game in [&mut g, &mut resumed] {
            game.apply(&b, Command::Wait).unwrap();
        }
        assert_eq!(g, resumed);
        if run(&g).groups.iter().any(|group| !group.present()) {
            break;
        }
    }
    assert!(
        run(&g)
            .groups
            .iter()
            .any(|group| group.resolution == GroupResolution::Defeated)
    );
    assert!(!run(&g).secured(1) && !run(&g).secured(5));
    assert_eq!(run(&g).earned, earned);
    assert_eq!(run(&g).battles, 0);
    assert!(g.route(&b).is_none());
}

#[test]
fn closing_the_link_stops_the_approach_and_reopening_does_not_pay_twice() {
    let (b, h) = setup();
    let (mut game, room, slot, to) = (0..200)
        .find_map(|seed| {
            let mut g = Game::new(h.clone(), seed, &b);
            let id = g
                .destinations(&b)
                .iter()
                .find(|e| e.spec.family == "mine")?
                .id;
            g.apply(&b, Command::Depart(id)).unwrap();
            let (room, slot, to) = run(&g).rooms.iter().enumerate().find_map(|(i, r)| {
                let (n, o) = r
                    .objects
                    .iter()
                    .enumerate()
                    .find(|(_, o)| o.locked && o.passage_to.is_some())?;
                Some((i, n as u8, o.passage_to?))
            })?;
            Some((g, room, slot, to))
        })
        .unwrap();
    let Context::Dungeon(r) = &mut game.context else {
        unreachable!()
    };
    r.groups.clear();
    r.position = room;
    r.rooms[room].visited = true;
    r.keys.push(
        r.rooms[room].objects[usize::from(slot)]
            .requires
            .clone()
            .unwrap(),
    );
    r.paths
        .iter_mut()
        .find(|p| p.other(room) == Some(to))
        .unwrap()
        .visible = true;
    r.place_group(&b, to, "clicker").unwrap();
    assert!(!r.visible(room, to));
    game.apply(&b, Command::Interact(slot, Verb::Unlock))
        .unwrap();
    assert!(run(&game).groups[0].attention.is_some());
    let after_unlock = run(&game).earned;
    game.apply(&b, Command::Interact(slot, Verb::Close))
        .unwrap();
    assert!(!run(&game).neighbors(to).contains(&room));
    assert!(!run(&game).visible(room, to));
    for _ in 0..6 {
        game.apply(&b, Command::Wait).unwrap();
    }
    assert_eq!(run(&game).groups[0].location, to);
    assert!(run(&game).groups[0].attention.is_none());
    let mut resumed: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
    for command in [Command::Interact(slot, Verb::Open), Command::Wait] {
        resumed.apply(&b, command.clone()).unwrap();
        game.apply(&b, command).unwrap();
        assert_eq!(game, resumed);
    }
    assert_eq!(run(&game).groups[0].location, room);
    assert_eq!(run(&game).earned, after_unlock);
    assert!(run(&game).encounter.is_none());
    game.apply(&b, Command::Wait).unwrap();
    assert_eq!(run(&game).engaged, Some(0));
}

#[test]
fn a_quiet_round_trip_keeps_the_board_and_ends_the_instance() {
    let (book, hero) = setup();
    let mut returned = BTreeSet::new();
    for seed in 0..200 {
        let home = Game::new(hero.clone(), seed, &book);
        for site in home.destinations(&book) {
            if returned.contains(&site.spec.family) {
                continue;
            }
            let mut g = home.clone();
            g.apply(&book, Command::Depart(site.id)).unwrap();
            if !run(&g).groups.is_empty() {
                continue;
            }
            let d = run(&g)
                .passages(0)
                .into_iter()
                .find(|p| p.barrier == Barrier::Open)
                .unwrap()
                .dir;
            g.apply(&book, Command::Walk(d)).unwrap();
            let before = g.clone();
            assert!(g.apply(&book, Command::Extract).is_err());
            assert_eq!(before, g);
            let back = run(&g)
                .passages(run(&g).position)
                .iter()
                .find(|p| run(&g).rooms[run(&g).position].at.step(p.dir) == Place(0, 0))
                .unwrap()
                .dir;
            g.apply(&book, Command::Walk(back)).unwrap();
            g.apply(&book, Command::Extract).unwrap();
            assert_eq!(g.context, Context::Home);
            assert_eq!(g.gold, home.gold);
            assert_eq!(g.board(), home.board());
            assert_eq!(g.inventory, home.inventory);
            assert!(!g.record.receipt.as_ref().unwrap().lost);
            returned.insert(site.spec.family);
        }
        if returned.len() == book.families.len() {
            break;
        }
    }
    assert_eq!(returned.len(), book.families.len());
}

#[test]
fn quest_sites_do_not_reroll_the_occupied_map() {
    let (book, hero) = setup();
    let mut compared = BTreeSet::new();
    for seed in 0..60 {
        let home = Game::new(hero.clone(), seed, &book);
        for entry in home.board().unwrap() {
            if entry.spec.goal == Goal::Explore || compared.contains(&entry.spec.family) {
                continue;
            }
            let mut g = home.clone();
            g.apply(&book, Command::Depart(entry.id)).unwrap();
            let r = run(&g);
            let coords: Vec<_> = r.rooms.iter().map(|q| q.at).collect();
            let mut free = entry.spec.clone();
            free.source = None;
            free.incident.clear();
            free.setting.clear();
            free.bounty = 0;
            free.targets.clear();
            free.goal = Goal::Explore;
            let plain = construct(&book, &free, &coords).unwrap();
            if !plain.iter().any(|r| {
                r.enemy
                    .as_deref()
                    .is_some_and(|e| Some(e) != free.boss(&book))
            }) {
                continue;
            }
            assert_eq!(
                r.paths,
                connections(&plain, free.definition(&book)).unwrap()
            );
            for (i, plan) in plain.iter().enumerate() {
                assert_eq!(plan.enemy.as_deref(), r.enemy(i));
                assert_eq!(plan.archetype, r.rooms[i].archetype);
                assert_eq!(plan.gold, r.rooms[i].gold);
                assert_eq!(plan.tonic, r.rooms[i].tonic);
            }
            assert!(
                r.rooms
                    .iter()
                    .flat_map(|r| &r.objects)
                    .filter_map(|o| o.state.as_ref())
                    .any(|s| entry.spec.targets.contains(&s.key))
            );
            compared.insert(free.family);
        }
    }
    assert_eq!(compared.len(), book.families.len());
}
