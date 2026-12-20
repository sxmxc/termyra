use engine::{adventure::*, combat::*, creation::Draft};
use std::collections::{BTreeSet, VecDeque};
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
    route_avoiding(rooms, from, to, None)
}
fn route_avoiding(
    rooms: &[Room],
    from: Place,
    to: Place,
    blocked: Option<Place>,
) -> Vec<Direction> {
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
                && Some(p) != blocked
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
    let mut variants = BTreeSet::new();
    let mut examples = BTreeSet::new();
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
        let boss = run
            .rooms
            .iter()
            .find(|r| r.enemy.as_deref() == Some(run.spec.boss(&book)))
            .unwrap();
        let length = route(&run.rooms, places[0], boss.at).len();
        assert!(length >= 3.max(places.len() / 2));
        let f = run.spec.definition(&book).unwrap();
        let mut hidden = 0;
        let mut locked = 0;
        let mut edges = 0;
        for r in &run.rooms {
            let links = r.links.as_ref().unwrap();
            edges += links.len();
            for o in &r.objects {
                let d = f.objects.iter().find(|d| d.id == o.id).unwrap();
                if d.kind == Kind::Gate || d.kind == Kind::Lever {
                    let barrier = if d.kind == Kind::Gate {
                        locked += 1;
                        Barrier::Locked
                    } else {
                        hidden += 1;
                        Barrier::Hidden
                    };
                    assert!(links.iter().any(|l| l.barrier == barrier))
                }
                if o.locked {
                    let key = run
                        .rooms
                        .iter()
                        .find(|room| {
                            room.objects
                                .iter()
                                .any(|item| item.key.is_some() && item.key == o.requires)
                        })
                        .unwrap();
                    route(&run.rooms, places[0], key.at);
                }
                if o.reward > 0
                    && r.enemy.is_none()
                    && r.at.0.abs() + r.at.1.abs() <= 1
                    && links.iter().any(|l| l.barrier == Barrier::Open)
                    && route(&run.rooms, places[0], r.at).len() == 1
                {
                    assert!(o.hazard.is_some());
                }
            }
        }
        assert_eq!(run.rooms[0].gold, 0);
        assert!(run.rooms[0].tonic.is_none());
        let loops = edges / 2 + 1 - places.len();
        variants.insert((
            hidden,
            locked,
            loops > 0,
            run.passages(0).len(),
            run.rooms[1].enemy.is_some(),
        ));
        if examples.insert(f.id.clone()) {
            println!(
                "seed {seed} offer {} {} · {} rooms · distance {length} · {loops} loops · {locked} locks · {hidden} secrets",
                seed % 4,
                run.spec.name,
                places.len()
            );
        }
        for (i, p) in places.iter().enumerate() {
            for link in run.passages(i) {
                let j = places.iter().position(|x| *x == p.step(link.dir)).unwrap();
                assert!(
                    run.passages(j)
                        .iter()
                        .any(|r| places[j].step(r.dir) == *p && r.barrier == link.barrier)
                );
            }
            if run.passages(i).iter().all(|l| l.barrier != Barrier::Open) {
                assert_eq!(run.passages(i).len(), 1);
                continue;
            }
            assert!(route(&run.rooms, places[0], *p).len() <= length);
        }
        let mut invalid = places.clone();
        invalid[1] = places[0];
        assert!(construct(&book, &run.spec, &invalid).is_err());
        invalid[1] = Place(8, 8);
        assert!(construct(&book, &run.spec, &invalid).is_err());
        layouts.insert(places);
    }
    assert!(layouts.len() > 100);
    println!("{} distinct opening/branch combinations", variants.len());
    for b in [true, false] {
        assert!(variants.iter().any(|v| v.2 == b));
        assert!(variants.iter().any(|v| v.4 == b));
        assert!(variants.iter().any(|v| (v.0 > 0) == b));
        assert!(variants.iter().any(|v| (v.1 > 0) == b))
    }
    assert!(variants.iter().any(|v| v.3 >= 3));
}
fn enter_guard(game: &mut Game, book: &Book) {
    let run = dungeon(game);
    let goal = run
        .rooms
        .iter()
        .find(|r| r.enemy.is_some() && r.enemy.as_deref() != Some(run.spec.boss(book)))
        .unwrap();
    for d in route(&run.rooms, run.rooms[0].at, goal.at) {
        game.apply(book, Command::Walk(d)).unwrap();
        if dungeon(game).battle.is_some() || dungeon(game).encounter.is_some() {
            return;
        }
    }
    panic!("missing guard")
}
#[test]
fn every_kit_enters_combat() {
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(ROOT, data).unwrap();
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
            let ids = player
                .grants()
                .iter()
                .map(|g| g.item.clone())
                .collect::<Vec<_>>();
            game.initialize_inventory(&book, &ids, player.actor())
                .unwrap();
            assert!(game.load(&book).unwrap() <= 36);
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
            enter_guard(&mut game, &book);
            assert!(game.hero.hp > 0, "{kit} opening {:?}", game.hero);
            let b = dungeon(&game).encounter.as_ref().unwrap();
            let decide = |skill| {
                Command::Decide(Decision {
                    skill,
                    encounter: b.room,
                    targets: if skill == Skill::Defend {
                        [0; 2]
                    } else {
                        [1, 0]
                    },
                })
            };
            let defend = decide(Skill::Defend);
            let cast = decide(Skill::Ability(0));
            if game.hero.points < class.cost {
                rejected(&mut game, &book, cast);
                game.apply(&book, defend).unwrap();
            }
            game.apply(&book, cast).unwrap();
        }
    }
}
#[test]
fn manual_turns_resume_and_settle_once() {
    let (mut book, hero) = setup();
    book.release.version = 3; // Rehearse the pinned pre-tactics settlement path.
    book.enemies
        .iter_mut()
        .filter(|e| book.families.iter().any(|f| f.boss == e.id))
        .for_each(|e| e.charge_every = Some(3));
    let mut wins = 0;
    let mut deaths = 0;
    let mut rescues = 0;
    for seed in 0..64 {
        let mut game = Game::new("inn".into(), hero.clone(), seed, &book);
        rejected(&mut game, &book, Command::Depart(4));
        game.apply(&book, Command::Depart(0)).unwrap();
        rejected(&mut game, &book, Command::Extract);
        let rooms = &dungeon(&game).rooms;
        let boss = rooms
            .iter()
            .find(|r| r.enemy.as_deref() == Some(dungeon(&game).spec.boss(&book)))
            .unwrap();
        let path = route(rooms, rooms[0].at, boss.at);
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
    let (mut book, mut hero) = setup();
    book.release.version = 3;
    hero.hp = hero.max_hp;
    let mut game = Game::new("inn".into(), hero, 13, &book);
    let tonic = book.tonics.iter().min_by_key(|t| t.healing).unwrap();
    game.pack = vec![tonic.id.clone(); 2];
    game.apply(&book, Command::Depart(0)).unwrap();
    enter_guard(&mut game, &book);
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
    for seed in 0..512 {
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
        let f = spec.definition(&book).unwrap();
        let targets: Vec<_> = run
            .rooms
            .iter()
            .enumerate()
            .flat_map(|(i, r)| {
                r.objects
                    .iter()
                    .enumerate()
                    .map(move |(slot, o)| (i, slot as u8, o.id.clone()))
            })
            .collect();
        for (i, slot, id) in targets {
            // Arrange the hero at each generated feature. Real movement and combat are covered above.
            let def = f.objects.iter().find(|d| d.id == id).unwrap();
            let mut sample = game.clone();
            let Context::Dungeon(active) = &mut sample.context else {
                unreachable!()
            };
            active.position = i;
            let act = |v| Command::Interact(slot, v);
            sample.apply(&book, act(Examine)).unwrap();
            let obj = &dungeon(&sample).rooms[i].objects[slot as usize];
            assert!(!obj.detected);
            rejected(&mut sample, &book, act(Disarm));
            let mut resumed: Game =
                serde_json::from_slice(&serde_json::to_vec(&sample).unwrap()).unwrap();
            let verb = match def.kind {
                Kind::Lever => Pull,
                Kind::Gate => Pick,
                Kind::BookPage => Read,
                Kind::Shrine => {
                    sample.hero.hp -= 1;
                    resumed.hero.hp -= 1;
                    Pray
                }
                Kind::Clue | Kind::Rubble => def.technique.as_ref().unwrap().verb,
                Kind::Chest => Search,
            };
            let events = sample.apply(&book, act(verb)).unwrap();
            assert_eq!(events, resumed.apply(&book, act(verb)).unwrap());
            assert_eq!(sample, resumed);
            rejected(&mut sample, &book, act(verb));
            match def.kind {
                Kind::Chest => {
                    assert!(matches!(
                        &events[0],
                        Event::Interaction(Outcome { check: Some(_), .. })
                    ));
                    if let Some(k) = dungeon(&sample).rooms[i].objects[slot as usize].requires {
                        rejected(&mut sample, &book, act(Unlock));
                        if let Context::Dungeon(r) = &mut sample.context {
                            r.keys.push(k)
                        }
                        sample.apply(&book, act(Unlock)).unwrap();
                    }
                    sample.apply(&book, act(Open)).unwrap();
                    sample.apply(&book, act(Loot)).unwrap();
                    sample.apply(&book, act(Close)).unwrap();
                    sample.apply(&book, act(Open)).unwrap();
                    rejected(&mut sample, &book, act(Loot));
                }
                Kind::BookPage => {
                    let mut all = sample.clone();
                    if let Context::Dungeon(r) = &mut all.context {
                        r.rooms[i].gold = 7
                    }
                    let taken = all.apply(&book, Command::Take).unwrap();
                    assert!(matches!(
                        taken.as_slice(),
                        [Event::Pocketed(_), Event::Taken(7, _)]
                    ));
                    rejected(&mut all, &book, Command::Take);
                    rejected(&mut all, &book, act(Take));
                    sample.apply(&book, act(Take)).unwrap();
                    rejected(&mut sample, &book, act(Take));
                }
                Kind::Lever => {
                    let dir = dungeon(&sample)
                        .passages(i)
                        .into_iter()
                        .find(|p| p.barrier == Barrier::Secret)
                        .unwrap()
                        .dir;
                    sample.apply(&book, Command::Walk(dir)).unwrap();
                    let run = dungeon(&sample);
                    let back = run.passages(run.position)[0].dir;
                    sample.apply(&book, Command::Walk(back)).unwrap();
                    assert_eq!(dungeon(&sample).position, i);
                }
                _ => {}
            }
        }
    }
    assert_eq!(coverage.len(), book.families.len() * 4 * 3);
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

#[test]
fn tactical_catalogue_replays_and_rejects_stale_targets() {
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(ROOT, data).unwrap();
    for c in &book.classes {
        let p = data
            .review(Draft {
                name: "Sable".into(),
                pronouns: None,
                build: data.recommend(&data.races[0].id, &c.id, None).unwrap(),
            })
            .unwrap();
        let hero = Hero::initialize(p.actor(), p.grants(), 1, c, &book.gear).unwrap();
        let mut g = Game::new("inn".into(), hero, 13, &book);
        g.pack = vec!["brine".into(), "rowan".into()];
        g.apply(&book, Command::Depart(0)).unwrap();
        if let Context::Dungeon(r) = &mut g.context {
            r.spec.threat = 2
        }
        enter_guard(&mut g, &book);
        g.hero.points = c.capacity;
        g.hero.hp = g.hero.max_hp - 1;
        let b = dungeon(&g).encounter.as_ref().unwrap();
        assert_eq!(b.pending.front(), Some(&0));
        assert_eq!(b.living().count(), 2);
        let room = b.room;
        let cmd = |skill, targets| {
            Command::Decide(Decision {
                skill,
                targets,
                encounter: room,
            })
        };
        for a in engine::encounter::Choice::list(&g.hero, c, &book, &g.pack).unwrap() {
            let mut game = g.clone();
            rejected(&mut game, &book, cmd(a.skill, [1, 1]));
            rejected(&mut game, &book, cmd(a.skill, [99, 0]));
            let targets = match a.aim {
                Aim::One => [1, 0],
                Aim::Pair => [1, 2],
                _ => [0; 2],
            };
            let action = cmd(a.skill, targets);
            let mut replay: Game =
                serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
            let events = game.apply(&book, action).unwrap();
            assert_eq!(events, replay.apply(&book, action).unwrap());
            if let Event::Combat(_, records) = &events[0]
                && a.cost > 0
            {
                assert_eq!(records[0].3, Fact::Used(a.skill));
                assert_eq!(
                    records[1],
                    Record(b.round, 0, 0, Fact::Points(-i16::from(a.cost)))
                );
                if c.resource == Resource::Focus && !a.quick {
                    let gain = records.iter().position(|r| r.3 == Fact::Points(1)).unwrap();
                    assert_eq!(records[gain].0, b.round);
                    assert!(
                        !records[..gain]
                            .iter()
                            .any(|r| matches!(r.3, Fact::Intent(_)))
                    );
                }
            }
            assert_eq!(game, replay);
            if a.quick {
                let mut saved: Game =
                    serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
                assert!(dungeon(&saved).encounter.as_ref().unwrap().quick_spent);
                rejected(&mut saved, &book, action);
                if let Skill::Drink(n) = a.skill {
                    assert!(!saved.pack.contains(&book.tonics[n as usize].id))
                }
            }
        }
    }
}

#[test]
fn escape_keeps_the_pending_round_and_never_grants_a_second_opening() {
    let (book, hero) = setup();
    let mut outcomes = [false; 2];
    for seed in 1..=64 {
        let mut g = Game::new("inn".into(), hero.clone(), seed, &book);
        g.apply(&book, Command::Depart(0)).unwrap();
        enter_guard(&mut g, &book);
        let r = dungeon(&g);
        let mut before = r.encounter.as_deref().unwrap().clone();
        let at = r.rooms[r.position].at;
        let dir = r
            .passages(before.exit)
            .into_iter()
            .find(|p| r.rooms[before.exit].at.step(p.dir) == at)
            .unwrap()
            .dir;
        let act = |room| {
            Command::Decide(Decision {
                encounter: room,
                skill: Skill::Flee,
                targets: [0, 0],
            })
        };
        rejected(&mut g, &book, act(0));
        let result = g.apply(&book, act(before.room)).unwrap();
        if matches!(result[0], Event::Combat(Some(BattleResult::Escaped), _)) {
            outcomes[0] = true;
            let r = dungeon(&g);
            assert_eq!(r.position, before.exit);
            assert!(r.encounter.is_none());
            assert_eq!(r.escaped[0].foes, before.foes);
            before.pending.pop_front();
            assert_eq!(r.escaped[0].pending, before.pending);
            assert_eq!((g.gold, g.xp), (0, 0));
            g.apply(&book, Command::Walk(dir)).unwrap();
            let b = dungeon(&g).encounter.as_ref().unwrap();
            assert_eq!(before.initiative, b.initiative);
            assert_eq!(b.foes[0].initiative, before.foes[0].initiative);
        } else {
            outcomes[1] = true
        }
        if g.hero.hp > 0 {
            assert_eq!(dungeon(&g).encounter.as_ref().unwrap().round, 2)
        }
        if outcomes == [true, true] {
            return;
        }
    }
    panic!("missing escape outcome")
}

#[test]
fn bell_echoes_wait_for_next_round_and_obey_cap() {
    use engine::{encounter::Encounter, resolution::Stream};
    let (book, hero) = setup();
    let mut g = Game::new("inn".into(), hero, 13, &book);
    g.apply(&book, Command::Depart(0)).unwrap();
    g.hero.hp = 200;
    g.hero.max_hp = 200;
    let Context::Dungeon(r) = &mut g.context else {
        panic!()
    };
    let e = book.enemies.iter().find(|e| e.id == "widow").unwrap();
    r.position = 1;
    r.rooms[1].enemy = Some(e.id.clone());
    r.encounter = Some(Box::new(
        Encounter::begin(1, 0, e, 3, true, &mut g.hero, &book, &mut Stream::new(7)).unwrap(),
    ));
    let mut summoned = None;
    let mut full = false;
    for _ in 0..8 {
        let events = g
            .apply(
                &book,
                Command::Decide(Decision {
                    skill: Skill::Defend,
                    encounter: 1,
                    targets: [0, 0],
                }),
            )
            .unwrap();
        let Event::Combat(None, records) = &events[0] else {
            panic!()
        };
        for &Record(round, source, target, fact) in records {
            if let Some((first, id)) = summoned
                && source == id
                && matches!(fact, Fact::Intent(_))
            {
                assert!(round > first)
            }
            if fact == Fact::Summon {
                assert!(summoned.replace((round, target)).is_none())
            }
            if fact == Fact::Fizzle && source == 1 {
                full = true
            }
        }
        let b = dungeon(&g).encounter.as_ref().unwrap();
        assert!(b.living().count() <= 4);
        assert_eq!(b.pending.front(), Some(&0));
    }
    assert!(summoned.is_some() && full);

    // Arrange one vacant slot before the next Toll. The earlier identity
    // must survive both slot reuse and a subsequent save and reload.
    let Context::Dungeon(run) = &mut g.context else {
        unreachable!()
    };
    let b = run.encounter.as_mut().unwrap();
    let prior = (b.foes[1].id, b.foes[1].kind.clone());
    b.foes[1].hp = 0;
    b.log.pop_front();
    b.log
        .push_back(Record(b.round, prior.0, prior.0, Fact::Defeated));
    b.foes[0].intent = Intent::Toll;
    b.pending = [0, 1].into();
    g.apply(
        &book,
        Command::Decide(Decision {
            skill: Skill::Defend,
            encounter: 1,
            targets: [0, 0],
        }),
    )
    .unwrap();
    let resumed: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    let b = dungeon(&resumed).encounter.as_ref().unwrap();
    assert!(b.retired.contains(&prior));
    assert_ne!(b.foes[1].id, prior.0);
    assert_eq!(b.foes[1].kind, "echo");
    assert!(b.log.len() <= 48);
}

#[test]
fn support_respects_disclosure_and_heals_injuries() {
    use engine::{encounter::Encounter, resolution::Stream};
    let (book, hero) = setup();
    for (lead, intent) in [
        ("chief", Intent::Banner),
        ("cook", Intent::Rally),
        ("widow", Intent::Mend),
    ] {
        let mut g = Game::new("inn".into(), hero.clone(), 13, &book);
        g.apply(&book, Command::Depart(0)).unwrap();
        let Context::Dungeon(r) = &mut g.context else {
            panic!()
        };
        let e = book.enemies.iter().find(|e| e.id == lead).unwrap();
        let mut b = (1..=64)
            .find_map(|seed| {
                let b = Encounter::begin(
                    1,
                    0,
                    e,
                    3,
                    true,
                    &mut g.hero.clone(),
                    &book,
                    &mut Stream::new(seed),
                )
                .unwrap();
                (b.pending.len() == 4).then_some(b)
            })
            .expect("hero opens before support");
        g.hero.hp = 50;
        g.hero.max_hp = 50;
        b.initiative = 10;
        b.foes[1].initiative = 20;
        b.foes[1].intent = Intent::Attack;
        let i = if intent == Intent::Mend { 2 } else { 0 };
        b.foes[i].initiative = 1;
        b.foes[i].intent = intent;
        b.foes[i].target = 2;
        b.pending = [0, b.foes[i].id].into();
        if intent == Intent::Mend {
            // Ask the actual planner to choose between a full moth and an injured boss.
            b.foes[0].hp = 5;
            b.foes[i].intent = Intent::Prepare;
        }
        r.position = 1;
        r.rooms[1].enemy = Some(e.id.clone());
        r.encounter = Some(Box::new(b));
        let command = Command::Decide(Decision {
            encounter: 1,
            skill: Skill::Defend,
            targets: [0, 0],
        });
        let mut saved: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        let events = g.apply(&book, command).unwrap();
        assert_eq!(events, saved.apply(&book, command).unwrap());
        let Event::Combat(None, records) = &events[0] else {
            panic!()
        };
        if intent == Intent::Mend {
            assert!(
                records.iter().any(|r| r.2 == 1 && r.3 == Fact::Heal(4)),
                "{records:?}"
            );
        } else {
            assert!(records.iter().any(|r| r.3 == Fact::Empowered));
            assert!(
                records
                    .iter()
                    .any(|r| r.1 == 2 && r.3 == Fact::Intent(Intent::Attack))
            );
            assert_eq!(
                dungeon(&g).encounter.as_ref().unwrap().foes[1].intent,
                Intent::Crush
            );
        }
    }
}

#[test]
fn depleted_kits_can_damage_echoes_and_face_the_widow() {
    use engine::{
        encounter::{Choice, Encounter},
        resolution::Stream,
    };
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(ROOT, data).unwrap();
    let widow = book.enemies.iter().find(|e| e.id == "widow").unwrap();
    let echo = book.enemies.iter().find(|e| e.id == "echo").unwrap();
    for class in &book.classes {
        let player = data
            .review(Draft {
                name: "Sable".into(),
                pronouns: None,
                build: data.recommend("human", &class.id, None).unwrap(),
            })
            .unwrap();
        let hero = Hero::initialize(player.actor(), player.grants(), 1, class, &book.gear).unwrap();
        let mut wins = [0; 3];
        for (scenario, total) in wins.iter_mut().enumerate() {
            for seed in 1..=6 {
                let mut g = Game::new("inn".into(), hero.clone(), seed, &book);
                g.apply(&book, Command::Depart(0)).unwrap();
                let mut stream = Stream::new(seed);
                if scenario == 1 {
                    g.hero.points = 0;
                } else if scenario == 2 {
                    // Spend what is available against a guard, then carry
                    // injuries and points into the boss room without resting.
                    let guard = book.enemies.iter().find(|e| e.id == "moth").unwrap();
                    let Context::Dungeon(run) = &mut g.context else {
                        panic!()
                    };
                    run.position = 2;
                    run.rooms[2].enemy = Some(guard.id.clone());
                    run.encounter = Some(Box::new(
                        Encounter::begin(2, 0, guard, 0, false, &mut g.hero, &book, &mut stream)
                            .unwrap(),
                    ));
                    for _ in 0..12 {
                        let Some(b) = dungeon(&g).encounter.as_ref() else {
                            break;
                        };
                        if g.hero.hp == 0 {
                            break;
                        }
                        let skill = Choice::list(&g.hero, class, &book, &[])
                            .unwrap()
                            .into_iter()
                            .find(|a| {
                                a.skill == Skill::Ability(0)
                                    && a.aim == Aim::One
                                    && a.reason(b, &g.hero).is_none()
                            })
                            .map_or(Skill::Weapon, |a| a.skill);
                        g.apply(
                            &book,
                            Command::Decide(Decision {
                                encounter: 2,
                                skill,
                                targets: [1, 0],
                            }),
                        )
                        .unwrap();
                    }
                    if dungeon(&g).encounter.is_some() {
                        continue;
                    }
                }
                let Context::Dungeon(r) = &mut g.context else {
                    panic!()
                };
                let test = Encounter::begin(
                    1,
                    0,
                    echo,
                    0,
                    false,
                    &mut g.hero.clone(),
                    &book,
                    &mut stream.clone(),
                )
                .unwrap();
                let weapon = Choice::list(&g.hero, class, &book, &[]).unwrap().remove(0);
                let knowledge = vec![(echo.id.clone(), Element::Void, Affinity::Immune)];
                let (chance, [lo, _]) = weapon
                    .preview(&test, &g.hero, &test.foes[0], echo, &knowledge)
                    .unwrap();
                assert!(weapon.cost == 0 && chance > 0 && lo > 0);
                r.position = 1;
                r.rooms[1].enemy = Some(widow.id.clone());
                r.encounter = Some(Box::new(
                    Encounter::begin(1, 0, widow, 0, true, &mut g.hero, &book, &mut stream)
                        .unwrap(),
                ));
                for _ in 0..24 {
                    let r = dungeon(&g);
                    let b = r.encounter.as_ref().unwrap();
                    if g.hero.hp == 0 {
                        break;
                    }
                    let target = b.living().min_by_key(|f| f.hp).unwrap();
                    let choices = Choice::list(&g.hero, class, &book, &[]).unwrap();
                    let available =
                        |a: &&Choice| a.reason(b, &g.hero).is_none() && a.aim == Aim::One;
                    let action = choices
                        .iter()
                        .filter(available)
                        .find(|a| a.effect == Effect::Curse)
                        .or_else(|| {
                            choices
                                .iter()
                                .filter(available)
                                .filter(|a| {
                                    a.dice.is_some()
                                        && !(target.kind == "echo"
                                            && a.element == Some(Element::Void))
                                })
                                .max_by_key(|a| a.dice.as_ref().unwrap().range()[1] + a.modifier)
                        })
                        .unwrap();
                    let events = g
                        .apply(
                            &book,
                            Command::Decide(Decision {
                                encounter: 1,
                                skill: action.skill,
                                targets: [target.id, 0],
                            }),
                        )
                        .unwrap();
                    if let Event::Victory(end) = &events[0] {
                        assert!(end.foes.iter().all(|f| f.hp == 0));
                        *total += 1;
                        break;
                    }
                }
            }
        }
        println!(
            "{} rested / depleted / after guard wins out of six: {wins:?}",
            class.id
        );
        assert!(wins[1] > 0);
    }
}

#[test]
fn inventory_transactions_and_extraction() {
    use InventoryAction::*;
    let catalog = termyra_content::load(ROOT).unwrap();
    let d = catalog.data();
    let b = termyra_content::load_play(ROOT, d).unwrap();
    let build = d.recommend("human", "warrior", None).unwrap();
    let (actor, grants) = d.resolve(&build).unwrap();
    let c = b.classes.iter().find(|c| c.id == "warrior").unwrap();
    let h = Hero::initialize(&actor, &grants, 1, c, &b.gear).unwrap();
    let mut g = Game::new("tin_bell".into(), h, 42, &b);
    let ids = [
        "sword",
        "round_shield",
        "warhammer",
        "longbow",
        "ring",
        "ring",
        "iron",
    ]
    .map(str::to_string);
    g.initialize_inventory(&b, &ids, &actor).unwrap();
    let before = g.load(&b).unwrap();
    let expected = g.comparison(&b, Equip(3, false)).unwrap();
    rejected(&mut g, &b, Command::Inventory(Equip(4, false)));
    g.apply(&b, Command::Inventory(Equip(3, false))).unwrap();
    assert_eq!(expected, g.hero);
    assert_eq!(g.load(&b).unwrap(), before);
    assert!(g.inventory.as_ref().unwrap().worn(Slot::Off).is_none());
    rejected(&mut g, &b, Command::Inventory(Equip(2, false)));
    g.apply(&b, Command::Inventory(Equip(6, true))).unwrap();
    assert_eq!(g.hero.skills["perception"], 2);
    g.pack.push("rowan".into());
    g.apply(&b, Command::Depart(0)).unwrap();
    g.pack.push("rowan".into());
    g.hero.hp -= 2;
    g.apply(
        &b,
        Command::Inventory(Drink(
            b.tonics.iter().position(|t| t.id == "rowan").unwrap() as u8,
        )),
    )
    .unwrap();
    assert_eq!(g.secured(), 1);
    g.apply(&b, Command::Inventory(Drop(7, 1))).unwrap();
    rejected(&mut g, &b, Command::Inventory(Collect(7, 2)));
    let mut resumed: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    resumed
        .apply(&b, Command::Inventory(Collect(7, 1)))
        .unwrap();
    assert_eq!(resumed.load(&b).unwrap(), before + 1);
    if let Context::Dungeon(r) = &mut resumed.context {
        r.rooms[1].visited = true;
        r.gold = 3
    }
    resumed.apply(&b, Command::Extract).unwrap();
    assert_eq!(resumed.gold, 3);
    rejected(&mut resumed, &b, Command::Extract);
}

#[test]
fn seeded_room_loot_is_stable_and_recoverable() {
    use InventoryAction::*;
    let catalog = termyra_content::load(ROOT).unwrap();
    let d = catalog.data();
    let b = termyra_content::load_play(ROOT, d).unwrap();
    let build = d.recommend("human", "mage", None).unwrap();
    let (actor, grants) = d.resolve(&build).unwrap();
    let h = Hero::initialize(
        &actor,
        &grants,
        1,
        b.classes.iter().find(|c| c.id == "mage").unwrap(),
        &b.gear,
    )
    .unwrap();
    let mut g = Game::new("tin_bell".into(), h, 13, &b);
    g.initialize_inventory(
        &b,
        &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
        &actor,
    )
    .unwrap();
    let mut save = serde_json::to_value(&g).unwrap();
    save["board"]["entries"][0]["spec"] = serde_json::json!({"family":"mine","name":"Cinderdeep","seed":12710348155395669505u64,"size":12,"threat":0,"bounty":10});
    let mut g: Game = serde_json::from_value(save).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    let mut replay = g.clone();
    let dir = dungeon(&g).rooms[0]
        .links
        .as_ref()
        .unwrap()
        .iter()
        .find(|l| l.barrier == Barrier::Open)
        .unwrap()
        .dir;
    for game in [&mut g, &mut replay] {
        game.apply(&b, Command::Walk(dir)).unwrap();
    }
    assert_eq!(g, replay);
    let stack = g
        .inventory
        .as_ref()
        .unwrap()
        .stacks
        .iter()
        .find(|s| s.room.is_some() && b.good(&s.item).unwrap().slot.is_some())
        .expect("mine gear")
        .clone();
    let k = stack.key;
    let collect = Command::Inventory(Collect(k, 1));
    g.apply(&b, collect).unwrap();
    rejected(&mut g, &b, collect);
    let drop = Command::Inventory(Drop(k, 1));
    g.apply(&b, drop).unwrap();
    let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    g.apply(&b, collect).unwrap();
    let old = g.hero.ac;
    g.apply(&b, Command::Inventory(Equip(k, false))).unwrap();
    assert_eq!(g.hero.ac, old + 1);
    let mut loss = g.clone();
    loss.hero.hp = 0;
    while matches!(loss.context, Context::Dungeon(_)) {
        loss.apply(&b, Command::DeathSave).unwrap();
    }
    assert_eq!(loss.hero.ac, old);
    assert!(
        loss.inventory
            .as_ref()
            .unwrap()
            .receipt
            .as_ref()
            .unwrap()
            .lost
    );
    let return_dir = dungeon(&g).rooms[dungeon(&g).position]
        .links
        .as_ref()
        .unwrap()
        .iter()
        .find(|l| dungeon(&g).rooms[dungeon(&g).position].at.step(l.dir) == dungeon(&g).rooms[0].at)
        .unwrap()
        .dir;
    g.apply(&b, Command::Walk(return_dir)).unwrap();
    g.apply(&b, Command::Extract).unwrap();
    let secured = g.inventory.as_ref().unwrap().worn(Slot::Head).unwrap();
    assert_eq!(secured.key, k);
    assert!(!secured.found);
    assert_eq!(g.hero.ac, old + 1);
}

#[test]
fn inventory_weight_partial_collection_and_mixed_stock() {
    use InventoryAction::*;
    let catalog = termyra_content::load(ROOT).unwrap();
    let d = catalog.data();
    let b = termyra_content::load_play(ROOT, d).unwrap();
    let (actor, grants) = d
        .resolve(&d.recommend("human", "ranger", None).unwrap())
        .unwrap();
    let class = b.classes.iter().find(|c| c.id == "ranger").unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b.gear).unwrap();
    let mut g = Game::new("tin_bell".into(), hero, 17, &b);
    let ids = grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>();
    g.initialize_inventory(&b, &ids, &actor).unwrap();
    g.pack = vec!["rowan".into(); 3];
    g.apply(&b, Command::Depart(0)).unwrap();
    g.pack.extend(["rowan".into(), "rowan".into()]);
    let tonic = b.tonics.iter().position(|t| t.id == "rowan").unwrap() as u32 + TONIC_KEY;
    g.apply(&b, Command::Inventory(Drop(tonic, 3))).unwrap();
    assert_eq!(g.secured(), 2);
    let stacks = g.inventory.as_ref().unwrap().stacks.clone();
    for s in stacks.iter().filter(|s| s.room == Some(0)) {
        g.apply(&b, Command::Inventory(Collect(s.key, s.count)))
            .unwrap();
    }
    assert_eq!((g.pack.len(), g.secured()), (5, 3));
    let space = g.capacity() - g.load(&b).unwrap();
    g.inventory.as_mut().unwrap().stacks.push(Stack {
        roll: None,
        key: 100,
        item: "iron".into(),
        count: 20,
        found: true,
        worn: None,
        room: Some(0),
    });
    rejected(&mut g, &b, Command::Inventory(Collect(100, 20)));
    assert!(
        matches!(g.apply(&b, Command::Take).unwrap().as_slice(), [Event::Packed { units, remaining: true, .. }] if *units == space / 2)
    );
    let i = g.inventory.as_ref().unwrap();
    assert_eq!(
        i.stacks.iter().find(|s| s.key == 100).unwrap().count,
        20 - (space / 2) as u8
    );
    assert!(g.load(&b).unwrap() <= g.capacity());
    let iron = i
        .stacks
        .iter()
        .find(|s| s.room.is_none() && s.item == "iron")
        .unwrap()
        .key;
    g.apply(&b, Command::Inventory(Drop(iron, 2))).unwrap();
    g.apply(&b, Command::Inventory(Collect(100, 2))).unwrap();
    assert_eq!(
        g.inventory
            .as_ref()
            .unwrap()
            .stacks
            .iter()
            .filter(|s| s.item == "iron")
            .count(),
        2
    );
}

#[test]
fn inventory_rare_guarantee_belongs_to_the_defeated_enemy() {
    let (mut book, mut hero) = setup();
    book.release.version = 3;
    hero.hp = 50;
    for e in &mut book.enemies {
        e.ac = 1;
    }
    let mut common = false;
    for seed in 0..24 {
        let mut start = Game::new("tin_bell".into(), hero.clone(), seed, &book);
        start.inventory = Some(Inventory::default());
        start.apply(&book, Command::Depart(0)).unwrap();
        let run = dungeon(&start);
        let boss = run.spec.boss(&book);
        let guard = run
            .rooms
            .iter()
            .filter_map(|r| r.enemy.as_deref())
            .find(|id| *id != boss)
            .unwrap();
        let table = book
            .treasures
            .iter()
            .find(|t| t.id == run.spec.family)
            .unwrap();
        let victory = |enemy: &str, already_defeated: bool| {
            let mut g = start.clone();
            let Context::Dungeon(r) = &mut g.context else {
                unreachable!()
            };
            r.boss_defeated = already_defeated;
            r.rooms[0].enemy = Some(enemy.into());
            r.battle = Some(Battle {
                enemy: enemy.into(),
                hp: 1,
                round: 1,
                initiative: [20, 1],
                enemy_first: false,
                quick_spent: false,
            });
            for _ in 0..10 {
                g.apply(&book, Command::Fight(Action::Attack)).unwrap();
                if dungeon(&g).battle.is_none() {
                    break;
                }
            }
            assert!(dungeon(&g).battle.is_none());
            rejected(&mut g, &book, Command::Fight(Action::Attack));
            g.inventory.unwrap().stacks.last().unwrap().item.clone()
        };
        let ordinary = victory(guard, false);
        assert_eq!(ordinary, victory(guard, true));
        assert!(table.rare.contains(&victory(boss, false)));
        common |= !table.rare.contains(&ordinary);
    }
    assert!(common);
}

#[test]
fn merchant_custody_quotes_and_replay() {
    use Trade::*;
    let (book, h) = setup();
    let mut g = Game::new("tin_bell".into(), h, 42, &book);
    g.inventory = Some(Inventory::default());
    let market = book.market.as_ref().unwrap();
    let listing = |id: &str| market.listings.iter().position(|l| l.item == id).unwrap() as u32;
    let op = |k, key, n, p| Command::Inventory(InventoryAction::Trade(k, key, n, p));
    let cordial = listing("rowan");
    let buy = op(Buy, cordial, 4, 6);
    rejected(&mut g, &book, buy);
    g.gold = 500;
    rejected(&mut g, &book, op(Buy, cordial, 4, 1));
    rejected(&mut g, &book, op(Buy, cordial, 0, 6));
    g.apply(&book, buy).unwrap();
    assert_eq!(g.gold, 476);
    let key = TONIC_KEY + book.tonics.iter().position(|t| t.id == "rowan").unwrap() as u32;
    g.apply(&book, op(Deposit, key, 2, 0)).unwrap();
    assert_eq!(g.load(&book), Ok(2));
    let store = g.inventory.as_ref().unwrap().account.storage[0].key;
    g.apply(&book, op(Withdraw, store, 1, 0)).unwrap();
    assert_eq!(g.pack.len(), 3);
    rejected(&mut g, &book, op(Withdraw, store, 2, 0));
    g.apply(&book, op(Expand, 0, 1, 20)).unwrap();
    assert_eq!(g.inventory.as_ref().unwrap().account.slots(), 40);
    let rare = op(Buy, listing("graveblade"), 1, 32);
    g.apply(&book, rare).unwrap();
    rejected(&mut g, &book, rare);
    let blade = g.inventory.as_ref().unwrap().stacks[0].clone();
    let protect = op(Favorite, blade.key, 1, 0);
    let sell = op(Sell, blade.key, 1, 16);
    g.apply(&book, protect).unwrap();
    rejected(&mut g, &book, sell);
    g.apply(&book, protect).unwrap();
    g.apply(&book, sell).unwrap();
    let mut restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(restored, g);
    let reclaim = op(Buyback, blade.key, 1, 16);
    rejected(&mut restored, &book, op(Buyback, blade.key, 1, 1));
    restored.apply(&book, reclaim).unwrap();
    rejected(&mut restored, &book, reclaim);
    assert_eq!(restored.inventory.as_ref().unwrap().stacks, [blade]);
    assert_eq!(restored.gold, 424);
    for _ in 0..11 {
        restored.apply(&book, op(Buy, cordial, 1, 6)).unwrap();
        restored.apply(&book, op(Sell, key, 1, 3)).unwrap();
    }
    assert_eq!(restored.inventory.as_ref().unwrap().account.sales.len(), 10);
    restored.apply(&book, Command::Depart(0)).unwrap();
    rejected(&mut restored, &book, buy);
    rejected(&mut restored, &book, op(Withdraw, store, 1, 0));
}

#[test]
fn private_company_recruitment_and_formation() {
    use CompanyAction::*;
    let (b, h) = setup();
    let mut g = Game::new("tin_bell".into(), h, 33, &b);
    let founder = engine::CharacterId(1.try_into().unwrap());
    let mut other = g.clone();
    g.initialize_company(&b, founder).unwrap();
    other
        .initialize_company(&b, engine::CharacterId(2.try_into().unwrap()))
        .unwrap();
    let team = g.company.as_ref().unwrap().clone();
    let ids: Vec<_> = team.candidates.iter().map(Member::key).collect();
    assert_eq!(ids.len(), 5);
    g.apply(&b, Command::Rest).unwrap();
    assert_eq!(g.company.as_ref(), Some(&team));
    let first = Command::Company(Hire(ids[0], 0));
    rejected(&mut other, &b, first);
    g.apply(&b, first).unwrap();
    rejected(&mut g, &b, first);
    let fee = g.company.as_ref().unwrap().fee(&b).unwrap();
    assert!(fee > 0);
    rejected(&mut g, &b, Command::Company(Hire(ids[1], fee)));
    g.gold = u64::from(fee) * 3;
    for &key in &ids[1..4] {
        g.apply(&b, Command::Company(Hire(key, fee))).unwrap();
    }
    assert_eq!(g.gold, 0);
    rejected(&mut g, &b, Command::Company(Deploy(ids[3])));
    g.apply(&b, Command::Company(Swap(ids[0], ids[3]))).unwrap();
    assert_eq!(
        g.company.as_ref().unwrap().active().next().unwrap().key(),
        ids[3]
    );
    g.apply(&b, Command::Company(Dismiss(ids[0]))).unwrap();
    rejected(&mut g, &b, Command::Company(Hire(ids[4], 0)));
    let restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(g, restored);
    g.apply(&b, Command::Depart(0)).unwrap();
    rejected(&mut g, &b, Command::Company(Reserve(ids[1])));
}

#[test]
fn hard_crypt_patrols_vary_escort_and_telegraph_blockable_pressure() {
    let (mut book, hero) = setup();
    let mut escorts = BTreeSet::new();
    let mut blocked = false;
    let mut defended = false;
    for seed in 1..=12 {
        let mut game = Game::new("tin_bell".into(), hero.clone(), seed, &book);
        game.initialize_company(&book, engine::CharacterId(3.try_into().unwrap()))
            .unwrap();
        game.gold = 30;
        for _ in 0..3 {
            let team = game.company.as_ref().unwrap();
            game.apply(
                &book,
                Command::Company(CompanyAction::Hire(
                    team.candidates[0].key(),
                    team.fee(&book).unwrap(),
                )),
            )
            .unwrap();
        }
        game.apply(&book, Command::Depart(0)).unwrap();
        if let Context::Dungeon(run) = &mut game.context {
            run.spec.threat = 2;
            for room in &mut run.rooms {
                if room.enemy.is_some() && room.enemy.as_deref() != Some(run.spec.boss(&book)) {
                    room.enemy = Some("moth".into());
                }
            }
        }
        if seed > 10 {
            book.enemies
                .iter_mut()
                .find(|e| e.id == "moth")
                .unwrap()
                .allies
                .truncate(12 - seed as usize);
        }
        let mut saved = serde_json::to_value(&game).unwrap();
        let mut replay: Game = serde_json::from_value(saved.clone()).unwrap();
        enter_guard(&mut game, &book);
        enter_guard(&mut replay, &book);
        assert_eq!(game, replay);
        let battle = dungeon(&game).encounter.as_ref().unwrap();
        if seed > 10 {
            assert_eq!(battle.foes.len(), 13 - seed as usize);
            continue;
        }
        // Compare the same pack at first contact, before its armor expires.
        let contact = |safe: bool| {
            let mut state = saved.clone();
            let field = &mut state["context"]["Dungeon"]["field"];
            field["alarm"] = true.into();
            field["safe"] = safe.into();
            let mut g: Game = serde_json::from_value(state).unwrap();
            enter_guard(&mut g, &book);
            dungeon(&g).encounter.clone().unwrap()
        };
        let alert = contact(false);
        let quiet = contact(true);
        assert_eq!(alert.foes[1].kind, quiet.foes[1].kind);
        if alert.foes[1].effects.get(Condition::Armor) == 6 {
            assert_eq!(alert.foes[1].intent, Intent::Crush);
            assert!(quiet.foes[1].effects.get(Condition::Armor) < 6);
            defended = true;
        }
        // With the same draw, remembering this patrol should change the escort.
        saved["context"]["Dungeon"]["previous_patrol"] =
            serde_json::to_value(dungeon(&game)).unwrap()["previous_patrol"].take();
        let mut following: Game = serde_json::from_value(saved).unwrap();
        enter_guard(&mut following, &book);
        assert_ne!(
            dungeon(&following).encounter.as_ref().unwrap().foes[1].kind,
            battle.foes[1].kind
        );
        escorts.insert(battle.foes[1].kind.clone());
        let room = battle.room;
        for _ in 0..8 {
            let battle = dungeon(&game).encounter.as_ref().unwrap();
            let warned = battle.foes[0].intent == Intent::Crush;
            let events = game
                .apply(
                    &book,
                    Command::Decide(Decision {
                        encounter: room,
                        skill: Skill::Defend,
                        targets: [0; 2],
                    }),
                )
                .unwrap();
            if warned
                && matches!(&events[0], Event::Combat(_, records) if records.iter().any(|r| r.1 == 1 && r.3 == Fact::Block))
            {
                blocked = true;
                break;
            }
        }
    }
    assert_eq!(escorts, BTreeSet::from(["sentry".into(), "acolyte".into()]));
    assert!(blocked && defended);
}

#[test]
fn company_manual_turns_rescue_and_reconnect() {
    use CompanyAction::*;
    let (b, h) = setup();
    let mut g = Game::new("tin_bell".into(), h, 37, &b);
    g.initialize_company(&b, engine::CharacterId(3.try_into().unwrap()))
        .unwrap();
    g.gold = 30;
    for _ in 0..3 {
        let team = g.company.as_ref().unwrap();
        g.apply(
            &b,
            Command::Company(Hire(team.candidates[0].key(), team.fee(&b).unwrap())),
        )
        .unwrap();
    }
    g.apply(&b, Command::Depart(0)).unwrap();
    enter_guard(&mut g, &b);
    let mut seen = BTreeSet::new();
    for _ in 0..4 {
        let combat = dungeon(&g).encounter.as_ref().unwrap();
        assert_eq!(combat.allies.len(), 3);
        assert_eq!(combat.pending.front(), Some(&combat.actor()));
        seen.insert(combat.actor());
        let action = Command::Decide(Decision {
            encounter: combat.room,
            skill: Skill::Defend,
            targets: [0; 2],
        });
        let mut restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(
            g.apply(&b, action).unwrap(),
            restored.apply(&b, action).unwrap()
        );
        assert_eq!(g, restored);
    }
    assert_eq!(seen.len(), 4);
    let combat = dungeon(&g).encounter.as_ref().unwrap();
    let room = combat.room;
    if combat.actor() == 0 {
        g.hero.hp = 1;
        if let Context::Dungeon(r) = &mut g.context {
            r.encounter
                .as_mut()
                .unwrap()
                .effects
                .0
                .push((Condition::Burn, 1));
        }
        g.apply(
            &b,
            Command::Decide(Decision {
                encounter: room,
                skill: Skill::Defend,
                targets: [0; 2],
            }),
        )
        .unwrap();
    } else {
        g.hero.hp = 0;
        g.apply(
            &b,
            Command::Decide(Decision {
                encounter: room,
                skill: Skill::Defend,
                targets: [0; 2],
            }),
        )
        .unwrap();
    }
    assert_eq!(g.hero.hp, 0);
    let combat = dungeon(&g).encounter.as_ref().unwrap();
    assert_ne!(combat.actor(), 0);
    rejected(&mut g, &b, Command::DeathSave);
    rejected(
        &mut g,
        &b,
        Command::Decide(Decision {
            encounter: room,
            skill: Skill::Aid,
            targets: [42, 1],
        }),
    );
    g.apply(
        &b,
        Command::Decide(Decision {
            encounter: room,
            skill: Skill::Aid,
            targets: [0, 1],
        }),
    )
    .unwrap();
    assert_eq!(g.hero.hp, 1);
}

#[test]
fn loan_is_unique_and_returns_on_dismissal() {
    let (b, h) = setup();
    let mut g = Game::new("tin_bell".into(), h, 75, &b);
    g.inventory = Some(Inventory::default());
    g.initialize_company(&b, engine::CharacterId(5.try_into().unwrap()))
        .unwrap();
    let id = g.company.as_ref().unwrap().candidates[0].key();
    g.apply(&b, Command::Company(CompanyAction::Hire(id, 0)))
        .unwrap();
    g.gold = 16;
    let helm = b
        .market
        .as_ref()
        .unwrap()
        .listings
        .iter()
        .position(|l| l.item == "helm")
        .unwrap() as u32;
    g.apply(
        &b,
        Command::Inventory(InventoryAction::Trade(Trade::Buy, helm, 1, 16)),
    )
    .unwrap();
    let original = g.inventory.as_ref().unwrap().stacks[0].clone();
    let preview = g.outfit_preview(&b, id, original.key, Some(false)).unwrap();
    let action = Command::Inventory(InventoryAction::Outfit(id, original.key, Some(false)));
    g.apply(&b, action).unwrap();
    rejected(&mut g, &b, action);
    let m = &g.company.as_ref().unwrap().members[0];
    assert_eq!((&m.hero, m.load(&b).unwrap()), (&preview.0, preview.1));
    assert!(g.inventory.as_ref().unwrap().stacks.is_empty());
    g.apply(&b, Command::Company(CompanyAction::Dismiss(id)))
        .unwrap();
    assert_eq!(g.inventory.unwrap().stacks, [original]);
}

#[test]
fn promotion_choices_resume_and_cap_every_path() {
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(ROOT, data).unwrap();
    let policy = book.progression.as_ref().unwrap();
    let mut seen = BTreeSet::new();
    for c in &data.classes {
        let class = book.classes.iter().find(|x| x.id == c.id).unwrap();
        let player = data
            .review(Draft {
                name: "Sable".into(),
                pronouns: None,
                build: data.recommend(&data.races[0].id, &c.id, None).unwrap(),
            })
            .unwrap();
        let h = Hero::initialize(player.actor(), player.grants(), 1, class, &book.gear).unwrap();
        let mut game = Game::new("tin_bell".into(), h, 13, &book);
        game.initialize_inventory(
            &book,
            &player
                .grants()
                .iter()
                .map(|v| v.item.clone())
                .collect::<Vec<_>>(),
            player.actor(),
        )
        .unwrap();
        let advance = |level, choice| Command::Company(CompanyAction::Advance(0, level, choice));
        rejected(&mut game, &book, advance(2, 0));
        game.initialize_company(&book, engine::CharacterId(9.try_into().unwrap()))
            .unwrap();
        game.xp = 4000;
        for (n, path) in c.specializations.iter().enumerate() {
            let mut g = game.clone();
            for level in 2..=20 {
                let choices = policy.choices(&g.hero, g.xp, &book).unwrap();
                if level == 5 {
                    g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
                    assert_eq!(choices.len(), 3)
                }
                let choice = if level == 5 { n as u8 } else { choices[0].0 };
                let previous = g.hero.max_hp;
                let action = advance(level, choice);
                g.apply(&book, action).unwrap();
                rejected(&mut g, &book, action);
                assert_eq!(g.hero.level, level);
                assert!(g.hero.max_hp > previous);
                assert!(g.hero.attributes.iter().all(|v| *v <= 20));
                let mut again = g.hero.clone();
                g.inventory
                    .as_ref()
                    .unwrap()
                    .apply(&book, &mut again)
                    .unwrap();
                assert_eq!(again, g.hero);
            }
            assert_eq!(g.hero.proficiency, 6);
            assert_eq!(g.hero.path.as_ref(), Some(path));
            assert!(policy.next(&g.hero).is_none());
            rejected(&mut g, &book, advance(21, 0));
            let mut batch = game.clone();
            for lv in 2..=5 {
                let choice = if lv == 5 { n as u8 } else { 0 };
                batch.apply(&book, advance(lv, choice)).unwrap();
            }
            assert_eq!(
                policy
                    .choices(&batch.hero, batch.xp, &book)
                    .unwrap()
                    .last()
                    .unwrap()
                    .1,
                20
            );
            batch.apply(&book, advance(6, 6)).unwrap();
            rejected(&mut batch, &book, advance(6, 6));
            assert_eq!(batch.hero.level, 20);
            assert_eq!(batch.hero.path.as_ref(), Some(path));
            batch.apply(&book, Command::Depart(0)).unwrap();
            if let Context::Dungeon(run) = &mut batch.context {
                run.spec.threat = 2;
            }
            enter_guard(&mut batch, &book);
            let room = dungeon(&batch).encounter.as_ref().unwrap().room;
            for skill in class
                .skills
                .iter()
                .filter(|s| s.path.as_ref() == Some(path))
            {
                let mut attempt = batch.clone();
                attempt.hero.hp -= 1;
                attempt.hero.points = class.capacity;
                let command = Command::Decide(Decision {
                    skill: Skill::Ability(skill.id),
                    targets: match skill.aim {
                        Aim::One => [1, 0],
                        Aim::Pair => [1, 2],
                        _ => [0, 0],
                    },
                    encounter: room,
                });
                if skill.aim == Aim::Pair
                    && dungeon(&attempt)
                        .encounter
                        .as_ref()
                        .unwrap()
                        .living()
                        .count()
                        < 2
                {
                    rejected(&mut attempt, &book, command);
                } else {
                    let events = attempt.apply(&book, command).unwrap();
                    let records = match &events[0] {
                        Event::Combat(_, records) => records.clone(),
                        Event::Victory(b) => b.log.iter().copied().collect(),
                        _ => panic!("expected tactical event"),
                    };
                    assert_eq!(records[0].3, Fact::Used(Skill::Ability(skill.id)));
                    let cost = skill.cost - u8::from(skill.unlock == Some(5));
                    if cost > 0 {
                        assert_eq!(records[1].3, Fact::Points(-i16::from(cost)))
                    }
                    assert!(records.iter().any(|r| matches!(
                        r.3,
                        Fact::Hit(..) | Fact::Miss(..) | Fact::Applied(..) | Fact::Heal(..)
                    )));
                }
            }
            seen.insert(path);
        }
    }
    assert_eq!(seen.len(), 27);
}

#[test]
fn earned_experience_survives_rescue_and_pays_reserves_once() {
    use CompanyAction::*;
    let (b, h) = setup();
    let mut g = Game::new("tin_bell".into(), h, 37, &b);
    g.initialize_company(&b, engine::CharacterId(3.try_into().unwrap()))
        .unwrap();
    g.gold = 24;
    for _ in 0..4 {
        let t = g.company.as_ref().unwrap();
        g.apply(
            &b,
            Command::Company(Hire(t.candidates[0].key(), t.fee(&b).unwrap())),
        )
        .unwrap();
    }
    g.inventory = Some(Inventory::default());
    g.apply(&b, Command::Depart(0)).unwrap();
    enter_guard(&mut g, &b);
    for _ in 0..40 {
        let Some(combat) = dungeon(&g).encounter.as_ref() else {
            break;
        };
        let cmd = Command::Decide(Decision {
            encounter: combat.room,
            skill: Skill::Weapon,
            targets: [combat.living().next().unwrap().id, 0],
        });
        g.apply(&b, cmd).unwrap();
    }
    assert_eq!(dungeon(&g).earned, 12);
    assert_eq!(g.xp, 0);
    let mut win = g.clone();
    if let Context::Dungeon(r) = &mut win.context {
        r.boss_defeated = true;
    }
    win.apply(&b, Command::Extract).unwrap();
    assert_eq!(win.xp, 62);
    assert_eq!(win.company.as_ref().unwrap().candidates[0].hero.level, 2);
    win.apply(&b, Command::Company(Advance(0, 2, 0))).unwrap();
    let id = win.company.as_ref().unwrap().members[0].key();
    win.apply(&b, Command::Company(Advance(id, 2, 0))).unwrap();
    win.apply(&b, Command::Depart(4)).unwrap();
    rejected(&mut win, &b, Command::Company(Advance(id, 3, 0)));
    g.hero.hp = 0;
    for _ in 0..5 {
        g.apply(&b, Command::DeathSave).unwrap();
        if !matches!(g.context, Context::Dungeon(_)) {
            break;
        }
    }
    if g.context == Context::Fallen {
        g.revive(&b).unwrap()
    }
    rejected(&mut g, &b, Command::DeathSave);
    assert_eq!((g.gold, g.xp), (0, 12));
    let t = g.company.unwrap();
    assert!(t.active().all(|m| m.xp == 12));
    assert_eq!(t.members[3].xp, 6);
    let receipt = g.inventory.unwrap().receipt.unwrap();
    assert_eq!((receipt.xp, receipt.bounty), (12, 0));
}

#[test]
fn abandonment_forfeits_field_loot_and_keeps_private_journal() {
    let (b, h) = setup();
    let mut g = Game::new("tin_bell".into(), h, 42, &b);
    g.inventory = Some(Inventory::default());
    g.pack.push("rowan".into());
    g.apply(&b, Command::Depart(0)).unwrap();
    rejected(&mut g, &b, Command::Abandon);
    if let Context::Dungeon(r) = &mut g.context {
        r.rooms[1].visited = true;
        r.trail.push(1);
        r.earned = 18;
        r.gold = 25;
        r.boss_defeated = true;
    }
    g.pack.push("brine".into());
    g.apply(&b, Command::Abandon).unwrap();
    rejected(&mut g, &b, Command::Abandon);
    assert_eq!(g.pack, ["rowan"]);
    assert_eq!((g.gold, g.xp), (0, 18));
    let r = g.inventory.as_ref().unwrap().receipt.as_ref().unwrap();
    assert!(r.abandoned && r.lost);
    assert_eq!(r.finds[0].item, "brine");
    assert_eq!(r.bounty, 0);
    g.apply(&b, Command::Depart(4)).unwrap();
    let saved: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    let inv = saved.inventory.unwrap();
    assert!(inv.journal[0].contains("Abandoned"));
    assert_eq!(inv.previous[0].finds[0].item, "brine");
    assert_eq!(inv.previous[0].xp, 18);
}

#[test]
fn resource_supply_caps_and_spends_quick_once() {
    let (b, h) = setup();
    let mut g = Game::new("tin_bell".into(), h, 13, &b);
    g.inventory = Some(Inventory::default());
    let cap = b
        .classes
        .iter()
        .find(|c| c.id == g.hero.class)
        .unwrap()
        .capacity;
    let n = b.tonics.iter().position(|t| t.id == "ember").unwrap() as u8;
    let drink = Command::Inventory(InventoryAction::Drink(n));
    g.pack = vec!["ember".into(); 3];
    g.hero.points = cap;
    rejected(&mut g, &b, drink);
    g.hero.points = cap - 1;
    g.apply(&b, drink).unwrap();
    assert_eq!(g.hero.points, cap);
    g.apply(&b, Command::Depart(0)).unwrap();
    enter_guard(&mut g, &b);
    g.hero.points = 0;
    g.hero.health.sick = true;
    let before = g.clone();
    g.apply(&b, drink).unwrap();
    assert!(g.hero.health.sick);
    assert_eq!(
        dungeon(&g).encounter.as_ref().unwrap().round,
        dungeon(&before).encounter.as_ref().unwrap().round
    );
    assert_eq!(g.hero.points, 2.min(cap));
    assert_eq!(g.pack.len(), 1);
    assert_eq!(dungeon(&g).used, 1);
    assert!(dungeon(&g).encounter.as_ref().unwrap().quick_spent);
    rejected(&mut g, &b, drink);
    // Defense is available either way. Spending the quick action restores
    // points without curing fever or consuming the main action.
    let defend = Command::Decide(Decision {
        encounter: dungeon(&g).encounter.as_ref().unwrap().room,
        skill: Skill::Defend,
        targets: [0; 2],
    });
    let mut conserve = before;
    conserve.apply(&b, defend).unwrap();
    g.apply(&b, defend).unwrap();
    assert_eq!(conserve.pack.len(), g.pack.len() + 1);
}

#[test]
fn untreated_wounds_follow_rules_and_loans_survive() {
    let (b, h) = setup();
    let mut g = Game::new("tin_bell".into(), h, 37, &b);
    g.initialize_company(&b, engine::CharacterId(3.try_into().unwrap()))
        .unwrap();
    g.inventory = Some(Inventory::default());
    let id = g.company.as_ref().unwrap().candidates[0].key();
    g.apply(&b, Command::Company(CompanyAction::Hire(id, 0)))
        .unwrap();
    g.gold = 16;
    let helm = b
        .market
        .as_ref()
        .unwrap()
        .listings
        .iter()
        .position(|l| l.item == "helm")
        .unwrap() as u32;
    g.apply(
        &b,
        Command::Inventory(InventoryAction::Trade(Trade::Buy, helm, 1, 16)),
    )
    .unwrap();
    let original = g.inventory.as_ref().unwrap().stacks[0].clone();
    g.apply(
        &b,
        Command::Inventory(InventoryAction::Outfit(id, original.key, Some(false))),
    )
    .unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    if let Context::Dungeon(run) = &mut g.context {
        run.rooms[1].visited = true
    }
    let m = &mut g.company.as_mut().unwrap().members[0];
    let before = m.hero.attack_bonus();
    m.hero.health = Health {
        wounds: 3,
        sick: true,
        exhausted: true,
    };
    assert_eq!(m.hero.attack_bonus(), before - 1);
    let mut hard = g.clone();
    let events = hard.apply_in_realm(&b, Command::Extract, &b, true).unwrap();
    assert!(events.iter().any(|e| matches!(e, Event::LostMember(_))));
    assert!(hard.company.as_ref().unwrap().members.is_empty());
    assert_eq!(hard.inventory.as_ref().unwrap().stacks, [original]);
    rejected(&mut hard, &b, Command::Extract);
    g.apply(&b, Command::Extract).unwrap();
    assert_eq!(g.company.as_ref().unwrap().members[0].hero.health.wounds, 3);
    g.apply(&b, Command::Rest).unwrap();
    let recovered = &g.company.as_ref().unwrap().members[0].hero;
    assert!(recovered.health.clear());
    assert_eq!(before, recovered.attack_bonus());
}

#[test]
fn peaceful_contracts_require_a_reachable_writ_and_pay_once() {
    let (mut book, hero) = setup();
    // Issued release-five boards keep their one-stair, writ-only solution.
    book.release.version = 5;
    let mut solved = BTreeSet::new();
    for seed in 0..256 {
        let mut g = Game::new("tin_bell".into(), hero.clone(), seed, &book);
        g.apply(&book, Command::Depart(0)).unwrap();
        let r = dungeon(&g);
        let f = r.spec.definition(&book).unwrap();
        if f.accord.is_none() || solved.contains(&f.id) {
            continue;
        }
        let locate = |kind| {
            r.rooms
                .iter()
                .find_map(|room| {
                    room.objects
                        .iter()
                        .position(|o| f.objects.iter().any(|d| d.id == o.id && d.kind == kind))
                        .map(|n| (room, n as u8))
                })
                .unwrap()
        };
        let (writ, n) = locate(Kind::BookPage);
        let (altar, _) = locate(Kind::Shrine);
        assert!(!writ.lower && altar.lower);
        let path = route(&r.rooms, r.rooms[0].at, writ.at);
        let stairs = route(&r.rooms, writ.at, altar.at);
        assert_eq!(stairs.len(), 1);
        let boss = r
            .rooms
            .iter()
            .position(|r| r.enemy.as_ref() == Some(&f.boss))
            .unwrap();
        let bounty = r.spec.bounty;
        let object = &r.rooms[0].objects[0];
        let clue = f
            .objects
            .iter()
            .find(|d| d.id == object.id)
            .unwrap()
            .technique
            .as_ref()
            .unwrap();
        let rescue = Command::Interact(0, clue.verb);
        g.inventory = Some(Inventory::default());
        g.apply(&book, rescue).unwrap();
        rejected(&mut g, &book, rescue);
        let helped = dungeon(&g).helped(f);
        for d in path {
            g.apply(&book, Command::Walk(d)).unwrap();
            if dungeon(&g).encounter.is_some() {
                break;
            }
        }
        if dungeon(&g).encounter.is_some() {
            continue;
        }
        let mut missing = g.clone();
        missing.apply(&book, Command::Walk(stairs[0])).unwrap();
        if dungeon(&missing).encounter.is_some() {
            continue;
        }
        rejected(&mut missing, &book, Command::Parley);
        g.apply(&book, Command::Interact(n, Verb::Read)).unwrap();
        rejected(&mut g, &book, Command::Parley);
        g.apply(&book, Command::Walk(stairs[0])).unwrap();
        let earned = dungeon(&g).earned;
        g.apply(&book, Command::Parley).unwrap();
        g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        rejected(&mut g, &book, Command::Parley);
        let r = dungeon(&g);
        assert!(r.complete() && !r.boss_defeated);
        assert_eq!(r.earned, earned + 12);
        assert_eq!(
            (
                &r.rooms[boss].enemy,
                r.rooms[boss].gold,
                &r.rooms[boss].tonic
            ),
            (&None, 0, &None)
        );
        let xp = r.return_xp(&book).unwrap();
        g.apply(&book, Command::Extract).unwrap();
        assert_eq!((g.gold, g.xp), (u64::from(bounty), u64::from(xp)));
        rejected(&mut g, &book, Command::Extract);
        assert_eq!(xp, earned + 12 + 50 + if helped { 10 } else { 0 });
        assert_eq!(
            g.inventory.unwrap().favors.get(&f.id).copied(),
            helped.then_some(1)
        );
        solved.insert(f.id.clone());
    }
    assert_eq!(solved.len(), 2);
}

#[test]
fn accord_signs_lead_to_evidence_or_witnesses_without_crossing_a_gate() {
    let (book, hero) = setup();
    let mut layouts = BTreeSet::new();
    let mut outcomes = BTreeSet::new();
    let mut remote = 0;
    let mut separated = 0;
    for seed in 0..96 {
        let mut game = Game::new("tin_bell".into(), hero.clone(), seed, &book);
        game.apply(&book, Command::Depart(0)).unwrap();
        let Context::Dungeon(r) = &mut game.context else {
            panic!()
        };
        let f = r.spec.definition(&book).unwrap();
        if f.accord.is_none() {
            continue;
        }
        let site = |kind| {
            r.rooms
                .iter()
                .enumerate()
                .find_map(|(i, room)| {
                    room.objects
                        .iter()
                        .position(|o| f.objects.iter().any(|d| d.id == o.id && d.kind == kind))
                        .map(|n| (i, n as u8))
                })
                .unwrap()
        };
        let (writ, slot) = site(Kind::BookPage);
        let (altar, _) = site(Kind::Shrine);
        let (aid, index) = site(Kind::Clue);
        assert!(!r.rooms[writ].lower && r.rooms[altar].lower && !r.rooms[aid].lower);
        remote += usize::from(aid != 0);
        separated += usize::from(route(&r.rooms, r.rooms[writ].at, r.rooms[altar].at).len() > 1);
        layouts.insert((seed, writ, altar, aid));
        let verb = f
            .objects
            .iter()
            .find(|d| d.kind == Kind::Clue)
            .unwrap()
            .technique
            .as_ref()
            .unwrap()
            .verb;
        // Isolate navigation and negotiation from combat. Keep the keeper live.
        for room in &mut r.rooms {
            if room.enemy.as_ref() != Some(&f.boss) {
                room.enemy = None;
            }
        }
        let walk = |g: &mut Game, kind, dest| {
            for _ in 0..22 {
                let run = dungeon(g);
                if run.position == dest {
                    return;
                }
                let d = run.signpost(f, kind).unwrap();
                g.apply(&book, Command::Walk(d)).unwrap();
                assert!(dungeon(g).encounter.is_none());
            }
            panic!("cyclic directions");
        };
        walk(&mut game, Kind::Clue, aid);
        let assist = Command::Interact(index, verb);
        game.apply(&book, assist).unwrap();
        rejected(&mut game, &book, assist);
        let helped = dungeon(&game).helped(f);
        assert_ne!(helped, dungeon(&game).relief_failed(f));
        if !helped {
            walk(&mut game, Kind::Shrine, altar);
            rejected(&mut game, &book, Command::Parley);
            walk(&mut game, Kind::BookPage, writ);
            game.apply(&book, Command::Interact(slot, Verb::Read))
                .unwrap();
            assert!(dungeon(&game).keys.is_empty());
            game.apply(&book, Command::Interact(slot, Verb::Take))
                .unwrap();
            assert_eq!(dungeon(&game).keys.len(), 1);
        }
        walk(&mut game, Kind::Shrine, altar);
        let mut restored: Game =
            serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
        game.apply(&book, Command::Parley).unwrap();
        restored.apply(&book, Command::Parley).unwrap();
        assert_eq!(game, restored);
        rejected(&mut game, &book, Command::Parley);
        outcomes.insert((f.id.clone(), helped));
    }
    println!(
        "{} accords, {remote} away from entrance, {separated} separated writs and altars",
        layouts.len()
    );
    assert!(remote > 0 && separated > 0);
    assert_eq!(outcomes.len(), 4);
}

#[test]
fn starter_boss_pacing_by_class_and_party() {
    for size in [1, 2, 4] {
        measure_keeper(size, 1, 0)
    }
}

#[test]
fn trained_company_keeper_pacing() {
    measure_keeper(2, 5, 2);
    measure_keeper(1, 13, 3);
}

#[test]
fn mythic_keeper_pacing() {
    measure_keeper(1, 20, 5);
    measure_keeper(4, 20, 5);
}

fn measure_keeper(size: usize, level: u8, tier: u32) {
    use engine::encounter::Choice;
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(ROOT, data).unwrap();

    for depleted in [false, true] {
        let mut rounds = vec![];
        let mut wins = [0; 9];
        let mut longest = (0, "", 0);
        for (index, class) in book.classes.iter().enumerate() {
            let build = data.recommend("human", &class.id, None).unwrap();
            let (actor, grants) = data.resolve(&build).unwrap();
            let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
            for seed in 1..=6 {
                let mut g = Game::new("tin_bell".into(), hero.clone(), seed, &book);
                g.initialize_company(&book, engine::CharacterId(1.try_into().unwrap()))
                    .unwrap();
                g.gold = 30;
                for _ in 1..size {
                    let t = g.company.as_ref().unwrap();
                    g.apply(
                        &book,
                        Command::Company(CompanyAction::Hire(
                            t.candidates[0].key(),
                            t.fee(&book).unwrap(),
                        )),
                    )
                    .unwrap();
                }
                if level > 1 {
                    g.initialize_inventory(
                        &book,
                        &grants.iter().map(|v| v.item.clone()).collect::<Vec<_>>(),
                        &actor,
                    )
                    .unwrap();
                    let team = g.company.as_mut().unwrap();
                    let mut ids = vec![0];
                    g.xp = 4000;
                    for member in &mut team.members {
                        member.xp = g.xp;
                        ids.push(member.key());
                    }
                    let policy = book.progression.as_ref().unwrap();
                    for id in ids {
                        for next in 2..=level {
                            let h = if id == 0 {
                                &g.hero
                            } else {
                                &g.company
                                    .as_ref()
                                    .unwrap()
                                    .members
                                    .iter()
                                    .find(|m| m.key() == id)
                                    .unwrap()
                                    .hero
                            };
                            let choice = policy.choices(h, g.xp, &book).unwrap()[0].0;
                            g.apply(
                                &book,
                                Command::Company(CompanyAction::Advance(id, next, choice)),
                            )
                            .unwrap();
                        }
                    }
                }
                if depleted {
                    g.hero.points = 0;
                    for m in &mut g.company.as_mut().unwrap().members {
                        m.hero.points = 0;
                    }
                }
                let contract = if tier > 3 {
                    g.apply(&book, Command::Depart(0)).unwrap();
                    let dir = dungeon(&g)
                        .passages(0)
                        .into_iter()
                        .find(|p| dungeon(&g).can_walk(p.dir))
                        .unwrap()
                        .dir;
                    let Context::Dungeon(r) = &mut g.context else {
                        panic!()
                    };
                    let at = r.rooms[0].at.step(dir);
                    r.rooms.iter_mut().find(|room| room.at == at).unwrap().enemy = None;
                    g.apply(&book, Command::Walk(dir)).unwrap();
                    g.apply(&book, Command::Abandon).unwrap();
                    g.board()
                        .unwrap()
                        .iter()
                        .find(|v| u32::from(v.spec.threat) == tier)
                        .unwrap()
                        .id
                } else {
                    tier
                };
                g.apply(&book, Command::Depart(contract)).unwrap();
                let Context::Dungeon(r) = &mut g.context else {
                    panic!()
                };
                let dir = r
                    .passages(0)
                    .into_iter()
                    .find(|p| r.can_walk(p.dir))
                    .unwrap()
                    .dir;
                let at = r.rooms[0].at.step(dir);
                let boss = r.spec.boss(&book).to_string();
                r.rooms.iter_mut().find(|v| v.at == at).unwrap().enemy = Some(boss);
                g.apply(&book, Command::Walk(dir)).unwrap();
                // Target the weakest living foe with the strongest available
                // single-target hit. No tonics, guards or tactical healing.
                loop {
                    let b = dungeon(&g).encounter.as_ref().unwrap();
                    assert!(b.round <= 48, "{} {seed} stalled", class.id);
                    if b.wiped() {
                        break;
                    }
                    let target = b.living().min_by_key(|v| v.hp).unwrap();
                    let h = g.acting_companion().map_or(&g.hero, |m| &m.hero);
                    let rules = book.classes.iter().find(|c| c.id == h.class).unwrap();
                    let choices = Choice::list(h, rules, &book, &[]).unwrap();
                    let a = choices
                        .iter()
                        .filter(|a| {
                            a.aim == Aim::One
                                && a.dice.is_some()
                                && a.reason(b, h).is_none()
                                && !(target.kind == "echo" && a.element == Some(Element::Void))
                        })
                        .max_by_key(|a| a.dice.as_ref().unwrap().range()[1] + a.modifier)
                        .unwrap();
                    let action = Decision {
                        encounter: b.room,
                        skill: a.skill,
                        targets: [target.id, 0],
                    };
                    let events = g.apply(&book, Command::Decide(action)).unwrap();
                    if let Event::Victory(end) = &events[0] {
                        wins[index] += 1;
                        rounds.push(end.round);
                        if end.round > longest.0 {
                            longest = (end.round, &class.id, seed)
                        }
                        break;
                    }
                }
            }
        }
        rounds.sort();
        println!(
            "tier {tier} level {level} size {size} depleted {depleted} wins {wins:?} of 6 each / median {} longest {longest:?}",
            rounds[rounds.len() / 2]
        );
        assert!(wins.iter().all(|n| *n > 0));
    }
}

#[test]
fn alternative_contracts_settle_once_with_a_living_keeper() {
    let (book, hero) = setup();
    for family in ["crypt", "warren"] {
        let (mut game, id) = (0..64)
            .find_map(|seed| {
                let game = Game::new("inn".into(), hero.clone(), seed, &book);
                let id = game
                    .board()?
                    .iter()
                    .find(|o| o.spec.family == family && o.spec.threat >= 2)?
                    .id;
                Some((game, id))
            })
            .unwrap();
        game.inventory = Some(Inventory::default());
        game.apply(&book, Command::Depart(id)).unwrap();
        let Context::Dungeon(run) = &mut game.context else {
            unreachable!()
        };
        assert!(!run.complete());
        if family == "crypt" {
            run.position = 1;
            for room in &mut run.rooms {
                room.visited = true;
            }
            assert!(!run.complete());
            run.position = 0;
        } else {
            run.battles = 1;
            assert!(!run.complete());
            for room in run
                .rooms
                .iter_mut()
                .rev()
                .filter(|r| r.enemy.is_some())
                .skip(1)
            {
                room.enemy = None;
            }
        }
        assert!(run.complete() && !run.boss_defeated);
        let label = run.route().unwrap().label();
        let bounty = run.spec.bounty;
        assert!(run.assignment(&book).unwrap().contains(label));
        let gold = game.gold;
        game.apply(&book, Command::Extract).unwrap();
        assert!(game.gold > gold);
        let receipt = game.inventory.as_ref().unwrap().receipt.as_ref().unwrap();
        assert_eq!(receipt.bounty, bounty);
        let story = receipt.story.as_ref().unwrap();
        assert!(story.contains(label) && story.contains("left undone"));
        rejected(&mut game, &book, Command::Extract);
    }
}

#[test]
fn keeper_campaign() {
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let b = termyra_content::load_play(ROOT, data).unwrap();
    let class = b.classes.iter().find(|c| c.id == "warrior").unwrap();
    let build = data.recommend("human", &class.id, None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b.gear).unwrap();
    let mut g = Game::new("tin_bell".into(), hero, 37, &b);
    g.initialize_company(&b, engine::CharacterId(1.try_into().unwrap()))
        .unwrap();
    g.initialize_inventory(
        &b,
        &grants.iter().map(|v| v.item.clone()).collect::<Vec<_>>(),
        &actor,
    )
    .unwrap();
    let mut bought = vec![];
    for n in 1..=26 {
        g.apply(&b, Command::Rest).unwrap();
        let team = g.company.as_ref().unwrap();
        let fee = team.fee(&b).unwrap();
        if team.members.len() < 3 && g.gold >= u64::from(fee) {
            g.apply(
                &b,
                Command::Company(CompanyAction::Hire(team.candidates[0].key(), fee)),
            )
            .unwrap();
        }
        let mut members = vec![0];
        members.extend(g.company.as_ref().unwrap().active().map(Member::key));
        for id in members {
            loop {
                let (hero, xp) = if id == 0 {
                    (&g.hero, g.xp)
                } else {
                    let m = g
                        .company
                        .as_ref()
                        .unwrap()
                        .active()
                        .find(|m| m.key() == id)
                        .unwrap();
                    (&m.hero, m.xp)
                };
                let Some(choice) = b
                    .progression
                    .as_ref()
                    .unwrap()
                    .choices(hero, xp, &b)
                    .unwrap()
                    .pop()
                else {
                    break;
                };
                g.apply(
                    &b,
                    Command::Company(CompanyAction::Advance(id, hero.level + 1, choice.0)),
                )
                .unwrap();
            }
        }
        let surplus = g.inventory.as_ref().unwrap().stacks.clone();
        for stack in surplus.iter().filter(|s| s.worn.is_none()) {
            if let Some(price) = stack.sale(b.market.as_ref().unwrap()) {
                g.apply(
                    &b,
                    Command::Inventory(InventoryAction::Trade(
                        Trade::Sell,
                        stack.key,
                        stack.count,
                        price,
                    )),
                )
                .unwrap();
            }
        }
        for item in ["helm", "wirewalk", "derrick", "cantor", "apothecary"] {
            let (i, l) = b
                .market
                .as_ref()
                .unwrap()
                .listings
                .iter()
                .enumerate()
                .find(|(_, l)| l.item == item)
                .unwrap();
            if !bought.contains(&item)
                && g.apply(
                    &b,
                    Command::Inventory(InventoryAction::Trade(Trade::Buy, i as u32, 1, l.price)),
                )
                .is_ok()
            {
                bought.push(item);
                let s = g
                    .inventory
                    .as_ref()
                    .unwrap()
                    .stacks
                    .iter()
                    .find(|s| s.item == item)
                    .unwrap();
                g.apply(&b, Command::Inventory(InventoryAction::Equip(s.key, false)))
                    .unwrap();
            }
        }
        let goal = (g.hero.level / 4).min(5);
        let offer = g
            .board()
            .unwrap()
            .iter()
            .min_by_key(|o| o.spec.threat.abs_diff(goal))
            .unwrap();
        let tier = offer.spec.threat;
        g.apply(&b, Command::Depart(offer.id)).unwrap();
        let run = dungeon(&g);
        let boss = run
            .rooms
            .iter()
            .find(|r| r.enemy.as_deref() == Some(run.spec.boss(&b)))
            .unwrap();
        for dir in route(&run.rooms, run.rooms[0].at, boss.at) {
            g.apply(&b, Command::Walk(dir)).unwrap();
            while let Some(enc) = dungeon(&g).encounter.as_ref() {
                assert!(!enc.wiped() && enc.round < 50);
                let h = g.acting_companion().map_or(&g.hero, |m| &m.hero);
                let c = b.classes.iter().find(|c| c.id == h.class).unwrap();
                let target = enc.living().min_by_key(|f| f.hp).unwrap();
                let choices = enc.choices(h, c, &b, &[]).unwrap();
                let a = choices
                    .iter()
                    .filter(|a| {
                        a.aim == Aim::One
                            && a.dice.is_some()
                            && a.reason(enc, h).is_none()
                            && !(target.kind == "echo" && a.element == Some(Element::Void))
                    })
                    .max_by_key(|a| a.dice.as_ref().unwrap().range()[1] + a.modifier)
                    .unwrap();
                g.apply(
                    &b,
                    Command::Decide(Decision {
                        encounter: enc.room,
                        skill: a.skill,
                        targets: [target.id, 0],
                    }),
                )
                .unwrap();
            }
            let _ = g.apply(&b, Command::Take);
            if g.hero.hp < g.hero.max_hp / 2 {
                let _ = g.apply(&b, Command::Drink);
            }
        }
        let run = dungeon(&g);
        let used = run.used;
        let found = g
            .inventory
            .as_ref()
            .unwrap()
            .stacks
            .iter()
            .filter(|s| s.found && s.room.is_none())
            .map(|s| s.item.clone())
            .collect::<Vec<_>>();
        let before = g.gold;
        g.apply(&b, Command::Extract).unwrap();
        println!(
            "run {n} L{} T{tier} xp {} gold {} +{} HP {} of {} used {used} bought {} found {found:?}",
            g.hero.level,
            g.xp,
            g.gold,
            g.gold - before,
            g.hero.hp,
            g.hero.max_hp,
            bought.len()
        );
        if g.hero.level == 20 {
            break;
        }
    }
    assert_eq!(g.hero.level, 20);
    assert_eq!(bought.len(), 5);
    assert_eq!(g.company.as_ref().unwrap().active().count(), 3);
}

#[test]
fn composed_contracts_and_force_replay() {
    let (b, h) = setup();
    let mut families = BTreeSet::new();
    let mut situations = BTreeSet::new();
    let mut proofs = BTreeSet::new();
    let mut forces = BTreeSet::new();
    for seed in 0..128 {
        let mut game = Game::new("tin_bell".into(), h.clone(), seed, &b);
        game.inventory = Some(Inventory::default());
        for entry in game.board().unwrap() {
            let s = &entry.spec;
            let plan = Director::new(&b).situation(s).unwrap();
            families.insert(s.family.clone());
            let mut g = game.clone();
            g.apply(&b, Command::Depart(entry.id)).unwrap();
            let run = dungeon(&g);
            let keeper = run
                .rooms
                .iter()
                .find(|r| r.enemy.as_deref() == Some(s.boss(&b)))
                .map(|r| r.at);
            if plan.mission == Mission::Direct && s.case(&b).unwrap().goal == Goal::Negotiate {
                assert!(plan.witness);
            }
            let mut sites = vec![];
            for (i, room) in run.rooms.iter().enumerate() {
                if let Some(c) = run.field.as_ref().unwrap().contact(&b, s, i) {
                    route_avoiding(&run.rooms, run.rooms[0].at, room.at, keeper);
                    sites.push((i, c.alias));
                }
            }
            assert_eq!(
                sites.len(),
                1 + usize::from(plan.witness) + usize::from(plan.danger)
            );
            if s.family == "crypt" && s.case.as_deref() == Some("counterfeit") {
                let new_mission = situations.insert(format!("{:?}", plan.mission));
                let new_proof = proofs.insert(format!("{:?}", plan.proof));
                if new_mission || new_proof {
                    println!(
                        "Twice Buried seed {seed} offer {}: {} / {:?} / {:?} / {sites:?}",
                        entry.id, plan.cause.name, plan.mission, plan.proof
                    );
                }
            }
            for (i, alias) in sites {
                if alias == "witness" || forces.contains(&alias) {
                    continue;
                }
                let mut copy = g.clone();
                let Context::Dungeon(r) = &mut copy.context else {
                    unreachable!()
                };
                r.position = i;
                copy.hero.hp = 1;
                let before = copy.clone();
                let (slot, hp, text) = copy.preview_force(&b).unwrap();
                assert_eq!(before, copy);
                assert_eq!(hp, 0);
                assert_eq!(text.contains("Forfeit"), alias == "job");
                let cmd = Command::Interact(slot, Verb::Force);
                let mut resumed: Game =
                    serde_json::from_slice(&serde_json::to_vec(&copy).unwrap()).unwrap();
                let events = copy.apply(&b, cmd).unwrap();
                assert_eq!(events, resumed.apply(&b, cmd).unwrap());
                assert_eq!(copy, resumed);
                assert!(matches!(&events[0],Event::Interaction(o) if o.text==text));
                assert_eq!(copy.hero.hp, hp);
                assert!(copy.hero.health.sick);
                rejected(&mut copy, &b, cmd);
                forces.insert(alias);
            }
        }
    }
    assert_eq!(
        (families.len(), situations.len(), proofs.len(), forces.len()),
        (5, 3, 3, 2)
    );
}

#[test]
fn field_routes_replay_and_custody() {
    // Release seven always issued all three contacts.
    let (mut book, h) = setup();
    book.release.version = 7;
    let mut cases = BTreeSet::new();
    let mut failed = false;
    let mut referred = false;
    let mut traded = false;
    for seed in 0..128 {
        let mut g = Game::new("tin_bell".into(), h.clone(), seed, &book);
        g.inventory = Some(Inventory::default());
        let offer = g.board().unwrap()[0].spec.clone();
        cases.insert(offer.case.clone().unwrap());
        g.apply(&book, Command::Depart(0)).unwrap();
        let run = dungeon(&g);
        let field = run.field.as_ref().unwrap();
        let site = |alias: &str| {
            (0..run.rooms.len())
                .find(|&i| {
                    field
                        .contact(&book, &offer, i)
                        .is_some_and(|v| v.alias == alias)
                })
                .unwrap()
        };
        let witness = site("witness");
        let target = site("job");
        let danger = site("danger");
        let keeper = run
            .rooms
            .iter()
            .find(|r| r.enemy.as_deref() == Some(offer.boss(&book)))
            .map(|r| r.at);
        for i in [witness, target, danger] {
            let _ = route_avoiding(&run.rooms, run.rooms[0].at, run.rooms[i].at, keeper);
        }
        // Isolate interaction from patrol rolls. Walk a real open route.
        let Context::Dungeon(run) = &mut g.context else {
            unreachable!()
        };
        for room in &mut run.rooms {
            if room.enemy.as_deref() != Some(offer.boss(&book)) {
                room.enemy = None;
            }
        }
        let visit = |g: &mut Game, to: usize| {
            let r = dungeon(g);
            for dir in route_avoiding(&r.rooms, r.rooms[r.position].at, r.rooms[to].at, keeper) {
                g.apply(&book, Command::Walk(dir)).unwrap();
            }
            Command::Interact(dungeon(g).rooms[to].objects.len() as u8, Verb::Examine)
        };
        let perform = |g: &mut Game, v| {
            let r = dungeon(g);
            let c = Command::Interact(r.rooms[r.position].objects.len() as u8, v);
            g.apply(&book, c).unwrap()
        };
        visit(&mut g, witness);
        perform(&mut g, Verb::Talk);
        perform(&mut g, Verb::Help);
        visit(&mut g, danger);
        perform(&mut g, Verb::Secure);
        visit(&mut g, target);
        perform(&mut g, Verb::Investigate);
        let mut copy: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        assert_eq!(
            perform(&mut g, Verb::Resolve),
            perform(&mut copy, Verb::Resolve)
        );
        assert_eq!(g, copy);
        let slot = dungeon(&g).rooms[target].objects.len() as u8;
        rejected(&mut g, &book, Command::Interact(slot, Verb::Resolve));
        if !dungeon(&g).field.as_ref().unwrap().solved {
            perform(&mut g, Verb::Force);
            failed = true;
        }
        assert!(dungeon(&g).complete() && !dungeon(&g).boss_defeated);
        let action = |g: &mut Game, a| g.apply(&book, Command::Inventory(a)).unwrap();
        let item = g
            .inventory
            .as_ref()
            .unwrap()
            .stacks
            .iter()
            .find(|s| {
                s.room == Some(target)
                    && s.roll.is_some()
                    && book.good(&s.item).unwrap().requires.is_empty()
            })
            .cloned();
        if let Some(s) = &item {
            action(&mut g, InventoryAction::Collect(s.key, 1));
            let mut abandoned = g.clone();
            abandoned.apply(&book, Command::Abandon).unwrap();
            let lost: Game =
                serde_json::from_slice(&serde_json::to_vec(&abandoned).unwrap()).unwrap();
            let inv = lost.inventory.unwrap();
            assert!(!inv.stacks.iter().any(|x| x.key == s.key));
            let history = inv.receipt.unwrap();
            assert!(
                history.lost
                    && history
                        .finds
                        .iter()
                        .any(|x| x.key == s.key && x.roll == s.roll)
            );
            action(&mut g, InventoryAction::Drop(s.key, 1));
            action(&mut g, InventoryAction::Collect(s.key, 1));
        }
        g.apply(&book, Command::Extract).unwrap();
        if let Some(e) = g.board().unwrap().iter().find(|e| e.spec.followup) {
            assert_eq!(e.spec.family, offer.family);
            let mut follow = g.clone();
            follow.apply(&book, Command::Depart(e.id)).unwrap();
            assert!(
                dungeon(&follow)
                    .rooms
                    .iter()
                    .all(|r| r.enemy.as_deref() != Some(offer.boss(&book)))
            );
            referred = true;
        }
        let Some(mut s) = item else { continue };
        s.found = false;
        s.room = None;
        let k = s.key;
        let trade = |kind, price| InventoryAction::Trade(kind, k, 1, price);
        let price = s.sale(book.market.as_ref().unwrap()).unwrap();
        action(&mut g, InventoryAction::Equip(k, false));
        action(&mut g, InventoryAction::Remove(k));
        action(&mut g, trade(Trade::Deposit, 0));
        action(&mut g, trade(Trade::Withdraw, 0));
        action(&mut g, trade(Trade::Sell, price));
        rejected(
            &mut g,
            &book,
            Command::Inventory(trade(Trade::Buyback, price + 1)),
        );
        g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        action(&mut g, trade(Trade::Buyback, price));
        rejected(
            &mut g,
            &book,
            Command::Inventory(trade(Trade::Buyback, price)),
        );
        assert_eq!(
            g.inventory
                .as_ref()
                .unwrap()
                .stacks
                .iter()
                .find(|x| x.key == k),
            Some(&s)
        );
        g.initialize_company(&book, engine::CharacterId(5.try_into().unwrap()))
            .unwrap();
        let id = g.company.as_ref().unwrap().candidates[0].key();
        g.apply(&book, Command::Company(CompanyAction::Hire(id, 0)))
            .unwrap();
        if let Ok(preview) = g.outfit_preview(&book, id, k, Some(false)) {
            action(&mut g, InventoryAction::Outfit(id, k, Some(false)));
            assert_eq!(g.company.as_ref().unwrap().members[0].hero, preview.0);
            g.apply(&book, Command::Company(CompanyAction::Dismiss(id)))
                .unwrap();
            assert_eq!(
                g.inventory
                    .as_ref()
                    .unwrap()
                    .stacks
                    .iter()
                    .find(|x| x.key == k),
                Some(&s)
            );
            traded = true;
        }
    }
    assert_eq!(cases.len(), book.guide.as_ref().unwrap().cases.len());
    assert!(failed && traded && referred)
}

#[test]
fn injured_sentry_honors_forecast_then_changes_one_attack() {
    use engine::{encounter::Encounter, resolution::Stream};
    let (book, hero) = setup();
    let mut game = Game::new("inn".into(), hero, 13, &book);
    game.apply(&book, Command::Depart(0)).unwrap();
    let e = book.enemies.iter().find(|e| e.id == "sentry").unwrap();
    let Context::Dungeon(run) = &mut game.context else {
        unreachable!()
    };
    run.position = 1;
    run.rooms[1].enemy = Some(e.id.clone());
    let mut battle = Encounter::begin(
        1,
        0,
        e,
        0,
        false,
        &mut game.hero,
        &book,
        &mut Stream::new(7),
    )
    .unwrap();
    let promised = battle.foes[0].intent;
    battle.foes[0].hp = 1;
    run.encounter = Some(Box::new(battle));
    let mut actions = vec![];
    for _ in 0..6 {
        let forecast = dungeon(&game).encounter.as_ref().unwrap().foes[0].intent;
        let events = game
            .apply(
                &book,
                Command::Decide(Decision {
                    skill: Skill::Defend,
                    encounter: 1,
                    targets: [0, 0],
                }),
            )
            .unwrap();
        let Event::Combat(None, records) = &events[0] else {
            panic!()
        };
        for record in records {
            let Record(_, 1, _, Fact::Intent(executed)) = *record else {
                continue;
            };
            assert_eq!(forecast, executed);
            actions.push(executed);
        }
    }
    assert_eq!(actions[0], promised);
    assert!(
        actions
            .windows(2)
            .any(|pair| pair == [Intent::Crush, Intent::Brace])
    );
    assert!(
        actions
            .windows(2)
            .any(|pair| pair == [Intent::Crush, Intent::Attack])
    );
}

// Isolate field decisions from travel and combat. The board, layout, rolls
// and offers are generated normally. Reachability is checked separately.
fn field_site(g: &mut Game, book: &Book, alias: &str) -> Option<u8> {
    let Context::Dungeon(r) = &mut g.context else {
        unreachable!()
    };
    let i = (0..r.rooms.len()).find(|&i| {
        r.field
            .as_ref()
            .unwrap()
            .contact(book, &r.spec, i)
            .is_some_and(|c| c.alias == alias)
    })?;
    r.position = i;
    Some(r.rooms[i].objects.len() as u8)
}
#[test]
fn exhausted_field_guidance_tracks_legal_actions() {
    let (book, hero) = setup();
    let mut exhausted = false;
    let mut reopened = false;
    let mut forced = false;
    for seed in 0..64 {
        let mut game = Game::new("tin_bell".into(), hero.clone(), seed, &book);
        game.inventory = Some(Inventory::default());
        game.apply(&book, Command::Depart(2)).unwrap();
        let job = field_site(&mut game, &book, "job").unwrap();
        let resolve = Command::Interact(job, Verb::Resolve);
        game.apply(&book, resolve).unwrap();
        if dungeon(&game).complete() {
            continue;
        }
        rejected(&mut game, &book, resolve);
        if dungeon(&game)
            .contact(&book)
            .unwrap()
            .actions
            .contains(&Verb::Investigate)
        {
            let events = game
                .apply(&book, Command::Interact(job, Verb::Investigate))
                .unwrap();
            let Event::Interaction(result) = &events[0] else {
                unreachable!()
            };
            if dungeon(&game)
                .contact(&book)
                .unwrap()
                .actions
                .contains(&Verb::Resolve)
            {
                assert!(result.text.contains("without a roll"));
                let events = game.apply(&book, resolve).unwrap();
                assert!(matches!(&events[0],Event::Interaction(o) if o.check.is_none()));
                reopened = true;
            } else if !result.discovery {
                assert!(!result.text.to_lowercase().contains("try resolve"));
                rejected(&mut game, &book, resolve);
                exhausted = true;
            }
        }
        if !dungeon(&game).complete()
            && let Some(h) = field_site(&mut game, &book, "danger")
        {
            game.apply(&book, Command::Interact(h, Verb::Secure))
                .unwrap();
            let run = dungeon(&game);
            let view = run.contact(&book).unwrap();
            if view.actions.contains(&Verb::Force) {
                assert!(!view.actions.contains(&Verb::Secure));
                let objective = run.assignment(&book).unwrap();
                assert!(!objective.contains("secure danger") && objective.contains("force danger"));
                assert!(objective.len() <= 160);
                forced = true;
            }
        }
    }
    assert!(exhausted && reopened && forced);
}

#[test]
fn twice_buried_changes_resolution() {
    let (book, hero) = setup();
    for (seed, id, site, action) in [
        (5, 0, "danger", Verb::Force),
        (7, 0, "witness", Verb::Help),
        (13, 3, "job", Verb::Investigate),
    ] {
        let mut g = Game::new("tin_bell".into(), hero.clone(), seed, &book);
        g.inventory = Some(Inventory::default());
        g.apply(&book, Command::Depart(id)).unwrap();
        assert_eq!(dungeon(&g).spec.case.as_deref(), Some("counterfeit"));
        let slot = field_site(&mut g, &book, site).unwrap();
        if site == "witness" {
            g.apply(&book, Command::Interact(slot, Verb::Talk)).unwrap();
        }
        let events = g.apply(&book, Command::Interact(slot, action)).unwrap();
        if site == "witness" {
            // The widow declines this roll. A history check is still available
            // at the base difficulty without credit for testimony or support.
            assert!(matches!(&events[0],Event::Interaction(o) if o.text.contains("Trust slips")));
            assert!(!dungeon(&g).field.as_ref().unwrap().note().contains("proof"));
        }
        let job = field_site(&mut g, &book, "job").unwrap();
        let result = g
            .apply(&book, Command::Interact(job, Verb::Resolve))
            .unwrap();
        let Event::Interaction(out) = &result[0] else {
            panic!()
        };
        assert_eq!(
            out.check.is_some(),
            site == "witness",
            "{events:?} {result:?}"
        );
        if let Some((skill, _, roll)) = &out.check {
            assert_eq!(skill, "history");
            assert_eq!(roll.target, 14);
        }
        assert!(dungeon(&g).complete(), "{events:?} {result:?}");
        assert_eq!(g.hero.health.sick, site == "danger");
    }
}

#[test]
fn proof_and_referral_survive_handoff() {
    let (book, h) = setup();
    let mut referred = false;
    let mut penalty = false;
    for seed in 0..128 {
        let mut g = Game::new("tin_bell".into(), h.clone(), seed, &book);
        let mut inv = Inventory::default();
        inv.origin = serde_json::from_value(
            serde_json::json!({"skills":[],"traits":["Resolve"],"luck":false}),
        )
        .unwrap();
        g.inventory = Some(inv);
        g.apply(&book, Command::Depart(0)).unwrap();
        let site = |g: &mut Game, alias: &str| field_site(g, &book, alias);
        let Some(witness) = site(&mut g, "witness") else {
            continue;
        };
        g.apply(&book, Command::Interact(witness, Verb::Talk))
            .unwrap();
        g.apply(&book, Command::Interact(witness, Verb::Help))
            .unwrap();
        let job = site(&mut g, "job").unwrap();
        if dungeon(&g)
            .contact(&book)
            .unwrap()
            .actions
            .contains(&Verb::Investigate)
        {
            let events = g
                .apply(&book, Command::Interact(job, Verb::Investigate))
                .unwrap();
            let Event::Interaction(out) = &events[0] else {
                panic!()
            };
            let (_, _, roll) = out.check.as_ref().unwrap();
            assert_eq!(
                roll.bonus,
                g.hero.check_bonus("investigation", g.hero.attributes[3]) - 2
            );
            assert!(out.text.contains("Traits -2"));
            penalty = true;
        }
        g.apply(&book, Command::Interact(job, Verb::Resolve))
            .unwrap();
        if !dungeon(&g).field.as_ref().unwrap().solved {
            continue;
        }
        g.apply(&book, Command::Extract).unwrap();
        let Some(id) = g
            .board()
            .unwrap()
            .iter()
            .find(|e| e.spec.followup)
            .map(|e| e.id)
        else {
            continue;
        };
        assert!(
            g.inventory
                .as_ref()
                .unwrap()
                .receipt
                .as_ref()
                .unwrap()
                .story
                .as_ref()
                .unwrap()
                .contains("Talk for proof")
        );
        let mut resumed: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        resumed.apply(&book, Command::Depart(id)).unwrap();
        let witness = site(&mut resumed, "witness").unwrap();
        resumed
            .apply(&book, Command::Interact(witness, Verb::Talk))
            .unwrap();
        assert!(
            dungeon(&resumed)
                .field
                .as_ref()
                .unwrap()
                .note()
                .contains("proof found")
        );
        referred = true;
        if penalty {
            break;
        }
    }
    assert!(penalty && referred);
}

#[test]
fn treatment_tools_and_training_are_distinct() {
    let data = termyra_content::load(ROOT).unwrap();
    let d = data.data();
    let book = termyra_content::load_play(ROOT, d).unwrap();
    let mut build = d.recommend("human", "mage", Some("scholar")).unwrap();
    build.traits = vec!["iron_memory".into(), "restless".into()];
    let origin = book.guide.as_ref().unwrap().background(&build);
    assert_eq!(origin.initiative(), 1);
    let (actor, grants) = d.resolve(&build).unwrap();
    let class = book.classes.iter().find(|c| c.id == "mage").unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
    let mut g = Game::new("tin_bell".into(), hero, 37, &book);
    g.initialize_inventory(
        &book,
        &["spellbook", "field_journal", "lockpick"].map(String::from),
        &actor,
    )
    .unwrap();
    let kit = g.inventory.as_ref().unwrap();
    assert!(!kit.trained("sleight_of_hand"));
    assert_eq!(g.hero.skills["sleight_of_hand"], 1);
    assert_eq!(kit.base_skills(&book).unwrap()["investigation"], 1);
    assert_eq!(
        origin.check(&g.hero, "investigation", g.hero.attributes[3], 1),
        g.hero.check_bonus("investigation", g.hero.attributes[3]) + 2
    );
    let remove = InventoryAction::Remove(1);
    let proposed = g.comparison(&book, remove).unwrap();
    assert_eq!(proposed.skills["arcana"] + 1, g.hero.skills["arcana"]);
    g.apply(&book, Command::Inventory(remove)).unwrap();
    assert_eq!(g.hero, proposed);
    let attack = g.hero.attack_bonus();
    let ability = g.hero.ability_bonus();
    g.hero.health.sick = true;
    assert_eq!(
        (g.hero.attack_bonus(), g.hero.ability_bonus()),
        (attack - 1, ability - 1)
    );
    g.pack.push("brine".into());
    g.apply(&book, Command::Depart(0)).unwrap();
    g.apply(&book, Command::Drink).unwrap();
    assert!(g.hero.health.clear() && g.pack.is_empty());
    assert_eq!(g.hero.attack_bonus(), attack);
}

#[test]
fn root_waits_for_heavy_strike_across_company_actions() {
    let (book, h) = setup();
    let mut game = Game::new("tin_bell".into(), h, 37, &book);
    game.initialize_company(&book, engine::CharacterId(3.try_into().unwrap()))
        .unwrap();
    let team = game.company.as_ref().unwrap();
    game.apply(
        &book,
        Command::Company(CompanyAction::Hire(
            team.candidates[0].key(),
            team.fee(&book).unwrap(),
        )),
    )
    .unwrap();
    game.apply(&book, Command::Depart(0)).unwrap();
    enter_guard(&mut game, &book);
    let Context::Dungeon(run) = &mut game.context else {
        panic!()
    };
    let b = run.encounter.as_mut().unwrap();
    let other = if b.actor() == 0 { b.allies[0].id } else { 0 };
    let foe = &mut b.foes[0];
    foe.effects.0 = vec![
        (Condition::Root, 2),
        (Condition::Mark, 2),
        (Condition::Expose, 2),
        (Condition::Weaken, 2),
    ];
    foe.intent = Intent::Crush;
    let id = foe.id;
    b.pending = [b.actor(), other, id].into();
    let defend = Command::Decide(Decision {
        encounter: b.room,
        skill: Skill::Defend,
        targets: [0; 2],
    });
    game.apply(&book, defend).unwrap();
    game.apply(&book, defend).unwrap();
    let b = dungeon(&game).encounter.as_ref().unwrap();
    assert!(b.log.iter().any(|r| r.1 == id && r.3 == Fact::Interrupted));
    assert_eq!(b.foes[0].effects.get(Condition::Root), 0);
    for c in [Condition::Mark, Condition::Expose] {
        assert!(b.foes[0].effects.get(c) > 0);
    }
}

#[test]
fn full_health_support_has_real_targets() {
    let (book, mut h) = setup();
    for name in ["Hallow", "Beacon"] {
        let c = book
            .classes
            .iter()
            .find(|c| c.skills.iter().any(|a| a.name == name))
            .unwrap();
        h.level = 5;
        h.path = c
            .skills
            .iter()
            .find(|a| a.name == name)
            .unwrap()
            .path
            .clone();
        h.class = c.id.clone();
        h.points = c.capacity;
        let choice = engine::encounter::Choice::list(&h, c, &book, &[])
            .unwrap()
            .into_iter()
            .find(|a| a.name == name)
            .unwrap();
        assert!(choice.availability(None, &h).is_none());
        let mut game = Game::new("tin_bell".into(), h.clone(), 37, &book);
        game.initialize_company(&book, engine::CharacterId(3.try_into().unwrap()))
            .unwrap();
        let t = game.company.as_ref().unwrap();
        game.apply(
            &book,
            Command::Company(CompanyAction::Hire(
                t.candidates[0].key(),
                t.fee(&book).unwrap(),
            )),
        )
        .unwrap();
        game.apply(&book, Command::Depart(0)).unwrap();
        enter_guard(&mut game, &book);
        let b = dungeon(&game).encounter.as_ref().unwrap();
        assert_eq!(
            b.ally_choices(&choice, &game.hero, game.company.as_ref())
                .len(),
            2
        );
        let mut battle = b.founder_view().unwrap();
        let ally = battle.allies[0].id;
        battle.pending = [0, ally].into();
        let room = battle.room;
        let Context::Dungeon(run) = &mut game.context else {
            panic!()
        };
        run.encounter = Some(Box::new(battle));
        let before = game.hero.points;
        game.apply(
            &book,
            Command::Decide(Decision {
                encounter: room,
                skill: choice.skill,
                targets: [0, 1],
            }),
        )
        .unwrap();
        let b = dungeon(&game).encounter.as_ref().unwrap();
        assert_eq!(game.hero.points, before - choice.cost);
        assert_eq!(
            b.effects_for(0).unwrap().get(Condition::Ward),
            if name == "Beacon" { 4 } else { 5 }
        );
        assert_eq!(b.actor(), ally);
    }
}
