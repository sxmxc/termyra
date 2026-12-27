//! A compatible setting owns the creatures, places, names and initial
//! circumstances. Reuse ordinary equipment and class progression to test the
//! shipped loader and rules rather than constructing a book inside the engine.
use super::{Tree, Value, fs, json, load};
use game_rules::{
    adventure::{Command, Context, Direction, Expedition, Game},
    combat::{Decision, Hero, Skill},
};
use std::collections::VecDeque;

fn sky_isles() -> Tree {
    let tree = Tree::copy_tree(false);
    for dir in [
        "requests", "sites", "entities", "families", "features", "enemies",
    ] {
        fs::remove_dir_all(tree.0.join("play").join(dir)).unwrap();
    }
    tree.fixture("sky");
    tree.edit("play/home.json", |v| *v=json!({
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

fn walk_to(game: &mut Game, book: &game_rules::adventure::Book, goal: usize) {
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
    assert!(book.quests.is_empty() && book.sites.len() == 1);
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

fn flight(
    book: &game_rules::adventure::Book,
    hero: &Hero,
    items: &[String],
    seed: u64,
    paid: bool,
) -> Game {
    let mut game = Game::new(hero.clone(), seed, book);
    game.initialize_inventory(book, items).unwrap();
    let id = if paid {
        game.board().unwrap()[0].id
    } else {
        game.destinations(book)[0].id
    };
    game.apply(book, Command::Depart(id)).unwrap();
    assert!(game.valid_world(book));
    game
}

#[test]
fn separate_kites_and_content_only_resolution() {
    use game_rules::adventure::Verb;
    let tree = sky_isles();
    let registry = load(&tree.0).unwrap();
    let data = registry.data();
    let (actor, grants) = data
        .resolve(&data.recommend("human", "windcaller", None).unwrap())
        .unwrap();
    let items: Vec<_> = grants.iter().map(|g| g.item.clone()).collect();
    for mode in 0..3 {
        if mode == 2 {
            tree.edit("play/requests/array.json", |v| {
                let q = &mut v[0];
                q["task"] = "Check the high line and bring the low kite back.".into();
                q["all"] = json!([{"Accessible":"zenith"},{"Collected":"nadir"}]);
                q["any"] = json!([]);
            });
        }
        let b = termyra_content::load_play(&tree.0, data).unwrap();
        let class = b.classes.iter().find(|c| c.id == "windcaller").unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &b.gear).unwrap();
        let mut g = (0..100)
            .map(|s| flight(&b, &hero, &items, s, true))
            .find(|g| run(g).groups.is_empty())
            .unwrap();
        let locate = |key: &str| {
            run(&g)
                .rooms
                .iter()
                .enumerate()
                .find_map(|(i, r)| {
                    r.objects
                        .iter()
                        .position(|o| o.state.as_ref().is_some_and(|s| s.key == key))
                        .map(|slot| (i, slot as u8))
                })
                .unwrap()
        };
        let (i, high) = locate("zenith");
        let (_, low) = locate("nadir");
        let control = run(&g).rooms[i].objects[high as usize]
            .state
            .as_ref()
            .unwrap()
            .source
            .unwrap();
        walk_to(&mut g, &b, i);
        for (slot, verb) in [(high, Verb::Take), (high, Verb::Read), (low, Verb::Disarm)] {
            let before = g.clone();
            assert!(g.apply(&b, Command::Interact(slot, verb)).is_err());
            assert_eq!(before, g);
        }
        g.apply(
            &b,
            Command::Interact(low, if mode == 0 { Verb::Read } else { Verb::Take }),
        )
        .unwrap();
        assert!(!g.complete(&b));
        g.apply(&b, Command::Interact(control, Verb::Force))
            .unwrap();
        assert_eq!(g.complete(&b), mode == 2);
        if mode != 2 {
            g.apply(&b, Command::Interact(high, Verb::Read)).unwrap();
        }
        assert!(g.complete(&b) && g.valid_world(&b));
        g.apply(&b, Command::Extract).unwrap();
        let after = g.clone();
        assert!(g.apply(&b, Command::Extract).is_err());
        assert_eq!(after, g);
        assert!(g.record.receipt.as_ref().unwrap().bounty > 0);
    }
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(24))]
    #[test]
    fn variable_links_and_commands(
        seed in 0..u64::MAX,
        linked in proptest::array::uniform2(proptest::bool::ANY),
        low in proptest::bool::ANY,
        dc in 5i16..=18,
        steps in proptest::collection::vec((0u8..7,0usize..10),5..24),
    ){
        use game_rules::{adventure::Verb, combat::InventoryAction};
        use proptest::prelude::*;
        let tree=sky_isles();
        tree.edit("play/families/cloister.json",|v|{
            v[0]["inhabitants"]=json!([]);
            v[0]["rooms"][1].as_object_mut().unwrap().remove("features");
            v[0]["objects"]=json!([]);
            v[0]["exploration"]["secret"]=json!(0);
        });
        for dir in ["features","enemies"] {
            fs::remove_dir_all(tree.0.join("play").join(dir)).unwrap();
        }
        tree.edit("play/entities/instruments.json",|v|v[1]["shift"]["dc"]=dc.into());
        tree.edit("play/sites/array.json",|v|{
            let owner = if low { "nadir" } else { "zenith" };
            v[0]["members"][usize::from(!low)]["owner"]=owner.into();
            for (i,gate) in linked.iter().enumerate(){
                v[0]["members"][i]["access"]=if *gate{json!([{"Through":"governor"}])}else{json!(["Open"])};
            }
        });
        tree.edit("play/requests/array.json",|v|{
            if low {
                v[0]["all"]=json!([{"Read":"nadir"}]);
                v[0]["any"]=json!([{"Read":"zenith"},{"Collected":"zenith"}]);
            }
        });
        let registry=load(&tree.0).unwrap();
        let data=registry.data();
        let b=termyra_content::load_play(&tree.0,data).unwrap();
        let (actor,grants)=data.resolve(&data.recommend("human","windcaller",None).unwrap()).unwrap();
        let hero=Hero::initialize(&actor,&grants,1,b.classes.iter().find(|c|c.id=="windcaller").unwrap(),&b.gear).unwrap();
        let items:Vec<_>=grants.iter().map(|g|g.item.clone()).collect();
        let mut game=flight(&b,&hero,&items,seed,true);
        prop_assert_eq!(&game,&flight(&b,&hero,&items,seed,true));
        let independent=flight(&b,&hero,&items,seed,false);
        for g in [&game,&independent]{
            let mut seen=0;
            for (i,r) in run(g).rooms.iter().enumerate(){
                if i!=run(g).position && !run(g).neighbors(run(g).position).contains(&i) {
                    prop_assert!(!g.can_observe(&b,i));
                }
                for o in r.objects.iter().filter(|o|o.id=="kite"){
                    let s=o.state.as_ref().unwrap();
                    if let Some(owner)=s.owner.as_ref(){
                        prop_assert_ne!(owner,&s.key);
                        prop_assert_eq!(owner, if low {"nadir"} else {"zenith"});
                    }
                    prop_assert_eq!(s.source.is_some(),linked[usize::from(s.key=="nadir")]);
                    if let Some(n)=s.source {prop_assert_eq!(&r.objects[n as usize].id,"governor");}
                    prop_assert!(i>0);
                    seen+=1;
                }
            }
            prop_assert_eq!(seen,2);
            prop_assert!(run(g).note(&b).is_empty());
        }
        // A bijection preserves order in the arrays that own weighted draws.
        tree.edit("play/entities/instruments.json",|v|{
            v[0]["id"]="sensor".into();
            v[0]["observation"]=json!(["A blue light.","A red light."]);
        });
        tree.edit("play/sites/array.json",|v|{
            *v=serde_json::from_str(&v.to_string().replace("\"kite\"","\"sensor\"").replace("zenith","upper")).unwrap();
        });
        tree.edit("play/requests/array.json",|v|{
            *v=serde_json::from_str(&v.to_string().replace("zenith","upper")).unwrap();
        });
        let renamed=termyra_content::load_play(&tree.0,data).unwrap();
        let mut other=flight(&renamed,&hero,&items,seed,true);
        let same=|a:&Game,z:&Game| serde_json::to_string(a).unwrap().replace("\"kite\"","\"sensor\"").replace("zenith","upper")==serde_json::to_string(z).unwrap();
        prop_assert!(same(&game,&other));
        let at=run(&game).rooms.iter().position(|r|r.objects.iter().any(|o|o.id=="kite")).unwrap();
        prop_assert!(run(&game).groups.is_empty());
        walk_to(&mut game,&b,at);
        walk_to(&mut other,&renamed,at);
        prop_assert!(same(&game,&other));
        let inventory = |game:&Game| {
            let mut totals=std::collections::BTreeMap::new();
            for s in &game.inventory.stacks{
                *totals.entry(s.item.clone()).or_insert(0usize)+=usize::from(s.count);
            }
            totals
        };
        for (slot,v) in steps {
            let before=game.clone();
            let mut resumed:Game=serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
            let cmd=if v<6 {
                Command::Interact(slot,[Verb::Read,Verb::Force,Verb::Move,Verb::Take,Verb::Examine,Verb::Calm][v])
            }else{
                let key=game.inventory.stacks.get(usize::from(slot)).map_or(0,|s|s.key);
                Command::Inventory(match v {
                    6=>InventoryAction::Drop(key,1),
                    7=>InventoryAction::Collect(key,1),
                    8=>InventoryAction::Remove(key),
                    _=>InventoryAction::Equip(key,false),
                })
            };
            let a=game.apply(&b,cmd.clone());
            let z=resumed.apply(&b,cmd.clone());
            prop_assert_eq!(&a,&z);
            prop_assert_eq!(&game,&resumed);
            prop_assert_eq!(a.is_ok(),other.apply(&renamed,cmd).is_ok());
            prop_assert!(same(&game,&other));
            if a.is_err(){prop_assert_eq!(&game,&before);}
            if v>=6 { prop_assert_eq!(inventory(&game),inventory(&before)); }
            let mut keys=std::collections::BTreeSet::new();
            for stack in &game.inventory.stacks {
                prop_assert!(stack.count>0 && keys.insert(stack.key));
                prop_assert!(stack.room.is_none() || stack.worn.is_none());
            }
            prop_assert!(game.valid_world(&b));
        }
    }
}

#[test]
fn a_report_about_one_kite_cannot_guarantee_both_readings() {
    let tree = sky_isles();
    let registry = load(&tree.0).unwrap();
    tree.edit("play/entities/instruments.json", |v| {
        v[0]["investigate"] = json!({
            "skill":"engineering", "dc":12,
            "success":"The ice has pulled the gauge out of plumb.",
            "failure":"The bead disappears into cloud."
        });
        v.as_array_mut().unwrap().push(json!({
            "id":"observer","name":"observer","aliases":[],
            "observation":["A watcher leans on the rail."],
            "accounts":{"kite":["The bead stuck when the frost came in."]}
        }));
    });
    tree.edit("play/sites/array.json", |v| {
        v[0]["members"].as_array_mut().unwrap().push(json!({
            "key":"watch","choose":["observer"],"knows":"zenith"
        }));
    });
    tree.edit("play/requests/array.json", |v| {
        v[0]["all"] = json!([{"Learned":"zenith"},{"Learned":"nadir"}]);
        v[0]["any"] = json!([]);
    });
    let load_book = || termyra_content::load_play(&tree.0, registry.data());
    assert!(load_book().unwrap_err().contains("compare"));
    tree.edit("play/sites/array.json", |v| {
        v[0]["members"][1]["support"] = json!({"Read":"zenith"});
    });
    load_book().unwrap();
}

#[test]
fn peaceful_populations_cannot_be_mandatory_combat_targets() {
    let tree = sky_isles();
    let registry = load(&tree.0).unwrap();
    tree.edit("play/families/cloister.json", |v| {
        v[0]["populations"] = json!([{
            "id":"wind","leads":["gust"],"hostile_to":[],"disposition":"Friendly",
            "hearing":0,"investigate":false,"pursuit":0,"radius":0,"cautious":false
        }]);
    });
    for objective in [json!({"Defeated":"gust"}), json!({"DefeatedAll":["gust"]})] {
        tree.edit("play/requests/array.json", |v| {
            v[0]["all"] = json!([objective]);
            v[0]["any"] = json!([]);
        });
        assert!(
            termyra_content::load_play(&tree.0, registry.data())
                .unwrap_err()
                .contains("compare")
        );
    }
}

#[test]
fn one_class_can_run_without_recruitment_or_offer_a_single_candidate() {
    let tree = sky_isles();
    for class in ["cleric", "mage", "ranger", "warrior"] {
        fs::remove_dir_all(tree.0.join("classes").join(class)).unwrap();
    }
    tree.edit("play/progression.json", |v| {
        v["schools"]
            .as_array_mut()
            .unwrap()
            .retain(|s| s["id"] == "windcaller");
    });
    tree.edit("play/disciplines/starting.json", |v| {
        v.as_array_mut()
            .unwrap()
            .retain(|s| s["id"] == "windcaller");
    });
    tree.edit("play/recruitment.json", |v| {
        v["groups"] = json!([["windcaller"]])
    });
    let registry = load(&tree.0).unwrap();
    let data = registry.data();
    let (actor, grants) = data
        .resolve(&data.recommend("human", "windcaller", None).unwrap())
        .unwrap();
    for count in [1, 0] {
        if count == 0 {
            fs::remove_file(tree.0.join("play/recruitment.json")).unwrap();
        }
        let b = termyra_content::load_play(&tree.0, data).unwrap();
        assert_eq!(b.classes.len(), 1);
        let h = Hero::initialize(&actor, &grants, 1, &b.classes[0], &b.gear).unwrap();
        let mut g = Game::new(h, 13, &b);
        g.initialize_company(&b, game_rules::CharacterId(1.try_into().unwrap()))
            .unwrap();
        assert_eq!(g.company.as_ref().unwrap().candidates.len(), count);
        let visit = g.destinations(&b)[0].id;
        g.apply(&b, Command::Depart(visit)).unwrap();
        assert!(g.valid_world(&b));
    }
}
