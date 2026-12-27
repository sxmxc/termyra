use game_rules::{
    adventure::*,
    combat::{Condition, *},
    creation::Draft,
};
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
        &book,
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
    let mut missing: BTreeSet<_> = book.sites.iter().map(|s| &s.id).collect();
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
            assert!(site.spec.quest.is_none());
            for id in &site.spec.sites {
                missing.remove(id);
            }
            game.apply(&book, Command::Depart(site.id)).unwrap();
            assert!(game.valid_world(&book), "{} {seed}", family.id);
            let r = run(&game);
            assert_eq!(r.spec.generated(), Some(&site.spec));
            let first = site.spec.seed;
            let initial = choices(r);
            quiet |= r.groups.is_empty();
            populated |= !r.groups.is_empty();
            shapes.insert((r.rooms.len(), r.paths.len(), r.groups.len()));
            assert!(!game.complete(&book));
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
    assert!(
        missing.is_empty(),
        "No independent visit reached {missing:?}"
    );
}

#[test]
fn stationary_sentries_detect_without_pursuing_even_after_reload() {
    let (b, hero) = setup();
    let mut game = Game::new(hero, 0, &b);
    let archive = game
        .destinations(&b)
        .into_iter()
        .find(|e| e.spec.family == "archive")
        .unwrap();
    game.apply(&b, Command::Depart(archive.id)).unwrap();
    let Context::Dungeon(r) = &mut game.context else {
        unreachable!()
    };
    r.groups.clear();
    let link = r.paths.iter_mut().find(|p| !p.ends.contains(&0)).unwrap();
    let [site, home] = link.ends;
    r.position = site;
    r.rooms[site].visited = true;
    link.barrier = Barrier::Open;
    link.visible = true;
    r.place_group(&b, home, "seal").unwrap();
    game.apply(&b, Command::Wait).unwrap();
    let Context::Dungeon(r) = &mut game.context else {
        unreachable!()
    };
    assert!(!r.groups[0].attention.unwrap().pursuing);
    // Previously saved sighting, before the stationary check.
    r.groups[0].attention.as_mut().unwrap().pursuing = true;
    let mut resumed: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
    assert!(!run(&resumed).can_close(&b, &run(&resumed).groups[0]));
    resumed.apply(&b, Command::Wait).unwrap();
    assert_eq!(run(&resumed).groups[0].location, home);
    assert!(!run(&resumed).groups[0].attention.unwrap().pursuing);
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
    assert!(run(&g).can_close(&b, &run(&g).groups[0]));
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
    assert!(!g.complete(&b));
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
                    .find(|(_, o)| o.locked() && o.passage_to.is_some())?;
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
    let gate = &r.rooms[room].objects[usize::from(slot)];
    let definition = r
        .spec
        .definition(&b)
        .unwrap()
        .objects
        .iter()
        .find(|d| d.id == gate.id)
        .unwrap();
    let key = format!("{} key", gate.requires.as_deref().unwrap());
    assert!(gate.detail(definition).contains(&key));
    game.apply(&b, Command::Interact(slot, Verb::Unlock))
        .unwrap();
    assert!(
        !run(&game).rooms[room].objects[usize::from(slot)]
            .detail(definition)
            .contains(&key)
    );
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
    // The arrival survives reconnect and rejection. Dropping a tonic neither
    // repeats the movement nor gives the arriving group another turn.
    assert!(matches!(
        run(&game).activity.as_slice(),
        [Activity::Moved { group: 0, .. }]
    ));
    game.inventory.grant(&b, "rowan", 1, false).unwrap();
    let key = game.inventory.usable(&b).next().unwrap().0.key;
    let before = game.clone();
    game = serde_json::from_slice(&serde_json::to_vec(&before).unwrap()).unwrap();
    assert!(
        game.apply(&b, Command::Inventory(InventoryAction::Drop(key, 2)))
            .is_err()
    );
    assert_eq!(game, before);
    game.apply(&b, Command::Inventory(InventoryAction::Drop(key, 1)))
        .unwrap();
    assert!(run(&game).activity.is_empty());
    assert_eq!(run(&game).groups, run(&before).groups);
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
fn unrelated_quests_preserve_quiet_and_occupied_destinations() {
    let (book, mut hero) = setup();
    for level in [1, 10, 20] {
        hero.level = level;
        let mut compared = BTreeSet::new();
        for seed in 0..80 {
            let home = Game::new(hero.clone(), seed, &book);
            for entry in home.board().unwrap() {
                let Some(quest) = entry.spec.quest.as_ref() else {
                    continue;
                };
                let mut g = home.clone();
                g.apply(&book, Command::Depart(entry.id)).unwrap();
                let r = run(&g);
                let coords: Vec<_> = r.rooms.iter().map(|q| q.at).collect();
                let mut free = entry.spec.clone();
                free.quest = None;
                let plain = construct(&book, &free, &coords).unwrap();
                assert_eq!(
                    r.paths,
                    connections(&plain, free.definition(&book)).unwrap()
                );
                for (i, plan) in plain.iter().enumerate() {
                    assert_eq!(plan.enemy.as_deref(), r.enemy(i));
                    assert_eq!(plan.archetype, r.rooms[i].archetype);
                    assert_eq!(plan.lower, r.rooms[i].lower);
                    assert_eq!(plan.gold, r.rooms[i].gold);
                    for stack in g.inventory.stacks.iter().filter(|s| s.room == Some(i)) {
                        assert!(stack.found && plan.enemy.is_some() && plan.gold > 0);
                        assert!(
                            book.treasures
                                .iter()
                                .any(|t| t.id == free.family && t.stock.contains(&stack.item))
                        );
                    }
                    for object in plan.objects.iter().filter(|o| o.reward > 0) {
                        assert!(r.rooms[i].objects.contains(object));
                    }
                }
                // Removing the reward must preserve every resolved relationship.
                for (room, plan) in r.rooms.iter().zip(&plain) {
                    assert_eq!(room.objects, plan.objects);
                }
                assert!(quest.conditions().filter_map(|c| c.key()).all(|key| {
                    r.rooms
                        .iter()
                        .flat_map(|r| &r.objects)
                        .filter_map(|o| o.state.as_ref())
                        .any(|s| s.key == key)
                }));
                compared.insert((free.family, r.groups.is_empty()));
            }
        }
        assert_eq!(
            compared.len(),
            book.families.len() * 2,
            "level {level}: {compared:?}"
        );
    }
}

#[test]
fn destination_previews_are_stable_across_reconnect_and_identifier_edits() {
    let (mut book, mut hero) = setup();
    for level in [1, 10, 20] {
        hero.level = level;
        let game = Game::new(hero.clone(), 42, &book);
        let expected = game.destinations(&book);
        let resumed: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
        assert_eq!(resumed.destinations(&book), expected);
        // Catalogue order is pinned. A consistent rename in that order
        // must preserve each stream, even when the identifier changes.
        for family in &mut book.families {
            family.id.push('_');
        }
        for site in &mut book.sites {
            for id in &mut site.families {
                id.push('_');
            }
        }
        for request in &mut book.requests {
            for family in &mut request.families {
                family.push('_');
            }
        }
        let mut renamed = expected;
        for site in &mut renamed {
            site.spec.family.push('_');
            assert_eq!(site.spec.level, level);
        }
        assert_eq!(resumed.destinations(&book), renamed);
    }
}

#[test]
fn returning_to_a_suspended_patrol_can_win_before_the_next_decision() {
    let (book, hero) = setup();
    for seed in 0..512 {
        let mut g = Game::new(hero.clone(), seed, &book);
        g.apply(&book, Command::Depart(2)).unwrap();
        let r = run(&g);
        let Some(dir) = r
            .passages(0)
            .into_iter()
            .find(|p| {
                p.barrier == Barrier::Open
                    && r.groups.iter().any(|group| {
                        group.attitude == Attitude::Hostile
                            && r.rooms[group.location].at == r.rooms[0].at.step(p.dir)
                            && group.members.iter().any(|f| f.kind != group.lead)
                    })
            })
            .map(|p| p.dir)
        else {
            continue;
        };
        let admitted = r.clone();
        g.apply(&book, Command::Walk(dir)).unwrap();
        let Some(battle) = run(&g).encounter.as_ref() else {
            continue;
        };
        assert!(run(&g).matches_checkpoint(&admitted));
        let mut damaged = run(&g).clone();
        damaged.encounter.as_mut().unwrap().foes.pop();
        assert!(!damaged.matches_checkpoint(&admitted));
        if g.hero.hp == 0 {
            continue;
        }
        let retreat = Command::Decide(Decision {
            encounter: battle.room,
            skill: Skill::Flee,
            targets: [0; 2],
        });
        let index = run(&g).engaged.unwrap();
        let escaped = g.apply(&book, retreat).unwrap();
        if !matches!(escaped[0], Event::Combat(Some(BattleResult::Escaped), _)) {
            continue;
        }
        // Isolate the end of an interrupted round. The lead has fallen, and
        // only an escort remains to act against a protected returning hero.
        let Context::Dungeon(r) = &mut g.context else {
            panic!()
        };
        let group = &mut r.groups[index];
        let lead = group.lead.clone();
        let battle = group.suspended.as_mut().unwrap();
        for foe in &mut battle.foes {
            foe.hp = 0;
        }
        let escort = battle.foes.iter_mut().find(|f| f.kind != lead).unwrap();
        escort.hp = 1;
        escort.intent = Intent::Attack;
        escort.target = 0;
        battle.pending = [escort.id].into();
        battle.effects = Default::default();
        battle.effects.set(Condition::Counter, 2);
        battle.effects.set(Condition::Ward, 20);
        let survivor = escort.kind.clone();
        assert!(r.matches_checkpoint(&admitted));
        let mut damaged = r.clone();
        damaged.groups[index].suspended.as_mut().unwrap().foes[0].maximum += 1;
        assert!(!damaged.matches_checkpoint(&admitted));
        assert_eq!(r.survivor(index), Some(survivor.as_str()));
        assert_eq!(r.enemy(r.groups[index].location), Some(survivor.as_str()));
        g.hero.ac = 1;
        let before = run(&g).earned;
        let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        assert!(restored.valid_world(&book));
        let events = g.apply(&book, Command::Walk(dir)).unwrap();
        assert_eq!(events, restored.apply(&book, Command::Walk(dir)).unwrap());
        assert_eq!(g, restored);
        if !matches!(events[0], Event::Victory(_)) {
            continue;
        }
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::Arrived { revisit: true, .. }))
        );
        let r = run(&g);
        assert!(r.encounter.is_none() && r.engaged.is_none());
        assert_eq!(r.groups[index].lead, lead);
        assert_eq!(r.groups[index].resolution, GroupResolution::Victory);
        assert_eq!(r.battles, 1);
        let xp = before + u32::from(book.progression.encounter);
        assert_eq!(r.earned, xp);
        assert!(
            g.inventory
                .stacks
                .iter()
                .any(|s| s.room == Some(r.position))
        );
        assert!(g.valid_world(&book));
        let inventory = g.inventory.clone();
        g.apply(&book, Command::Wait).unwrap();
        assert_eq!(run(&g).earned, xp);
        assert_eq!(g.inventory, inventory);
        return;
    }
    panic!("expected a resumed escort attack to trigger a decisive counter");
}
