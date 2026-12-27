use game_rules::{adventure::Condition as Objective, combat::Condition};
use game_rules::{adventure::*, combat::*, creation::Draft};
use std::collections::{BTreeSet, VecDeque};
const ROOT: &str = "../../content";

fn carried<'a>(g: &'a Game, id: &str, found: bool) -> &'a Stack {
    g.inventory
        .stacks
        .iter()
        .find(|s| s.item == id && s.found == found && s.room.is_none())
        .unwrap()
}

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
// Arrange a high-cost opponent independently of board selection or room order.
fn elite_lead<'a>(family: &'a Family, book: &Book) -> &'a String {
    family
        .inhabitants
        .iter()
        .find(|id| {
            book.enemies
                .iter()
                .any(|e| &e.id == *id && e.rank == Rank::Elite)
        })
        .expect("production family with an elite")
}

fn resolve_group(r: &mut Expedition, b: &Book, result: GroupResolution) {
    let spec = r.spec.generated().unwrap();
    let lead = spec
        .inhabitants
        .iter()
        .find(|id| spec.requires_group(id))
        .unwrap_or_else(|| elite_lead(spec.definition(b).unwrap(), b))
        .clone();
    if !r.groups.iter().any(|g| g.lead == lead) {
        r.place_group(b, r.rooms.len() - 1, &lead).unwrap();
    }
    let guard = r
        .groups
        .iter_mut()
        .filter(|g| g.lead == lead)
        .min_by_key(|g| g.home)
        .unwrap();
    guard.members.clear();
    guard.resolution = result;
}
fn generated_mut(r: &mut Expedition) -> &mut Offer {
    let Destination::Generated(c) = &mut r.spec else {
        panic!("expected procedural expedition")
    };
    c
}
fn arrange_encounter(r: &mut Expedition, b: &Book, i: usize, lead: &str) {
    r.place_group(b, i, lead).unwrap();
    let index = r.groups.iter().position(|g| g.home == i).unwrap();
    r.engaged = Some(index);
    r.groups[index].members.clear();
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
fn route(run: &Expedition, from: Place, to: Place) -> Vec<Direction> {
    route_avoiding(run, from, to, None)
}
fn route_avoiding(
    run: &Expedition,
    from: Place,
    to: Place,
    avoid: Option<Place>,
) -> Vec<Direction> {
    let mut queue = VecDeque::from([(from, vec![])]);
    let mut seen = BTreeSet::from([from]);
    while let Some((at, steps)) = queue.pop_front() {
        if at == to {
            return steps;
        }
        let index = run.rooms.iter().position(|r| r.at == at).unwrap();
        for link in run.passages(index) {
            let p = at.step(link.dir);
            if link.barrier == Barrier::Open && Some(p) != avoid && seen.insert(p) {
                let mut path = steps.clone();
                path.push(link.dir);
                queue.push_back((p, path))
            }
        }
    }
    panic!("unreachable")
}
#[test]
fn editorial_changes_preserve_generation_and_streams() {
    let (book, hero) = setup();
    let (mut edited, _) = setup();
    for family in &mut edited.families {
        for room in &mut family.rooms {
            room.description = "A revised room.".into();
        }
    }
    for seed in 0..12 {
        let start = |b: &Book| {
            let mut game = Game::new(hero.clone(), seed, b);
            game.apply(b, Command::Depart(0)).unwrap();
            game
        };
        assert_eq!(start(&book), start(&edited));
    }
}

#[test]
fn altered_resource_label_is_cosmetic_and_recovery_only_spends_a_real_gain() {
    let (mut book, hero) = setup();
    let class = book
        .classes
        .iter_mut()
        .find(|c| c.id == hero.class)
        .unwrap();
    class.resource = "Starlight".into();
    class.rest_empty = false;
    class.reset_after_battle = false;
    class.gain = Some(ResourceGain {
        on: GainOn::MainAction {
            free_only: false,
            exclude_flee: true,
        },
        amount: 1,
        once_per_battle: true,
    });
    assert!(class.valid_resource());
    let mut game = (0..32)
        .map(|seed| Game::new(hero.clone(), seed, &book))
        .find(|g| !g.board().unwrap()[0].spec.inhabitants.is_empty())
        .unwrap();
    game.apply(&book, Command::Rest).unwrap();
    let cap = game.hero.points;
    assert!(cap > 0);
    game.apply(&book, Command::Depart(0)).unwrap();
    enter_guard(&mut game, &book);
    let defend = Command::Decide(Decision {
        encounter: dungeon(&game).encounter.as_ref().unwrap().room,
        skill: Skill::Defend,
        targets: [0; 2],
    });
    game.apply(&book, defend.clone()).unwrap();
    assert!(!dungeon(&game).encounter.as_ref().unwrap().reclaimed());
    game.hero.points = cap - 1;
    game.apply(&book, defend.clone()).unwrap();
    assert_eq!(game.hero.points, cap);
    assert!(dungeon(&game).encounter.as_ref().unwrap().reclaimed());
    let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
    restored.hero.points = cap - 1;
    restored.apply(&book, defend).unwrap();
    assert_eq!(restored.hero.points, cap - 1);
}

#[test]
fn wounded_group_retains_its_dead_lead_and_living_escort_on_contact() {
    let (book, hero) = setup();
    let mut game = Game::new(hero, 13, &book);
    game.apply(&book, Command::Depart(0)).unwrap();
    let Context::Dungeon(r) = &mut game.context else {
        unreachable!()
    };
    let open = r
        .passages(0)
        .into_iter()
        .find(|p| p.barrier == Barrier::Open)
        .unwrap()
        .dir;
    let room = r
        .rooms
        .iter()
        .position(|a| a.at == r.rooms[0].at.step(open))
        .unwrap();
    generated_mut(r).threat = 2;
    r.groups.clear();
    r.place_group(&book, room, "rat").unwrap();
    let g = &mut r.groups[0];
    g.population = None;
    g.attitude = Attitude::Hostile;
    assert_eq!(g.members.len(), 2);
    g.members[0].hp = 0;
    g.members[1].hp = 1;
    let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
    for game in [&mut game, &mut restored] {
        game.apply(&book, Command::Walk(open)).unwrap();
        let r = dungeon(game);
        let fight = r.encounter.as_ref().unwrap();
        assert!(r.groups[0].members.is_empty());
        assert_eq!(
            fight.living().map(|f| (f.id, f.hp)).collect::<Vec<_>>(),
            vec![(2, 1)]
        );
        assert!(!fight.pending.contains(&1));
        assert_eq!(r.earned, 0);
        assert!(!r.secured(room));
    }
    assert_eq!(game, restored);
}

#[test]
fn generate_and_reconstruct() {
    let (book, hero) = setup();
    let mut variants = BTreeSet::new();
    let mut examples = BTreeSet::new();
    let mut layouts = BTreeSet::new();
    for seed in 0..256 {
        let mut game = Game::new(hero.clone(), seed, &book);
        game.apply(&book, Command::Depart((seed % 4) as u32))
            .unwrap();
        let run = dungeon(&game);
        let places: Vec<_> = run.rooms.iter().map(|r| r.at).collect();
        let plan = construct(&book, run.spec.generated().unwrap(), &places).unwrap();
        assert_eq!(plan.len(), run.rooms.len());
        for (i, room) in plan.iter().enumerate() {
            assert_eq!(room.room, run.rooms[i]);
            assert_eq!(room.enemy.as_deref(), run.enemy(i));
            assert_eq!(room.links.as_ref().unwrap().len(), run.passages(i).len());
            for passage in room.links.iter().flatten() {
                assert!(run.passages(i).contains(passage));
            }
        }
        let length = run
            .rooms
            .iter()
            .enumerate()
            .filter(|(i, _)| run.passages(*i).iter().any(|l| l.barrier == Barrier::Open))
            .map(|(_, r)| route(run, places[0], r.at).len())
            .max()
            .unwrap();
        let mut drawn = run.spec.generated().unwrap().inhabitants.clone();
        let mut placed = run
            .groups
            .iter()
            .map(|g| g.lead.clone())
            .collect::<Vec<_>>();
        drawn.sort();
        placed.sort();
        assert_eq!(drawn, placed);
        assert!(length >= 3.max(places.len() / 2));
        let f = run.spec.definition(&book).unwrap();
        let mut hidden = 0;
        let mut locked = 0;
        let mut edges = 0;
        for (i, r) in run.rooms.iter().enumerate() {
            let links = run.passages(i);
            edges += links.len();
            for o in &r.objects {
                if o.state.is_some() {
                    assert!(book.entity(&o.id).is_some());
                    continue;
                }
                let d = f.objects.iter().find(|d| d.id == o.id).unwrap();
                if d.passage.is_some() {
                    let barrier = if d.passage == Some(Barrier::Locked) {
                        locked += 1;
                        Barrier::Locked
                    } else {
                        hidden += 1;
                        Barrier::Hidden
                    };
                    assert!(links.iter().any(|l| l.barrier == barrier))
                }
                if o.locked() {
                    let fit = format!("The {} key fits.", f.exploration.key);
                    assert!(o.detail(d).ends_with(&fit));
                    let mut unlocked = o.clone();
                    unlocked.lock = Gate::Resolved(Verb::Unlock);
                    assert!(!unlocked.detail(d).contains(&fit));
                    let key = run
                        .rooms
                        .iter()
                        .find(|room| {
                            room.objects
                                .iter()
                                .any(|item| item.key.is_some() && item.key == o.requires)
                        })
                        .unwrap();
                    route(run, places[0], key.at);
                }
                if o.reward > 0
                    && run.enemy(i).is_none()
                    && r.at.0.abs() + r.at.1.abs() <= 1
                    && links.iter().any(|l| l.barrier == Barrier::Open)
                    && route(run, places[0], r.at).len() == 1
                {
                    assert!(o.hazard.is_some());
                }
            }
        }
        assert_eq!(run.rooms[0].gold, 0);
        assert!(!game.inventory.stacks.iter().any(|s| s.room == Some(0)));
        let loops = edges / 2 + 1 - places.len();
        variants.insert((
            hidden,
            locked,
            loops > 0,
            run.passages(0).len(),
            run.enemy(1).is_some(),
        ));
        if examples.insert(f.id.clone()) {
            println!(
                "seed {seed} offer {} {} · {} rooms · distance {length} · {loops} loops · {locked} locks · {hidden} secrets",
                seed % 4,
                run.spec.generated().unwrap().name,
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
            assert!(route(run, places[0], *p).len() <= length);
        }
        let mut invalid = places.clone();
        invalid[1] = places[0];
        assert!(construct(&book, run.spec.generated().unwrap(), &invalid).is_err());
        invalid[1] = Place(8, 8);
        assert!(construct(&book, run.spec.generated().unwrap(), &invalid).is_err());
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
// Controlled tactical tests isolate a patrol from other responding inhabitants.
fn enter_guard(game: &mut Game, book: &Book) {
    let Context::Dungeon(run) = &mut game.context else {
        panic!()
    };
    let guard = run
        .groups
        .iter()
        .filter(|g| g.present())
        .min_by_key(|g| g.location)
        .unwrap()
        .location;
    for group in &mut run.groups {
        group.population = None;
        group.attitude = Attitude::Hostile;
    }
    let run = dungeon(game);
    let goal = &run.rooms[guard];
    for d in route(run, run.rooms[0].at, goal.at) {
        game.apply(book, Command::Walk(d)).unwrap();
        if dungeon(game).encounter.is_some() {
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
            let hero = Hero::initialize(player.actor(), player.grants(), 1, class, &book).unwrap();
            assert_eq!(
                hero.hp,
                class.hit_die as i16 + game_rules::modifier(player.actor().attributes[2])
            );
            let mut game = Game::new(hero, 13, &book);
            let ids = player
                .grants()
                .iter()
                .map(|g| g.item.clone())
                .collect::<Vec<_>>();
            game.initialize_inventory(&book, &ids).unwrap();
            assert!(game.load(&book).unwrap() <= 36);
            game.hero.points = class.capacity;
            game.apply(&book, Command::Rest).unwrap();
            assert_eq!(
                game.hero.points,
                if class.rest_empty { 0 } else { class.capacity }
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
            if game.hero.points < class.skills[0].cost {
                rejected(&mut game, &book, cast.clone());
                game.apply(&book, defend).unwrap();
            }
            game.apply(&book, cast).unwrap();
        }
    }
}
#[test]
fn narrative_collisions_preserve_boards_layouts_and_draws() {
    let (book, hero) = setup();
    let (mut edited, _) = setup();
    edited.home.name = "Renamed".into();
    for d in &mut edited.entities {
        d.name = "Same subject".into();
    }
    for seed in 0..128 {
        let mut a = Game::new(hero.clone(), seed, &book);
        let mut b = Game::new(hero.clone(), seed, &edited);
        assert_eq!(a, b);
        for index in [seed as usize % 4, 0] {
            let id = a.board().unwrap()[index].id;
            for (game, defs) in [(&mut a, &book), (&mut b, &edited)] {
                game.apply(defs, Command::Depart(id)).unwrap();
            }
            assert_eq!(a, b);
            for (game, defs) in [(&mut a, &book), (&mut b, &edited)] {
                let Context::Dungeon(r) = &mut game.context else {
                    panic!()
                };
                r.rooms[1].visited = true;
                game.apply(defs, Command::Abandon).unwrap();
            }
            assert_eq!(a.board(), b.board());
            // Receipts deliberately retain the wording at settlement.
            b.record = a.record.clone();
            assert_eq!(a, b);
        }
    }
}

#[test]
fn private_board_compatibility_and_non_mutating_reads() {
    let (mut book, hero) = setup();
    let original = Game::new(hero.clone(), 42, &book);
    let mut game: Game = serde_json::from_value(serde_json::to_value(&original).unwrap()).unwrap();
    assert_eq!(game, original);
    assert_eq!(game, Game::new(hero.clone(), 42, &book));
    for _ in 0..5 {
        assert_eq!(game.board(), original.board());
    }
    assert_eq!(game, original);
    game.apply(&book, Command::Rest).unwrap();
    assert_eq!(game.board(), original.board());
    assert_eq!(game.seconds, u64::from(Game::REST_SECONDS));
    rejected(&mut game, &book, Command::Depart(99));
    book.release.board_tiers = vec![2, 0, 1, 0, 3, 2];
    let game = Game::new(hero, 91, &book);
    let last = game.board().unwrap()[5].clone();
    let mut saved = serde_json::to_value(game).unwrap();
    let mut obsolete = saved.clone();
    obsolete["home"] = "removed".into();
    assert!(serde_json::from_value::<Game>(obsolete).is_err());
    saved["board"]["entries"].as_array_mut().unwrap().reverse();
    let mut game: Game = serde_json::from_value(saved).unwrap();
    game.apply(&book, Command::Depart(last.id)).unwrap();
    assert_eq!(dungeon(&game).spec.generated(), Some(&last.spec));
    assert!(game.board().is_none());
    rejected(&mut game, &book, Command::Depart(last.id));
}

#[test]
fn discover_backtrack_and_unlock_once() {
    use Verb::*;
    let (book, hero) = setup();
    let mut coverage = BTreeSet::new();
    let (mut unresolved, _) = setup();
    for f in &mut unresolved.families {
        for t in f.objects.iter_mut().filter_map(|d| d.technique.as_mut()) {
            t.check.skill.clear();
        }
    }
    for seed in 0..512 {
        let mut game = Game::new(hero.clone(), seed, &book);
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
        let spec = run.spec.generated().unwrap();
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
                    .filter(|(_, o)| o.state.is_none())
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
            active.groups.clear();
            let act = |v| Command::Interact(slot, v);
            sample.apply(&book, act(Examine)).unwrap();
            let obj = &dungeon(&sample).rooms[i].objects[slot as usize];
            assert!(!obj.detected);
            rejected(&mut sample, &book, act(Disarm));
            let mut resumed: Game =
                serde_json::from_slice(&serde_json::to_vec(&sample).unwrap()).unwrap();
            let verb = if let Some(t) = &def.technique {
                if t.healing > 0 {
                    rejected(&mut sample, &book, act(t.verb));
                    sample.hero.hp -= 1;
                    resumed.hero.hp -= 1;
                    if t.cost > 0 {
                        sample.hero.points = 0;
                        rejected(&mut sample, &book, act(t.verb));
                        sample.hero.points = t.cost;
                        resumed.hero.points = t.cost;
                    }
                }
                rejected(&mut sample, &unresolved, act(t.verb));
                t.verb
            } else if def.cache == Some(Open) {
                Search
            } else if def.key_source {
                Take
            } else if let Some(passage) = def.passage {
                if passage == Barrier::Locked {
                    Pick
                } else {
                    Pull
                }
            } else {
                Read
            };
            let mut all = (verb == Take).then(|| sample.clone());
            let events = sample.apply(&book, act(verb)).unwrap();
            assert_eq!(events, resumed.apply(&book, act(verb)).unwrap());
            if def.noise > 0 && matches!(&events[0], Event::Interaction(out) if out.discovery) {
                assert_eq!(dungeon(&sample).activity, [Activity::NoMovement]);
            }
            assert_eq!(sample, resumed);
            rejected(&mut sample, &book, act(verb));
            match verb {
                Search => {
                    assert!(matches!(
                        &events[0],
                        Event::Interaction(Outcome { check: Some(_), .. })
                    ));
                    if let Some(k) = dungeon(&sample).rooms[i].objects[slot as usize]
                        .requires
                        .clone()
                    {
                        rejected(&mut sample, &book, act(Unlock));
                        if let Context::Dungeon(r) = &mut sample.context {
                            r.keys.push(k)
                        }
                        sample.apply(&book, act(Unlock)).unwrap();
                    }
                    let events = sample.apply(&book, act(Open)).unwrap();
                    let reward = dungeon(&sample).rooms[i].objects[slot as usize].reward;
                    if reward == 0
                        && dungeon(&sample).rooms[i].objects[slot as usize]
                            .key
                            .is_some()
                    {
                        sample.apply(&book, act(Loot)).unwrap();
                        assert_eq!(
                            dungeon(&sample).keys.as_slice(),
                            std::slice::from_ref(&f.exploration.key)
                        );
                        rejected(&mut sample, &book, act(Loot));
                        continue;
                    }
                    if reward == 0 {
                        rejected(&mut sample, &book, act(Loot));
                        assert!(
                            dungeon(&sample).rooms[i]
                                .objects
                                .iter()
                                .any(|o| o.state.as_ref().is_some_and(|s| s.source == Some(slot)))
                        );
                        continue;
                    }
                    assert!(
                        events
                            .iter()
                            .any(|event| matches!(event, Event::Interaction(out)
                        if out.gold == 0 && out.text.contains(&format!("{reward} gold"))))
                    );
                    let mut all = sample.clone();
                    let Context::Dungeon(run) = &mut all.context else {
                        unreachable!()
                    };
                    let room = &mut run.rooms[i];
                    let opened = &mut room.objects[usize::from(slot)];
                    opened.reward = 5;
                    let mut closed = opened.clone();
                    closed.open = false;
                    closed.requires = Some("different".into());
                    closed.lock = Gate::Pending;
                    room.objects.push(closed.clone());
                    let minimum = run.gold + u32::from(room.gold) + 5;
                    all.apply(&book, Command::Take).unwrap();
                    let after = dungeon(&all);
                    assert!(after.gold >= minimum);
                    assert_eq!(after.rooms[i].objects.last(), Some(&closed));
                    rejected(&mut all, &book, act(Loot));
                    sample.apply(&book, act(Loot)).unwrap();
                    sample.apply(&book, act(Close)).unwrap();
                    sample.apply(&book, act(Open)).unwrap();
                    rejected(&mut sample, &book, act(Loot));
                }
                Read => {
                    assert!(dungeon(&sample).keys.is_empty());
                    assert!(!dungeon(&sample).rooms[i].objects[slot as usize].open);
                    rejected(&mut sample, &book, act(Take));
                }
                Take => {
                    assert_eq!(
                        dungeon(&sample).keys.as_slice(),
                        std::slice::from_ref(&f.exploration.key)
                    );
                    let mut all = all.take().unwrap();
                    if let Context::Dungeon(r) = &mut all.context {
                        r.rooms[i].gold = 7
                    }
                    // Isolate the key and coins from unrelated loose supply rolls.
                    all.inventory.stacks.retain(|s| s.room != Some(i));
                    let admitted = dungeon(&all).clone();
                    let taken = all.apply(&book, Command::Take).unwrap();
                    assert!(dungeon(&all).matches_checkpoint(&admitted));
                    let mut damaged = dungeon(&all).clone();
                    damaged.keys.clear();
                    assert!(!damaged.matches_checkpoint(&admitted));
                    assert!(matches!(
                        taken.as_slice(),
                        [Event::Pocketed(_), Event::Taken(7)]
                    ));
                    rejected(&mut all, &book, Command::Take);
                    rejected(&mut all, &book, act(Take));
                    assert_eq!(dungeon(&all).keys, dungeon(&sample).keys);
                }
                Pull => {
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
fn a_locked_subject_stays_visible_and_reopening_never_repeats_the_reward() {
    let (mut book, hero) = setup();
    book.sites.retain(|s| s.id == "survey");
    book.sites[0].members[0].access = vec![Access::Locked];
    book.requests.retain(|q| q.id == "missing_shift");
    book.requests[0].all = vec![Objective::Accessible("workers".into())];
    book.validate_world().unwrap();

    // Use a quiet visit so every change, including taking the key, goes
    // through ordinary exploration without rearranging the generated rooms.
    let (mut game, id) = (0..64)
        .find_map(|seed| {
            let game = Game::new(hero.clone(), seed, &book);
            let id = game
                .board()?
                .iter()
                .find(|e| e.spec.has_quest() && e.spec.inhabitants.is_empty())?
                .id;
            Some((game, id))
        })
        .expect("an unguarded visit");
    game.apply(&book, Command::Depart(id)).unwrap();
    let run = dungeon(&game);
    let find = |test: fn(&Object) -> bool| {
        run.rooms
            .iter()
            .find_map(|room| Some((room.at, room.objects.iter().position(test)? as u8)))
            .unwrap()
    };
    let (key_room, key) = find(|o| o.key.is_some());
    let (whereabouts, crew) = find(|o| o.id == "crew");
    let walk = |game: &mut Game, to| {
        let r = dungeon(game);
        for dir in route(r, r.rooms[r.position].at, to) {
            game.apply(&book, Command::Walk(dir)).unwrap();
        }
    };
    walk(&mut game, key_room);
    let collect = if dungeon(&game)
        .actions(&book, key.into())
        .unwrap()
        .contains(&Verb::Take)
    {
        vec![Verb::Take]
    } else {
        vec![Verb::Open, Verb::Loot]
    };
    for v in collect {
        game.apply(&book, Command::Interact(key, v)).unwrap();
    }
    walk(&mut game, whereabouts);
    let run = dungeon(&game);
    let here = &run.rooms[run.position];
    let lock = here.objects[usize::from(crew)]
        .state
        .as_ref()
        .unwrap()
        .source
        .unwrap();
    let chest = &here.objects[usize::from(lock)];
    assert!(chest.locked());
    let def = run
        .spec
        .definition(&book)
        .unwrap()
        .objects
        .iter()
        .find(|d| d.id == chest.id)
        .unwrap();
    let blocked = run.observe_entity(&book, crew.into()).unwrap();
    assert!(blocked.state.contains(&def.name));
    assert!(blocked.actions.contains(&Verb::Talk));
    assert!(!blocked.actions.contains(&Verb::Free));
    rejected(&mut game, &book, Command::Interact(crew, Verb::Free));
    let act = |v| Command::Interact(lock, v);
    game.apply(&book, act(Verb::Unlock)).unwrap();
    assert!(!dungeon(&game).quest_complete());
    game.apply(&book, act(Verb::Open)).unwrap();
    assert!(dungeon(&game).quest_complete());
    assert!(game.inventory.stacks.iter().any(|s| {
        s.found
            && s.roll.as_ref().is_some_and(|roll| {
                roll.details(book.good(&s.item).unwrap(), &game.hero, &book)
                    .contains("bounty")
            })
    }));
    let mut damaged = serde_json::to_value(&game).unwrap();
    let stack = damaged["inventory"]["stacks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|s| !s["roll"].is_null() && !s["room"].is_null())
        .unwrap();
    stack["roll"]["weight"] = 0.into();
    let mut damaged: Game = serde_json::from_value(damaged).unwrap();
    assert!(!damaged.valid_world(&book));
    rejected(&mut damaged, &book, Command::Take);
    let inventory = game.inventory.clone();
    game.apply(&book, act(Verb::Close)).unwrap();
    assert!(!dungeon(&game).quest_complete());
    let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
    assert!(restored.valid_world(&book));
    restored.apply(&book, act(Verb::Open)).unwrap();
    assert!(dungeon(&restored).quest_complete());
    assert_eq!(restored.inventory, inventory);
}

#[test]
fn reading_costs_and_restoration_follow_the_feature_definition() {
    use proptest::prelude::*;
    let (book, hero) = setup();
    proptest!(|(seed in any::<u64>(), healing in 0u8..8, cost in 0u8..4,
        hurt in any::<bool>(), sick in any::<bool>(), cure in any::<bool>(), pray in any::<bool>())| {
        let verb = if pray { Verb::Pray } else { Verb::Vent };
        let family: Family = serde_json::from_value(serde_json::json!({
            "id":"tunnel", "title":"Tunnel", "entry":"door", "names":["Tunnel"],
            "inhabitants":[], "exploration":{"loops":0,"secret":0,"gate":0,"traps":[]},
            "rooms":[{"id":"door","name":"Door","description":"Entrance."},
                     {"id":"duct","name":"Duct","description":"A narrow duct."}],
            "objects":[{"id":"filter","name":"Filter","aliases":[],"observation":"A dial.",
                "detail":"Small print.", "inscription":"Clean every six weeks.",
                "technique":{"verb":verb, "cost":cost, "healing":healing,
                    "treats": (cure || healing == 0).then_some(1),
                    "check":{"skill":"engineering","dc":10,"success":"Fresh air.","failure":"Stale air."}}}]
        })).unwrap();
        let mut run = Region {family:&family, forces:None, sites:&[], entities:&[]}
            .generate(seed, 6, 1, 0).unwrap();
        let rules = FieldRules {family:Some(&family), guide:&book.guide, classes:&[], entities:&[], alert_room:0};
        let mut actor = hero.clone();
        actor.points = 3;
        actor.hp = actor.max_hp - if hurt {3} else {0};
        actor.health.condition = sick.then_some((1,-1));
        let target = Object {id:"filter".into(), ..Object::default()};
        run.rooms[0].objects = vec![target.clone(), target.clone()];
        let read = run.interact_solo(rules,&mut actor,0,Verb::Read).unwrap();
        prop_assert_eq!(read.text,"Clean every six weeks.");
        prop_assert!(!run.rooms[0].objects[0].open);
        prop_assert!(run.keys.is_empty());
        let prior = run.clone();
        let before = actor.clone();
        prop_assert!(run.interact_solo(rules,&mut actor,0,Verb::Take).is_err());
        prop_assert_eq!(&run,&prior);
        let outcome = run.interact_solo(rules,&mut actor,0,verb);
        let can_cure = sick && (cure || healing == 0);
        if can_cure || (hurt && healing > 0) {
            let success = outcome.unwrap().discovery;
            prop_assert_eq!(actor.points,3-cost);
            prop_assert_eq!(actor.hp, if success { (before.hp + i16::from(healing)).min(before.max_hp) } else { before.hp });
            prop_assert_eq!(actor.health.condition.is_none(), !sick || (success && can_cure));
            prop_assert!(run.interact_solo(rules,&mut actor,0,verb).is_err());
        } else {
            prop_assert!(outcome.is_err());
            prop_assert_eq!(&actor,&before);
            prop_assert_eq!(&run,&prior);
        }
        prop_assert_eq!(&run.rooms[0].objects[1],&target);
    });
}

#[test]
fn hidden_traps_have_no_completion_or_action_side_channel() {
    let (book, _) = setup();
    let def = book.families[0]
        .objects
        .iter()
        .find(|d| d.cache == Some(Verb::Open))
        .unwrap();
    let safe = Object::default();
    let trapped = Object {
        hazard: Some("Needles".into()),
        ..Default::default()
    };
    assert_eq!(trapped.available(def, &[]), safe.available(def, &[]));
    assert!(!trapped.available(def, &[]).contains(&Verb::Disarm));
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
        let hero = Hero::initialize(p.actor(), p.grants(), 1, c, &book).unwrap();
        let mut g = Game::new(hero, 13, &book);
        g.inventory.grant(&book, "brine", 1, false).unwrap();
        g.inventory.grant(&book, "rowan", 1, false).unwrap();
        g.apply(&book, Command::Depart(0)).unwrap();
        if let Context::Dungeon(r) = &mut g.context {
            generated_mut(r).threat = 2;
            let i = r.groups.first().unwrap().home;
            r.groups.clear();
            r.place_group(&book, i, "rat").unwrap();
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
        for a in game_rules::encounter::Choice::list(&g.hero, c, &book, &g.inventory).unwrap() {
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
            let events = game.apply(&book, action.clone()).unwrap();
            assert_eq!(events, replay.apply(&book, action.clone()).unwrap());
            if let Event::Combat(_, records) = &events[0]
                && a.cost > 0
            {
                assert_eq!(records[0].3, Fact::Used(a.skill));
                assert_eq!(
                    records[1],
                    Record(b.round, 0, 0, Fact::Points(-i16::from(a.cost)))
                );
                if c.gain.is_some_and(|g| {
                    matches!(
                        g.on,
                        GainOn::MainAction {
                            free_only: false,
                            ..
                        }
                    ) && g.amount == 1
                }) && !a.quick
                {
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
                if let Skill::Use(n) = a.skill {
                    assert!(!saved.inventory.stacks.iter().any(|s| s.key == n));
                    let item = &g.inventory.stacks.iter().find(|s| s.key == n).unwrap().item;
                    assert_eq!(
                        dungeon(&saved).encounter.as_ref().unwrap().consumed.get(&n),
                        Some(item)
                    );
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
        let mut g = Game::new(hero.clone(), seed, &book);
        g.apply(&book, Command::Depart(0)).unwrap();
        enter_guard(&mut g, &book);
        let r = dungeon(&g);
        let mut before = r.encounter.as_deref().unwrap().clone();
        let seen = g.story.enemies.clone();
        assert!(before.foes.iter().all(|f| seen.contains_key(&f.kind)));
        assert!(
            Game::new(hero.clone(), seed, &book)
                .story
                .enemies
                .is_empty()
        );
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
            assert_eq!(
                r.groups
                    .iter()
                    .find_map(|g| g.suspended.as_ref())
                    .unwrap()
                    .foes,
                before.foes
            );
            let saved = serde_json::to_string(&g).unwrap();
            let resumed: Game = serde_json::from_str(&saved).unwrap();
            assert_eq!(resumed.story.enemies, seen);
            before.pending.pop_front();
            assert_eq!(
                r.groups
                    .iter()
                    .find_map(|g| g.suspended.as_ref())
                    .unwrap()
                    .pending,
                before.pending
            );
            assert_eq!((g.gold, g.xp), (0, 0));
            g.apply(&book, Command::Walk(dir)).unwrap();
            let b = dungeon(&g).encounter.as_ref().unwrap();
            assert_eq!(g.story.enemies, seen);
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
    use game_rules::{encounter::Encounter, resolution::Stream};
    let (book, hero) = setup();
    let mut g = Game::new(hero, 13, &book);
    g.apply(&book, Command::Depart(0)).unwrap();
    g.hero.hp = 200;
    g.hero.max_hp = 200;
    let Context::Dungeon(r) = &mut g.context else {
        panic!()
    };
    let e = book.enemies.iter().find(|e| e.id == "widow").unwrap();
    generated_mut(r).seed = 7;
    generated_mut(r).level = 3;
    g.hero.level = 3;
    generated_mut(r).threat = 3;
    r.position = 1;
    arrange_encounter(r, &book, 1, &e.id);
    r.encounter = Some(Box::new(
        Encounter::begin(1, 0, e, 3, &mut g.hero, &book, &mut Stream::new(7)).unwrap(),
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
    let mut aged = b.clone();
    aged.log.clear();
    aged.retired.clear();
    assert!(aged.foes.iter().all(|f| f.hp > 0));
    assert!(aged.has_fallen_foe());
    assert_ne!(b.foes[1].id, prior.0);
    assert_eq!(b.foes[1].kind, "echo");
    assert!(b.log.len() <= 48);
}

#[test]
fn support_respects_disclosure_and_heals_injuries() {
    use game_rules::{encounter::Encounter, resolution::Stream};
    let (mut book, hero) = setup();
    // Give all three support patterns enough budget for two escorts.
    book.enemies
        .iter_mut()
        .find(|e| e.id == "cook")
        .unwrap()
        .escort_cost = Some([1, 1]);
    for amount in [4, 6] {
        book.enemies
            .iter_mut()
            .find(|e| e.id == "acolyte")
            .unwrap()
            .mend = Some(amount);
        for (lead, intent) in [
            ("chief", Intent::Banner),
            ("cook", Intent::Rally),
            ("widow", Intent::Mend),
        ] {
            let mut g = Game::new(hero.clone(), 13, &book);
            g.apply(&book, Command::Depart(0)).unwrap();
            let Context::Dungeon(r) = &mut g.context else {
                panic!()
            };
            let e = book.enemies.iter().find(|e| e.id == lead).unwrap();
            let (seed, mut b) = (1..=64)
                .find_map(|seed| {
                    let b = Encounter::begin(
                        1,
                        0,
                        e,
                        3,
                        &mut g.hero.clone(),
                        &book,
                        &mut Stream::new(seed),
                    )
                    .unwrap();
                    (b.pending.len() == 4).then_some((seed, b))
                })
                .unwrap_or_else(|| panic!("hero opens before support {lead}"));
            generated_mut(r).seed = seed;
            generated_mut(r).threat = 3;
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
            arrange_encounter(r, &book, 1, &e.id);
            r.encounter = Some(Box::new(b));
            let command = Command::Decide(Decision {
                encounter: 1,
                skill: Skill::Defend,
                targets: [0, 0],
            });
            let mut saved: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            let events = g.apply(&book, command.clone()).unwrap();
            assert_eq!(events, saved.apply(&book, command).unwrap());
            let Event::Combat(None, records) = &events[0] else {
                panic!()
            };
            if intent == Intent::Mend {
                assert!(
                    records
                        .iter()
                        .any(|r| r.2 == 1 && r.3 == Fact::Heal(amount.into())),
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
}

#[test]
fn depleted_kits_can_damage_echoes_and_face_the_widow() {
    use game_rules::{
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
        let hero = Hero::initialize(player.actor(), player.grants(), 1, class, &book).unwrap();
        let mut wins = [0; 3];
        for (scenario, total) in wins.iter_mut().enumerate() {
            for seed in 1..=6 {
                let mut g = Game::new(hero.clone(), seed, &book);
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
                    arrange_encounter(run, &book, 2, &guard.id);
                    run.encounter = Some(Box::new(
                        Encounter::begin(2, 0, guard, 0, &mut g.hero, &book, &mut stream).unwrap(),
                    ));
                    for _ in 0..12 {
                        let Some(b) = dungeon(&g).encounter.as_ref() else {
                            break;
                        };
                        if g.hero.hp == 0 {
                            break;
                        }
                        let skill = Choice::list(&g.hero, class, &book, &Default::default())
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
                    &mut g.hero.clone(),
                    &book,
                    &mut stream.clone(),
                )
                .unwrap();
                let weapon = Choice::list(&g.hero, class, &book, &Default::default())
                    .unwrap()
                    .remove(0);
                let knowledge = vec![(echo.id.clone(), Element::Void, Affinity::Immune)];
                let (chance, [lo, _]) = weapon
                    .preview(&test, &g.hero, &test.foes[0], &knowledge)
                    .unwrap();
                assert!(weapon.cost == 0 && chance > 0 && lo > 0);
                r.position = 1;
                arrange_encounter(r, &book, 1, &widow.id);
                r.encounter = Some(Box::new(
                    Encounter::begin(1, 0, widow, 0, &mut g.hero, &book, &mut stream).unwrap(),
                ));
                for _ in 0..24 {
                    let r = dungeon(&g);
                    let b = r.encounter.as_ref().unwrap();
                    if g.hero.hp == 0 {
                        break;
                    }
                    let target = b.living().min_by_key(|f| f.hp).unwrap();
                    let choices = Choice::list(&g.hero, class, &book, &Default::default()).unwrap();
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
    let h = Hero::initialize(&actor, &grants, 1, c, &b).unwrap();
    let mut g = Game::new(h, 42, &b);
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
    g.initialize_inventory(&b, &ids).unwrap();
    let before = g.load(&b).unwrap();
    let expected = g.comparison(&b, Equip(3, false)).unwrap();
    rejected(&mut g, &b, Command::Inventory(Equip(4, false)));
    g.apply(&b, Command::Inventory(Equip(3, false))).unwrap();
    assert_eq!(expected, g.hero);
    assert_eq!(g.load(&b).unwrap(), before);
    assert!(g.inventory.worn(Slot::Off).is_none());
    rejected(&mut g, &b, Command::Inventory(Equip(2, false)));
    g.apply(&b, Command::Inventory(Equip(6, true))).unwrap();
    assert_eq!(g.hero.skills["perception"], 2);
    g.inventory.grant(&b, "rowan", 1, false).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    g.inventory.grant(&b, "rowan", 1, true).unwrap();
    g.hero.hp -= 2;
    let found = carried(&g, "rowan", true).key;
    g.apply(&b, Command::Inventory(Use(found, None))).unwrap();
    assert_eq!(carried(&g, "rowan", false).count, 1);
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

// A known cache roll. Simple movement no longer mints equipment.
fn mine_cache(g: &mut Game, b: &Book, dir: Direction, seed: u64) {
    let Context::Dungeon(r) = &mut g.context else {
        panic!()
    };
    isolate_occupants(r);
    let before = g.inventory.clone();
    g.apply(b, Command::Walk(dir)).unwrap();
    assert_eq!(g.inventory, before);
    let Context::Dungeon(r) = &mut g.context else {
        panic!()
    };
    r.rooms[r.position].objects = vec![Object {
        id: "ore_chest".into(),
        reward: 1,
        ..Object::default()
    }];
    generated_mut(r).seed = seed;
    g.apply(b, Command::Interact(0, Verb::Open)).unwrap();
}

#[test]
fn reading_a_new_instance_is_a_new_discovery() {
    let (book, hero) = setup();
    // Find two consecutive instances with an unguarded book. The same
    // family and definition are fair discoveries on each fresh map.
    for seed in 0..256 {
        let mut game = Game::new(hero.clone(), seed, &book);
        let mut books = Vec::new();
        for _ in 0..2 {
            let id = game.destinations(&book)[0].id;
            game.apply(&book, Command::Depart(id)).unwrap();
            let Context::Dungeon(run) = &mut game.context else {
                unreachable!()
            };
            isolate_occupants(run);
            let Some((at, slot, id)) = run.rooms.iter().skip(1).find_map(|room| {
                room.objects
                    .iter()
                    .enumerate()
                    .find(|(_, o)| {
                        run.spec
                            .definition(&book)
                            .unwrap()
                            .objects
                            .iter()
                            .any(|d| d.id == o.id && d.inscription.is_some())
                    })
                    .map(|(i, o)| (room.at, i, o.id.clone()))
            }) else {
                break;
            };
            for dir in route(run, Place(0, 0), at) {
                game.apply(&book, Command::Walk(dir)).unwrap();
            }
            game.apply(&book, Command::Interact(slot as u8, Verb::Read))
                .unwrap();
            assert_eq!(dungeon(&game).earned, u32::from(book.progression.discovery));
            game.apply(&book, Command::Abandon).unwrap();
            books.push(id);
        }
        if books.len() == 2 && books[0] == books[1] {
            assert_eq!(game.xp, 2 * u64::from(book.progression.discovery));
            return;
        }
    }
    panic!("no consecutive books");
}

#[test]
fn a_quest_does_not_change_cache_equipment() {
    let (book, hero) = setup();
    let mut game = Game::new(hero, 13, &book);
    let id = game
        .board()
        .unwrap()
        .iter()
        .find(|e| e.spec.family == "mine")
        .unwrap()
        .id;
    game.apply(&book, Command::Depart(id)).unwrap();
    let run = dungeon(&game);
    assert!(run.spec.generated().unwrap().has_quest());
    let dir = run
        .passages(0)
        .into_iter()
        .find(|p| p.barrier == Barrier::Open)
        .unwrap()
        .dir;
    let mut equipment = 0;
    for seed in 0..128 {
        let mut with = game.clone();
        let mut without = game.clone();
        let Context::Dungeon(r) = &mut without.context else {
            unreachable!()
        };
        generated_mut(r).quest = None;
        mine_cache(&mut with, &book, dir, seed);
        mine_cache(&mut without, &book, dir, seed);
        assert_eq!(with.inventory, without.inventory, "seed {seed}");
        equipment += usize::from(with.inventory.stacks.iter().any(|s| s.roll.is_some()));
    }
    assert!(equipment > 0);
}

#[test]
fn mine_blade_distinguishes_assassin_from_other_rogues() {
    use InventoryAction::*;
    let catalog = termyra_content::load(ROOT).unwrap();
    let d = catalog.data();
    let b = termyra_content::load_play(ROOT, d).unwrap();
    let build = d.recommend("human", "rogue", None).unwrap();
    let (actor, grants) = d.resolve(&build).unwrap();
    let h = Hero::initialize(
        &actor,
        &grants,
        1,
        b.classes.iter().find(|c| c.id == "rogue").unwrap(),
        &b,
    )
    .unwrap();
    let mut g = Game::new(h, 13, &b);
    g.initialize_inventory(
        &b,
        &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
    )
    .unwrap();
    assert!(!g.story.discoveries.contains(&490));
    for command in [
        Command::Talk(2),
        Command::Reply("pursuit".into()),
        Command::Leave,
    ] {
        g.apply(&b, command).unwrap();
    }
    assert!(g.story.discoveries.contains(&490));
    let mut save = serde_json::to_value(&g).unwrap();
    save["board"]["entries"][0]["spec"] = serde_json::json!({"level":1,"family":"mine","name":"Cinderdeep","sites":[],"inhabitants":["rat"],"seed":4005104237u64,"size":12,"threat":0});
    let mut g: Game = serde_json::from_value(save).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    mine_cache(&mut g, &b, Direction::South, 2779);
    let blade = b.good("blade").unwrap();
    let stack = g
        .inventory
        .stacks
        .iter()
        .find(|s| s.item == "blade")
        .unwrap()
        .clone();
    assert_eq!(stack.title(blade), "Mythril Blade of the Assassin");
    let roll = stack.roll.as_ref().unwrap();
    let key = stack.key;
    g.apply(&b, Command::Inventory(Collect(key, 1))).unwrap();
    g.apply(&b, Command::Walk(Direction::North)).unwrap();
    g.apply(&b, Command::Extract).unwrap();
    g.apply(
        &b,
        Command::Inventory(Trade(game_rules::combat::Trade::Deposit, key, 1, 0)),
    )
    .unwrap();
    let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    let stored = &g.inventory.account.storage[0];
    assert_eq!(stored.roll, stack.roll);
    g.apply(
        &b,
        Command::Inventory(Trade(game_rules::combat::Trade::Withdraw, stored.key, 1, 0)),
    )
    .unwrap();
    let key = g
        .inventory
        .stacks
        .iter()
        .find(|s| s.item == "blade")
        .unwrap()
        .key;
    for (path, bonus) in [("thief", 0), ("assassin", 4)] {
        let mut wearer = g.clone();
        wearer.hero.path = Some(path.into());
        let preview = wearer.comparison(&b, Equip(key, false)).unwrap();
        assert_eq!(preview.trigger(Trigger::BreakMark), bonus);
        assert_eq!(
            roll.details(blade, &wearer.hero, &b).contains("Inactive"),
            bonus == 0
        );
        wearer
            .apply(&b, Command::Inventory(Equip(key, false)))
            .unwrap();
        assert_eq!(wearer.hero, preview);
        assert_eq!(wearer.inventory.worn(Slot::Main).unwrap().roll, stack.roll);
    }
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
        &b,
    )
    .unwrap();
    let mut g = Game::new(h, 13, &b);
    g.initialize_inventory(
        &b,
        &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
    )
    .unwrap();
    let mut save = serde_json::to_value(&g).unwrap();
    save["board"]["entries"][0]["spec"] = serde_json::json!({"level":1,"family":"mine","name":"Cinderdeep","sites":[],"inhabitants":["rat"],"seed":12710348155395669505u64,"size":12,"threat":0});
    let mut g: Game = serde_json::from_value(save).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    let mut replay = g.clone();
    let dir = dungeon(&g)
        .passages(0)
        .iter()
        .find(|l| l.barrier == Barrier::Open)
        .unwrap()
        .dir;
    for game in [&mut g, &mut replay] {
        mine_cache(game, &b, dir, 531);
    }
    assert_eq!(g, replay);
    let stack = g
        .inventory
        .stacks
        .iter()
        .find(|s| s.room.is_some() && b.good(&s.item).unwrap().slot.is_some())
        .expect("mine gear")
        .clone();
    assert_eq!(
        stack.title(b.good(&stack.item).unwrap()),
        "Steel Pit Helmet"
    );
    // Reopen the ordinary cache while its first drop is still on the floor.
    g.apply(&b, Command::Interact(0, Verb::Close)).unwrap();
    g.apply(&b, Command::Interact(0, Verb::Open)).unwrap();
    assert_eq!(g.inventory, replay.inventory);
    let k = stack.key;
    let collect = Command::Inventory(Collect(k, 1));
    g.apply(&b, collect.clone()).unwrap();
    rejected(&mut g, &b, collect.clone());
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
    assert!(loss.record.receipt.as_ref().unwrap().lost);
    let return_dir = dungeon(&g)
        .passages(dungeon(&g).position)
        .iter()
        .find(|l| dungeon(&g).rooms[dungeon(&g).position].at.step(l.dir) == dungeon(&g).rooms[0].at)
        .unwrap()
        .dir;
    g.apply(&b, Command::Walk(return_dir)).unwrap();
    g.apply(&b, Command::Extract).unwrap();
    let secured = g.inventory.worn(Slot::Head).unwrap();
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
    let hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    let mut g = Game::new(hero, 17, &b);
    let ids = grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>();
    g.initialize_inventory(&b, &ids).unwrap();
    g.inventory.grant(&b, "rowan", 3, false).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    // Isolate stack limits from loose keys placed at the entrance.
    if let Context::Dungeon(run) = &mut g.context {
        run.rooms[0].objects.clear();
    }
    g.inventory.grant(&b, "rowan", 2, true).unwrap();
    let find = carried(&g, "rowan", true).key;
    let home = carried(&g, "rowan", false).key;
    rejected(&mut g, &b, Command::Inventory(Drop(find, 3)));
    g.apply(&b, Command::Inventory(Drop(find, 2))).unwrap();
    g.apply(&b, Command::Inventory(Drop(home, 1))).unwrap();
    assert_eq!(carried(&g, "rowan", false).count, 2);
    let stacks = g.inventory.stacks.clone();
    for s in stacks.iter().filter(|s| s.room == Some(0)) {
        g.apply(&b, Command::Inventory(Collect(s.key, s.count)))
            .unwrap();
    }
    assert_eq!(carried(&g, "rowan", true).count, 2);
    assert_eq!(carried(&g, "rowan", false).count, 3);
    let space = g.capacity() - g.load(&b).unwrap();
    g.inventory.stacks.push(Stack {
        unique: None,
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
        matches!(g.apply(&b, Command::Take).unwrap().as_slice(), [Event::Packed { items,units, remaining: true, .. }] if *units == space / 2 && *items==[(b.good("iron").unwrap().name.clone(),*units)])
    );
    let i = &g.inventory;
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
            .stacks
            .iter()
            .filter(|s| s.item == "iron")
            .count(),
        2
    );
}

#[test]
fn merchant_custody_quotes_and_replay() {
    use Trade::*;
    let (book, h) = setup();
    let mut g = Game::new(h, 42, &book);
    let market = &book.market;
    let listing = |id: &str| market.listings.iter().position(|l| l.item == id).unwrap() as u32;
    let op = |k, key, n, p| Command::Inventory(InventoryAction::Trade(k, key, n, p));
    let cordial = listing("rowan");
    let buy = op(Buy, cordial, 4, 6);
    rejected(&mut g, &book, buy.clone());
    g.gold = 500;
    rejected(&mut g, &book, op(Buy, cordial, 4, 1));
    rejected(&mut g, &book, op(Buy, cordial, 0, 6));
    g.apply(&book, buy.clone()).unwrap();
    assert_eq!(g.gold, 476);
    let key = carried(&g, "rowan", false).key;
    g.apply(&book, op(Deposit, key, 2, 0)).unwrap();
    assert_eq!(g.load(&book), Ok(2));
    let store = g.inventory.account.storage[0].key;
    g.apply(&book, op(Withdraw, store, 1, 0)).unwrap();
    assert_eq!(carried(&g, "rowan", false).count, 3);
    rejected(&mut g, &book, op(Withdraw, store, 2, 0));
    g.apply(&book, op(Expand, 0, 1, 20)).unwrap();
    assert_eq!(g.inventory.account.slots(), 40);
    let rare = op(Buy, listing("graveblade"), 1, 32);
    g.apply(&book, rare.clone()).unwrap();
    rejected(&mut g, &book, rare);
    let blade = carried(&g, "graveblade", false).clone();
    let protect = op(Favorite, blade.key, 1, 0);
    let sell = op(Sell, blade.key, 1, 16);
    g.apply(&book, protect.clone()).unwrap();
    rejected(&mut g, &book, sell.clone());
    g.apply(&book, protect).unwrap();
    g.apply(&book, sell).unwrap();
    let mut restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(restored, g);
    let reclaim = op(Buyback, blade.key, 1, 16);
    rejected(&mut restored, &book, op(Buyback, blade.key, 1, 1));
    restored.apply(&book, reclaim.clone()).unwrap();
    rejected(&mut restored, &book, reclaim);
    assert_eq!(
        restored.inventory.stacks,
        [carried(&g, "rowan", false).clone(), blade]
    );
    assert_eq!(restored.gold, 424);
    for _ in 0..11 {
        restored.apply(&book, op(Buy, cordial, 1, 6)).unwrap();
        restored.apply(&book, op(Sell, key, 1, 3)).unwrap();
    }
    assert_eq!(restored.inventory.account.sales.len(), 10);
    restored.apply(&book, Command::Depart(0)).unwrap();
    rejected(&mut restored, &book, buy);
    rejected(&mut restored, &book, op(Withdraw, store, 1, 0));
}

#[test]
fn private_company_recruitment_and_formation() {
    use CompanyAction::*;
    let (b, h) = setup();
    let mut g = Game::new(h, 33, &b);
    let founder = game_rules::CharacterId(1.try_into().unwrap());
    let mut other = g.clone();
    g.initialize_company(&b, founder).unwrap();
    other
        .initialize_company(&b, game_rules::CharacterId(2.try_into().unwrap()))
        .unwrap();
    let team = g.company.as_ref().unwrap().clone();
    let mut invalid = serde_json::to_value(&g).unwrap();
    invalid["company"]["candidates"][0]
        .as_object_mut()
        .unwrap()
        .remove("build");
    assert!(serde_json::from_value::<Game>(invalid).is_err());
    let ids: Vec<_> = team.candidates.iter().map(Member::key).collect();
    assert_eq!(ids.len(), 5);
    g.apply(&b, Command::Rest).unwrap();
    assert_eq!(g.company.as_ref(), Some(&team));
    let first = Command::Company(Hire(ids[0], 0));
    rejected(&mut other, &b, first.clone());
    g.apply(&b, first.clone()).unwrap();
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
        let mut game = Game::new(hero.clone(), seed, &book);
        game.initialize_company(&book, game_rules::CharacterId(3.try_into().unwrap()))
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
            generated_mut(run).threat = 2;
        }
        if seed > 10 {
            book.enemies
                .iter_mut()
                .find(|e| e.id == "moth")
                .unwrap()
                .allies
                .truncate(12 - seed as usize);
        }
        if let Context::Dungeon(run) = &mut game.context {
            let i = run
                .groups
                .first()
                .map_or_else(|| run.neighbors(0)[0], |g| g.home);
            run.groups.clear();
            run.place_group(&book, i, "moth").unwrap();
        }
        let saved = serde_json::to_value(&game).unwrap();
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
            let mut g: Game = serde_json::from_value(saved.clone()).unwrap();
            let Context::Dungeon(run) = &mut g.context else {
                panic!()
            };
            // Keep all other pressure sources equal to the chosen alert state.
            for state in run
                .rooms
                .iter_mut()
                .flat_map(|r| &mut r.objects)
                .filter_map(|o| o.state.as_mut())
            {
                if state.disabled.is_some() {
                    state.disabled = Some(if safe {
                        Gate::Resolved(Verb::Disarm)
                    } else {
                        Gate::Pending
                    })
                }
            }
            run.rooms[usize::from(battle.room)].objects.push(Object {
                id: "alarm_wire".into(),
                state: Some(State {
                    disabled: Some(if safe {
                        Gate::Resolved(Verb::Disarm)
                    } else {
                        Gate::Pending
                    }),
                    ..State::default()
                }),
                ..Default::default()
            });
            run.rooms[usize::from(battle.room)].objects.push(Object {
                id: "porter".into(),
                state: Some(State {
                    disposition: Some(Disposition::Intimidated),
                    ..State::default()
                }),
                ..Default::default()
            });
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
        let mut following: Game = serde_json::from_value(saved).unwrap();
        let Context::Dungeon(next) = &mut following.context else {
            panic!()
        };
        next.place_group(&book, usize::from(battle.room), "moth")
            .unwrap();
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
    let mut g = Game::new(h, 13, &b);
    g.initialize_company(&b, game_rules::CharacterId(3.try_into().unwrap()))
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
        let mut inspected = combat.founder_view().unwrap();
        assert_eq!(inspected.actor(), 0);
        assert_eq!(inspected.effects, combat.effects);
        assert_eq!(inspected.allies, combat.allies);
        assert_eq!(
            combat.current_effects(),
            combat.effects_for(combat.actor()).unwrap()
        );
        inspected.effects.set(Condition::Burn, 1);
        assert_ne!(combat.effects, inspected.effects);
        assert_eq!(combat.pending.front(), Some(&combat.actor()));
        seen.insert(combat.actor());
        let action = Command::Decide(Decision {
            encounter: combat.room,
            skill: Skill::Defend,
            targets: [0; 2],
        });
        let mut restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(
            g.apply(&b, action.clone()).unwrap(),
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
                .set(Condition::Burn, 1);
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
    let aid = Command::Decide(Decision {
        encounter: room,
        skill: Skill::Aid,
        targets: [0, 1],
    });
    let rescuer = dungeon(&g).encounter.as_ref().unwrap().actor();
    let mut equipped = g.clone();
    for member in &mut equipped.company.as_mut().unwrap().members {
        member.hero.triggers = vec![(Trigger::Rescue, 3)];
    }
    // Exercise the same rescue on either side of an enemy action,
    // including a save before the recipient is selected.
    for enemy_first in [false, true] {
        let mut trial = equipped.clone();
        let Context::Dungeon(run) = &mut trial.context else {
            panic!()
        };
        let battle = run.encounter.as_mut().unwrap();
        let next = battle.allies.iter().find(|a| a.id != rescuer).unwrap().id;
        let foe = battle.foes[0].id;
        battle.foes[0].intent = Intent::Brace;
        battle.pending = VecDeque::from([rescuer, next]);
        if enemy_first {
            battle.pending.push_back(foe)
        }
        battle.pending.push_back(0);
        trial.apply(&b, aid.clone()).unwrap();
        let mut replay: Game =
            serde_json::from_slice(&serde_json::to_vec(&trial).unwrap()).unwrap();
        let defend = Command::Decide(Decision {
            encounter: room,
            skill: Skill::Defend,
            targets: [0; 2],
        });
        assert_eq!(
            trial.apply(&b, defend.clone()).unwrap(),
            replay.apply(&b, defend.clone()).unwrap()
        );
        assert_eq!(trial, replay);
        let battle = dungeon(&trial).encounter.as_ref().unwrap();
        assert_eq!(battle.actor(), 0);
        assert_eq!(
            battle.effects.get(Condition::Ward),
            if enemy_first { 0 } else { 3 }
        );
        if !enemy_first {
            // An unspent grant expires even without a damaging attack.
            let Context::Dungeon(run) = &mut trial.context else {
                panic!()
            };
            let battle = run.encounter.as_mut().unwrap();
            battle.pending = VecDeque::from([0, foe]);
            battle.initiative = 100;
            let round = battle.round;
            trial.hero.triggers = vec![(Trigger::Brace, 1)];
            let events = trial.apply(&b, defend).unwrap();
            let Event::Combat(_, log) = &events[0] else {
                panic!()
            };
            assert!(!log.iter().any(|r| r.3 == Fact::Applied(Condition::Ward, 1)));
            let battle = dungeon(&trial).encounter.as_ref().unwrap();
            assert_eq!(battle.round, round + 1);
            assert_eq!(battle.effects.get(Condition::Ward), 0);
            assert_eq!(battle.effects.get(Condition::Guard), 0);
        }
    }
    let events = equipped.apply(&b, aid.clone()).unwrap();
    let Event::Combat(_, records) = &events[0] else {
        panic!()
    };
    let grants: Vec<_> = records
        .iter()
        .filter(|r| matches!(r.3, Fact::Gear(..) | Fact::Applied(Condition::Ward, _)))
        .collect();
    assert_eq!(grants.len(), 2);
    assert!(grants.iter().all(|r| (r.1, r.2) == (rescuer, 0)));
    assert_eq!(grants[0].3, Fact::Gear(Trigger::Rescue, 3));
    assert_eq!(grants[1].3, Fact::Applied(Condition::Ward, 3));
    assert_eq!(equipped.hero.hp, 1);
    g.apply(&b, aid).unwrap();
    assert_eq!(g.hero.hp, 1);
}

#[test]
fn loan_is_unique_and_returns_on_dismissal() {
    let (b, h) = setup();
    let mut g = Game::new(h, 75, &b);
    g.initialize_company(&b, game_rules::CharacterId(5.try_into().unwrap()))
        .unwrap();
    let id = g.company.as_ref().unwrap().candidates[0].key();
    g.apply(&b, Command::Company(CompanyAction::Hire(id, 0)))
        .unwrap();
    g.gold = 16;
    let helm = b
        .market
        .listings
        .iter()
        .position(|l| l.item == "helm")
        .unwrap() as u32;
    g.apply(
        &b,
        Command::Inventory(InventoryAction::Trade(Trade::Buy, helm, 1, 16)),
    )
    .unwrap();
    let original = g.inventory.stacks[0].clone();
    let preview = g.outfit_preview(&b, id, original.key, Some(false)).unwrap();
    let action = Command::Inventory(InventoryAction::Outfit(id, original.key, Some(false)));
    g.apply(&b, action.clone()).unwrap();
    rejected(&mut g, &b, action);
    let m = &g.company.as_ref().unwrap().members[0];
    assert_eq!((&m.hero, m.load(&b).unwrap()), (&preview.0, preview.1));
    assert!(g.inventory.stacks.is_empty());
    g.apply(&b, Command::Company(CompanyAction::Dismiss(id)))
        .unwrap();
    assert_eq!(g.inventory.stacks, [original]);
}

#[test]
fn promotion_choices_resume_and_cap_every_path() {
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(ROOT, data).unwrap();
    let policy = &book.progression;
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
        let h = Hero::initialize(player.actor(), player.grants(), 1, class, &book).unwrap();
        let mut game = Game::new(h, 13, &book);
        game.initialize_inventory(
            &book,
            &player
                .grants()
                .iter()
                .map(|v| v.item.clone())
                .collect::<Vec<_>>(),
        )
        .unwrap();
        let advance = |level, choice| {
            Command::Company(CompanyAction::Advance(
                0,
                level,
                game_rules::combat::Development::at(level, choice),
            ))
        };
        rejected(&mut game, &book, advance(2, 0));
        game.initialize_company(&book, game_rules::CharacterId(9.try_into().unwrap()))
            .unwrap();
        game.xp = 4000;
        let old = game_rules::combat::Development::at(15, 1);
        let (new, replaced) = policy
            .revise(&game.hero, &book, game.xp, old, 5, 1)
            .unwrap();
        assert_eq!(new.picks[3], 1);
        assert_eq!(new.picks[13], 0);
        assert!(replaced.contains(&15));
        assert!(
            policy
                .revise(&game.hero, &book, game.xp, old, 5, 255)
                .is_err()
        );
        for (n, path) in c.specializations.iter().enumerate() {
            let mut g = game.clone();
            for level in 2..=20 {
                let (_, preview) = policy
                    .project(
                        &g.hero,
                        &g.inventory,
                        g.xp,
                        &book,
                        level,
                        Default::default(),
                    )
                    .unwrap();
                let choices = &preview.steps[0].options;
                if level == 5 {
                    g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
                    assert_eq!(choices.len(), 3)
                }
                let choice = if level == 5 { n as u8 } else { 0 };
                let previous = g.hero.max_hp;
                let action = advance(level, choice);
                g.apply(&book, action.clone()).unwrap();
                rejected(&mut g, &book, action);
                assert_eq!(g.hero.level, level);
                assert!(g.hero.max_hp > previous);
                assert!(g.hero.attributes.iter().all(|v| *v <= 20));
                let mut again = g.hero.clone();
                g.inventory.apply(&book, &mut again).unwrap();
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
            let (_, preview) = policy
                .project(
                    &batch.hero,
                    &batch.inventory,
                    batch.xp,
                    &book,
                    20,
                    Default::default(),
                )
                .unwrap();
            assert_eq!(preview.steps.len(), 15);
            let actions =
                game_rules::encounter::Choice::list(&g.hero, class, &book, &Default::default())
                    .unwrap();
            for step in &preview.steps {
                for technique in step.techniques.iter().skip(usize::from(step.mastery)) {
                    let action = actions.iter().find(|a| a.name == technique.name).unwrap();
                    assert_eq!(action.damage_modifier(), technique.damage_modifier);
                    assert_eq!(action.rider, technique.rider);
                    assert_eq!(action.cost, technique.cost);
                    assert_eq!(action.aim, technique.aim);
                    assert_eq!(action.strength, technique.strength);
                }
            }
            for (kind, id) in [("Class", &c.id), ("Path", path)] {
                let effect = book
                    .forge
                    .modifiers
                    .iter()
                    .map(|m| serde_json::to_value(m).unwrap()["effect"].clone())
                    .find(|e| e[kind][0] == *id)
                    .unwrap();
                let item:Stack=serde_json::from_value(serde_json::json!({
                    "item":"ring","key":1,"count":1,"found":false,
                    "roll":{"name":"Ring","origin":"mine","quality":"Rare","weight":1,"premium":2,"effects":[[effect,1]]}
                })).unwrap();
                let (trigger, amount) = item.roll.as_ref().unwrap().triggers().next().unwrap();
                let preview = g.fitting(&book, &item, false).unwrap();
                assert_eq!(preview.trigger(trigger), amount, "{id}");
            }
            batch.apply(&book, advance(20, 0)).unwrap();
            rejected(&mut batch, &book, advance(20, 0));
            assert_eq!(batch.hero, g.hero);
            assert!(batch.valid_world(&book));
            let mut invalid = batch.clone();
            invalid.hero.mastery.insert(255, 0);
            assert!(!invalid.valid_world(&book));
            assert_eq!(batch.hero.mastery.len(), 4);
            assert_eq!(
                batch
                    .hero
                    .training
                    .values()
                    .filter(|&&r| r == game_rules::Rank::Master)
                    .count(),
                1
            );
            for (key, rank) in &batch.hero.training {
                if matches!(rank, game_rules::Rank::Expert | game_rules::Rank::Master) {
                    let mut ordinary = batch.hero.clone();
                    ordinary
                        .training
                        .insert(key.clone(), game_rules::Rank::Trained);
                    batch.inventory.apply(&book, &mut ordinary).unwrap();
                    assert_eq!(
                        batch.hero.check_bonus(key, 12) - ordinary.check_bonus(key, 12),
                        if *rank == game_rules::Rank::Master {
                            6
                        } else {
                            3
                        }
                    );
                }
            }
            assert_eq!(batch.hero.level, 20);
            assert_eq!(batch.hero.path.as_ref(), Some(path));
            batch.apply(&book, Command::Depart(0)).unwrap();
            if let Context::Dungeon(run) = &mut batch.context {
                generated_mut(run).threat = 2;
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
                    let cost = skill.effective(&attempt.hero).unwrap().cost;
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
    let mut g = Game::new(h, 13, &b);
    g.initialize_company(&b, game_rules::CharacterId(3.try_into().unwrap()))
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
        let boss = elite_lead(r.spec.definition(&b).unwrap(), &b).clone();
        let q = generated_mut(r).quest.as_mut().unwrap();
        q.all = vec![Objective::Defeated(boss)];
        q.any.clear();
        resolve_group(r, &b, GroupResolution::Victory);
    }
    win.apply(&b, Command::Extract).unwrap();
    let crew = win
        .company
        .as_ref()
        .unwrap()
        .active()
        .map(|m| m.name.as_str())
        .collect::<Vec<_>>();
    assert!(
        win.record
            .receipt
            .as_ref()
            .unwrap()
            .story
            .contains(&format!("Company · You · {}", crew.join(" · ")))
    );
    assert_eq!(win.xp, 62);
    assert_eq!(win.company.as_ref().unwrap().candidates[0].hero.level, 1);
    win.apply(&b, Command::Company(Advance(0, 2, Default::default())))
        .unwrap();
    let id = win.company.as_ref().unwrap().members[0].key();
    win.apply(&b, Command::Company(Advance(id, 2, Default::default())))
        .unwrap();
    win.apply(&b, Command::Depart(win.board().unwrap()[0].id))
        .unwrap();
    rejected(
        &mut win,
        &b,
        Command::Company(Advance(id, 3, Default::default())),
    );
    g.hero.hp = 0;
    for _ in 0..5 {
        g.apply(&b, Command::DeathSave).unwrap();
        if !matches!(g.context, Context::Dungeon(_)) {
            break;
        }
    }
    assert_eq!(g.context, Context::Home);
    rejected(&mut g, &b, Command::DeathSave);
    assert_eq!((g.gold, g.xp), (0, 12));
    let t = g.company.unwrap();
    assert!(t.active().all(|m| m.xp == 12));
    assert_eq!(t.members[3].xp, 6);
    let receipt = g.record.receipt.unwrap();
    assert_eq!((receipt.xp, receipt.bounty), (12, 0));
}

#[test]
fn same_failed_save_revives_only_on_normal_and_forfeits_completed_work() {
    let (b, h) = setup();
    for seed in 0..128 {
        let mut normal = Game::new(h.clone(), seed, &b);
        let Some(id) = normal
            .board()
            .unwrap()
            .iter()
            .find(|e| {
                e.spec
                    .inhabitants
                    .iter()
                    .any(|id| e.spec.requires_group(id))
            })
            .map(|e| e.id)
        else {
            continue;
        };
        normal.apply(&b, Command::Depart(id)).unwrap();
        normal.hero.hp = 0;
        let Context::Dungeon(r) = &mut normal.context else {
            panic!()
        };
        resolve_group(r, &b, GroupResolution::Victory);
        r.saves = [2, 0];
        r.earned = 9;
        r.gold = 15;
        let mut hard = normal.clone();
        hard.apply_in_realm(&b, Command::DeathSave, true).unwrap();
        if hard.context != Context::Fallen {
            continue;
        }
        normal
            .apply_in_realm(&b, Command::DeathSave, false)
            .unwrap();
        assert_eq!(normal.context, Context::Home);
        assert!(normal.hero.hp > 0 && normal.board().is_some());
        assert_eq!(hard.hero.hp, 0);
        for game in [&mut normal, &mut hard] {
            let result = game.record.receipt.as_ref().unwrap();
            assert!(result.lost);
            assert_eq!(
                (result.gold, result.bounty, game.gold, game.xp),
                (15, 0, 0, 9)
            );
            rejected(game, &b, Command::DeathSave);
            rejected(game, &b, Command::Extract);
            assert_eq!(
                *game,
                serde_json::from_value::<Game>(serde_json::to_value(&*game).unwrap()).unwrap()
            );
        }
        return;
    }
    panic!("no fatal save sampled");
}

#[test]
fn abandonment_forfeits_field_loot_and_keeps_private_journal() {
    let (b, h) = setup();
    let mut g = Game::new(h, 42, &b);
    g.inventory.grant(&b, "rowan", 1, false).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    rejected(&mut g, &b, Command::Abandon);
    if let Context::Dungeon(r) = &mut g.context {
        r.rooms[1].visited = true;
        r.trail.push(1);
        r.earned = 18;
        r.gold = 25;
        resolve_group(r, &b, GroupResolution::Victory);
    }
    g.inventory.grant(&b, "brine", 1, true).unwrap();
    g.apply(&b, Command::Abandon).unwrap();
    rejected(&mut g, &b, Command::Abandon);
    assert_eq!(g.inventory.stacks.len(), 1);
    assert_eq!(carried(&g, "rowan", false).count, 1);
    assert_eq!((g.gold, g.xp), (0, 18));
    let r = g.record.receipt.as_ref().unwrap();
    assert!(r.abandoned && r.lost);
    assert_eq!(r.finds[0].item, "brine");
    assert_eq!(r.bounty, 0);
    g.apply(&b, Command::Depart(g.board().unwrap()[0].id))
        .unwrap();
    let saved: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    let inv = saved.record;
    assert!(inv.previous[0].summary.contains("Abandoned"));
    assert_eq!(inv.previous[0].finds[0].item, "brine");
    assert_eq!(inv.previous[0].xp, 18);
}

#[test]
fn resource_supply_caps_and_spends_quick_once() {
    let (b, h) = setup();
    let mut g = Game::new(h, 13, &b);
    let cap = b
        .classes
        .iter()
        .find(|c| c.id == g.hero.class)
        .unwrap()
        .capacity;
    g.inventory.grant(&b, "ember", 3, false).unwrap();
    let drink = Command::Inventory(InventoryAction::Use(carried(&g, "ember", false).key, None));
    g.hero.points = cap;
    rejected(&mut g, &b, drink.clone());
    g.hero.points = cap - 1;
    g.apply(&b, drink.clone()).unwrap();
    assert_eq!(g.hero.points, cap);
    g.apply(&b, Command::Depart(0)).unwrap();
    enter_guard(&mut g, &b);
    g.hero.points = 0;
    g.hero.health.condition = Some((1, -1));
    let before = g.clone();
    g.apply(&b, drink.clone()).unwrap();
    assert!(g.hero.health.condition.is_some());
    assert_eq!(
        dungeon(&g).encounter.as_ref().unwrap().round,
        dungeon(&before).encounter.as_ref().unwrap().round
    );
    assert_eq!(g.hero.points, 2.min(cap));
    assert_eq!(carried(&g, "ember", false).count, 1);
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
    conserve.apply(&b, defend.clone()).unwrap();
    g.apply(&b, defend).unwrap();
    assert_eq!(
        carried(&conserve, "ember", false).count,
        carried(&g, "ember", false).count + 1
    );
}

#[test]
fn untreated_wounds_follow_rules_and_loans_survive() {
    let (b, h) = setup();
    let mut g = Game::new(h, 37, &b);
    g.initialize_company(&b, game_rules::CharacterId(3.try_into().unwrap()))
        .unwrap();
    let id = g.company.as_ref().unwrap().candidates[0].key();
    g.apply(&b, Command::Company(CompanyAction::Hire(id, 0)))
        .unwrap();
    g.gold = 16;
    let helm = b
        .market
        .listings
        .iter()
        .position(|l| l.item == "helm")
        .unwrap() as u32;
    g.apply(
        &b,
        Command::Inventory(InventoryAction::Trade(Trade::Buy, helm, 1, 16)),
    )
    .unwrap();
    let original = g.inventory.stacks[0].clone();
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
        condition: Some((1, -1)),
        exhausted: true,
    };
    assert_eq!(m.hero.attack_bonus(), before - 1);
    let mut hard = g.clone();
    let events = hard.apply_in_realm(&b, Command::Extract, true).unwrap();
    assert!(events.iter().any(|e| matches!(e, Event::LostMember(_))));
    assert!(hard.company.as_ref().unwrap().members.is_empty());
    assert_eq!(hard.inventory.stacks, [original]);
    rejected(&mut hard, &b, Command::Extract);
    g.apply(&b, Command::Extract).unwrap();
    assert_eq!(g.company.as_ref().unwrap().members[0].hero.health.wounds, 3);
    g.apply(&b, Command::Rest).unwrap();
    let recovered = &g.company.as_ref().unwrap().members[0].hero;
    assert!(recovered.health.clear());
    assert_eq!(before, recovered.attack_bonus());
}

#[test]
fn parley_support_is_reachable_without_crossing_a_gate_or_fighting_the_negotiating_party() {
    let (book, hero) = setup();
    let mut layouts = BTreeSet::new();
    let mut outcomes = BTreeSet::new();
    let mut remote = 0;
    let mut separated = 0;
    let mut posted_outcomes = BTreeSet::new();
    for seed in 0..2048 {
        let mut game = Game::new(hero.clone(), seed, &book);
        let Some(id) = game
            .board()
            .unwrap()
            .iter()
            .find(|e| {
                e.spec
                    .definition(&book)
                    .unwrap()
                    .parley
                    .as_ref()
                    .is_some_and(|p| e.spec.inhabitants.contains(&p.lead))
            })
            .map(|e| e.id)
        else {
            continue;
        };
        game.apply(&book, Command::Depart(id)).unwrap();
        let Context::Dungeon(r) = &mut game.context else {
            panic!()
        };
        let f = r.spec.definition(&book).unwrap();
        let Some(rule) = &f.parley else { continue };
        if !r.groups.iter().any(|g| g.lead == rule.lead) {
            continue;
        }
        let posted = r.spec.generated().unwrap().quest.as_ref().is_some_and(|q| {
            q.conditions()
                .any(|c| matches!(c, Objective::Peace(lead) if *lead == rule.lead))
        });
        let hint = r.parley_hint(&book);
        assert_eq!(hint.is_some(), posted);
        if posted {
            assert_eq!(r.terms(&book), hint);
            let hint = hint.unwrap();
            assert!(hint.contains("writ") && hint.contains(&f.relief.as_ref().unwrap().group));
            assert!(!hint.contains("altar"));
        }
        let site = |id: &str| {
            r.rooms
                .iter()
                .enumerate()
                .find_map(|(i, room)| {
                    room.objects
                        .iter()
                        .position(|o| o.id == id)
                        .map(|n| (i, n as u8))
                })
                .unwrap()
        };
        let page = f
            .objects
            .iter()
            .find(|d| {
                d.inscription.is_some()
                    && d.technique.is_none()
                    && rule.action(&d.id) == Some(Verb::Read)
            })
            .unwrap();
        let relief = f.relief.as_ref().unwrap();
        assert!(rule.action(&relief.feature).is_some());
        let (writ, slot) = site(&page.id);
        let (altar, _) = site(&rule.place);
        let (aid, index) = site(&relief.feature);
        assert!(writ != altar && aid != altar && writ != aid);
        remote += usize::from(aid != 0);
        separated += usize::from(route(r, r.rooms[writ].at, r.rooms[altar].at).len() > 1);
        layouts.insert((seed, writ, altar, aid));
        let verb = f
            .objects
            .iter()
            .find(|d| d.id == relief.feature)
            .unwrap()
            .technique
            .as_ref()
            .unwrap()
            .verb;
        // Isolate navigation and negotiation from combat. Keep the negotiating group present.
        r.groups.retain(|g| g.lead == rule.lead);
        let guard = r.rooms[r.groups[0].location].at;
        let walk = |g: &mut Game, dest: usize| {
            let run = dungeon(g);
            let path = route_avoiding(
                run,
                run.rooms[run.position].at,
                run.rooms[dest].at,
                Some(guard),
            );
            for d in path {
                g.apply(&book, Command::Walk(d)).unwrap();
                assert!(dungeon(g).encounter.is_none());
            }
            assert_eq!(dungeon(g).position, dest);
        };
        walk(&mut game, aid);
        let assist = Command::Interact(index, verb);
        game.apply(&book, assist.clone()).unwrap();
        rejected(&mut game, &book, assist);
        let helped = dungeon(&game).helped(f);
        assert_ne!(helped, dungeon(&game).relief_failed(f));
        if !helped {
            if posted {
                let hint = dungeon(&game).parley_hint(&book).unwrap();
                assert!(hint.contains("writ") && !hint.contains(&f.relief.as_ref().unwrap().group));
            }
            walk(&mut game, altar);
            rejected(&mut game, &book, Command::Parley);
            walk(&mut game, writ);
            game.apply(&book, Command::Interact(slot, Verb::Read))
                .unwrap();
            assert!(dungeon(&game).keys.is_empty());
            rejected(&mut game, &book, Command::Interact(slot, Verb::Take));
        }
        if posted {
            posted_outcomes.insert(helped);
            assert!(dungeon(&game).terms(&book).unwrap().contains("Parley"));
        }
        walk(&mut game, altar);
        let mut restored: Game =
            serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
        game.apply(&book, Command::Parley).unwrap();
        restored.apply(&book, Command::Parley).unwrap();
        assert_eq!(game, restored);
        rejected(&mut game, &book, Command::Parley);
        assert!(dungeon(&game).parley_hint(&book).is_none());
        outcomes.insert((f.id.clone(), helped));
    }
    println!(
        "{} accords, {remote} away from entrance, {separated} separated writs and altars",
        layouts.len()
    );
    assert!(remote > 0 && separated > 0);
    assert_eq!(posted_outcomes.len(), 2);
    for f in book.families.iter().filter(|f| f.parley.is_some()) {
        for helped in [false, true] {
            assert!(outcomes.contains(&(f.id.clone(), helped)));
        }
    }
}

#[test]
fn starter_elite_pacing_by_class_and_party() {
    for size in [1, 2, 4] {
        measure_encounters(size, 1, 0, true)
    }
}

#[test]
fn trained_company_elite_pacing() {
    measure_encounters(2, 5, 2, true);
    measure_encounters(1, 13, 3, true);
}

#[test]
fn mythic_elite_pacing() {
    measure_encounters(1, 20, 5, true);
    measure_encounters(4, 20, 5, true);
}

#[test]
fn patrol_pacing() {
    for (size, level, tier) in [
        (1, 1, 0),
        (2, 5, 2),
        (2, 10, 3),
        (4, 15, 4),
        (4, 20, 4),
        (4, 20, 5),
    ] {
        measure_encounters(size, level, tier, false);
    }
}

fn measure_encounters(size: usize, level: u8, tier: u32, elite: bool) {
    use game_rules::encounter::Choice;
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(ROOT, data).unwrap();

    for depleted in [false, true] {
        let mut rounds = vec![];
        let mut spent = vec![];
        let mut orders = 0;
        let mut net = 0;
        let mut lineups = BTreeSet::new();
        let mut budget = 0;
        let points = |g: &Game| {
            i32::from(g.hero.points)
                + g.company
                    .iter()
                    .flat_map(|t| t.active())
                    .map(|m| i32::from(m.hero.points))
                    .sum::<i32>()
        };
        let mut wins = [0; 9];
        let mut longest = (0, "", 0);
        for (index, class) in book.classes.iter().enumerate() {
            let build = data.recommend("human", &class.id, None).unwrap();
            let (actor, grants) = data.resolve(&build).unwrap();
            let hero = Hero::initialize(&actor, &grants, 1, class, &book).unwrap();
            // Keep six real fights per class now that assignments can be quiet.
            let mut fights = 0;
            for seed in 1..=64 {
                if fights == 6 {
                    break;
                }
                let mut g = Game::new(hero.clone(), seed, &book);
                g.initialize_company(&book, game_rules::CharacterId(1.try_into().unwrap()))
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
                    )
                    .unwrap();
                    let team = g.company.as_mut().unwrap();
                    let mut ids = vec![0];
                    g.xp = 4000;
                    for member in &mut team.members {
                        member.xp = g.xp;
                        ids.push(member.key());
                    }
                    for id in ids {
                        g.apply(
                            &book,
                            Command::Company(CompanyAction::Advance(id, level, Default::default())),
                        )
                        .unwrap();
                    }
                }
                if depleted {
                    g.hero.points = 0;
                    for m in &mut g.company.as_mut().unwrap().members {
                        m.hero.points = 0;
                    }
                }
                let contract = if level > 1 {
                    // Measure a fresh board at the trained level. Empty returns now keep the same board.
                    let mut trained = Game::new(g.hero, seed, &book);
                    trained.inventory = g.inventory;
                    trained.company = g.company;
                    g = trained;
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
                budget = u16::from(book.director.budget[tier as usize]) * r.company_percent / 100;
                let boss = if elite {
                    elite_lead(r.spec.definition(&book).unwrap(), &book).clone()
                } else {
                    let Some(patrol) = r.groups.first() else {
                        continue;
                    };
                    patrol.lead.clone()
                };
                fights += 1;
                let i = r.rooms.iter().position(|r| r.at == at).unwrap();
                r.groups.clear();
                r.place_group(&book, i, &boss).unwrap();
                r.groups[0].population = None;
                r.groups[0].attitude = Attitude::Hostile;
                g.apply(&book, Command::Walk(dir)).unwrap();
                let r = dungeon(&g);
                let b = r.encounter.as_ref().unwrap();
                if !elite {
                    spent.push(
                        b.foes
                            .iter()
                            .map(|f| {
                                book.enemies.iter().find(|e| e.id == f.kind).unwrap().cost(
                                    &book.director,
                                    f.level,
                                    r.spec.level(),
                                )
                            })
                            .sum::<u16>(),
                    );
                    lineups.insert(b.foes.iter().map(|f| f.kind.clone()).collect::<Vec<_>>());
                }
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
                    let choices = Choice::list(h, rules, &book, &Default::default()).unwrap();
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
                    let before = points(&g);
                    let events = g.apply(&book, Command::Decide(action)).unwrap();
                    net += before - points(&g);
                    if let Event::Combat(_, records) = &events[0] {
                        orders += records
                            .iter()
                            .filter(|r| matches!(r.3, Fact::Intent(_)))
                            .count();
                    }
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
            assert_eq!(fights, 6);
        }
        if !elite {
            spent.sort();
            println!(
                "patrol {level} T{tier} party {size} depleted {depleted} allocated {budget} spent median {} max {} formations {} enemy intents between decisions {orders} net points {net}",
                spent[spent.len() / 2],
                spent.last().unwrap(),
                lineups.len()
            );
            assert!(lineups.len() > 1);
            if level == 20 {
                assert!(*spent.last().unwrap() > 20);
            }
        }
        rounds.sort();
        println!(
            "tier {tier} level {level} size {size} depleted {depleted} wins {wins:?} of 6 each / median {} longest {longest:?}",
            rounds[rounds.len() / 2]
        );
        if elite {
            assert!(wins.iter().all(|n| *n > 0));
        }
    }
}

#[test]
fn alternative_conditions_settle_once_without_defeating_the_target() {
    let (book, hero) = setup();
    for family in ["crypt", "warren"] {
        let (mut game, id) = (0..64)
            .find_map(|seed| {
                let game = Game::new(hero.clone(), seed, &book);
                let id = game
                    .board()?
                    .iter()
                    .find(|o| {
                        o.spec.family == family
                            && o.spec.threat >= 2
                            && o.spec
                                .inhabitants
                                .iter()
                                .any(|id| o.spec.requires_group(id))
                    })?
                    .id;
                Some((game, id))
            })
            .unwrap();
        game.apply(&book, Command::Depart(id)).unwrap();
        let Context::Dungeon(run) = &mut game.context else {
            unreachable!()
        };
        assert!(!run.quest_complete());
        if family == "crypt" {
            run.position = 1;
            for room in &mut run.rooms {
                room.visited = true;
            }
            assert!(!run.quest_complete());
            run.position = 0;
        } else {
            run.battles = 1;
            assert!(!run.quest_complete());
            for group in run.groups.iter_mut().filter(|g| g.lead != "chief") {
                group.resolution = GroupResolution::Victory;
                group.members.clear();
            }
        }
        assert!(
            run.quest_complete()
                && run
                    .groups
                    .iter()
                    .any(|g| run.spec.generated().unwrap().requires_group(&g.lead) && g.present())
        );
        let terms = generated_mut(run).quest.as_mut().unwrap();
        let label = terms.ending.clone();
        let alternatives = std::mem::take(&mut terms.any);
        generated_mut(run).quest.as_mut().unwrap().all = vec![Objective::Examined("other".into())];
        assert!(!run.quest_complete());
        let before = run.groups.clone();
        resolve_group(run, &book, GroupResolution::Victory);
        assert!(!run.quest_complete());
        run.groups = before;
        let terms = generated_mut(run).quest.as_mut().unwrap();
        terms.all.clear();
        terms.any = alternatives;
        assert!(run.quest_complete());
        let bounty = run.spec.bounty();
        assert!(run.terms(&book).is_none());
        let gold = game.gold;
        game.apply(&book, Command::Extract).unwrap();
        assert!(game.gold > gold);
        let receipt = game.record.receipt.as_ref().unwrap();
        assert_eq!(receipt.bounty, bounty);
        let story = receipt.story.join(" / ");
        assert!(story.contains(&label) && !story.contains("No bounty"));
        rejected(&mut game, &book, Command::Extract);
    }
}

#[test]
fn an_investigation_does_not_pay_for_unrelated_victories() {
    let (mut book, hero) = setup();
    let (mut game, id) = (0..128)
        .find_map(|seed| {
            let game = Game::new(hero.clone(), seed, &book);
            let offer = game
                .board()?
                .iter()
                .find(|e| e.spec.quest.as_ref().is_some_and(|q| q.id == "die"))?;
            let id = offer.id;
            // This case isolates testimony and proof from access checks.
            let mut sample = game.clone();
            sample.apply(&book, Command::Depart(id)).ok()?;
            site(&mut sample, |s| s.key == "trace" && s.source.is_none())?;
            Some((game, id))
        })
        .unwrap();
    game.apply(&book, Command::Depart(id)).unwrap();
    let Context::Dungeon(run) = &mut game.context else {
        unreachable!()
    };
    for room in &mut run.rooms {
        room.visited = true
    }
    run.trail = (0..run.rooms.len()).collect();
    assert!(!run.quest_complete());
    resolve_group(run, &book, GroupResolution::Victory);
    assert!(!run.quest_complete());
    resolve_group(run, &book, GroupResolution::Peace);
    assert!(!run.quest_complete());
    run.gold = 3;
    let before = game.gold;
    let mut withdrawal = game.clone();
    withdrawal.apply(&book, Command::Extract).unwrap();
    assert_eq!(withdrawal.gold, before + 3);
    let receipt = withdrawal.record.receipt.as_ref().unwrap();
    assert_eq!(receipt.bounty, 0);
    assert!(receipt.story.iter().any(|s| s.contains("No bounty")));
    rejected(&mut withdrawal, &book, Command::Extract);
    let witness = site(&mut game, |s| s.knows.as_deref() == Some("trace")).unwrap();
    let run = dungeon(&game);
    let entity = &run.rooms[run.position].objects[witness as usize].id;
    book.npcs = serde_json::from_value(serde_json::json!([{"id":1,"entity":entity,"name":"Reeve","description":"A witness.","dialogue":"witness"}])).unwrap();
    book.dialogue = vec![
        termyra_content::load_dialogue(
            "with: witness\nstart: [hello]\nnodes: {hello: {say: Good morning., next: end}}",
        )
        .unwrap(),
    ];
    let prior = game.context.clone();
    game.apply(&book, Command::Talk(1)).unwrap();
    assert_eq!(game.story.conversation, Some((1, "hello".into())));
    game.apply(&book, Command::Leave).unwrap();
    assert_eq!(game.context, prior);
    assert!(
        dungeon(&game)
            .actions(&book, witness as usize)
            .unwrap()
            .contains(&Verb::Talk)
    );
    game.apply(&book, Command::Interact(witness, Verb::Talk))
        .unwrap();
    assert!(!dungeon(&game).quest_complete());
    let slot = site(&mut game, |s| s.key == "trace").unwrap();
    game.apply(&book, Command::Interact(slot, Verb::Investigate))
        .unwrap();
    let outcome = dungeon(&game)
        .spec
        .generated()
        .unwrap()
        .quest
        .as_ref()
        .unwrap()
        .ending
        .clone();
    let run = dungeon(&game);
    assert!(run.quest_complete());
    assert!(run.terms(&book).is_none());
    let bounty = run.spec.bounty();
    game.apply(&book, Command::Extract).unwrap();
    let receipt = game.record.receipt.as_ref().unwrap();
    assert_eq!(receipt.bounty, bounty);
    assert!(receipt.story.contains(&outcome));
    rejected(&mut game, &book, Command::Extract);
}

#[test]
fn elite_encounter_campaign() {
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let b = termyra_content::load_play(ROOT, data).unwrap();
    let class = b.classes.iter().find(|c| c.id == "warrior").unwrap();
    let build = data.recommend("human", &class.id, None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    let mut g = Game::new(hero, 37, &b);
    g.initialize_company(&b, game_rules::CharacterId(1.try_into().unwrap()))
        .unwrap();
    g.initialize_inventory(
        &b,
        &grants.iter().map(|v| v.item.clone()).collect::<Vec<_>>(),
    )
    .unwrap();
    let mut bought = vec![];
    let mut expenses = [0_u64; 3];
    // Continue seeking treasure at the cap until the group can afford
    // the three high-end loans. Measure level from earned XP after each settlement.
    let loans = ["survey", "surgeon", "silent"];
    let budget: u64 = b
        .market
        .listings
        .iter()
        .filter(|l| loans.contains(&l.item.as_str()))
        .map(|l| u64::from(l.price))
        .sum();
    for n in 1..=48 {
        let band = match g.hero.level {
            1..=5 => 0,
            6..=14 => 1,
            _ => 2,
        };
        g.apply(&b, Command::Rest).unwrap();
        let team = g.company.as_ref().unwrap();
        let fee = team.fee(&b).unwrap();
        if team.members.len() < 3 && g.gold >= u64::from(fee) {
            let balance = g.gold;
            g.apply(
                &b,
                Command::Company(CompanyAction::Hire(team.candidates[0].key(), fee)),
            )
            .unwrap();
            assert_eq!(balance - g.gold, u64::from(fee));
            expenses[band] += u64::from(fee);
        }
        let surplus = g.inventory.stacks.clone();
        for stack in surplus.iter().filter(|s| s.worn.is_none()) {
            if let Some(price) = stack.sale(&b.market) {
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
                .listings
                .iter()
                .enumerate()
                .find(|(_, l)| l.item == item)
                .unwrap();
            let balance = g.gold;
            let price = g.inventory.account.price(l, &b.market);
            if !bought.contains(&item)
                && g.apply(
                    &b,
                    Command::Inventory(InventoryAction::Trade(Trade::Buy, i as u32, 1, price)),
                )
                .is_ok()
            {
                assert_eq!(balance - g.gold, u64::from(price));
                expenses[band] += u64::from(price);
                bought.push(item);
                let s = g.inventory.stacks.iter().find(|s| s.item == item).unwrap();
                g.apply(&b, Command::Inventory(InventoryAction::Equip(s.key, false)))
                    .unwrap();
            }
        }
        // Hold the encounter under test constant across generated populations.
        let mut snapshot = serde_json::to_value(&g).unwrap();
        for offer in snapshot["board"]["entries"].as_array_mut().unwrap() {
            let f = b
                .families
                .iter()
                .find(|f| offer["spec"]["family"] == f.id)
                .unwrap();
            let lead = elite_lead(f, &b);
            offer["spec"]["inhabitants"] = serde_json::json!([lead]);
            offer["spec"]["quest"]["all"] = serde_json::json!([{"Defeated":lead}]);
            offer["spec"]["quest"]["any"] = serde_json::json!([]);
        }
        g = serde_json::from_value(snapshot).unwrap();
        let goal = (g.hero.level / 4).min(5);
        let offer = g
            .board()
            .unwrap()
            .iter()
            .min_by_key(|o| o.spec.threat.abs_diff(goal))
            .unwrap();
        let tier = offer.spec.threat;
        g.apply(&b, Command::Depart(offer.id)).unwrap();
        if let Context::Dungeon(r) = &mut g.context {
            for group in &mut r.groups {
                group.population = None;
                group.attitude = Attitude::Hostile;
            }
        }
        let run = dungeon(&g);
        let boss = &run.rooms[run.groups[0].location];
        for dir in route(run, run.rooms[0].at, boss.at) {
            g.apply(&b, Command::Walk(dir)).unwrap();
            while let Some(enc) = dungeon(&g).encounter.as_ref() {
                assert!(!enc.wiped() && enc.round < 50);
                let h = g.acting_companion().map_or(&g.hero, |m| &m.hero);
                let c = b.classes.iter().find(|c| c.id == h.class).unwrap();
                let target = enc.living().min_by_key(|f| f.hp).unwrap();
                let choices = enc.choices(h, c, &b, &Default::default()).unwrap();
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
            let healing = g
                .inventory
                .usable(&b)
                .find(|(_, _, u)| u.healing > 0)
                .map(|(s, _, _)| s.key);
            if g.hero.hp < g.hero.max_hp / 2
                && let Some(key) = healing
            {
                let _ = g.apply(&b, Command::Inventory(InventoryAction::Use(key, None)));
            }
        }
        let run = dungeon(&g);
        let used = run.used;
        let found = g
            .inventory
            .stacks
            .iter()
            .filter(|s| s.found && s.room.is_none())
            .map(|s| s.item.clone())
            .collect::<Vec<_>>();
        let before = g.gold;
        assert!(run.quest_complete());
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
        // Apply this outing's XP before measuring progression at settlement.
        // The lone elite grants no incidental patrol XP.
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
                let target = b.progression.earned(xp);
                if target <= hero.level {
                    break;
                }
                g.apply(
                    &b,
                    Command::Company(CompanyAction::Advance(id, target, Default::default())),
                )
                .unwrap();
            }
        }
        assert_eq!(g.hero.level, b.progression.earned(g.xp));
        if g.hero.level == 20 && g.gold >= budget {
            break;
        }
    }
    assert_eq!(g.hero.level, 20);
    // Free pack space at Orla's counter before shopping.
    for s in g
        .inventory
        .stacks
        .clone()
        .into_iter()
        .filter(|s| s.worn.is_none())
    {
        g.apply(
            &b,
            Command::Inventory(InventoryAction::Trade(Trade::Deposit, s.key, s.count, 0)),
        )
        .unwrap();
    }
    let mut outfitted = g.clone();
    // Earlier purchases can also land in the final level band.
    let before_loans = expenses[2];
    for (recipient, item) in g.company.as_ref().unwrap().active().zip(loans) {
        let (i, l) = b
            .market
            .listings
            .iter()
            .enumerate()
            .find(|(_, l)| l.item == item)
            .unwrap();
        let price = outfitted.inventory.account.price(l, &b.market);
        outfitted
            .apply(
                &b,
                Command::Inventory(InventoryAction::Trade(Trade::Buy, i as u32, 1, price)),
            )
            .unwrap();
        let key = outfitted
            .inventory
            .stacks
            .iter()
            .find(|s| s.item == item)
            .unwrap()
            .key;
        let (preview, _) = outfitted
            .outfit_preview(&b, recipient.key(), key, Some(false))
            .unwrap();
        outfitted
            .apply(
                &b,
                Command::Inventory(InventoryAction::Outfit(recipient.key(), key, Some(false))),
            )
            .unwrap();
        let member = outfitted
            .company
            .as_ref()
            .unwrap()
            .active()
            .find(|m| m.key() == recipient.key())
            .unwrap();
        assert_eq!(member.hero, preview);
        expenses[2] += u64::from(price);
    }
    assert_eq!(g.gold - outfitted.gold, expenses[2] - before_loans);
    println!(
        "Purchases and recruitment across level bands: {expenses:?}. Balance after loans: {}",
        outfitted.gold
    );
    assert_eq!(bought.len(), 5);
    assert_eq!(g.company.as_ref().unwrap().active().count(), 3);
    for (item, hp) in [("rowan", 5), ("syrup", 28), ("stillwater", 8)] {
        let mut shopper = g.clone();
        let (i, l) = b
            .market
            .listings
            .iter()
            .enumerate()
            .find(|(_, l)| l.item == item)
            .unwrap();
        let price = shopper.inventory.account.price(l, &b.market);
        let buy = Command::Inventory(InventoryAction::Trade(Trade::Buy, i as u32, 1, price));
        shopper.apply(&b, buy.clone()).unwrap();
        assert_eq!(shopper.gold, g.gold - u64::from(price));
        if item != "rowan" {
            rejected(&mut shopper, &b, buy);
        }
        let id = shopper.board().unwrap()[0].id;
        shopper.apply(&b, Command::Depart(id)).unwrap();
        shopper.hero.hp = 1;
        shopper.hero.points = 0;
        let n = carried(&shopper, item, false).key;
        shopper
            .apply(&b, Command::Inventory(InventoryAction::Use(n, None)))
            .unwrap();
        assert_eq!(shopper.hero.hp, 1 + hp);
        if item == "stillwater" {
            assert_eq!(shopper.hero.points, 4);
        }
    }
}

#[test]
fn injured_sentry_honors_forecast_then_changes_one_attack() {
    use game_rules::{encounter::Encounter, resolution::Stream};
    let (book, hero) = setup();
    let mut game = Game::new(hero, 13, &book);
    game.apply(&book, Command::Depart(0)).unwrap();
    let e = book.enemies.iter().find(|e| e.id == "sentry").unwrap();
    let Context::Dungeon(run) = &mut game.context else {
        unreachable!()
    };
    run.position = 1;
    arrange_encounter(run, &book, 1, &e.id);
    let mut battle =
        Encounter::begin(1, 0, e, 0, &mut game.hero, &book, &mut Stream::new(7)).unwrap();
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
fn isolate_occupants(run: &mut Expedition) {
    for group in &mut run.groups {
        group.attitude = Attitude::Neutral;
        group.population = None;
    }
}
fn site(g: &mut Game, matches: impl Fn(&State) -> bool) -> Option<u8> {
    let Context::Dungeon(r) = &mut g.context else {
        panic!()
    };
    isolate_occupants(r);
    for (i, room) in r.rooms.iter().enumerate() {
        if let Some(n) = room
            .objects
            .iter()
            .position(|o| o.state.as_ref().is_some_and(&matches))
        {
            r.position = i;
            return Some(n as u8);
        }
    }
    None
}
#[test]
fn treatment_tools_and_training_are_distinct() {
    let data = termyra_content::load(ROOT).unwrap();
    let d = data.data();
    let book = termyra_content::load_play(ROOT, d).unwrap();
    let mut build = d.recommend("human", "mage", Some("scholar")).unwrap();
    build.traits = vec!["iron_memory".into(), "restless".into()];
    let origin = book.guide.background(&build);
    assert_eq!(origin.initiative(), 1);
    let (actor, grants) = d.resolve(&build).unwrap();
    let class = book.classes.iter().find(|c| c.id == "mage").unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &book).unwrap();
    let mut g = Game::new(hero, 37, &book);
    g.initialize_inventory(
        &book,
        &["spellbook", "field_journal", "lockpick"].map(String::from),
    )
    .unwrap();
    let kit = &g.inventory;
    assert!(!g.hero.trained("sleight_of_hand"));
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
    let ability = g.hero.accuracy() + g.hero.technique_modifier(Some(Element::Arcane));
    g.hero.health.condition = Some((1, -1));
    assert_eq!(
        (
            g.hero.attack_bonus(),
            g.hero.accuracy() + g.hero.technique_modifier(Some(Element::Arcane))
        ),
        (attack - 1, ability - 1)
    );
    g.inventory.grant(&book, "brine", 1, false).unwrap();
    g.apply(&book, Command::Depart(0)).unwrap();
    let key = carried(&g, "brine", false).key;
    g.apply(&book, Command::Inventory(InventoryAction::Use(key, None)))
        .unwrap();
    assert!(g.hero.health.clear() && g.inventory.usable(&book).next().is_none());
    assert_eq!(g.hero.attack_bonus(), attack);
}

#[test]
fn companion_treatment_is_scoped_and_cannot_bypass_combat() {
    let (b, h) = setup();
    let mut g = Game::new(h, 13, &b);
    g.initialize_company(&b, game_rules::CharacterId(3.try_into().unwrap()))
        .unwrap();
    let team = g.company.as_ref().unwrap();
    let key = team.candidates[0].key();
    g.apply(
        &b,
        Command::Company(CompanyAction::Hire(key, team.fee(&b).unwrap())),
    )
    .unwrap();
    g.inventory.grant(&b, "brine", 2, false).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    let n = carried(&g, "brine", false).key;
    let treat = |id| Command::Inventory(InventoryAction::Use(n, Some(id)));
    let m = &mut g.company.as_mut().unwrap().members[0].hero;
    m.health.condition = Some((1, -1));
    m.hp = 0;
    rejected(&mut g, &b, treat(key));
    let m = &mut g.company.as_mut().unwrap().members[0].hero;
    m.hp = m.max_hp;
    rejected(&mut g, &b, treat(key + 1));
    let player = g.hero.clone();
    g.apply(&b, treat(key)).unwrap();
    assert!(
        !g.company.as_ref().unwrap().members[0]
            .hero
            .health
            .condition
            .is_some()
    );
    assert_eq!(player, g.hero);
    assert_eq!(carried(&g, "brine", false).count, 1);
    rejected(&mut g, &b, treat(key));
    enter_guard(&mut g, &b);
    g.company.as_mut().unwrap().members[0].hero.health.condition = Some((1, -1));
    rejected(&mut g, &b, treat(key));
}

#[test]
fn root_waits_for_heavy_strike_across_company_actions() {
    let (book, h) = setup();
    let mut game = Game::new(h, 13, &book);
    game.initialize_company(&book, game_rules::CharacterId(3.try_into().unwrap()))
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
    foe.effects = Default::default();
    for c in [
        Condition::Root,
        Condition::Mark,
        Condition::Expose,
        Condition::Weaken,
    ] {
        foe.effects.set(c, 2);
    }
    foe.intent = Intent::Crush;
    let id = foe.id;
    b.pending = [b.actor(), other, id].into();
    let defend = Command::Decide(Decision {
        encounter: b.room,
        skill: Skill::Defend,
        targets: [0; 2],
    });
    game.apply(&book, defend.clone()).unwrap();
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
        let choice = game_rules::encounter::Choice::list(&h, c, &book, &Default::default())
            .unwrap()
            .into_iter()
            .find(|a| a.name == name)
            .unwrap();
        assert!(choice.availability(None, &h).is_none());
        let mut game = Game::new(h.clone(), 13, &book);
        game.initialize_company(&book, game_rules::CharacterId(3.try_into().unwrap()))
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

#[test]
fn forced_and_secured_air_hazards_report_final_lead_health() {
    let (b, h) = setup();
    let mut covered = BTreeSet::new();
    for seed in 0..512 {
        let mut g = Game::new(h.clone(), seed, &b);
        g.initialize_company(&b, game_rules::CharacterId(3.try_into().unwrap()))
            .unwrap();
        let t = g.company.as_ref().unwrap();
        g.apply(
            &b,
            Command::Company(CompanyAction::Hire(
                t.candidates[0].key(),
                t.fee(&b).unwrap(),
            )),
        )
        .unwrap();
        g.apply(&b, Command::Depart(0)).unwrap();
        let Some(slot) = site(&mut g, |s| s.disabled.is_some()) else {
            continue;
        };
        let r = dungeon(&g);
        let name = r.rooms[r.position].objects[slot as usize].id.clone();
        if b.entity(&name).unwrap().treats != Some(1) {
            continue;
        }
        for ally in [false, true] {
            if ally {
                g.apply(&b, Command::Lead(game_rules::encounter::FIRST_ALLY))
                    .unwrap();
            }
            for sick in [false, true] {
                let mut run = g.clone();
                let lead = if ally {
                    &mut run.company.as_mut().unwrap().members[0].hero
                } else {
                    &mut run.hero
                };
                lead.health.condition = sick.then_some((1, -1));
                let hp = lead.hp;
                let before = run.clone();
                let (after, preview) = run.preview_force(&b, slot.into()).unwrap();
                assert_eq!(run, before);
                let events = run.apply(&b, Command::Interact(slot, Verb::Force)).unwrap();
                assert!(matches!(&events[0],Event::Interaction(o) if o.damage==1));
                assert_eq!(after, hp - 1);
                assert!(preview.contains("Fever") && preview.contains("-1"));
                assert!(!preview.contains("cured"));
                let check = |game: &Game| {
                    let lead = if ally {
                        &game.company.as_ref().unwrap().members[0].hero
                    } else {
                        &game.hero
                    };
                    (lead.hp, lead.health.condition.is_some())
                };
                assert_eq!(check(&run), (after, true));
                let mut secure = before;
                let events = secure
                    .apply(&b, Command::Interact(slot, Verb::Secure))
                    .unwrap();
                if matches!(&events[0],Event::Interaction(o) if o.discovery) {
                    assert_eq!(check(&secure), (hp, false));
                    covered.insert((name.clone(), ally, sick));
                }
            }
        }
        if covered.len() == 4 {
            break;
        }
    }
    assert_eq!(covered.len(), 4, "{covered:?}");
}

#[test]
fn trap_saves_resolve_only_the_authored_consequence() {
    let (book, h) = setup();
    let mut outcomes = BTreeSet::new();
    for seed in 0..512 {
        let mut game = Game::new(h.clone(), seed, &book);
        game.apply(&book, Command::Depart(0)).unwrap();
        let family = dungeon(&game).spec.definition(&book).unwrap();
        let chest = family
            .objects
            .iter()
            .find(|d| d.cache == Some(Verb::Open))
            .unwrap();
        for hazard in &family.exploration.traps {
            let mut g = game.clone();
            let Context::Dungeon(r) = &mut g.context else {
                unreachable!()
            };
            r.rooms[0].objects = vec![Object {
                id: chest.id.clone(),
                hazard: Some(hazard.id.clone()),
                ..Default::default()
            }];
            let mut replay = g.clone();
            let cmd = Command::Interact(0, Verb::Open);
            let events = g.apply(&book, cmd.clone()).unwrap();
            assert_eq!(events, replay.apply(&book, cmd).unwrap());
            assert_eq!(g, replay);
            let Event::Interaction(out) = &events[0] else {
                panic!()
            };
            assert!(
                out.followup[0].contains(&hazard.name)
                    && out.followup[1].contains(&format!("{:?}", hazard.save))
            );
            let mut expected = game.hero.clone();
            let failed = g.hero != expected;
            if failed {
                match hazard.consequence {
                    Consequence::Damage(n) => expected.hp -= i16::from(n),
                    Consequence::Drain(n) => expected.points = expected.points.saturating_sub(n),
                    Consequence::Exhaustion => expected.health.exhausted = true,
                    Consequence::Condition(id) => expected.health.condition = Some((id, -1)),
                }
            }
            assert_eq!(g.hero, expected);
            outcomes.insert((&family.id, &hazard.name, failed));
        }
        if outcomes.len() == 20 {
            break;
        }
    }
    assert_eq!(outcomes.len(), 20, "{outcomes:?}");
}

#[test]
fn generated_patrols_pin_levels_variants_and_company_at_departure() {
    let (book, mut hero) = setup();
    let mut elite = false;
    let mut covered = false;
    let mut variants = BTreeSet::new();
    for level in 1..=20 {
        hero.level = level;
        hero.hp = 500;
        hero.max_hp = 500;
        let mut patrols = 0;
        for seed in 1..=48 {
            let mut g = Game::new(hero.clone(), seed, &book);
            if g.board()
                .unwrap()
                .last()
                .unwrap()
                .spec
                .inhabitants
                .is_empty()
            {
                continue;
            }
            patrols += 1;
            let offers = g.board().unwrap();
            assert_eq!(offers[0].spec.level, level.saturating_sub(3).max(1));
            assert_eq!(offers[1].spec.level, level);
            let offer = offers.last().unwrap().clone();
            assert_eq!(offer.spec.level, (level + 2).min(20));
            g.initialize_company(&book, game_rules::CharacterId(1.try_into().unwrap()))
                .unwrap();
            let recruit = g.company.as_ref().unwrap().candidates[0].key();
            g.apply(&book, Command::Company(CompanyAction::Hire(recruit, 0)))
                .unwrap();
            assert_eq!(g.board().unwrap().last(), Some(&offer));
            g.apply(&book, Command::Depart(offer.id)).unwrap();
            assert_eq!(dungeon(&g).company_percent, 100 + 40 / u16::from(level));
            let mut replay: Game =
                serde_json::from_value(serde_json::to_value(&g).unwrap()).unwrap();
            enter_guard(&mut g, &book);
            enter_guard(&mut replay, &book);
            assert_eq!(g, replay);
            let battle = dungeon(&g).encounter.as_ref().unwrap();
            assert!((1..=4).contains(&battle.foes.len()));
            assert_eq!(battle.foes[0].level, offer.spec.level);
            if patrols == 1 {
                let mut corrupt = serde_json::to_value(&g).unwrap();
                corrupt["context"]["Dungeon"]["company_percent"] = 100.into();
                assert!(serde_json::from_value::<Game>(corrupt).is_err());
            }
            for foe in &battle.foes {
                let def = book.enemies.iter().find(|e| e.id == foe.kind).unwrap();
                assert!(def.eligible(foe.level));
                assert!(foe.hp <= foe.maximum);
                if foe.level >= 5 {
                    assert!(foe.maximum > def.hp)
                }
                elite |= def.rank == Rank::Elite;
                if let Some(v) = foe.variant {
                    assert_eq!(def.variant, Some(v));
                    variants.insert(format!("{v:?}"));
                }
                if foe.intent == Intent::Cover {
                    assert_ne!(foe.target, foe.id);
                    assert!(battle.living().any(|a| a.id == foe.target));
                    covered = true;
                }
            }
            let cmd = Command::Decide(Decision {
                encounter: battle.room,
                skill: Skill::Defend,
                targets: [0, 0],
            });
            let mut restored: Game =
                serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            assert_eq!(
                g.apply(&book, cmd.clone()).unwrap(),
                restored.apply(&book, cmd).unwrap()
            );
            assert_eq!(g, restored);
            if patrols == 12 {
                break;
            }
        }
        assert_eq!(patrols, 12);
    }
    assert!(covered && elite && variants.len() == 2);
}

#[test]
fn independent_force_costs_and_pure_treatments() {
    let (mut b, h) = setup();
    b.guide.conditions.push(Affliction {
        id: 2,
        name: "Chill".into(),
        attack: -2,
        description: "Shivering.".into(),
    });
    let usage = b
        .goods
        .iter_mut()
        .find(|t| t.id == "brine")
        .unwrap()
        .usage
        .as_mut()
        .unwrap();
    usage.healing = 0;
    usage.treats = Some(2);
    for exposure in [
        Exposure {
            damage: 2,
            ..Default::default()
        },
        Exposure {
            condition: Some(2),
            ..Default::default()
        },
        Exposure {
            drain: 1,
            ..Default::default()
        },
    ] {
        let mut g = (0..100)
            .find_map(|seed| {
                let mut g = Game::new(h.clone(), seed, &b);
                g.apply(&b, Command::Depart(2)).unwrap();
                site(&mut g, |s| s.disabled.is_some())?;
                Some(g)
            })
            .unwrap();
        g.inventory.grant(&b, "brine", 2, false).unwrap();
        let drink = Command::Inventory(InventoryAction::Use(carried(&g, "brine", false).key, None));
        g.hero.points = 1;
        let assignment = site(&mut g, |s| s.disabled.is_some()).unwrap();
        let r = dungeon(&g);
        let id = &r.rooms[r.position].objects[assignment as usize].id;
        b.entities.iter_mut().find(|d| d.id == *id).unwrap().force = Some(exposure);
        let cost = b.entity(id).unwrap().force.as_ref().unwrap();
        let (hp, preview) = g.preview_force(&b, assignment.into()).unwrap();
        let before = g.hero.hp;
        g.apply(&b, Command::Interact(assignment, Verb::Force))
            .unwrap();
        assert_eq!(
            (hp, g.hero.hp, g.hero.points),
            (before - i16::from(cost.damage), hp, 1 - cost.drain)
        );
        assert_eq!(preview.contains("Chill"), cost.condition.is_some());
        assert_eq!(g.hero.health.condition.map(|c| c.0), cost.condition);
        if cost.condition.is_some() {
            g.apply(&b, drink.clone()).unwrap();
            assert!(g.hero.health.condition.is_none());
        }
        rejected(&mut g, &b, drink.clone());
    }
    let mut g = Game::new(h, 13, &b);
    g.inventory.grant(&b, "brine", 1, false).unwrap();
    let drink = Command::Inventory(InventoryAction::Use(carried(&g, "brine", false).key, None));
    g.apply(&b, Command::Depart(0)).unwrap();
    enter_guard(&mut g, &b);
    g.hero.hp = g.hero.max_hp;
    rejected(&mut g, &b, drink.clone());
    g.hero.health.contract(&b.guide, 2).unwrap();
    g.apply(&b, drink).unwrap();
    assert!(g.hero.health.condition.is_none() && g.inventory.usable(&b).next().is_none());
    assert!(dungeon(&g).encounter.as_ref().unwrap().quick_spent);
}

#[test]
fn escort_coverage_and_summon_floor() {
    use game_rules::{encounter::Encounter, resolution::Stream};
    let (b, mut hero) = setup();
    for e in &b.enemies {
        for level in e.levels[0]..=e.levels[1] {
            assert!(
                e.allies.is_empty()
                    || b.enemies.iter().any(|a| e.allies.contains(&a.id)
                        && a.rank != Rank::Elite
                        && a.levels[0] <= level
                        && a.levels[1] + 2 >= level),
                "{} at level {level}",
                e.id
            );
        }
    }
    let mut b = b;
    b.enemies
        .iter_mut()
        .find(|e| e.id == "widow")
        .unwrap()
        .pattern = vec![Intent::Toll];
    let widow = b.enemies.iter().find(|e| e.id == "widow").unwrap();
    for level in 1..=3 {
        hero.level = level;
        let battle = Encounter::begin(1, 0, widow, 3, &mut hero, &b, &mut Stream::new(1)).unwrap();
        if level < 3 {
            assert!(
                battle
                    .foes
                    .iter()
                    .all(|f| f.kind != "echo" && f.intent != Intent::Toll)
            )
        }
    }
}

#[test]
fn melee_screens_the_rear_but_ranged_attacks_can_reach_it() {
    for reach in [Reach::Front, Reach::Any] {
        let (mut b, h) = setup();
        for e in &mut b.enemies {
            e.reach = reach;
            e.pattern = vec![Intent::Distract];
        }
        let mut g = Game::new(h, 13, &b);
        g.initialize_company(&b, game_rules::CharacterId(1.try_into().unwrap()))
            .unwrap();
        let team = g.company.as_ref().unwrap();
        g.apply(
            &b,
            Command::Company(CompanyAction::Hire(
                team.candidates[0].key(),
                team.fee(&b).unwrap(),
            )),
        )
        .unwrap();
        let team = g.company.as_mut().unwrap();
        team.founder_back = false;
        team.members[0].back = true;
        g.apply(&b, Command::Depart(0)).unwrap();
        enter_guard(&mut g, &b);
        for _ in 0..6 {
            let battle = dungeon(&g).encounter.as_ref().unwrap();
            let d = Decision {
                skill: Skill::Defend,
                targets: [0, 0],
                encounter: battle.room,
            };
            g.apply(&b, Command::Decide(d)).unwrap();
        }
        let battle = dungeon(&g).encounter.as_ref().unwrap();
        let targets = battle
            .log
            .iter()
            .filter(|r| matches!(r.3, Fact::Applied(Condition::Weaken, _)))
            .map(|r| r.2)
            .collect::<BTreeSet<_>>();
        assert!(targets.contains(&0));
        assert_eq!(
            targets.contains(&game_rules::encounter::FIRST_ALLY),
            reach == Reach::Any
        );
    }
}

#[test]
fn replacement_danger_uses_its_own_observations_and_result() {
    let (mut book, hero) = setup();
    for seed in 0..100 {
        let mut game = Game::new(hero.clone(), seed, &book);
        let Some(offer) = game.board().unwrap().iter().find(|offer| {
            offer
                .spec
                .quest
                .as_ref()
                .unwrap()
                .conditions()
                .any(|c| matches!(c, Objective::Disabled(_)))
                && !offer.spec.sites.iter().any(|id| id == "magazine")
        }) else {
            continue;
        };
        game.apply(&book, Command::Depart(offer.id)).unwrap();
        let slot = site(&mut game, |s| s.disabled.is_some()).unwrap();
        let run = dungeon(&game);
        let id = &run.rooms[run.position].objects[usize::from(slot)].id;
        let entity = book.entities.iter_mut().find(|e| e.id == *id).unwrap();
        entity.name = "steam valve".into();
        entity.aliases = vec!["wheel".into()];
        entity.observation = vec!["Steam hisses around a bent wheel.".into()];
        entity.forced = Some("You wrench the wheel shut.".into());
        entity.after = vec!["The valve is shut.".into()];
        book.validate_world().unwrap();
        let before = run.observe_entity(&book, slot.into()).unwrap();
        assert_eq!(before.state, "Steam hisses around a bent wheel.");
        assert!(before.actions.contains(&Verb::Force));
        let events = game
            .apply(&book, Command::Interact(slot, Verb::Force))
            .unwrap();
        assert!(
            matches!(&events[0], Event::Interaction(o) if o.text == "You wrench the wheel shut.")
        );
        let after = dungeon(&game).observe_entity(&book, slot.into()).unwrap();
        assert_eq!(after.state, "The valve is shut.");
        assert!(!after.actions.contains(&Verb::Force));
        return;
    }
    panic!("no assigned hazard");
}

/// A matching contract is selected through the real board. Move the active
/// position to isolate each operation from navigation and encounter outcomes.
#[test]
fn world_routes_replay_and_settle_once() {
    use Verb::*;
    let (book, hero) = setup();
    let mut examples = BTreeSet::new();
    let mut guards = BTreeSet::new();
    let mut combat_objectives = BTreeSet::new();
    let mut families = BTreeSet::new();
    let mut outcomes = BTreeSet::new();
    let mut alarms = 0;
    let mut blocked_failures = 0;
    for seed in 0..160 {
        let board = Game::new(hero.clone(), seed, &book);
        for offer in board.board().unwrap() {
            let mut game = board.clone();
            game.apply(&book, Command::Depart(offer.id)).unwrap();
            assert!(game.valid_world(&book));
            if let Context::Dungeon(r) = &mut game.context {
                isolate_occupants(r);
            }
            let r = dungeon(&game);
            assert!(!r.quest_complete());
            let s = &offer.spec;
            let quest = s.quest.as_ref().unwrap();
            families.insert(s.family.clone());
            let act = |g: &mut Game, n, v| {
                let cmd = Command::Interact(n, v);
                let mut saved: Game =
                    serde_json::from_slice(&serde_json::to_vec(g).unwrap()).unwrap();
                let result = g
                    .apply(&book, cmd.clone())
                    .unwrap_or_else(|e| panic!("{seed} {} {cmd:?} {e:?}", quest.id));
                assert_eq!(result, saved.apply(&book, cmd).unwrap());
                assert_eq!(*g, saved);
                assert!(saved.valid_world(&book), "{seed} {:?} {v:?}", quest.id);
                let Event::Interaction(o) = &result[0] else {
                    panic!()
                };
                o.clone()
            };
            let clear = |game: &mut Game, slot: u8, n: u8, verb: Verb, alarms: &mut usize| {
                let r = dungeon(game);
                let i = r.position;
                let h = &r.rooms[i].objects[n as usize];
                let state = h.state.clone();
                let key = h.requires.clone();
                rejected(game, &book, Command::Interact(slot, verb));
                match state {
                    Some(State {
                        disposition: Some(_),
                        ..
                    }) => {
                        rejected(game, &book, Command::Interact(n, Persuade));
                        act(game, n, Talk);
                        act(game, n, Threaten);
                        *alarms += 1;
                    }
                    Some(State {
                        cleared: Some(_), ..
                    }) => {
                        act(game, n, Force);
                    }
                    None => {
                        let Context::Dungeon(r) = &mut game.context else {
                            panic!()
                        };
                        if r.keys.iter().any(|k| Some(k) == key.as_ref()) {
                            act(game, n, Unlock);
                            act(game, n, Open);
                            return;
                        }
                        let (j, k) = r
                            .rooms
                            .iter()
                            .enumerate()
                            .find_map(|(j, r)| {
                                r.objects
                                    .iter()
                                    .position(|o| o.key.is_some() && o.key == key)
                                    .map(|k| (j, k as u8))
                            })
                            .unwrap();
                        r.position = j;
                        if r.actions(&book, k.into()).unwrap().contains(&Take) {
                            act(game, k, Take);
                        } else {
                            act(game, k, Open);
                            act(game, k, Loot);
                        }
                        let Context::Dungeon(r) = &mut game.context else {
                            panic!()
                        };
                        r.position = i;
                        assert!(act(game, n, Unlock).check.is_none());
                        act(game, n, Open);
                    }
                    _ => panic!(),
                }
            };
            if s.inhabitants.iter().any(|id| s.requires_group(id)) {
                combat_objectives.insert(s.family.clone());
                continue;
            }
            let mut last = None;
            let alternative = if quest.any.is_empty() {
                None
            } else {
                Some(&quest.any[seed as usize % quest.any.len()])
            };
            let mut steps = vec![];
            for condition in quest.all.iter().chain(alternative) {
                if let Some(k) = condition.key()
                    && let Some(support) = r
                        .rooms
                        .iter()
                        .flat_map(|r| &r.objects)
                        .filter_map(|o| o.state.as_ref())
                        .find(|s| s.key == k)
                        .and_then(|s| s.support.as_ref())
                {
                    // Try blocked hazards before consulting a witness on alternate runs.
                    if !matches!(condition, Objective::Disabled(_)) || seed % 2 == 0 {
                        steps.push(support.clone());
                    }
                }
                steps.push(condition.clone());
            }
            for condition in &steps {
                if condition.holds(dungeon(&game)) {
                    continue;
                }
                let n = || condition.key().unwrap();
                last = Some(match condition {
                    Objective::Collected(_) => {
                        let slot = site(&mut game, |x| x.key == n()).unwrap();
                        let r = dungeon(&game);
                        let i = r.position;
                        let o = &r.rooms[i].objects[slot as usize];
                        let holder = o.state.as_ref().unwrap().source;
                        let initial = r.observe_entity(&book, slot.into()).unwrap().state;
                        let obstacle =
                            match holder.map(|n| r.rooms[i].objects[n as usize].state.as_ref()) {
                                None => "loose",
                                Some(None) => "chest",
                                Some(Some(State {
                                    disposition: Some(_),
                                    ..
                                })) => "held",
                                Some(Some(State {
                                    cleared: Some(_), ..
                                })) => "blocked",
                                _ => panic!(),
                            };
                        if let Some(n) = holder {
                            let h = &r.rooms[i].objects[n as usize];
                            if obstacle == "held" && book.entity(&o.id).unwrap().blocked.is_empty()
                            {
                                let guard = &book.entity(&h.id).unwrap().name;
                                let item = &book.entity(&o.id).unwrap().name;
                                assert_eq!(
                                    initial,
                                    format!("You see the {guard} guarding the {item}.")
                                );
                                if guards.is_empty() {
                                    let (mut alternate, _) = setup();
                                    for (who, what) in
                                        [("watchman", "letters"), ("children", "key")]
                                    {
                                        alternate
                                            .entities
                                            .iter_mut()
                                            .find(|e| e.id == h.id)
                                            .unwrap()
                                            .name = who.into();
                                        alternate
                                            .entities
                                            .iter_mut()
                                            .find(|e| e.id == o.id)
                                            .unwrap()
                                            .name = what.into();
                                        assert_eq!(
                                            r.observe_entity(&alternate, slot.into())
                                                .unwrap()
                                                .state,
                                            format!("You see the {who} guarding the {what}.")
                                        );
                                    }
                                }
                                guards.insert((guard, item));
                            }
                            clear(&mut game, slot, n, Take, &mut alarms);
                        }
                        let outcome = act(&mut game, slot, Take);
                        assert!(outcome.check.is_none());
                        let r = dungeon(&game);
                        let after = r.observe_entity(&book, slot.into()).unwrap();
                        assert!(!after.actions.contains(&Take));
                        assert_eq!(
                            after.state,
                            format!(
                                "You have the {}.",
                                book.entity(&r.rooms[r.position].objects[slot as usize].id)
                                    .unwrap()
                                    .name
                            )
                        );
                        if examples.insert(obstacle) {
                            println!(
                                "board {seed}/{} {} · {} · {} → {}",
                                offer.id,
                                s.family,
                                format_args!(
                                    "{} {}.",
                                    s.brief().unwrap(),
                                    s.quest.as_ref().unwrap().task
                                ),
                                initial,
                                outcome.text
                            );
                        }
                        (slot, Take)
                    }
                    Objective::Read(_) => {
                        let deed = site(&mut game, |s| s.key == n()).unwrap();
                        let r = dungeon(&game);
                        if let Some(source) = r.rooms[r.position].objects[deed as usize]
                            .state
                            .as_ref()
                            .unwrap()
                            .source
                        {
                            clear(&mut game, deed, source, Read, &mut alarms);
                        }
                        let request = dungeon(&game).terms(&book);
                        act(&mut game, deed, Examine);
                        assert_eq!(dungeon(&game).terms(&book), request);
                        let reading = act(&mut game, deed, Read);
                        assert_eq!(
                            dungeon(&game)
                                .observe_entity(&book, deed.into())
                                .unwrap()
                                .detail,
                            Some(reading.text)
                        );
                        (deed, Read)
                    }
                    Objective::Friendly(_) => {
                        let actor = site(&mut game, |s| s.key == n()).unwrap();
                        rejected(&mut game, &book, Command::Interact(actor, Present));
                        act(&mut game, actor, Talk);
                        if seed % 3 == 0 {
                            act(&mut game, actor, Persuade);
                        }
                        if !condition.holds(dungeon(&game)) {
                            act(&mut game, actor, Present);
                        }
                        (actor, Present)
                    }
                    Objective::Helped(_) | Objective::Survey(_) => {
                        if condition.key().is_some() {
                            let target = site(&mut game, |s| s.key == n()).unwrap();
                            act(&mut game, target, Calm);
                            if condition.holds(dungeon(&game)) {
                                last = Some((target, Calm));
                                continue;
                            }
                        }
                        assert!(quest.any.iter().any(|c| matches!(c, Objective::Survey(_))));
                        let Context::Dungeon(run) = &mut game.context else {
                            unreachable!()
                        };
                        for room in &mut run.rooms {
                            room.visited = true;
                        }
                        run.position = 0;
                        last = None;
                        continue;
                    }
                    Objective::Contacted(_) | Objective::Examined(_) => {
                        let target = site(&mut game, |s| s.key == n()).unwrap();
                        let v = if matches!(condition, Objective::Contacted(_)) {
                            Talk
                        } else {
                            Examine
                        };
                        act(&mut game, target, v);
                        (target, v)
                    }
                    Objective::Disabled(_) => {
                        let n = site(&mut game, |s| s.key == n()).unwrap();
                        let r = dungeon(&game);
                        let source = r.rooms[r.position].objects[n as usize]
                            .state
                            .as_ref()
                            .unwrap()
                            .source;
                        if let Some(source) = source {
                            let blocked = r.observe_entity(&book, n.into()).unwrap();
                            for verb in [Disarm, Secure] {
                                assert!(!blocked.actions.contains(&verb));
                                assert!(
                                    blocked.unavailable.contains(&(verb, blocked.state.clone()))
                                );
                            }
                            clear(&mut game, n, source, Disarm, &mut alarms);
                        }
                        let before = dungeon(&game).observe_entity(&book, n.into()).unwrap();
                        assert!(
                            before.actions.contains(&Disarm) && before.actions.contains(&Secure)
                        );
                        let o = act(&mut game, n, Disarm);
                        if !condition.holds(dungeon(&game)) {
                            blocked_failures += usize::from(source.is_some());
                            assert!(!o.discovery);
                            let view = dungeon(&game).observe_entity(&book, n.into()).unwrap();
                            assert_eq!(view.state, before.state);
                            assert!(view.actions.contains(&Force));
                            assert!(
                                view.unavailable
                                    .iter()
                                    .any(|(v, why)| *v == Disarm && why.contains("Failed"))
                            );
                            rejected(&mut game, &book, Command::Interact(n, Secure));
                            let (hp, _) = game.preview_force(&book, n.into()).unwrap();
                            act(&mut game, n, Force);
                            assert_eq!(hp, game.hero.hp);
                        }
                        let done = dungeon(&game).observe_entity(&book, n.into()).unwrap();
                        assert!(done.unavailable.contains(&(Disarm, "Already done.".into())));
                        (n, Disarm)
                    }
                    Objective::Accessible(_) => {
                        let n = site(&mut game, |s| s.key == n()).unwrap();
                        let r = dungeon(&game);
                        let barrier = r.rooms[r.position].objects[n as usize]
                            .state
                            .as_ref()
                            .unwrap()
                            .source
                            .unwrap();
                        let o = act(&mut game, n, Free);
                        if !condition.holds(dungeon(&game)) {
                            let view = dungeon(&game)
                                .observe_entity(&book, barrier.into())
                                .unwrap();
                            assert!(view.actions.contains(&Force) && !view.actions.contains(&Move));
                            rejected(&mut game, &book, Command::Interact(barrier, Move));
                            act(&mut game, barrier, Force);
                        } else {
                            assert!(o.discovery)
                        }
                        (n, Free)
                    }
                    Objective::Learned(_) => {
                        let witness = site(&mut game, |s| s.knows.as_deref() == Some(n()));
                        let target = site(&mut game, |s| s.key == n()).unwrap();
                        let r = dungeon(&game);
                        if let Some(source) = r.rooms[r.position].objects[target as usize]
                            .state
                            .as_ref()
                            .unwrap()
                            .source
                        {
                            clear(&mut game, target, source, Investigate, &mut alarms);
                        }
                        if seed % 2 == 0 {
                            let first = act(&mut game, target, Investigate);
                            if !first.discovery {
                                rejected(&mut game, &book, Command::Interact(target, Investigate));
                            }
                        }
                        if !condition.holds(dungeon(&game)) {
                            if let Some(witness) = witness {
                                site(&mut game, |s| s.knows.as_deref() == Some(n()));
                                if dungeon(&game)
                                    .actions(&book, witness.into())
                                    .unwrap()
                                    .contains(&Talk)
                                {
                                    act(&mut game, witness, Talk);
                                    assert!(!condition.holds(dungeon(&game)));
                                }
                            }
                            site(&mut game, |s| s.key == n());
                            let proof = act(&mut game, target, Investigate);
                            assert!(proof.check.is_none());
                            assert!(dungeon(&game).note(&book).contains(&proof.text));
                        }
                        (target, Investigate)
                    }
                    Objective::Peace(_) | Objective::Defeated(_) | Objective::DefeatedAll(_) => {
                        unreachable!()
                    }
                });
                assert!(condition.holds(dungeon(&game)), "{seed} {condition:?}");
            }
            assert!(dungeon(&game).quest_complete(), "{seed} {quest:?}");
            if let Some((slot, v)) = last {
                rejected(&mut game, &book, Command::Interact(slot, v));
            }
            outcomes.insert(quest.id.clone());
            let xp = dungeon(&game)
                .return_xp(&book, game.complete(&book))
                .unwrap();
            game.apply(&book, Command::Extract).unwrap();
            assert_eq!(game.record.receipt.as_ref().unwrap().bounty, quest.bounty);
            assert_eq!(game.xp, u64::from(xp));
            rejected(&mut game, &book, Command::Extract);
        }
    }
    assert_eq!(families.len(), 5);
    assert_eq!(
        combat_objectives, families,
        "all five production families can issue combat objectives"
    );
    assert!(guards.len() >= 2);
    assert!(blocked_failures > 0);
    assert!(examples.len() == 4 && alarms > 0);
    assert!(outcomes.len() >= 12, "{outcomes:?}");
}

#[test]
fn optional_assistance_reactions_and_revisit() {
    let (b, h) = setup();
    let mut results = BTreeSet::new();
    for seed in 0..512 {
        let mut g = Game::new(h.clone(), seed, &b);
        g.apply(&b, Command::Depart(0)).unwrap();
        if dungeon(&g)
            .spec
            .generated()
            .unwrap()
            .quest
            .as_ref()
            .unwrap()
            .conditions()
            .any(|c| matches!(c, Objective::Helped(_)))
        {
            continue;
        }
        let Some(n) = site(&mut g, |s| s.helped.is_some() && s.support.is_none()) else {
            continue;
        };
        let r = dungeon(&g);
        let i = r.position;
        let Some(p) = r
            .passages(i)
            .iter()
            .find(|p| {
                p.barrier == Barrier::Open
                    && r.rooms
                        .iter()
                        .enumerate()
                        .any(|(j, t)| t.at == r.rooms[i].at.step(p.dir) && r.enemy(j).is_none())
                    && r.enemy(i).is_none()
            })
            .copied()
        else {
            continue;
        };
        let actor = r.rooms[i]
            .objects
            .iter()
            .position(|o| o.state.as_ref().is_some_and(|s| s.subject == Some(n)))
            .unwrap() as u8;
        let id = r.rooms[i].objects[n as usize].id.clone();
        let initial = r.observe_entity(&b, n.into()).unwrap().state;
        let speech = g.apply(&b, Command::Interact(actor, Verb::Talk)).unwrap();
        assert!(
            matches!(&speech[0],Event::Interaction(o) if o.text.contains(&b.entity(&id).unwrap().name))
        );
        let events = g.apply(&b, Command::Interact(n, Verb::Calm)).unwrap();
        let Event::Interaction(o) = &events[0] else {
            panic!()
        };
        let success = o.discovery;
        assert!(!dungeon(&g).quest_complete());
        rejected(&mut g, &b, Command::Interact(n, Verb::Help));
        if success {
            g.apply(&b, Command::Interact(actor, Verb::Talk)).unwrap();
        }
        let at = dungeon(&g).rooms[i].at;
        g.apply(&b, Command::Walk(p.dir)).unwrap();
        let mut resumed: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        assert!(resumed.valid_world(&b));
        let r = dungeon(&resumed);
        let back = r
            .passages(r.position)
            .into_iter()
            .find(|p| r.rooms[r.position].at.step(p.dir) == at)
            .unwrap()
            .dir;
        resumed.apply(&b, Command::Walk(back)).unwrap();
        let after = dungeon(&resumed).observe_entity(&b, n.into()).unwrap();
        assert!(!after.actions.contains(&Verb::Calm));
        if success {
            assert_ne!(after.state, initial)
        } else {
            assert_eq!(after.state, initial);
            assert!(
                after
                    .unavailable
                    .iter()
                    .any(|(v, why)| *v == Verb::Calm && why.contains("Failed"))
            );
        }
        if results.insert((id, success)) {
            println!("board {seed}/0 · {} → {}", o.text, after.state)
        }
        if results.len() == 4 {
            break;
        }
    }
    assert_eq!(results.len(), 4);
}

/// Matched patrols. Advance the builds with normal promotions, then isolate
/// approach and formation by controlling only the entrance to each fight.
/// No rest, tonics, healing between fights, generated gear or forced rolls.
#[test]
fn consecutive_elementalist_openings() {
    use game_rules::encounter::Choice;
    let creation = termyra_content::load(ROOT).unwrap();
    let data = creation.data();
    let b = termyra_content::load_play(ROOT, data).unwrap();
    let build = data.recommend("human", "mage", None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let class = b.classes.iter().find(|c| c.id == "mage").unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    let variations = ["no slow", "attune one", "discount"].map(|change| {
        let mut book = termyra_content::load_play(ROOT, data).unwrap();
        let spell = book
            .classes
            .iter_mut()
            .find(|c| c.id == "mage")
            .unwrap()
            .skills
            .iter_mut()
            .find(|a| a.name == "Hail")
            .unwrap();
        match change {
            "no slow" => spell.effect = game_rules::combat::Effect::None,
            "attune one" => spell.rider = Some(game_rules::combat::Rider::Attune(1)),
            _ => spell.cost -= 1,
        }
        assert!(spell.valid_shape());
        (change, book)
    });
    let vitality = |g: &Game| {
        i32::from(g.hero.hp)
            + g.company
                .as_ref()
                .unwrap()
                .active()
                .map(|m| i32::from(m.hero.hp))
                .sum::<i32>()
    };
    let mut samples = std::collections::BTreeMap::new();
    let mut packs = BTreeSet::new();
    for pair in [false, true] {
        let mut template = (0..256)
            .find_map(|seed| {
                let mut g = Game::new(hero.clone(), seed, &b);
                g.initialize_company(&b, game_rules::CharacterId(1.try_into().unwrap()))
                    .unwrap();
                ["warrior", "cleric", "mage", "bard"]
                    .iter()
                    .all(|&k| {
                        g.company
                            .as_ref()
                            .unwrap()
                            .candidates
                            .iter()
                            .any(|m| m.hero.class == k)
                    })
                    .then_some(g)
            })
            .unwrap();
        template
            .initialize_inventory(
                &b,
                &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
            )
            .unwrap();
        template.gold = 30;
        let mut ids = vec![0];
        for k in ["warrior", "cleric", if pair { "mage" } else { "bard" }] {
            let t = template.company.as_ref().unwrap();
            let key = t
                .candidates
                .iter()
                .find(|m| m.hero.class == k)
                .unwrap()
                .key();
            template
                .apply(
                    &b,
                    Command::Company(CompanyAction::Hire(key, t.fee(&b).unwrap())),
                )
                .unwrap();
            ids.push(key);
        }
        template.xp = 4000;
        for m in &mut template.company.as_mut().unwrap().members {
            m.xp = 4000
        }
        for id in ids {
            template
                .apply(
                    &b,
                    Command::Company(CompanyAction::Advance(
                        id,
                        if id == 0 { 14 } else { 7 },
                        Default::default(),
                    )),
                )
                .unwrap();
        }
        template
            .apply(&b, Command::Company(CompanyAction::Rank(0)))
            .unwrap();
        let mut occupied = 0;
        for seed in 0..128 {
            if occupied == 60 {
                break;
            }
            let mut initial = Game::new(template.hero.clone(), seed, &b);
            initial.inventory = template.inventory.clone();
            initial.company = template.company.clone();
            initial.apply(&b, Command::Depart(3)).unwrap();
            if let Context::Dungeon(r) = &mut initial.context {
                for group in &mut r.groups {
                    group.population = None;
                    group.attitude = Attitude::Hostile;
                }
            }
            let r = dungeon(&initial);
            let leads: Vec<_> = r
                .rooms
                .iter()
                .enumerate()
                .filter_map(|(i, t)| {
                    r.groups.iter().find(|g| g.location == i && g.present())?;
                    let from = r.rooms.iter().enumerate().find_map(|(j, a)| {
                        r.passages(j)
                            .into_iter()
                            .find(|p| p.barrier == Barrier::Open && a.at.step(p.dir) == t.at)
                            .map(|p| (j, p.dir))
                    })?;
                    Some((i, from))
                })
                .take(3)
                .collect();
            if leads.is_empty() {
                continue;
            }
            assert_eq!(leads.len(), 3);
            occupied += 1;
            for (approach, b) in ["hail", "interrupt", "guard", "focus"]
                .map(|a| (a, &b))
                .into_iter()
                .chain(variations.iter().map(|(a, x)| (*a, x)))
            {
                let mut g = initial.clone();
                for &(i, (from, dir)) in &leads {
                    let Context::Dungeon(run) = &mut g.context else {
                        panic!()
                    };
                    run.position = from;
                    let start = vitality(&g);
                    let mana = g.hero.points;
                    g.apply(b, Command::Walk(dir)).unwrap();
                    let battle = dungeon(&g).encounter.as_ref().unwrap();
                    let cold = battle
                        .foes
                        .iter()
                        .filter(|f| {
                            b.enemies
                                .iter()
                                .any(|e| e.id == f.kind && e.weak == Some(Element::Cold))
                        })
                        .count();
                    let lineup = battle
                        .foes
                        .iter()
                        .map(|f| f.kind.clone())
                        .collect::<Vec<_>>();
                    packs.insert((r.spec.generated().unwrap().family.clone(), lineup));
                    let stats = samples
                        .entry((pair, cold * 2 >= battle.foes.len(), approach))
                        .or_insert([0i32; 7]);
                    stats[0] += 1;
                    loop {
                        let battle = dungeon(&g).encounter.as_ref().unwrap();
                        assert_eq!(battle.room as usize, i);
                        assert!(battle.round < 40);
                        if battle.wiped() {
                            break;
                        }
                        let h = g.acting_companion().map_or(&g.hero, |m| &m.hero);
                        let rules = b.classes.iter().find(|d| d.id == h.class).unwrap();
                        let choices = Choice::list(h, rules, b, &Default::default()).unwrap();
                        let legal = |a: &&Choice| a.reason(battle, h).is_none();
                        let casting = if approach == "guard"
                            && battle.round == 1
                            && battle
                                .living()
                                .any(|f| matches!(f.intent, Intent::Crush | Intent::Surface))
                        {
                            choices
                                .iter()
                                .filter(legal)
                                .find(|a| a.skill == Skill::Defend)
                        } else {
                            choices.iter().filter(legal).find(|a| {
                                a.name
                                    == match approach {
                                        "hail" | "guard" | "no slow" | "attune one"
                                        | "discount" => "Hail",
                                        "interrupt" => "Starfall",
                                        _ => "",
                                    }
                            })
                        };
                        let a = casting.unwrap_or_else(|| {
                            choices
                                .iter()
                                .filter(legal)
                                .filter(|a| a.aim == Aim::One && a.dice.is_some())
                                .max_by_key(|a| a.dice.as_ref().unwrap().range()[1] + a.modifier)
                                .unwrap()
                        });
                        if a.name == "Hail" {
                            stats[5] += 1;
                        }
                        let targets = if a.aim == Aim::One {
                            [battle.living().min_by_key(|f| f.hp).unwrap().id, 0]
                        } else {
                            [0; 2]
                        };
                        let cmd = Decision {
                            encounter: battle.room,
                            skill: a.skill,
                            targets,
                        };
                        let result = g.apply(b, Command::Decide(cmd)).unwrap();
                        if let Event::Victory(end) = &result[0] {
                            stats[1] += 1;
                            stats[2] += i32::from(end.round == 1);
                            stats[3] += start - vitality(&g);
                            stats[4] += i32::from(mana) - i32::from(g.hero.points);
                            stats[6] += end.round as i32;
                            break;
                        }
                    }
                    if dungeon(&g).encounter.is_some() {
                        break;
                    }
                }
            }
        }
        assert_eq!(occupied, 60);
    }
    println!(
        "{} different packs. (dual, majority cold weak, policy): starts wins first-round HP-loss founder-mana Hails rounds",
        packs.len()
    );
    for (key, row) in &samples {
        println!("{key:?} {row:?}")
    }
    assert_eq!(samples.len(), 28);
    assert!(packs.len() > 10);
    assert_eq!(
        packs
            .iter()
            .map(|(family, _)| family)
            .collect::<BTreeSet<_>>()
            .len(),
        5
    );
    for pair in [false, true] {
        for cold in [false, true] {
            let actual = samples[&(pair, cold, "hail")];
            let discounted = samples[&(pair, cold, "discount")];
            assert!(
                actual[5] < discounted[5],
                "Mastery must change sustained area casting"
            );
        }
    }
}

#[test]
fn loading_rejects_forged_custody_and_discovery() {
    let (book, hero) = setup();
    for seed in 0..64 {
        let mut g = Game::new(hero.clone(), seed, &book);
        g.apply(&book, Command::Depart(0)).unwrap();
        let Some(n) = site(&mut g, |state| state.source.is_some()) else {
            continue;
        };
        let Context::Dungeon(r) = &mut g.context else {
            panic!()
        };
        let o = &mut r.rooms[r.position].objects[usize::from(n)];
        o.state.as_mut().unwrap().source = None;
        assert!(!g.valid_world(&book));
        let Context::Dungeon(r) = &mut g.context else {
            panic!()
        };
        let o = &mut r.rooms[r.position].objects[usize::from(n)];
        o.state.as_mut().unwrap().proven = Some(true);
        o.tried.push(Verb::Investigate);
        assert!(!g.valid_world(&book));
        return;
    }
    panic!("no guarded subject")
}

/// Match actual board entries by their people, belongings, local links, trace
/// and account. Compare the resulting jobs independently of the dungeon map.
#[test]
fn instance_facts_and_outcomes_vary_independently() {
    use std::collections::BTreeMap;
    let (book, hero) = setup();
    let mut worlds = BTreeMap::new();
    let mut combinations = BTreeSet::new();
    let mut matched = false;
    let mut optional = false;
    let mut joint = false;
    for seed in 0..4096 {
        let board = Game::new(hero.clone(), seed, &book);
        for e in board.board().unwrap() {
            let spec = &e.spec;
            let quest = spec.quest.as_ref().unwrap();

            let mut g = board.clone();
            g.apply(&book, Command::Depart(e.id)).unwrap();
            let r = dungeon(&g);
            let mut facts = vec![];
            for room in &r.rooms {
                for o in &room.objects {
                    let Some(s) = &o.state else { continue };
                    let link = |n: Option<u8>| n.map(|i| room.objects[i as usize].id.as_str());
                    facts.push(format!(
                        "{}={} owner={:?} access={:?} subject={:?} account={:?}",
                        s.key,
                        o.id,
                        s.owner,
                        link(s.source),
                        link(s.subject),
                        s.knows
                    ))
                }
            }
            facts.sort();
            let brief = format!(
                "{seed}/{} {} {} {}",
                e.id,
                spec.family,
                spec.brief().unwrap(),
                spec.quest.as_ref().unwrap().task
            );
            combinations.insert(spec.sites.clone());
            if !matched && !facts.is_empty() {
                let key = (spec.family.clone(), facts.clone());
                let conditions = (&quest.all, &quest.any);
                if let Some((other, prior)) = worlds.get(&key) {
                    if other != &(conditions.0.clone(), conditions.1.clone()) {
                        println!("shared {prior} | {brief} {facts:?}");
                        matched = true;
                    }
                } else {
                    worlds.insert(
                        key,
                        ((conditions.0.clone(), conditions.1.clone()), brief.clone()),
                    );
                }
            }
            if !optional
                && quest.all
                    == [
                        Objective::Contacted("workers".into()),
                        Objective::Accessible("workers".into()),
                    ]
                && let Some(n) = site(&mut g, |s| s.key == "shipment")
                && site(&mut g, |s| s.key == "workers" && s.source.is_some()).is_some()
            {
                site(&mut g, |s| s.key == "shipment");
                let r = dungeon(&g);
                let item = &r.rooms[r.position].objects[n as usize];
                let source = item.state.as_ref().unwrap().source;
                let Some(holder) = source else { continue };
                let Some(controller) = r.rooms[r.position].objects[holder as usize].state.as_ref()
                else {
                    continue;
                };
                if controller.cleared.is_none() {
                    continue;
                }
                let initial = r.observe_entity(&book, n.into()).unwrap();
                assert!(!initial.actions.contains(&Verb::Take));
                let Event::Interaction(cleared) = &g
                    .apply(&book, Command::Interact(holder, Verb::Force))
                    .unwrap()[0]
                else {
                    panic!()
                };
                let Event::Interaction(pickup) =
                    &g.apply(&book, Command::Interact(n, Verb::Take)).unwrap()[0]
                else {
                    panic!()
                };
                assert!(!dungeon(&g).quest_complete());
                let crew = site(&mut g, |s| s.key == "workers").unwrap();
                let r = dungeon(&g);
                let barrier = r.rooms[r.position].objects[crew as usize]
                    .state
                    .as_ref()
                    .unwrap()
                    .source
                    .unwrap();
                let Event::Interaction(release) = &g
                    .apply(&book, Command::Interact(barrier, Verb::Force))
                    .unwrap()[0]
                else {
                    panic!()
                };
                assert!(!dungeon(&g).quest_complete());
                g.apply(&book, Command::Interact(crew, Verb::Talk)).unwrap();
                assert!(dungeon(&g).quest_complete() && g.valid_world(&book));
                println!(
                    "separate {brief} | {} | {} {:?} | {} | {} {:?}",
                    initial.state,
                    cleared.text,
                    cleared.followup,
                    pickup.text,
                    release.text,
                    release.followup
                );
                optional = true;
            }
            if !joint
                && let Some(n) = site(&mut g, |s| s.knows.is_some() && s.disposition.is_some())
            {
                let Event::Interaction(account) =
                    &g.apply(&book, Command::Interact(n, Verb::Talk)).unwrap()[0]
                else {
                    panic!()
                };
                let r = dungeon(&g);
                assert!(!r.quest_complete());
                assert!(
                    r.actions(&book, n.into())
                        .unwrap()
                        .contains(&Verb::Persuade)
                );
                let subject = r.rooms[r.position].objects[usize::from(n)]
                    .state
                    .as_ref()
                    .unwrap()
                    .knows
                    .clone()
                    .unwrap();
                let Some(trace) = site(&mut g, |s| s.key == subject && s.source.is_none()) else {
                    continue;
                };
                let Event::Interaction(proof) = &g
                    .apply(&book, Command::Interact(trace, Verb::Investigate))
                    .unwrap()[0]
                else {
                    panic!()
                };
                assert_eq!(
                    dungeon(&g).quest_complete(),
                    quest.all.is_empty() && quest.any.contains(&Objective::Learned(subject))
                );
                assert!(proof.check.is_none() && g.valid_world(&book));
                println!(
                    "combined {brief} | {} | {} {:?}",
                    account.text, proof.text, proof.followup
                );
                joint = true;
            }
            if matched && optional && joint && combinations.len() >= 3 {
                return;
            }
        }
    }
    panic!("matched {matched} optional {optional} joint {joint} {combinations:?}")
}

#[test]
fn field_loans_follow_the_find_through_displacement_and_settlement() {
    let (b, h) = setup();
    let mut g = Game::new(h, 75, &b);
    g.initialize_company(&b, game_rules::CharacterId(5.try_into().unwrap()))
        .unwrap();
    let id = g.company.as_ref().unwrap().candidates[0].key();
    g.apply(&b, Command::Company(CompanyAction::Hire(id, 0)))
        .unwrap();
    g.gold = 16;
    let index = b
        .market
        .listings
        .iter()
        .position(|l| l.item == "helm")
        .unwrap() as u32;
    g.apply(
        &b,
        Command::Inventory(InventoryAction::Trade(Trade::Buy, index, 1, 16)),
    )
    .unwrap();
    let original = g.inventory.stacks[0].clone();
    let lend = |key| Command::Inventory(InventoryAction::Outfit(id, key, Some(false)));
    g.apply(&b, lend(original.key)).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    rejected(&mut g, &b, Command::Company(CompanyAction::Reserve(id)));
    let rank = Command::Company(CompanyAction::Rank(id));
    g.apply(&b, rank.clone()).unwrap();
    let mut found = original.clone();
    found.key += 1;
    found.found = true;
    g.inventory.stacks.push(found.clone());
    let mut fight = g.clone();
    enter_guard(&mut fight, &b);
    rejected(&mut fight, &b, rank);
    rejected(&mut fight, &b, lend(found.key));
    g.apply(&b, lend(found.key)).unwrap();
    assert_eq!(
        g.inventory.stacks.as_slice(),
        std::slice::from_ref(&original)
    );
    let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    assert_eq!(g, restored);
    restored
        .apply(
            &b,
            Command::Inventory(InventoryAction::Outfit(id, found.key, None)),
        )
        .unwrap();
    assert!(restored.inventory.stacks.contains(&found));
    if let Context::Dungeon(d) = &mut g.context {
        d.rooms[1].visited = true;
        d.trail.push(1);
    }
    for action in [Command::Abandon, Command::Extract] {
        let mut end = g.clone();
        end.apply(&b, action.clone()).unwrap();
        assert_eq!(
            end.inventory.stacks.as_slice(),
            std::slice::from_ref(&original)
        );
        let kit = &end.company.as_ref().unwrap().members[0].kit;
        assert!(!kit.stacks.iter().any(|s| s.found));
        assert_eq!(
            kit.stacks.iter().filter(|s| s.key == found.key).count(),
            usize::from(matches!(action, Command::Extract))
        );
        assert_eq!(end.record.receipt.unwrap().finds.len(), 1);
    }
}

#[test]
fn defend_uses_only_the_strongest_worn_ward_once() {
    let (b, mut h) = setup();
    h.triggers = vec![(Trigger::Brace, 2), (Trigger::Brace, 3)];
    let mut g = Game::new(h, 75, &b);
    g.apply(&b, Command::Depart(0)).unwrap();
    enter_guard(&mut g, &b);
    let cmd = Command::Decide(Decision {
        encounter: dungeon(&g).encounter.as_ref().unwrap().room,
        skill: Skill::Defend,
        targets: [0, 0],
    });
    let mut replay: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    let events = g.apply(&b, cmd.clone()).unwrap();
    assert_eq!(events, replay.apply(&b, cmd).unwrap());
    let Event::Combat(_, records) = &events[0] else {
        panic!()
    };
    assert_eq!(
        records
            .iter()
            .filter(|r| r.3 == Fact::Gear(Trigger::Brace, 3))
            .count(),
        1
    );
    assert_eq!(g, replay);
}

#[test]
fn companion_curse_returns_pact_charge_to_its_source_after_reload() {
    let (b, h) = setup();
    let warlock = b
        .classes
        .iter()
        .find(|c| {
            c.gain.is_some_and(|g| {
                matches!(
                    g.on,
                    GainOn::Defeat {
                        required_condition: Some(Condition::Curse),
                        applied_by_recipient: true
                    }
                )
            })
        })
        .unwrap();
    let brand = warlock
        .skills
        .iter()
        .find(|a| a.effect == game_rules::combat::Effect::Curse)
        .unwrap();
    for seed in 0..128 {
        let mut g = Game::new(h.clone(), seed, &b);
        g.initialize_company(&b, game_rules::CharacterId(5.try_into().unwrap()))
            .unwrap();
        let Some(id) = g
            .company
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|m| m.hero.class == warlock.id)
            .map(Member::key)
        else {
            continue;
        };
        g.apply(&b, Command::Company(CompanyAction::Hire(id, 0)))
            .unwrap();
        if g.board().unwrap()[0].spec.inhabitants.is_empty() {
            continue;
        }
        g.company.as_mut().unwrap().members[0].hero.points = 0;
        g.hero.points = 0;
        g.apply(&b, Command::Depart(0)).unwrap();
        enter_guard(&mut g, &b);
        let battle = dungeon(&g).encounter.as_ref().unwrap();
        if battle.actor() == 0 {
            continue;
        }
        let room = battle.room;
        let source = battle.actor();
        let target = battle.living().next().unwrap().id;
        let act = |skill, targets| {
            Command::Decide(Decision {
                encounter: room,
                skill,
                targets,
            })
        };
        g.apply(&b, act(Skill::Ability(brand.id), [target, 0]))
            .unwrap();
        g.apply(&b, act(Skill::Defend, [0, 0])).unwrap();
        let Context::Dungeon(d) = &mut g.context else {
            panic!()
        };
        let fight = d.encounter.as_mut().unwrap();
        if fight.actor() != 0 || fight.foes[0].effects.get(Condition::Curse) == 0 {
            continue;
        }
        fight.foes[0].hp = 1;
        g.hero.weapon_modifier = 20;
        let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        let strike = act(Skill::Weapon, [target, 0]);
        let before_strike = g.clone();
        let events = g.apply(&b, strike.clone()).unwrap();
        assert_eq!(events, restored.apply(&b, strike.clone()).unwrap());
        assert_eq!(g, restored);
        let credit = (source, source, Fact::Points(1));
        let credited = |r: &Record| (r.1, r.2, r.3) == credit;
        if !match &events[0] {
            Event::Victory(e) => e.log.iter().any(credited),
            Event::Combat(_, log) => log.iter().any(credited),
            _ => false,
        } {
            continue;
        }
        assert_eq!(g.company.unwrap().members[0].hero.points, 1);
        assert_eq!(g.hero.points, 0);
        // Arrange prior recovery by either caster on the same combat turn.
        for (used, initial, expected) in [
            (0, 0, 1),
            (source, 0, 0),
            (0, warlock.capacity, warlock.capacity),
        ] {
            let mut another = before_strike.clone();
            another.hero.class.clone_from(&warlock.id);
            another.company.as_mut().unwrap().members[0].hero.points = initial;
            let Context::Dungeon(run) = &mut another.context else {
                unreachable!()
            };
            let mut state = serde_json::to_value(&run.encounter).unwrap();
            state["reclaimed"] = serde_json::json!([used]);
            run.encounter = serde_json::from_value(state).unwrap();
            let events = another.apply(&b, strike.clone()).unwrap();
            assert_eq!(
                another.company.as_ref().unwrap().members[0].hero.points,
                expected
            );
            let battle = match &events[0] {
                Event::Victory(e) => e.as_ref(),
                Event::Combat(..) => dungeon(&another).encounter.as_deref().unwrap(),
                _ => panic!("expected a direct killing blow"),
            };
            let spent = serde_json::to_value(battle).unwrap()["reclaimed"].clone();
            assert_eq!(
                spent.as_array().unwrap().len(),
                if expected > initial { 2 } else { 1 }
            );
        }
        return;
    }
    panic!("no ally curse credited");
}

#[test]
fn guild_rebuilds_each_member_once_without_restoring_or_losing_ownership() {
    let (b, h) = setup();
    let mut g = Game::new(h, 79, &b);
    g.initialize_company(&b, game_rules::CharacterId(1.try_into().unwrap()))
        .unwrap();
    let id = g.company.as_ref().unwrap().candidates[0].key();
    g.apply(&b, Command::Company(CompanyAction::Hire(id, 0)))
        .unwrap();
    g.xp = 3885;
    g.company.as_mut().unwrap().members[0].xp = g.xp;
    let train = |id, plan| Command::Company(CompanyAction::Advance(id, 20, plan));
    for key in [0, id] {
        let mut invalid = Development::at(18, 255);
        rejected(&mut g, &b, train(key, invalid));
        g.apply(&b, train(key, Development::default())).unwrap();
        invalid.retrain = true;
        let plan = Development {
            retrain: true,
            ..Development::at(5, 1)
        };
        rejected(&mut g, &b, train(key, plan));
        g.apply(&b, Command::Talk(5)).unwrap();
        g.apply(&b, Command::Reply("retrain".into())).unwrap();
        rejected(&mut g, &b, train(key, invalid));
        g.hero.points = 0;
        g.hero.hp = 1;
        let before = g.clone();
        g.apply(&b, train(key, plan)).unwrap();
        assert_eq!(g.gold, before.gold);
        assert_eq!(g.story, before.story);
        assert_eq!(g.inventory, before.inventory);
        assert_eq!(g.xp, before.xp);
        assert_eq!((g.hero.hp, g.hero.points), (1, 0));
        let subject = |game: &Game| {
            if key == 0 {
                game.hero.clone()
            } else {
                game.company.as_ref().unwrap().members[0].hero.clone()
            }
        };
        assert_ne!(subject(&g).path, subject(&before).path);
        assert_eq!(subject(&g).initial, subject(&before).initial);
        let again = train(
            key,
            Development {
                retrain: true,
                ..Default::default()
            },
        );
        rejected(&mut g, &b, again.clone());
        g.gold = 60;
        g.apply(&b, again.clone()).unwrap();
        assert_eq!(g.gold, 0);
        let mut expected = subject(&before);
        expected.retrained = true;
        expected.hp = expected.hp.min(subject(&g).hp);
        assert_eq!(subject(&g), expected);
        g.apply(&b, Command::Rest).unwrap();
        rejected(&mut g, &b, again);
    }
}

#[test]
fn unspent_xp_limits_reserve_gap_and_recruitment() {
    let (b, h) = setup();
    let mut g = Game::new(h, 37, &b);
    g.initialize_company(&b, game_rules::CharacterId(3.try_into().unwrap()))
        .unwrap();
    g.gold = 24;
    for _ in 0..4 {
        let t = g.company.as_ref().unwrap();
        g.apply(
            &b,
            Command::Company(CompanyAction::Hire(
                t.candidates[0].key(),
                t.fee(&b).unwrap(),
            )),
        )
        .unwrap();
    }
    g.xp = 3885;
    g.apply(&b, Command::Depart(0)).unwrap();
    if let Context::Dungeon(r) = &mut g.context {
        let boss = elite_lead(r.spec.definition(&b).unwrap(), &b).clone();
        let q = generated_mut(r).quest.as_mut().unwrap();
        q.all = vec![Objective::Defeated(boss)];
        q.any.clear();
        resolve_group(r, &b, GroupResolution::Victory);
    }
    g.apply(&b, Command::Extract).unwrap();
    assert_eq!(g.hero.level, 1);
    let team = g.company.as_ref().unwrap();
    let reserve = &team.members[3];
    assert_eq!(b.progression.earned(reserve.xp), 18);
    assert_eq!(reserve.hero.level, 1);
    for m in &team.candidates {
        assert_eq!(m.xp, reserve.xp);
        assert_eq!(m.hero.level, 3);
        assert!(m.hero.path.is_none() && m.hero.mastery.is_empty());
    }
}

#[test]
fn magic_equipment_changes_spell_attacks_only() {
    use game_rules::encounter::Choice;
    let (mut book, hero) = setup();
    let class = book
        .classes
        .iter_mut()
        .find(|c| c.id == hero.class)
        .unwrap();
    class.skills[0].element = Some(Element::Slashing);
    class.skills[1].element = Some(Element::Arcane);
    let mut g = Game::new(hero, 12, &book);
    g.initialize_inventory(&book, &["tidebook".into()]).unwrap();
    let without = g.comparison(&book, InventoryAction::Remove(1)).unwrap();
    let class = book.classes.iter().find(|c| c.id == g.hero.class).unwrap();
    let choices = |h: &Hero| Choice::list(h, class, &book, &g.inventory).unwrap();
    let before = choices(&without);
    let after = choices(&g.hero);
    for (i, expected) in [(0, 0), (1, 0), (2, 1)] {
        assert_eq!(after[i].modifier - before[i].modifier, expected);
        assert_eq!(
            after[i].damage_modifier() - before[i].damage_modifier(),
            expected
        );
    }
}

#[test]
fn starting_grants_respect_proficiency_and_displacement_in_both_orders() {
    let (book, mut hero) = setup();
    hero.proficiencies.clear();
    let mut game = Game::new(hero, 17, &book);
    game.initialize_inventory(&book, &["longbow".into()])
        .unwrap();
    assert_eq!(game.inventory.worn(Slot::Main), None);
    rejected(
        &mut game,
        &book,
        Command::Inventory(InventoryAction::Equip(1, false)),
    );
    for item in ["warhammer", "round_shield"] {
        game.hero
            .proficiencies
            .extend(book.good(item).unwrap().requires.clone());
    }
    for order in [["warhammer", "round_shield"], ["round_shield", "warhammer"]] {
        game.initialize_inventory(&book, &order.map(str::to_owned))
            .unwrap();
        assert_eq!(game.inventory.worn(Slot::Main).unwrap().item, "warhammer");
        let shield = carried(&game, "round_shield", false);
        assert_eq!(shield.worn, None);
        let key = shield.key;
        rejected(
            &mut game,
            &book,
            Command::Inventory(InventoryAction::Equip(key, false)),
        );
    }
}

#[test]
fn combat_uses_selected_stack_and_rejects_ineligible_custody() {
    let (mut b, h) = setup();
    b.goods
        .iter_mut()
        .find(|g| g.id == "brine")
        .unwrap()
        .usage
        .as_mut()
        .unwrap()
        .combat = None;
    let mut g = Game::new(h, 13, &b);
    g.inventory.grant(&b, "rowan", 1, false).unwrap();
    g.inventory.grant(&b, "brine", 1, false).unwrap();
    g.apply(&b, Command::Depart(0)).unwrap();
    g.inventory.grant(&b, "rowan", 2, true).unwrap();
    enter_guard(&mut g, &b);
    g.hero.hp = g.hero.max_hp - 1;
    let at_risk = carried(&g, "rowan", true).key;
    let secured = carried(&g, "rowan", false).key;
    let excluded = carried(&g, "brine", false).key;
    let battle = dungeon(&g).encounter.as_ref().unwrap();
    let class = b.classes.iter().find(|c| c.id == g.hero.class).unwrap();
    let menu = battle.choices(&g.hero, class, &b, &g.inventory).unwrap();
    let keys: Vec<_> = menu
        .iter()
        .filter_map(|a| {
            if let Skill::Use(key) = a.skill {
                Some(key)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(keys, [at_risk]);
    let use_item = |key| Command::Inventory(InventoryAction::Use(key, None));
    rejected(&mut g, &b, use_item(excluded));
    let mut saved = g.clone();
    saved
        .inventory
        .stacks
        .iter_mut()
        .find(|s| s.key == secured)
        .unwrap()
        .room = Some(0);
    rejected(&mut saved, &b, use_item(secured));
    g.apply(&b, use_item(secured)).unwrap();
    assert_eq!(carried(&g, "rowan", true).count, 2);
    assert!(!g.inventory.stacks.iter().any(|s| s.key == secured));
}
