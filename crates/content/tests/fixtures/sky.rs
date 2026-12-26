//! A compatible setting owns the creatures, places, names and initial
//! circumstances. Reuse ordinary equipment and class progression to test the
//! shipped loader and rules rather than constructing a book inside the engine.
use super::{Tree, Value, fs, json, load};
use engine::{
    adventure::{Command, Context, Direction, Expedition, Game},
    combat::{Decision, Hero, Skill},
};
use std::collections::VecDeque;

fn sky_isles() -> Tree {
    let tree = Tree::copy_tree(false);
    for dir in [
        "incidents",
        "settings",
        "sites",
        "entities",
        "families",
        "features",
        "enemies",
    ] {
        fs::remove_dir_all(tree.0.join("play").join(dir)).unwrap();
    }
    tree.fixture("sky");
    tree.edit("play/tavern.json", |v| *v=json!({
        "id":"roost", "name":"Skyport", "description":"A flock of airships sleeps beneath the quay."
    }));
    tree.edit("play/market.json", |v| v["name"] = json!("The Kite Bazaar"));
    tree.edit("play/release.json", |v| {
        v["board_tiers"] = json!([0]);
        v["sizes"] = json!([[7, 7], [7, 7], [7, 7]]);
    });
    tree.edit("play/treasures/families.json", |v| {
        *v = json!([{
            "id":"cloister", "common":["silver"], "uncommon":["ring"], "rare":["sword"]
        }])
    });
    for file in ["discoveries", "keepers"] {
        tree.edit(&format!("play/goods/{file}.json"), |v| {
            for good in v.as_array_mut().unwrap() {
                good.as_object_mut().unwrap().remove("bane");
            }
        });
    }
    tree.edit("play/forge.json", |v| {
        v["materials"] = json!([{"name":"Skyglass", "weight":0, "value":1, "bases":["sword","ring"], "families":["cloister"]}]);
        v["relics"] = json!([]);
        v["modifiers"].as_array_mut().unwrap().retain(|m| {
            ["Hunt", "Class", "Path"].iter().all(|key| m["effect"].get(key).is_none())
        });
    });

    // Five recruitment pools, five different disciplines, no production class IDs.
    let schools = [
        ("bard", "windcaller"),
        ("cleric", "healer"),
        ("mage", "starseer"),
        ("ranger", "kitehunter"),
        ("warrior", "skyrider"),
    ];
    for old in ["druid", "paladin", "rogue", "warlock"] {
        fs::remove_dir_all(tree.0.join("classes").join(old)).unwrap();
    }
    for (original, id) in schools {
        tree.edit(&format!("classes/{original}/class.json"), |c| {
            c["id"] = id.into();
            c["display_name"] = id.into();
            c["opening"] = json!("The monks cast off your mooring line.");
        });
    }
    tree.edit("play/recruitment.json", |v| {
        v["groups"] = json!(schools.map(|(_, id)| [id]))
    });
    let adapt = |v: &mut Value| {
        v.as_array_mut().unwrap().retain_mut(|row| {
            let Some((_, id)) = schools.iter().find(|(old, _)| row["id"] == *old) else {
                return false;
            };
            row["id"] = json!(id);
            true
        })
    };
    tree.edit("play/progression.json", |v| adapt(&mut v["schools"]));
    tree.edit("play/disciplines/starting.json", |v| {
        adapt(v);
        let wind = v
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|c| c["id"] == "windcaller")
            .unwrap();
        wind["resource"] = json!("Concentration");
        wind["rest_empty"] = json!(true);
        wind["ability"] = json!("Whirlwind");
        wind["skills"][0]["name"] = json!("Still air");
        wind["skills"][0]["id"] = json!(20);
    });
    tree
}

fn run(game: &Game) -> &Expedition {
    let Context::Dungeon(run) = &game.context else {
        panic!("expected expedition")
    };
    run
}

fn walk_to(game: &mut Game, book: &engine::adventure::Book, goal: usize) {
    let r = run(game);
    let mut visited = vec![false; r.rooms.len()];
    let mut paths = VecDeque::from([(r.position, vec![])]);
    while let Some((i, path)) = paths.pop_front() {
        if i == goal {
            for d in path {
                game.apply(book, Command::Walk(d)).unwrap();
            }
            return;
        }
        if std::mem::replace(&mut visited[i], true) {
            continue;
        }
        for j in r.neighbors(i) {
            let dir = r
                .passages(i)
                .into_iter()
                .find(|p| r.rooms[i].at.step(p.dir) == r.rooms[j].at)
                .unwrap()
                .dir;
            let mut next: Vec<Direction> = path.clone();
            next.push(dir);
            paths.push_back((j, next));
        }
    }
    panic!("no path to {goal}")
}

#[test]
fn interrupt_a_storm_spirit_and_return_without_a_quest() {
    let tree = sky_isles();
    let registry = load(&tree.0).unwrap();
    let data = registry.data();
    let book = termyra_content::load_play(&tree.0, data).unwrap();
    assert_eq!(book.classes.len(), 5);
    assert!(book.quests.is_empty() && book.incidents.is_empty());
    let build = data.recommend("human", "windcaller", None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let class = book.classes.iter().find(|c| c.id == "windcaller").unwrap();
    assert_eq!(class.resource, "Concentration");
    let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
    assert_eq!(hero.points, 0);
    let items: Vec<_> = grants.into_iter().map(|g| g.item).collect();
    // Quiet visits are valid. Select the first occupied one before playing it.
    let mut game = (0..32)
        .find_map(|seed| {
            let mut game = Game::new(hero.clone(), seed, &book);
            game.initialize_inventory(&book, &items).unwrap();
            assert!(game.valid_world(&book));
            let destination = &game.destinations(&book)[0];
            assert_eq!(destination.spec.family, "cloister");
            assert!(destination.spec.quest.is_none());
            game.apply(&book, Command::Depart(destination.id)).unwrap();
            assert!(game.valid_world(&book));
            (!run(&game).groups.is_empty()).then_some(game)
        })
        .expect("the cloister should have occupied visits");
    let group = run(&game).groups.iter().find(|g| g.lead == "gust").unwrap();
    assert!(!group.guardian);
    let target = group.location;
    walk_to(&mut game, &book, target);
    let saved = serde_json::to_vec(&game).unwrap();
    let mut resumed: Game = serde_json::from_slice(&saved).unwrap();
    for _ in 0..20 {
        let Some(battle) = &run(&game).encounter else {
            break;
        };
        let cmd = Command::Decide(Decision {
            encounter: battle.room,
            skill: Skill::Ability(20),
            targets: [battle.living().next().unwrap().id, 0],
        });
        game.apply(&book, cmd.clone()).unwrap();
        resumed.apply(&book, cmd).unwrap();
        assert_eq!(game, resumed);
    }
    assert!(game.hero.points > 0);
    assert_eq!(run(&game).battles, 1);
    walk_to(&mut game, &book, 0);
    game.apply(&book, Command::Extract).unwrap();
    assert!(matches!(game.context, Context::Home));
    assert!(game.story.quests.is_empty());
    assert_eq!(game.record.receipt.as_ref().unwrap().bounty, 0);
    assert!(game.xp >= u64::from(book.progression.encounter));
}
