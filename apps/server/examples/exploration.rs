//! Produce public scenes, without linking simulation or storage into either client.
//! Use a synthetic cleared trail for deep views. All topology, interactions and
//! discovery rolls use the actual release and the normal realm projection.
use engine::{adventure::*, combat::Hero, creation::Draft};
use std::collections::{BTreeMap, BTreeSet};
use termyra_server::characters::play::project;

fn run(game: &mut Game) -> &mut Expedition {
    let Context::Dungeon(d) = &mut game.context else {
        panic!()
    };
    d
}
fn main() {
    let creation = game_content::load("content").unwrap();
    let data = creation.data();
    let book = game_content::load_play("content", data).unwrap();
    let class = book.classes.iter().find(|c| c.id == "mage").unwrap();
    let player = data
        .review(Draft {
            name: "Sable".into(),
            pronouns: None,
            build: data.recommend("human", &class.id, None).unwrap(),
        })
        .unwrap();
    let hero = Hero::initialize(player.actor(), player.grants(), 1, class, &book.gear).unwrap();
    let mut scenes = BTreeMap::new();
    'seeds: for seed in 0..256 {
        let home = Game::new(
            book.release.starting_location.clone(),
            hero.clone(),
            seed,
            &book,
        );
        for contract in home.board().unwrap() {
            let f = contract.spec.definition(&book).unwrap();
            let mut game = home.clone();
            let arrival = game.apply(&book, Command::Depart(contract.id)).unwrap();
            if f.id == "crypt" && contract.spec.size <= 8 {
                scenes
                    .entry("explore-entry")
                    .or_insert_with(|| project(&book, &game, 1, &arrival, false).unwrap());
            }
            let d = run(&mut game);
            let mut known = BTreeSet::from([0]);
            let mut queue = vec![0];
            while let Some(i) = queue.pop() {
                let at = d.rooms[i].at;
                if d.rooms[i].archetype == f.lair {
                    known.remove(&i);
                    continue;
                }
                d.rooms[i].visited = true;
                d.rooms[i].enemy = None;
                d.rooms[i].gold = 0;
                d.rooms[i].tonic = None;
                for p in d.passages(i) {
                    if p.barrier != Barrier::Open {
                        continue;
                    }
                    let j = d.rooms.iter().position(|r| r.at == at.step(p.dir)).unwrap();
                    if known.insert(j) {
                        queue.push(j)
                    }
                }
            }
            let edges: Vec<_> = known.iter().flat_map(|&i| d.passages(i)).collect();
            let large = known.len() >= 15
                && edges.iter().filter(|p| p.barrier == Barrier::Open).count() >= known.len() * 2
                && edges.iter().any(|p| p.barrier == Barrier::Locked);
            for &i in &known {
                run(&mut game).position = i;
                for (j, o) in run(&mut game).rooms[i].objects.clone().iter().enumerate() {
                    if o.state.is_some() {
                        continue;
                    }
                    let def = f.objects.iter().find(|v| v.id == o.id).unwrap();
                    let command = |v| Command::Interact(j as u8, v);
                    if large && def.kind == Kind::Lever && !scenes.contains_key("explore-map") {
                        scenes.insert(
                            "explore-hidden",
                            project(&book, &game, 31, &[], false).unwrap(),
                        );
                        let mut after = game.clone();
                        let log = after.apply(&book, command(Verb::Pull)).unwrap();
                        for name in ["explore-secret", "explore-map"] {
                            scenes.insert(name, project(&book, &after, 32, &log, false).unwrap());
                        }
                    }
                    if def
                        .technique
                        .as_ref()
                        .is_some_and(|t| t.verb == Verb::Vent && t.skill == "medicine")
                        && i != 0
                    {
                        let mut after = game.clone();
                        let log = after.apply(&book, command(Verb::Examine)).unwrap();
                        scenes
                            .entry("explore-complete")
                            .or_insert_with(|| project(&book, &after, 8, &log, false).unwrap());
                    }
                    if let Some(t) = &def.technique {
                        let mut after = game.clone();
                        let log = after.apply(&book, command(t.verb)).unwrap();
                        let Event::Interaction(result) = &log[0] else {
                            panic!()
                        };
                        let label = match (f.id.as_str(), result.discovery) {
                            ("mine", true) => "explore-success",
                            ("warren", false) => "explore-failure",
                            _ => continue,
                        };
                        scenes
                            .entry(label)
                            .or_insert_with(|| project(&book, &after, 9, &log, false).unwrap());
                    }
                    if o.hazard.is_some() && def.kind == Kind::Rubble {
                        let mut after = game.clone();
                        let log = after.apply(&book, command(Verb::Move)).unwrap();
                        scenes
                            .entry("explore-hazard")
                            .or_insert_with(|| project(&book, &after, 12, &log, false).unwrap());
                    }
                    if scenes.len() == 8 {
                        break 'seeds;
                    }
                }
            }
        }
    }
    assert_eq!(scenes.len(), 8, "{:?}", scenes.keys());
    assert!(scenes.values().all(|s| s.valid()));
    println!("{}", serde_json::to_string(&scenes).unwrap());
}
