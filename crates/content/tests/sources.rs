use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
use termyra_content::load;

// Isolate mutation tests from each other and from author edits.
struct Tree(PathBuf);
impl Tree {
    fn new() -> Self {
        Self::copy_tree(true)
    }
    fn copy_tree(production: bool) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        fn copy(from: &Path, to: &Path, production: bool) {
            fs::create_dir(to).unwrap();
            for entry in fs::read_dir(from).unwrap() {
                let entry = entry.unwrap();
                let dest = to.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    if production
                        || !["npcs", "dialogue", "campaigns", "quests", "adventures"]
                            .iter()
                            .any(|dir| entry.path().ends_with(Path::new("play").join(dir)))
                    {
                        copy(&entry.path(), &dest, production)
                    }
                } else if entry.file_type().unwrap().is_file() {
                    fs::copy(entry.path(), dest).unwrap();
                }
            }
        }
        let dir = std::env::temp_dir().join(format!(
            "termyra-content-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        copy(Path::new("../../content"), &dir, production);
        let tree = Self(dir);
        if !production {
            tree.edit("play/home.json", |v| {
                v.as_object_mut().unwrap().remove("descriptions");
            });
            tree.edit("play/requests/locations.json", |rows| {
                rows.as_array_mut()
                    .unwrap()
                    .retain(|e| e.get("source").is_none());
            });
        }
        tree
    }
    fn fixture(&self, name: &str) {
        for category in fs::read_dir(Path::new("tests/fixtures").join(name))
            .unwrap()
            .flatten()
        {
            let dest = self.0.join("play").join(category.file_name());
            fs::create_dir_all(&dest).unwrap();
            for path in fs::read_dir(category.path()).unwrap().flatten() {
                fs::copy(path.path(), dest.join(path.file_name())).unwrap();
            }
        }
    }
    fn edit(&self, path: &str, change: impl FnOnce(&mut Value)) {
        let path = self.0.join(path);
        if path.extension().unwrap() == "yaml" {
            let mut v: Value = serde_saphyr::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            change(&mut v);
            fs::write(path, serde_saphyr::to_string(&v).unwrap()).unwrap();
            return;
        }
        let mut value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        change(&mut value);
        fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
    }
    fn rejected(&self, file: &str, reason: &str) {
        let message = load(&self.0).unwrap_err();
        assert!(
            message.contains(file) && message.contains(reason),
            "{message} (expected {file}, {reason})"
        );
    }
}
#[test]
fn standard_field_checks_follow_the_catalogue_attribute() {
    use game_rules::{Attribute, adventure::Verb};
    let tree = Tree::new();
    tree.edit("skills/core.json", |skills| {
        for skill in skills.as_array_mut().unwrap() {
            if matches!(skill["id"].as_str(), Some("perception" | "sleight_of_hand")) {
                skill["attribute"] = json!("intelligence");
            }
        }
    });
    tree.edit("play/field.json", |v| {
        v["checks"][4][1] = json!("perception");
    });
    let creation = load(&tree.0).unwrap();
    let book = termyra_content::load_play(&tree.0, creation.data()).unwrap();
    for (verb, id) in [
        (Verb::Search, "perception"),
        (Verb::Force, "perception"),
        (Verb::Pick, "sleight_of_hand"),
        (Verb::Disarm, "sleight_of_hand"),
    ] {
        assert_eq!(
            book.guide.field_skill(verb),
            Some((id, Attribute::Intelligence as usize))
        );
    }
}

#[test]
fn field_labels_are_editorial_but_verbs_are_pinned() {
    use termyra_content::compatible_play;

    let t = Tree::new();
    let creation = load(&t.0).unwrap();
    let read = || json!(termyra_content::load_play(&t.0, creation.data()).unwrap());
    let edit = |field: &str, value: &str| {
        t.edit("play/adventures/relief.json", |v| {
            let action = &mut v[0]["rooms"][1]["work"][1];
            assert_eq!(action["id"], "oats");
            action[field] = value.into();
        });
    };
    edit("name", "wet oats");
    let previous = read();
    edit("name", "grain porters");
    let revised = read();
    assert_eq!(
        compatible_play(previous.clone(), revised.clone()),
        Some(false)
    );
    assert_eq!(compatible_play(revised.clone(), previous), Some(false));
    edit("verb", "move");
    assert_eq!(compatible_play(revised, read()), None);
}

#[test]
fn long_narrative_is_editorial_and_bounded() {
    let t = Tree::new();
    let creation = load(&t.0).unwrap();
    let read = || termyra_content::load_play(&t.0, creation.data());
    let before = serde_json::to_value(read().unwrap()).unwrap();
    let prose = "Fog over the quay.\n\nFootsteps on the stairs. "
        .repeat(36)
        .trim()
        .to_string();
    t.edit("play/npcs/brin.json", |v| {
        v[0]["description"] = prose.clone().into();
        v[0]["journal"] = serde_json::json!([]);
    });
    t.edit("play/adventures/daylight.json", |v| {
        v[0]["description"] = prose.clone().into();
        v[0]["rooms"][0]["description"] = prose.repeat(4).into();
    });
    t.edit("play/dialogue/brin.yaml", |v| {
        v["nodes"]["welcome"]["say"] = prose.clone().into()
    });
    t.edit("play/quests/roads.json", |v| {
        v[0]["outcomes"][0]["text"] = prose.clone().into();
        v[0]["discoveries"][0]["text"] = prose.clone().into();
    });
    t.edit("play/home.json", |v| {
        v["descriptions"] = serde_json::json!([]);
    });
    t.edit("play/adventures/relief.json", |v| {
        v[0]["rooms"][1]["descriptions"] = serde_json::json!([]);
        v[0]["unfinished"] = serde_json::json!([]);
    });
    let after = serde_json::to_value(read().unwrap()).unwrap();
    assert_eq!(termyra_content::compatible_play(before, after), Some(false));
    for invalid in ["x".repeat(2049), "unsafe\x1b[2J".into()] {
        t.edit("play/npcs/brin.json", |v| {
            v[0]["description"] = invalid.into()
        });
        assert!(read().is_err());
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn deterministic_across_moves_and_reordering() {
    let tree = Tree::new();
    let baseline = serde_json::to_vec(&load(&tree.0).unwrap()).unwrap();
    for list in [
        "skills/core.json",
        "items/weapons.json",
        "equipment/packages/bard.json",
    ] {
        tree.edit(list, |v| v.as_array_mut().unwrap().reverse());
    }
    tree.edit("manifest.json", |v| {
        v["sources"].as_array_mut().unwrap().reverse()
    });
    for (a, b) in [
        ("races/elf.json", "races/z.json"),
        ("classes/bard", "classes/zed"),
        ("names/human.json", "names/a.json"),
    ] {
        fs::rename(tree.0.join(a), tree.0.join(b)).unwrap();
    }
    assert_eq!(
        baseline,
        serde_json::to_vec(&load(&tree.0).unwrap()).unwrap()
    );
}

#[test]
fn reject_unexpected_sources_and_duplicate_ids() {
    let t = Tree::new();
    let bad = t.0.join("items/extra.json");
    fs::copy(t.0.join("items/armor.json"), &bad).unwrap();
    t.rejected("extra.json", "duplicate items id");
    fs::write(&bad, "[").unwrap();
    t.rejected("extra.json", "line 1");
    fs::rename(bad, t.0.join("items/notes.txt")).unwrap();
    t.rejected("notes.txt", "expected .json");
}

#[test]
fn invalid_data() {
    let class = "classes/warrior/class.json";
    let race = "races/elf.json";
    for (file, field, value, reason) in [
        ("manifest.json", "/schema_version", json!(0), "unsupported"),
        ("manifest.json", "/content_version", json!(2), "unsupported"),
        (
            class,
            "/recommended_attributes/purchased/strength",
            json!(16),
            "warrior.recommended_attributes",
        ),
        (
            class,
            "/recommended_attributes/plus_one",
            json!("strength"),
            "warrior.recommended_attributes",
        ),
        (
            class,
            "/starting_packages/0",
            json!("absent"),
            "warrior.starting_packages",
        ),
        (class, "/equipment_proficiencies", json!([]), "cannot use"),
        (
            "items/weapons.json",
            "/0/required_proficiencies/0",
            json!("absent"),
            "required_proficiencies",
        ),
        (
            "equipment/packages/warrior.json",
            "/0/items/0",
            json!("absent"),
            "missing items",
        ),
        (
            "backgrounds/soldier.json",
            "/starting_possessions/0",
            json!("sword"),
            "soldier.starting_possessions",
        ),
        (
            race,
            "/additional_trained_skill_choices",
            json!(2),
            "elf.additional_trained_skill_choices",
        ),
        (
            race,
            "/trained_skills/0",
            json!("absent"),
            "elf.trained_skills",
        ),
        (
            "names/human.json",
            "/given_names/0",
            json!("GM"),
            "invalid suggestion",
        ),
        (
            "traits/starting/restless.json",
            "/conflicts/0",
            json!("restless"),
            "cannot conflict with itself",
        ),
    ] {
        let t = Tree::new();
        t.edit(file, |v| *v.pointer_mut(field).unwrap() = value);
        t.rejected(file, reason);
    }
    let t = Tree::new();
    t.edit(race, |v| v["extra"] = json!(1));
    t.rejected(race, "unknown field");
    t.edit(race, |v| {
        v.as_object_mut().unwrap().remove("extra");
        v.as_object_mut().unwrap().remove("display_name");
    });
    t.rejected(race, "missing field");
    let t = Tree::new();
    fs::remove_file(t.0.join("names/elf.json")).unwrap();
    t.rejected(race, "elf.name_pool");
}

#[test]
fn new_definition_needs_no_manifest_entry() {
    let t = Tree::new();
    let path = "races/new.json";
    fs::copy(t.0.join("races/elf.json"), t.0.join(path)).unwrap();
    t.edit(path, |v| {
        v["id"] = json!("new_race");
        v["display_name"] = json!("Test race");
    });
    let registry = load(&t.0).unwrap();
    let data = registry.data();
    assert_eq!(
        data.recommend("new_race", "bard", None).unwrap().skills,
        data.recommend("elf", "bard", None).unwrap().skills
    );
}

#[test]
fn retired_selector_required_tuning_and_reading_capability() {
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let read = || termyra_content::load_play(&tree.0, creation.data());
    let snapshot = || serde_json::to_value(read().unwrap()).unwrap();
    let base = snapshot();
    let line = |text: &str| {
        tree.edit("play/entities/evidence.json", |v| {
            v[0]["reading"] = json!(text)
        })
    };
    line("First reading.");
    let readable = snapshot();
    line("Edited reading.");
    assert_eq!(
        termyra_content::compatible_play(readable.clone(), snapshot()),
        Some(false)
    );
    assert_eq!(
        termyra_content::compatible_play(base.clone(), readable.clone()),
        None
    );
    assert_eq!(termyra_content::compatible_play(readable, base), None);
    tree.edit("play/forge.json", |v| {
        v.as_object_mut().unwrap().remove("tuning");
    });
    assert!(read().unwrap_err().contains("tuning"));
    tree.edit("play/release.json", |v| {
        v["starting_location"] = json!("tin_bell")
    });
    assert!(read().unwrap_err().contains("starting_location"));
}

#[test]
fn invalid_family_references_and_sizes() {
    for (file, path, value) in [
        (
            "play/families/mine.json",
            "/0/exploration/traps/0/consequence/Damage",
            json!(0),
        ),
        (
            "play/features/crypt.json",
            "/7/technique/neutralizes",
            json!("unknown"),
        ),
        (
            "play/families/warren.json",
            "/0/exploration/cache_gold",
            json!([6, 2]),
        ),
        ("play/features/mine.json", "/2/passage", json!("Open")),
        ("play/features/warren.json", "/3/cache", json!("pray")),
        (
            "play/families/warren.json",
            "/0/rooms/1/features/0",
            json!("missing"),
        ),
        (
            "play/families/warren.json",
            "/0/populations/0/hearing",
            json!(3),
        ),
        (
            "play/families/warren.json",
            "/0/populations/0/radius",
            json!(23),
        ),
        (
            "play/families/warren.json",
            "/0/populations/0/pursuit",
            json!(7),
        ),
        (
            "play/families/warren.json",
            "/0/populations/0/hostile_to/0",
            json!("watch"),
        ),
        (
            "play/families/warren.json",
            "/0/populations/0/hostile_to/0",
            json!("missing"),
        ),
        (
            "play/families/warren.json",
            "/0/populations/0/leads/0",
            json!("rat"),
        ),
        (
            "play/families/warren.json",
            "/0/populations/0/leads/0",
            json!("absent"),
        ),
        (
            "play/families/mine.json",
            "/0/exploration/traps/0/id",
            json!("choke_gas"),
        ),
        ("play/features/crypt.json", "/1/aliases", json!(["\u{1b}"])),
        (
            "play/features/crypt.json",
            "/5/technique/check/skill",
            json!("unknown"),
        ),
        (
            "play/features/glasshouse.json",
            "/3/technique/treats",
            json!(255),
        ),
        (
            "play/sites/locations.json",
            "/0/requires/0",
            json!("missing"),
        ),
        ("play/director.json", "/guard_limit", json!(4)),
        ("play/director.json", "/budget/0", json!(0)),
        ("play/enemies/mine.json", "/2/company_divisor", json!(0)),
        ("play/enemies/mine.json", "/0/hp_tenths", json!(0)),
        ("play/director.json", "/frenzy_percent", json!(101)),
        ("play/director.json", "/mend_limit", json!(0)),
        ("play/market.json", "/resale_percent", json!(101)),
        (
            "play/disciplines/starting.json",
            "/0/skills/3/strength",
            json!(0),
        ),
        (
            "play/disciplines/starting.json",
            "/0/skills/4/mastery",
            json!([5, 5]),
        ),
        (
            "play/disciplines/starting.json",
            "/0/gain/amount",
            json!(20),
        ),
        ("play/disciplines/starting.json", "/0/resource", json!("")),
        ("play/field.json", "/conditions/0/attack", json!(-10)),
        ("play/entities/objects.json", "/8/force/condition", json!(2)),
        ("play/field.json", "/traits/pack_mule/travel/0", json!(0)),
        (
            "play/progression.json",
            "/difficulty/attack_levels",
            json!(0),
        ),
        ("play/enemies/crypt.json", "/0/levels", json!([15, 3])),
        (
            "play/enemies/crypt.json",
            "/0/pattern",
            json!(["Toll", "Attack"]),
        ),
        (
            "play/families/crypt.json",
            "/0/inhabitants",
            json!(["moth"]),
        ),
        (
            "play/forge.json",
            "/tuning/thresholds",
            json!([35, 35, 112, 130]),
        ),
        ("play/forge.json", "/materials/0/bases/0", json!("missing")),
        ("play/forge.json", "/modifiers/0/weight", json!(0)),
        (
            "play/forge.json",
            "/modifiers/0/effect",
            json!({"On":["Brace",5]}),
        ),
        ("play/sites/locations.json", "/3/weight", json!(0)),
        (
            "play/forge.json",
            "/relics/0/effects",
            json!(["Frail", "Guard"]),
        ),
        ("play/requests/locations.json", "/0/skill", json!("missing")),
        (
            "play/entities/objects.json",
            "/7/observation/0",
            json!("\u{1b}"),
        ),
        ("play/release.json", "/sizes/1", json!([4, 90])),
    ] {
        let tree = Tree::new();
        tree.edit(file, |v| *v.pointer_mut(path).unwrap() = value);
        let creation = load(&tree.0).unwrap();
        assert!(
            termyra_content::load_play(&tree.0, creation.data())
                .unwrap_err()
                .contains("play")
        );
    }
}

#[test]
fn site_dependencies_change_available_actions() {
    use game_rules::{adventure::*, combat::Hero};
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let data = creation.data();
    let build = data.recommend("human", "mage", None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    fs::remove_dir_all(tree.0.join("play/requests")).unwrap();
    for file in fs::read_dir(tree.0.join("play/sites")).unwrap() {
        let file = file.unwrap();
        if file.file_name() != "locations.json" {
            fs::remove_file(file.path()).unwrap();
        }
    }
    for include in [false, true] {
        // An independent visit uses the same dependencies as a posted request.
        tree.edit("play/sites/locations.json", |rows| {
            *rows = if include {
                json!([
                    {"id":"bells","weight":1,"families":["mine"],"members":[{"key":"alarm","choose":["alarm_wire"]}]},
                    {"id":"camp","weight":20,"families":["mine"],"requires":["bells"],"members":[{"key":"visitor","choose":["porter"]}]}
                ])
            } else {
                json!([{"id":"camp","weight":20,"families":["mine"],"members":[{"key":"visitor","choose":["porter"]}]}])
            };
        });
        let book = termyra_content::load_play(&tree.0, data).unwrap();
        let class = book.classes.iter().find(|c| c.id == "mage").unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book).unwrap();
        let (mut game, id) = (0..128)
            .find_map(|seed| {
                let g = Game::new(hero.clone(), seed, &book);
                let site = g
                    .destinations(&book)
                    .into_iter()
                    .find(|d| d.spec.sites.iter().any(|id| id == "camp"))?;
                Some((g, site.id))
            })
            .unwrap();
        game.apply(&book, Command::Depart(id)).unwrap();
        let Context::Dungeon(mut r) = game.context else {
            panic!()
        };
        assert_eq!(
            (0..r.rooms.len()).any(|i| {
                r.position = i;
                (0..r.rooms[i].objects.len())
                    .any(|n| r.actions(&book, n).unwrap().contains(&Verb::Secure))
            }),
            include
        );
    }
}

#[test]
fn authored_condition_treatment_training_and_enemy_overrides() {
    use game_rules::{
        combat::{Hero, Reach},
        encounter::Choice,
    };
    let tree = Tree::new();
    tree.edit("play/field.json", |v| {
        v["conditions"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":2,"name":"Chill","attack":-2,"description":"Shivering."}));
        v["traits"]["restless"]["initiative"] = json!(3);
    });
    tree.edit("play/goods/supplies.json", |v| {
        v[1]["usage"]["healing"] = json!(0);
        v[1]["usage"]["treats"] = json!(2);
    });
    tree.edit("play/disciplines/starting.json", |v| {
        v[0]["skills"][3]["strength"] = json!(7);
        v[0]["skills"][3]["mastery"][1] = json!({"Strength":9});
        v[0]["skills"][4]["mastery"] = json!(["Efficient",{"Focus":"2d10"}]);
        v[0]["gain"]["amount"] = json!(2);
    });
    tree.edit("play/enemies/crypt.json", |v| {
        let healer = v
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|a| a["id"] == "acolyte")
            .unwrap();
        healer["mend"] = json!(6);
        healer["reach"] = json!("Any");
    });
    let creation = load(&tree.0).unwrap();
    let d = creation.data();
    let b = termyra_content::load_play(&tree.0, d).unwrap();
    let e = b.enemies.iter().find(|e| e.id == "acolyte").unwrap();
    assert_eq!((e.mend, e.reach), (Some(6), Reach::Any));
    let mut build = d.recommend("human", "warrior", None).unwrap();
    let (actor, grants) = d.resolve(&build).unwrap();
    build.traits = vec!["restless".into()];
    assert_eq!(b.guide.background(&build).initiative(), 3);
    let c = b.classes.iter().find(|c| c.id == "warrior").unwrap();
    let mut h = Hero::initialize(&actor, &grants, 1, c, &b).unwrap();
    h.level = 6;
    h.mastery.insert(4, 0);
    let actions = Choice::list(&h, c, &b, &Default::default()).unwrap();
    assert_eq!(
        actions
            .iter()
            .find(|a| a.name == "Iron Stance")
            .unwrap()
            .strength,
        7
    );
    assert_eq!(
        actions.iter().find(|a| a.name == "Rim Sweep").unwrap().cost,
        1
    );
    let t = b.good("brine").unwrap().usage.as_ref().unwrap();
    let before = h.attack_bonus();
    h.health.contract(&b.guide, 1).unwrap();
    assert!(!t.usable(&h, c));
    h.health.contract(&b.guide, 2).unwrap();
    assert_eq!(h.attack_bonus(), before - 2);
    assert!(t.usable(&h, c));
    assert!(t.description(&b.guide).contains("Chill"));
    tree.edit("play/goods/supplies.json", |v| {
        v[1]["usage"]["treats"] = json!(3)
    });
    assert!(
        termyra_content::load_play(&tree.0, d)
            .unwrap_err()
            .contains("invalid item use")
    );
}

#[test]
fn reject_incompatible_dependencies_and_unbound_narration() {
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    for (file, path, value) in [
        ("sites/locations", "/0/members/0/choose/0", json!("missing")),
        (
            "requests/locations",
            "/0/all/0",
            json!({"Friendly":"shipment"}),
        ),
        ("sites/locations", "/6/members/1/choose/0", json!("porter")),
        (
            "sites/locations",
            "/7/members/1/support/Read",
            json!("missing"),
        ),
        ("sites/locations", "/0/members/0/owner", json!("missing")),
        ("sites/locations", "/0/requires/0", json!("supplies")),
        ("sites/locations", "/0/requires/0", json!("handlers")),
        (
            "sites/workshops",
            "/3/members/0/support",
            json!({"Read":"traveller"}),
        ),
        ("sites/workshops", "/3/requires", json!([])),
        ("sites/workshops", "/3/members/0/support", Value::Null),
        (
            "requests/locations",
            "/0/any/0",
            json!({"Collected":"absent"}),
        ),
        ("requests/locations", "/0/all", json!([{"Survey":5}])),
        ("requests/locations", "/1/id", json!("payday")),
        (
            "requests/locations",
            "/1/sites",
            json!(["letters", "audit"]),
        ),
        ("requests/approaches", "/0/any/0", json!({"Peace":"borer"})),
        ("families/archive", "/0/parley/lead", json!("missing")),
        (
            "families/archive",
            "/0/parley/accepts",
            json!([["ferry_bell", "consecrate"]]),
        ),
        ("families/archive", "/0/parley/place", json!("missing")),
        (
            "families/archive",
            "/0/parley/accepts/0/0",
            json!("missing"),
        ),
        (
            "entities/people",
            "/0/observation/0",
            json!("Behind the {unbound}."),
        ),
        (
            "entities/objects",
            "/0/observation/0",
            json!("Behind the {subject}."),
        ),
    ] {
        let name = format!("play/{file}.json");
        let prior = fs::read(tree.0.join(&name)).unwrap();
        tree.edit(&name, |v| *v.pointer_mut(path).unwrap() = value);
        assert!(
            termyra_content::load_play(&tree.0, creation.data()).is_err(),
            "{file} {path}"
        );
        fs::write(tree.0.join(name), prior).unwrap();
    }
}

#[test]
fn author_without_new_dispatch() {
    use game_rules::{adventure::*, combat::Hero};
    use std::collections::BTreeSet;
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let data = creation.data();
    // This fixture visits specific placements directly to compare edits. Use
    // peaceful occupants so a pursuit cannot interrupt the interaction sequence.
    for family in ["mine", "crypt", "warren", "archive", "glasshouse"] {
        tree.edit(&format!("play/families/{family}.json"), |v| {
            v[0]["populations"] = json!([{
                "id":"locals", "leads":v[0]["inhabitants"], "hostile_to":[],
                "disposition":"Neutral", "hearing":0, "investigate":false,
                "pursuit":0, "radius":0, "cautious":false
            }]);
        });
    }
    tree.edit("play/families/mine.json", |v| {
        let family = &mut v[0];
        let rename = |id: &mut Value| {
            if matches!(id.as_str(), Some("ore_chest" | "pay_chest")) {
                *id = json!(format!("locker_{}", id.as_str().unwrap()));
            }
        };
        for id in family["objects"].as_array_mut().unwrap() {
            rename(id);
        }
        for room in family["rooms"].as_array_mut().unwrap() {
            if let Some(features) = room.get_mut("features").and_then(Value::as_array_mut) {
                features.iter_mut().for_each(rename);
            }
        }
    });
    tree.edit("play/features/mine.json", |v| {
        for (n, x) in v.as_array_mut().unwrap().iter_mut().enumerate() {
            if x["cache"] == "open" {
                x["id"] = json!(format!("locker_{}", x["id"].as_str().unwrap()));
                x["name"] = json!(format!("Iron locker {n}"));
                x["observation"] = json!("An iron locker stands on short legs.");
            }
        }
    });
    tree.edit("play/entities/objects.json",|v|{
        let rows=v.as_array_mut().unwrap();
        rows.push(json!({"id":"parcel","name":"parcel","aliases":[],"portable":true,"observation":["A wax seal closes the parcel."]}));
        rows.push(json!({"id":"schedule","name":"loading order","aliases":[],"observation":["An order bears two seals."],"reading":"Millers load before noon. Weavers load after noon."}));
        rows.iter_mut().find(|x|x["id"]=="alarm_wire").unwrap()["force"]=json!({"damage":2,"drain":1});
    });
    tree.edit("play/entities/people.json",|v|{
        let rows=v.as_array_mut().unwrap();
        rows.push(json!({"id":"reeve","name":"reeve","aliases":[],"observation":["A reeve holds a lead."],"after":["The reeve ties a loose knot."],"dialogue":["Can you help my {subject}?"],"reply":["My thanks. The {subject} is quiet again."]}));
        rows.push(json!({"id":"foal","name":"foal","aliases":[],"observation":["A foal shies."],"after":["The foal nuzzles your hand."],"calm":{"skill":"animal_handling","dc":9,"success":"The foal settles.","failure":"The foal bolts away."}}));
        rows.push(json!({"id":"smith","name":"smith","aliases":[],"observation":["A smith watches."],"dialogue":["I keep tools for the crew."],"accounts":{"kerf":["I heard a saw."]},"after":["The smith hands over the work order."],"persuade":{"skill":"engineering","dc":9,"success":"The smith lets you pass.","failure":"The smith wants a receipt."}}));
    });
    tree.edit("play/entities/evidence.json",|v|{
        v.as_array_mut().unwrap().push(json!({"id":"kerf","name":"kerf","aliases":[],"observation":["A narrow cut marks the post."],"investigate":{"skill":"investigation","dc":11,"success":"You match the teeth.","failure":"The marks are too faint."}}));
    });
    tree.edit("play/adventures/ward.json", |v| {
        for room in v[0]["rooms"].as_array_mut().unwrap() {
            if room["id"] == "tool_cage" {
                room["objects"][0]["feature"] = json!("locker_ore_chest");
            }
        }
    });
    // Use authored bindings and dependencies without changing any action rules.
    tree.edit("play/sites/locations.json", |v| {
        for site in v.as_array_mut().unwrap() {
            match site["id"].as_str().unwrap() {
                "signal" => site["members"][0]["choose"] = json!(["alarm_wire"]),
                "loading" => {
                    site["members"][0]["choose"] = json!(["schedule"]);
                    site["members"][0]["access"] = json!(["Open"]);
                }
                "handlers" => {
                    site["members"][0]["choose"] = json!(["reeve"]);
                    site["members"][1]["choose"] = json!(["foal", "mare"]);
                }
                "supplies" => {
                    site["members"][0]["choose"] = json!(["parcel"]);
                    site["members"][0]["access"][2] = json!({"Local":"keeper"});
                    site["members"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"key":"keeper","choose":["smith"]}));
                }
                "strut" => site["members"][0]["choose"] = json!(["kerf"]),
                "strut_account" => site["members"][0]["choose"] = json!(["smith"]),
                _ => {}
            }
        }
    });
    let b = termyra_content::load_play(&tree.0, data).unwrap();
    tree.edit("play/entities/people.json", |v| {
        v.as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|x| x["id"] == "reeve")
            .unwrap()["dialogue"] = json!(["Please settle my {subject}.", "Mind my {subject}."]);
    });
    let edited = termyra_content::load_play(&tree.0, data).unwrap();
    let (actor, grants) = data
        .resolve(&data.recommend("human", "mage", None).unwrap())
        .unwrap();
    let hero = Hero::initialize(
        &actor,
        &grants,
        1,
        b.classes.iter().find(|x| x.id == "mage").unwrap(),
        &b,
    )
    .unwrap();
    fn locate(g: &mut Game, id: &str) -> u8 {
        let Context::Dungeon(r) = &mut g.context else {
            panic!()
        };
        let (i, n) = r
            .rooms
            .iter()
            .enumerate()
            .find_map(|(i, x)| x.objects.iter().position(|o| o.id == id).map(|n| (i, n)))
            .unwrap();
        r.position = i;
        n as u8
    }
    fn act(g: &mut Game, b: &Book, id: &str, v: Verb) -> Outcome {
        let n = locate(g, id);
        let result = g.apply(b, Command::Interact(n, v)).unwrap();
        let Event::Interaction(o) = &result[0] else {
            panic!()
        };
        o.clone()
    }
    let mut custody = BTreeSet::new();
    let mut settled = BTreeSet::new();
    let mut completed = BTreeSet::new();
    let mut forced = false;
    let mut read = false;
    let mut locker = false;
    let mut routes = BTreeSet::new();
    for seed in 0..1024 {
        let board = Game::new(hero.clone(), seed, &b);
        for offer in board.board().unwrap() {
            let mut g = board.clone();
            // Exercise the six individual agreements in isolation.
            let Some(reward) = offer
                .spec
                .quest
                .as_ref()
                .filter(|q| q.additional.is_none())
                .map(|q| &q.id)
            else {
                continue;
            };
            if !matches!(
                reward.as_str(),
                "rota" | "roof" | "payday" | "missing_shift" | "late_cart" | "bells"
            ) {
                continue;
            }
            let mut other = Game::new(hero.clone(), seed, &edited);
            g.apply(&b, Command::Depart(offer.id)).unwrap();
            other.apply(&edited, Command::Depart(offer.id)).unwrap();
            assert_eq!(g, other);
            let Context::Dungeon(r) = &g.context else {
                panic!()
            };
            match reward.as_str() {
                "rota" => {
                    let reading = act(&mut g, &b, "schedule", Verb::Read);
                    assert!(reading.text.contains("before noon"));
                    act(&mut g, &b, "millers", Verb::Talk);
                    act(&mut g, &b, "millers", Verb::Present);
                    read = true;
                }
                "late_cart" => {
                    let animal = if r
                        .rooms
                        .iter()
                        .flat_map(|x| &x.objects)
                        .any(|o| o.id == "foal")
                    {
                        "foal"
                    } else {
                        "mare"
                    };
                    assert_ne!(
                        act(&mut g, &b, "reeve", Verb::Talk).text,
                        act(&mut other, &edited, "reeve", Verb::Talk).text
                    );
                    let result = act(&mut g, &b, animal, Verb::Calm);
                    assert_eq!(result, act(&mut other, &edited, animal, Verb::Calm));
                    assert_eq!(g, other);
                    if result.discovery {
                        assert!(
                            act(&mut g, &b, "reeve", Verb::Talk)
                                .text
                                .contains("quiet again")
                        );
                        let slot = locate(&mut g, "reeve");
                        let Context::Dungeon(r) = &g.context else {
                            panic!()
                        };
                        assert!(
                            r.observe_entity(&b, slot.into())
                                .unwrap()
                                .state
                                .contains("loose knot")
                        );
                        settled.insert(animal);
                    }
                    if !result.discovery {
                        continue;
                    }
                }
                "bells" => {
                    let hp = g.hero.hp;
                    act(&mut g, &b, "alarm_wire", Verb::Force);
                    assert_eq!(g.hero.hp, hp - 2);
                    forced = true;
                }
                "roof" => {
                    act(&mut g, &b, "crew", Verb::Talk);
                    let statement = act(&mut g, &b, "smith", Verb::Talk);
                    assert!(statement.text.contains("heard a saw"));
                    let proof = act(&mut g, &b, "kerf", Verb::Investigate);
                    assert_eq!(proof.text, "You match the teeth.");
                    assert!(proof.check.is_none());
                }
                "payday" => {
                    act(&mut g, &b, "crew", Verb::Talk);
                    let slot = locate(&mut g, "parcel");
                    let Context::Dungeon(r) = &g.context else {
                        panic!()
                    };
                    let objects = &r.rooms[r.position].objects;
                    let holder = objects[slot as usize].state.as_ref().unwrap().source;
                    match holder.map(|i| &objects[usize::from(i)]) {
                        None => {
                            custody.insert("loose");
                        }
                        Some(h) if h.locked() => {
                            custody.insert("locked");
                            if h.id.starts_with("locker_") {
                                let n = holder.unwrap();
                                assert!(r.actions(&b, n.into()).unwrap().contains(&Verb::Pick));
                                g.apply(&b, Command::Interact(n, Verb::Pick)).unwrap();
                                locker = true;
                            }
                            continue;
                        }
                        Some(h) if h.id == "smith" => {
                            custody.insert("held");
                            act(&mut g, &b, "smith", Verb::Talk);
                            let mut try_talk = g.clone();
                            let check = act(&mut try_talk, &b, "smith", Verb::Persuade);
                            assert_eq!(check.check.unwrap().0, "engineering");
                            act(&mut g, &b, "smith", Verb::Threaten);
                        }
                        Some(_) => {
                            custody.insert("blocked");
                            let n = holder.unwrap();
                            g.apply(&b, Command::Interact(n, Verb::Force)).unwrap();
                        }
                    }
                    act(&mut g, &b, "parcel", Verb::Take);
                }
                "missing_shift" => {
                    act(&mut g, &b, "crew", Verb::Talk);
                    let n = locate(&mut g, "crew");
                    let Context::Dungeon(r) = &g.context else {
                        panic!()
                    };
                    let Some(barrier) = r.rooms[r.position].objects[n as usize]
                        .state
                        .as_ref()
                        .unwrap()
                        .source
                    else {
                        assert!(g.complete(&b));
                        routes.insert("open");
                        continue;
                    };
                    if act(&mut g, &b, "crew", Verb::Free).discovery {
                        routes.insert("lift");
                    } else {
                        g.apply(&b, Command::Interact(barrier, Verb::Force))
                            .unwrap();
                        routes.insert("force");
                    }
                }
                _ => panic!(),
            }
            assert!(g.complete(&b));
            assert!(g.valid_world(&b));
            completed.insert(reward.clone());
            if read
                && locker
                && forced
                && settled.len() == 2
                && custody.len() == 4
                && completed.len() == 6
                && routes.len() == 3
            {
                return;
            }
        }
    }
    panic!("{read} {locker} {settled:?} {custody:?} {completed:?} {routes:?}");
}

#[test]
fn private_conversation_replay_and_editorial_limits() {
    use game_rules::{
        adventure::{Command::*, Game},
        combat::Hero,
        creation::Draft,
    };
    let tree = Tree::copy_tree(false);
    tree.fixture("conversation");
    let creation = load(&tree.0).unwrap();
    let data = creation.data();
    let read = || termyra_content::load_play(&tree.0, data);
    let book = read().unwrap();
    let class = &book.classes[0];
    let player = data
        .review(Draft {
            name: "Sable".into(),
            pronouns: None,
            build: data.recommend(&data.races[0].id, &class.id, None).unwrap(),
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
    let mut outcomes = std::collections::BTreeSet::new();
    for seed in 0..100 {
        let mut g = Game::new(hero.clone(), seed, &book);
        let board = g.board().unwrap().to_vec();
        g.apply(&book, Talk(5)).unwrap();
        assert_eq!(g.story.conversation, Some((5, "welcome".into())));
        let before = g.clone();
        for cmd in [
            Reply("fix_screw".into()),
            Reply("fault".into()),
            Depart(board[0].id),
        ] {
            assert!(g.apply(&book, cmd).is_err());
            assert_eq!(g, before);
        }
        for cmd in [
            Reply("labels".into()),
            Reply("labels".into()),
            Reply("thanks".into()),
            Leave,
            Talk(5),
        ] {
            g.apply(&book, cmd).unwrap();
        }
        assert_eq!(g.story.conversation, Some((5, "return".into())));
        let mut copy: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        assert_eq!(
            g.apply(&book, Reply("fault".into())),
            copy.apply(&book, Reply("fault".into()))
        );
        assert_eq!(g, copy);
        let exchange = g.conversation(&book).unwrap();
        let success = exchange.choices[0].0 == "fix_screw";
        assert_eq!(exchange.choices.len(), 1);
        assert_eq!(
            exchange.lines[0].text(),
            if success {
                "What did you find?"
            } else {
                "Any ideas?"
            }
        );
        let attempts = g.story.clone();
        for cmd in [Leave, Talk(5), Reply("fault".into())] {
            g.apply(&book, cmd).unwrap();
        }
        assert_eq!(attempts, g.story);
        let commit = Reply(
            if success {
                "fix_screw"
            } else {
                "call_mechanic"
            }
            .into(),
        );
        g.apply(&book, commit.clone()).unwrap();
        let expected = if success { 1 } else { 2 };
        outcomes.insert(expected);
        assert_eq!(g.story.quests[&2], Some(expected));
        assert_eq!(g.gold, if success { 2 } else { 0 });
        g.apply(&book, Leave).unwrap();
        g.apply(&book, Talk(5)).unwrap();
        let before = g.clone();
        for cmd in [commit, Reply("thanks".into()), Reply("fault".into())] {
            assert!(g.apply(&book, cmd).is_err());
            assert_eq!(g, before);
        }
        assert_eq!(
            g.conversation(&book)
                .unwrap()
                .choices
                .iter()
                .any(|r| r.0 == "open"),
            success
        );
        g.apply(&book, Leave).unwrap();
        assert_eq!(g.board().unwrap(), board);
        let progress = g.story.clone();
        g.apply(&book, Depart(board[0].id)).unwrap();
        let game_rules::adventure::Context::Dungeon(run) = &g.context else {
            panic!()
        };
        let Some(path) = run.passages(0).into_iter().find(|p| {
            run.can_walk(p.dir)
                && run
                    .rooms
                    .iter()
                    .enumerate()
                    .any(|(i, r)| r.at == run.rooms[0].at.step(p.dir) && run.enemy(i).is_none())
        }) else {
            outcomes.remove(&expected);
            continue;
        };
        g.apply(&book, Walk(path.dir)).unwrap();
        g.apply(&book, Abandon).unwrap();
        assert_eq!(g.story, progress);
        assert!(g.valid_world(&book));
        if outcomes.len() == 2 {
            break;
        }
    }
    assert_eq!(outcomes.len(), 2);
    let compare = || termyra_content::compatible_play(json!(book), json!(read().unwrap()));
    tree.edit("play/dialogue/printer.yaml", |v| {
        v["nodes"]["welcome"]["say"] = "Rewritten.".into();
    });
    assert_eq!(compare(), Some(false));
    tree.edit("play/dialogue/printer.yaml", |v| {
        v["nodes"]["topics_welcome"]["options"][2]["then"][0]["check"]["dc"] = 14.into()
    });
    assert_eq!(compare(), None);
    tree.edit("play/dialogue/printer.yaml", |v| {
        v["nodes"]["topics_welcome"]["options"][2]["go"] = "missing".into()
    });
    assert!(read().unwrap_err().contains("missing"));
}

#[test]
fn explicit_layout_dialogue_custody_and_settlement() {
    use game_rules::{
        adventure::{Command::*, Context, Direction::*, Game},
        combat::Hero,
        creation::Draft,
    };
    let tree = Tree::copy_tree(false);
    tree.fixture("crossing");
    let creation = load(&tree.0).unwrap();
    let data = creation.data();
    let read = || termyra_content::load_play(&tree.0, data);
    let book = read().unwrap();
    let class = &book.classes[0];
    let player = data
        .review(Draft {
            name: "Sable".into(),
            pronouns: None,
            build: data.recommend(&data.races[0].id, &class.id, None).unwrap(),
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
    let mut game = Game::new(hero, 83, &book);
    let mut other = game.clone();
    for _ in 0..2 {
        game.apply(&book, Talk(521)).unwrap();
        assert_eq!(game.story.conversation, Some((521, "tide".into())));
        game.apply(&book, Reply("merchant".into())).unwrap();
        assert!(game.story.conversation.is_none());
    }
    game.apply(&book, Story(550)).unwrap();
    use game_rules::combat::{InventoryAction as Op, Trade, Verb};
    let mut retry = game.clone();
    for cmd in [Walk(East), Take] {
        retry.apply(&book, cmd).unwrap();
        assert!(!retry.complete(&book));
        let before = retry.clone();
        assert!(retry.apply(&book, Extract).is_err());
        assert_eq!(retry, before);
    }
    let key = retry
        .inventory
        .stacks
        .iter()
        .find(|s| s.unique == Some(555))
        .unwrap()
        .key;
    let mut stored = retry.clone();
    for cmd in [
        Walk(West),
        Extract,
        Inventory(Op::Trade(Trade::Deposit, key, 1, 0)),
        Story(550),
        Walk(East),
        Talk(521),
        Reply("cross".into()),
        Leave,
    ] {
        stored.apply(&book, cmd).unwrap();
    }
    assert!(!stored.complete(&book));
    assert_eq!(stored.inventory.account.storage[0].unique, Some(555));
    assert!(
        !stored
            .inventory
            .stacks
            .iter()
            .any(|s| s.unique == Some(555))
    );
    assert!(
        stored
            .apply(&book, Inventory(Op::Trade(Trade::Withdraw, key, 1, 0)))
            .is_err()
    );
    for cmd in [Walk(West), Extract, Story(550), Walk(East), Talk(521)] {
        retry.apply(&book, cmd).unwrap();
    }
    assert_eq!(
        retry
            .inventory
            .stacks
            .iter()
            .filter(|s| s.unique == Some(555))
            .count(),
        1
    );
    assert!(retry.apply(&book, Reply("merchant".into())).is_err());
    retry.apply(&book, Reply("cross".into())).unwrap();
    assert!(retry.complete(&book));
    retry.apply(&book, Leave).unwrap();
    retry.apply(&book, Inventory(Op::Drop(key, 1))).unwrap();
    assert!(!retry.complete(&book));
    retry.apply(&book, Take).unwrap();
    assert!(retry.complete(&book));
    let mut ordinary = retry.clone();
    ordinary
        .inventory
        .stacks
        .iter_mut()
        .find(|s| s.unique == Some(555))
        .unwrap()
        .unique = None;
    assert!(!ordinary.complete(&book));
    let mut duplicate = retry.clone();
    duplicate.inventory.stacks.push(
        retry
            .inventory
            .stacks
            .iter()
            .find(|s| s.unique == Some(555))
            .unwrap()
            .clone(),
    );
    assert!(!duplicate.valid_world(&book));
    let mut combat = game.clone();
    combat.apply(&book, Walk(South)).unwrap();
    assert!(matches!(&combat.context,Context::Dungeon(r) if r.encounter.is_some()));
    assert!(combat.apply(&book, Talk(521)).is_err());
    for cmd in [Walk(East), Talk(521), Reply("cross".into()), Leave, Take] {
        game.apply(&book, cmd).unwrap();
        game = serde_json::from_value(json!(game)).unwrap();
        assert!(game.valid_world(&book));
    }
    let mut lost = game.clone();
    lost.apply(&book, Abandon).unwrap();
    assert!(lost.story.discoveries.contains(&511));
    assert!(lost.story.decisions.contains("rope_confirmed"));
    assert!(!lost.story.finished.contains(&550));
    assert!(!lost.inventory.stacks.iter().any(|s| s.item == "dirk"));
    for cmd in [Story(550), Walk(East), Take, Extract] {
        lost.apply(&book, cmd).unwrap();
    }
    assert!(lost.story.finished.contains(&550));
    game.apply(&book, Extract).unwrap();
    assert_eq!(
        game.record.receipt.as_ref().unwrap().story[0],
        "Survey the crossing / recover the dirk."
    );
    assert_eq!(game.gold, 3);
    assert!(game.story.finished.contains(&550));
    assert_eq!(
        game.story
            .decisions
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["crossing_complete", "crossing_returned", "rope_confirmed"]
    );
    let saved = game.clone();
    for cmd in [Extract, Story(550)] {
        assert!(game.apply(&book, cmd).is_err());
        assert_eq!(game, saved);
    }
    let mut later = game.clone();
    let offer = later.board().unwrap()[0].id;
    later.apply(&book, Depart(offer)).unwrap();
    let key = later
        .inventory
        .stacks
        .iter()
        .find(|s| s.unique == Some(555))
        .unwrap()
        .key;
    let before = later.clone();
    for _ in 0..2 {
        assert!(later.apply(&book, Inventory(Op::Drop(key, 1))).is_err());
        assert_eq!(later, before);
    }
    later = [East, West, North, South]
        .into_iter()
        .find_map(|dir| {
            let mut branch = later.clone();
            branch.apply(&book, Walk(dir)).ok()?;
            branch.apply(&book, Abandon).ok()?;
            Some(branch)
        })
        .unwrap();
    game = later;
    game.apply(&book, Talk(522)).unwrap();
    let mut protected = game.clone();
    let key = protected
        .inventory
        .stacks
        .iter()
        .find(|s| s.item == "dirk")
        .unwrap()
        .key;
    protected.inventory.account.favorites.push(key);
    let before = protected.clone();
    assert!(protected.conversation(&book).unwrap().choices.is_empty());
    assert!(protected.apply(&book, Reply("trade".into())).is_err());
    assert_eq!(protected, before);
    game.apply(&book, Reply("trade".into())).unwrap();
    assert!(
        game.inventory
            .stacks
            .iter()
            .any(|s| s.item == "spear" && !s.found)
    );
    assert!(!game.inventory.stacks.iter().any(|s| s.item == "dirk"));
    let delivered = game.clone();
    assert!(game.apply(&book, Reply("trade".into())).is_err());
    assert_eq!(game, delivered);
    other.apply(&book, Talk(522)).unwrap();
    assert!(other.conversation(&book).unwrap().choices.is_empty());
    let source = "play/adventures/crossing.json";
    tree.edit(source, |v| {
        let a = &mut v[0];
        a["rooms"][1]["entities"] = json!(["deed"]);
        a["requires"] = json!({"any":[{"read":"deed"},{"decided":"rope_confirmed"}]});
    });
    let alternate = read().unwrap();
    tree.edit(source, |v| {
        v[0]["features"] = json!("archive");
        v[0]["rooms"][1]["objects"] = json!([{"feature":"ferry_bell"}]);
        v[0]["requires"] = json!({"all":[{"read":"ferry_bell"}]});
    });
    let inscriptions = read().unwrap();
    let mut reader = Game::new(other.hero.clone(), 42, &inscriptions);
    for cmd in [Story(550), Walk(East)] {
        reader.apply(&inscriptions, cmd).unwrap();
    }
    let Context::Dungeon(r) = &reader.context else {
        panic!()
    };
    let index = |key: &str| {
        r.rooms[r.position]
            .objects
            .iter()
            .position(|o| o.id == key)
            .unwrap() as u8
    };
    let (deed, bell) = (index("deed"), index("ferry_bell"));
    reader
        .apply(&inscriptions, Interact(deed, Verb::Read))
        .unwrap();
    assert!(!reader.complete(&inscriptions));
    reader
        .apply(&inscriptions, Interact(bell, Verb::Read))
        .unwrap();
    assert!(reader.complete(&inscriptions));
    assert!(reader.valid_world(&inscriptions));
    assert!(reader.story.quests.is_empty());
    tree.edit(source, |v| {
        v[0].as_object_mut().unwrap().remove("features");
        v[0]["rooms"][1].as_object_mut().unwrap().remove("objects");
        let a = &mut v[0];
        a["rooms"][1]["item"] = json!("helm");
        a["requires"] = json!({"all":[{"possession":555}]});
    });
    let wearable = read().unwrap();
    let mut wearer = Game::new(other.hero.clone(), 75, &wearable);
    wearer
        .initialize_company(&wearable, game_rules::CharacterId(5.try_into().unwrap()))
        .unwrap();
    let member = wearer.company.as_ref().unwrap().candidates[0].key();
    for cmd in [
        Company(game_rules::combat::CompanyAction::Hire(member, 0)),
        Story(550),
        Walk(East),
        Take,
    ] {
        wearer.apply(&wearable, cmd).unwrap();
    }
    let key = wearer
        .inventory
        .stacks
        .iter()
        .find(|s| s.unique == Some(555))
        .unwrap()
        .key;
    wearer
        .apply(&wearable, Inventory(Op::Equip(key, false)))
        .unwrap();
    assert!(wearer.complete(&wearable));
    for cmd in [
        Inventory(Op::Remove(key)),
        Inventory(Op::Outfit(member, key, Some(false))),
        Walk(West),
        Extract,
        Company(game_rules::combat::CompanyAction::Reserve(member)),
        Story(550),
        Walk(East),
    ] {
        wearer.apply(&wearable, cmd).unwrap();
        assert!(wearer.valid_world(&wearable));
    }
    let class = &wearer.company.as_ref().unwrap().members[0].hero.class;
    let requires = |role: &str| {
        game_rules::adventure::dialogue::requirement(&format!("{role}_{class}"))
            .unwrap()
            .holds(&wearer)
    };
    assert!(requires("member"));
    assert!(!requires("companion"));
    assert!(!wearer.complete(&wearable));
    assert!(
        !wearer
            .inventory
            .stacks
            .iter()
            .any(|s| s.unique == Some(555))
    );
    assert!(
        wearer.company.as_ref().unwrap().members[0]
            .kit
            .stacks
            .iter()
            .any(|s| s.unique == Some(555))
    );

    other.apply(&book, Leave).unwrap();
    for path in [
        vec![Interact(0, Verb::Read)],
        vec![Talk(521), Reply("cross".into()), Leave],
    ] {
        let mut g = other.clone();
        for cmd in [Story(550), Walk(East), Interact(0, Verb::Examine)] {
            g.apply(&alternate, cmd).unwrap();
        }
        assert!(!g.complete(&alternate));
        for cmd in path {
            g.apply(&alternate, cmd).unwrap();
        }
        g.apply(&alternate, Extract).unwrap();
        assert!(g.story.finished.contains(&550));
    }
    for (pointer, value) in [
        ("/0/requires", json!({"all":[{"read":"missing"}]})),
        ("/0/requires", json!({"any":[{"possession":556}]})),
        (
            "ada/nodes/topics_tide/options/0/then/0/service",
            json!("unknown"),
        ),
        ("ada/nodes/topics_tide/options/0/when", json!("not home")),
        (
            "rigger/nodes/topics_tools/options/0/when",
            json!("home and possession_555"),
        ),
        (
            "/0/rooms/0",
            json!({"id":"bank","name":"Bank","description":"Wet.","at":[0,0],"item":"dirk","unique":555}),
        ),
    ] {
        let (source, pointer) = if let Some(rest) = pointer.strip_prefix("ada") {
            ("play/dialogue/ada.yaml", rest)
        } else if let Some(rest) = pointer.strip_prefix("rigger") {
            ("play/dialogue/rigger.yaml", rest)
        } else {
            (source, pointer)
        };
        let original = fs::read(tree.0.join(source)).unwrap();
        tree.edit(source, |v| *v.pointer_mut(pointer).unwrap() = value);
        assert!(read().is_err(), "{pointer}");
        fs::write(tree.0.join(source), original).unwrap();
    }
    tree.edit("play/adventures/crossing.json", |v| {
        v[0]["connections"] = json!([["bank", "pier"]])
    });
    assert!(read().unwrap_err().contains("550"));
}

#[test]
fn independent_lesson_and_rearranged_expedition() {
    use game_rules::{
        adventure::{Command::*, Direction::*, Game},
        combat::Hero,
        creation::Draft,
    };
    let tree = Tree::copy_tree(false);
    tree.fixture("lesson");
    let creation = load(&tree.0).unwrap();
    let data = creation.data();
    let read = || termyra_content::load_play(&tree.0, data).unwrap();
    tree.fixture("crossing");
    tree.edit("play/adventures/crossing.json", |v| {
        let a = &mut v[0];
        a["requires"] = json!({});
        a["when"] = json!({"all":[{"outcome":[81,3]}]});
        a["rooms"][2]["at"] = json!([1, 1]);
        a["rooms"][2]["enemy"] = json!("sentry");
        a["rooms"][1]["item"] = json!("spear");
        a["connections"][1] = json!(["pier", "spur"]);
        a["rooms"].as_array_mut().unwrap().reverse();
    });
    for (original, eligible) in [(true, "bard"), (false, "mage")] {
        if !original {
            tree.edit("play/campaigns/lesson.json", |v| {
                v[0]["when"]["all"][0]["class"] = json!(eligible)
            });
            tree.edit("play/dialogue/usher.yaml", |v| {
                v["nodes"]["welcome"]["say"][0] = json!("Come inside.");
                v["nodes"]["welcome"]["say"][1]["when"] = json!(format!("class_{eligible}"));
            });
            tree.edit("play/dialogue/listener.yaml", |v| {
                v["nodes"]["topics_length"]["options"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"id":"break","say":"Any breaks?","go":"break"}));
                v["nodes"]["break"] = json!({"say":"One.","next":"end"});
            });
        }
        let book = read();
        for class in book.classes.iter() {
            let player = data
                .review(Draft {
                    name: "Sable".into(),
                    pronouns: None,
                    build: data.recommend("human", &class.id, None).unwrap(),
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
            let mut g = Game::new(hero, 10, &book);
            let locked = g.clone();
            assert!(g.apply(&book, Story(550)).is_err());
            assert_eq!(g, locked);
            g.apply(&book, Talk(73)).unwrap();
            let before = g.clone();
            for _ in 0..2 {
                g.apply(&book, Reply("length".into())).unwrap();
            }
            if !original {
                g.apply(&book, Reply("break".into())).unwrap();
            }
            g.apply(&book, Leave).unwrap();
            g.apply(&book, Talk(73)).unwrap();
            assert_eq!(g, before);
            g.apply(&book, Leave).unwrap();
            g.apply(&book, Talk(70)).unwrap();
            assert_eq!(
                g.conversation(&book).unwrap().lines[0].text() == "Do you perform?",
                class.id == eligible
            );
            if class.id == eligible {
                for [first, second, last] in [
                    ["seat", "lead", "stalls"],
                    ["seat", "stalls", "lead"],
                    ["lead", "seat", "stalls"],
                ] {
                    let mut branch = g.clone();
                    for cmd in [
                        Reply(first.into()),
                        Leave,
                        Talk(70),
                        Reply(second.into()),
                        Leave,
                        Talk(70),
                    ] {
                        branch.apply(&book, cmd).unwrap();
                    }
                    let before = branch.clone();
                    assert!(branch.apply(&book, Reply(last.into())).is_err());
                    assert_eq!(branch, before);
                    if last == "stalls" {
                        branch.apply(&book, Reply("stage".into())).unwrap();
                    }
                    assert_ne!(branch.story.quests.get(&80), Some(&None));
                }
            }
            g.apply(&book, Reply("seat".into())).unwrap();
            if class.id == eligible {
                g.apply(&book, Reply("lead".into())).unwrap();
                assert_eq!(g.story.quests.len(), 2);
                g.apply(&book, Reply("stage".into())).unwrap();
                assert_eq!(g.story.quests[&80], Some(1));
                assert_eq!(g.story.quests[&81], Some(3));
            } else {
                let before = g.clone();
                assert!(g.apply(&book, Reply("lead".into())).is_err());
                assert_eq!(g, before);
                g.apply(&book, Reply("stalls".into())).unwrap();
                assert_eq!(g.story.quests[&81], Some(2));
            }
            g.apply(&book, Leave).unwrap();
            let accepted = class.id == eligible;
            assert_eq!(book.adventures[0].available(&g, &book), accepted);
            assert_eq!(g.apply(&book, Story(550)).is_ok(), accepted);
            if accepted {
                for action in [Walk(East), Take, Extract] {
                    g.apply(&book, action).unwrap();
                }
                assert!(
                    g.inventory
                        .stacks
                        .iter()
                        .any(|s| s.item == "spear" && !s.found)
                );
                assert_eq!(g.story.quests[&81], Some(3));
            }
            assert!(g.valid_world(&book));
        }
    }
    let b = read();
    let rooms = b.adventures[0].construct(&b).unwrap();
    assert!(
        rooms[1]
            .links
            .as_ref()
            .unwrap()
            .iter()
            .any(|l| l.dir == South)
    );
    assert_eq!(rooms[2].enemy.as_deref(), Some("sentry"));
    tree.edit("play/quests/lesson.json", |v| {
        v[0]["when"] = json!({"all":[{"active":81}]});
        v[1]["when"] = json!({"any":[{"outcome":[80,1]}]});
    });
    assert!(
        termyra_content::load_play(&tree.0, data)
            .err()
            .unwrap()
            .contains("cyclic prerequisites")
    );
    tree.edit("play/quests/lesson.json", |v| {
        v[1]["when"] = json!({"any":[{"outcome":[80,1]},{"class":"bard"}]});
    });
    read();
    let bare = Tree::copy_tree(false);
    let clean = termyra_content::load_play(&bare.0, data).unwrap();
    assert!(clean.npcs.is_empty() && clean.adventures.is_empty());
}

#[test]
fn tin_bell_meetings_and_new_replies() {
    use game_rules::{
        adventure::{Command::*, Game},
        combat::Hero,
    };
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let data = creation.data();
    let read = || termyra_content::load_play(&tree.0, data).unwrap();
    let book = read();
    let founder = |i: usize, background: &str| {
        let class = &book.classes[i];
        let race = &data.races[i % data.races.len()].id;
        let build = data.recommend(race, &class.id, Some(background)).unwrap();
        let (actor, grants) = data.resolve(&build).unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book).unwrap();
        let mut g = Game::new(hero, 83, &book);
        g.initialize_inventory(
            &book,
            &grants.iter().map(|x| x.item.clone()).collect::<Vec<_>>(),
        )
        .unwrap();
        g.hero.origin = book.guide.background(&build);
        g
    };
    for (i, class) in book.classes.iter().enumerate() {
        let background = &data.backgrounds[i % data.backgrounds.len()].id;
        let mut g = founder(i, background);
        for id in 1..=6 {
            g.apply(&book, Talk(id)).unwrap();
            let first = g.story.conversation.clone();
            let exchange = g.conversation(&book).unwrap();
            assert_eq!(
                first.as_ref().unwrap().1 == "goblin",
                id == 6 && data.races[i % data.races.len()].id == "goblin"
            );
            let script = book.script(exchange.person).unwrap();
            let mut navigated = false;
            for (topic, _, _) in exchange.choices {
                let o = script
                    .graph
                    .nodes
                    .iter()
                    .flat_map(|n| &n.options)
                    .find(|o| script.symbols.option_key(o.id) == Some(&topic))
                    .unwrap();
                let mut branch = g.clone();
                branch.apply(&book, Reply(topic)).unwrap();
                if let dramaturge::DialogTarget::Node(target) = o.target {
                    navigated = true;
                    let line = branch.conversation(&book).unwrap();
                    let key = script.symbols.node_key(target).unwrap();
                    assert_eq!(branch.story.conversation.as_ref().unwrap().1, key);
                    assert_eq!(line.person.id, id);
                    if key == "verse" {
                        assert_eq!(
                            line.choices.iter().any(|r| r.0 == "harmony"),
                            class.id == "bard" || branch.hero.trained("performance")
                        )
                    }
                } else {
                    assert!(branch.story.conversation.is_none())
                }
            }
            assert!(navigated);
            g.apply(&book, Leave).unwrap();
            g.apply(&book, Talk(id)).unwrap();
            assert_ne!(first, g.story.conversation);
            g.apply(&book, Leave).unwrap();
        }
    }
    let merchant = book.npcs.iter().find(|p| p.id == 2).unwrap();
    assert_eq!(merchant.name, book.market.name);
    let mut g = founder(0, "gravekeeper");
    g.apply(&book, Talk(4)).unwrap();
    assert!(
        g.conversation(&book)
            .unwrap()
            .choices
            .iter()
            .any(|r| r.0 == "graves")
    );
    g.apply(&book, Leave).unwrap();
    fs::write(
        tree.0.join("play/quests/visit.json"),
        json!([{"id":91,"title":"Book a table","outcomes":[{"id":1,"text":"Booked."}]}])
            .to_string(),
    )
    .unwrap();
    tree.edit("play/dialogue/edric.yaml",|v|{
        v["nodes"]["topics_welcome"]["options"].as_array_mut().unwrap().push(json!(
            {"id":"table","say":"A table for two.","when":"met_2","then":[{"accept":91}],"go":"table"}));
        v["nodes"]["table"]=json!({"say":"By the window?","options":[{"id":"booked","say":"Yes.","go":"booked","then":[{"finish":[91,1]},{"decide":"table_booked"}]}]});
        v["nodes"]["booked"]=json!({"say":"Done.","next":"end"});
    });
    assert_eq!(
        termyra_content::compatible_play(json!(book), json!(read())),
        Some(true)
    );
    tree.edit("play/dialogue/mara.yaml",|v|{
        let say=&mut v["nodes"]["welcome"]["say"];
        *say=json!([say,{"when":"decided_table_booked","replaces":true,"text":"I’ll meet you by the window."}]);
    });
    let expanded = read();
    assert!(termyra_content::compatible_play(json!(book), json!(expanded)).is_some());
    assert!(g.valid_world(&expanded));
    g.apply(&expanded, Talk(1)).unwrap();
    assert!(g.apply(&expanded, Reply("table".into())).is_err());
    for cmd in [
        Reply("frost".into()),
        Leave,
        Talk(2),
        Leave,
        Talk(1),
        Reply("table".into()),
        Reply("booked".into()),
        Leave,
        Talk(3),
    ] {
        g.apply(&expanded, cmd).unwrap();
    }
    let g: Game = serde_json::from_value(json!(g)).unwrap();
    assert!(g.story.met.contains(&4) && g.valid_world(&expanded));
    assert_eq!(
        g.conversation(&expanded).unwrap().lines[0].text(),
        "I’ll meet you by the window."
    );
}

#[test]
fn exchanges_reserve_every_copy_and_check_capacity_before_rolling() {
    use game_rules::{
        adventure::{Command::*, Game},
        combat::Hero,
    };
    let tree = Tree::copy_tree(false);
    tree.fixture("crossing");
    tree.edit("play/dialogue/ada.yaml",|v|{
        let rows=v["nodes"]["topics_tide"]["options"].as_array_mut().unwrap();
        for (id,effects) in [("sell_pair",json!([{"gold":2},{"take":"dirk"},{"take":"dirk"}])),
            ("overload",json!([{"gold":2},{"give":"warhammer"},{"give":"warhammer"},{"give":"warhammer"},{"give":"warhammer"},{"give":"warhammer"},{"give":"warhammer"},{"give":"warhammer"}])),
            ("sell_dirk",json!([{"take":"dirk"},{"gold":2}]))] {
            let mut row=json!({"id":id,"say":"Trade","go":"tide","when":"home","then":effects});
            if id!="sell_dirk"{row["then"].as_array_mut().unwrap().insert(0,json!({"check":{"skill":"investigation","dc":10}}));}
            rows.push(row);
        }
    });
    let registry = load(&tree.0).unwrap();
    let data = registry.data();
    let b = termyra_content::load_play(&tree.0, data).unwrap();
    let class = &b.classes[0];
    let build = data.recommend("human", &class.id, None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    let mut game = Game::new(hero, 83, &b);
    game.initialize_inventory(&b, &["dirk".into(), "dirk".into()])
        .unwrap();
    assert_eq!(
        game.inventory
            .stacks
            .iter()
            .filter(|s| s.worn.is_none())
            .count(),
        1
    );
    assert!(game.capacity() < 49);
    game.apply(&b, Talk(521)).unwrap();
    let before = game.clone();
    for id in ["sell_pair", "overload"] {
        assert!(
            !game
                .conversation(&b)
                .unwrap()
                .choices
                .iter()
                .any(|r| r.0 == id)
        );
        assert!(game.apply(&b, Reply(id.into())).is_err());
        assert_eq!(game, before);
    }
    game.apply(&b, Reply("sell_dirk".into())).unwrap();
    assert_eq!(game.gold, before.gold + 2);
    assert_eq!(game.inventory.stacks.len(), 1);
    assert!(game.inventory.stacks[0].worn.is_some());
    let after = game.clone();
    assert!(game.apply(&b, Reply("sell_dirk".into())).is_err());
    assert_eq!(game, after);
}

#[test]
fn authored_help_leaves_unrelated_failed_move_closed() {
    use game_rules::{
        adventure::{Command::*, Event, Game, Verb},
        combat::Hero,
    };
    let tree = Tree::copy_tree(false);
    tree.fixture("crossing");
    tree.edit("play/adventures/crossing.json", |v| {
        v[0]["rooms"][0]["entities"] = json!(["beam", "mule", "grille"]);
    });
    let registry = load(&tree.0).unwrap();
    let data = registry.data();
    let b = termyra_content::load_play(&tree.0, data).unwrap();
    let class = &b.classes[0];
    let build = data.recommend("human", &class.id, None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    for seed in 0..100 {
        let mut g = Game::new(hero.clone(), seed, &b);
        g.apply(&b, Story(550)).unwrap();
        let mut rolled = |i, v| {
            let events = g.apply(&b, Interact(i, v)).unwrap();
            let Event::Interaction(o) = &events[0] else {
                panic!()
            };
            let (_, _, roll) = o.check.as_ref().unwrap();
            (roll.kept + roll.bonus >= roll.target, roll.target)
        };
        if rolled(0, Verb::Move).0 || !rolled(1, Verb::Help).0 {
            continue;
        }
        assert_eq!(
            rolled(2, Verb::Move).1,
            b.entity("grille").unwrap().shift.as_ref().unwrap().dc
        );
        let game_rules::adventure::Context::Dungeon(site) = &g.context else {
            panic!()
        };
        assert!(!site.note(&b).iter().any(|s| s.contains("Local help")));
        let prior = g.clone();
        assert!(g.apply(&b, Interact(0, Verb::Move)).is_err());
        assert_eq!(g, prior);
        assert!(g.valid_world(&b));
        return;
    }
    panic!("expected a failed move followed by successful help");
}

#[test]
fn one_dialogue_owner_and_valid_fact_references() {
    let tree = Tree::new();
    let registry = load(&tree.0).unwrap();
    let read = || termyra_content::load_play(&tree.0, registry.data());
    let duplicate = tree.0.join("play/dialogue/duplicate.yaml");
    fs::copy(tree.0.join("play/dialogue/cael.yaml"), &duplicate).unwrap();
    assert!(read().unwrap_err().contains("duplicate conversation"));
    fs::remove_file(duplicate).unwrap();
    for (file, field, bad) in [
        ("dialogue/cael", "/nodes/welcome/say", json!("unsafe\nline")),
        (
            "dialogue/cael",
            "/nodes/welcome/say",
            json!([{"emote":"unknown"}]),
        ),
        (
            "dialogue/cael",
            "/nodes/topics_welcome/options/0",
            json!({"id":"ask","say":"Ask","when":"decided_absent","go":"welcome"}),
        ),
        (
            "adventures/relief",
            "/0/rooms/1/work/0/id",
            json!("mandate_1"),
        ),
        (
            "adventures/relief",
            "/0/rooms/1/work/1/when",
            json!({"all":[{"visited":"floodgate"}]}),
        ),
        (
            "adventures/relief",
            "/0/rooms/1/work/0/verb",
            json!("examine"),
        ),
        ("quests/roads", "/0/discoveries/0/id", json!(101)),
        ("quests/roads", "/0/discoveries/0/id", json!(9999)),
    ] {
        let ext = if file.starts_with("dialogue/") {
            "yaml"
        } else {
            "json"
        };
        let path = format!("play/{file}.{ext}");
        let original = fs::read(tree.0.join(&path)).unwrap();
        tree.edit(&path, |v| *v.pointer_mut(field).unwrap() = bad);
        assert!(read().is_err(), "{field}");
        fs::write(tree.0.join(path), original).unwrap();
    }
    read().unwrap();
}

#[test]
fn independent_catalogue_additions_pin_new_references_only() {
    let tree = Tree::copy_tree(false);
    let creation = load(&tree.0).unwrap();
    let read = || json!(termyra_content::load_play(&tree.0, creation.data()).unwrap());
    let empty = read();
    tree.fixture("crossing");
    let crossing = read();
    tree.fixture("lesson");
    let both = read();
    use termyra_content::compatible_play;
    assert_eq!(compatible_play(empty, crossing.clone()), Some(true));
    assert_eq!(compatible_play(crossing.clone(), both.clone()), Some(true));
    assert_eq!(compatible_play(both.clone(), crossing), None);
    tree.edit("play/adventures/crossing.json", |v| {
        v[0]["discoveries"][0]["text"] = json!("The blade was found.")
    });
    assert_eq!(compatible_play(both.clone(), read()), Some(false));
    tree.edit("play/adventures/crossing.json", |v| {
        v[0]["requires"] = json!({"all":[{"possession":555}]})
    });
    assert_eq!(compatible_play(both, read()), None);
}

#[test]
fn independent_requests_share_a_site_without_changing_prior_offers() {
    use game_rules::{
        adventure::{Command::*, Game},
        combat::Hero,
    };
    use std::collections::BTreeSet;
    use termyra_content::compatible_play;
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let data = creation.data();
    let read = || termyra_content::load_play(&tree.0, data);
    let base = read().unwrap();
    let class = &base.classes[0];
    let build = data.recommend("human", &class.id, None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &base).unwrap();
    let company = |seed| {
        let mut g = Game::new(hero.clone(), seed, &base);
        g.hero.origin = base.guide.background(&build);
        g
    };
    let mut prior = company(0);
    for cmd in [
        Talk(1),
        Reply("whistle".into()),
        Reply("promise".into()),
        Leave,
        Talk(4),
        Reply("cat".into()),
        Leave,
        Talk(1),
        Reply("pans".into()),
    ] {
        prior.apply(&base, cmd).unwrap();
    }
    let path = "play/requests/locations.json";
    let add = |value: Value| tree.edit(path, |v| v.as_array_mut().unwrap().push(value));
    let request = |id: &str, source: u32, requirements: Value| json!({"id":id,"sites":["survey"],"source":source,"request":"A survey cooperative needs help.","task":"Check in with the crew.","ending":"The office records their names.","skill":"perception","all":[{"Contacted":"workers"}],"when":requirements});
    add(request(
        "cooperative",
        100,
        json!({"all":[{"race":"human"},{"class":class.id},{"background":build.background}]}),
    ));
    let first = read().unwrap();
    assert_eq!(compatible_play(json!(base), json!(first)), Some(true));
    let mut active = company(1);
    let job = active.postings(&first).pop().unwrap();
    active.apply(&first, Depart(job.id)).unwrap();
    tree.edit("play/dialogue/edric.yaml",|v|{
        v["nodes"]["topics_welcome"]["options"].as_array_mut().unwrap().push(json!({"id":"survey","say":"Send me the survey work.","go":"return","then":[{"decide":"ask_survey"}]}));
    });
    let mut other = request(
        "lodgers",
        101,
        json!({"all":[{"met":1},{"decided":"ask_survey"}]}),
    );
    other["npc"] = json!(1);
    other["bonus"] = json!(3);
    other["task"] = json!("Speak to the crew and make sure they can get out.");
    other["all"]
        .as_array_mut()
        .unwrap()
        .push(json!({"Accessible":"workers"}));
    add(other);
    let both = read().unwrap();
    assert_eq!(compatible_play(json!(first), json!(both)), Some(true));
    assert!(active.valid_world(&both));
    assert!(prior.valid_world(&both));
    assert_eq!(prior.story.quests[&30], Some(1));
    assert_eq!(prior.story.conversation.as_ref().unwrap().1, "pans");
    let mut compositions = BTreeSet::new();
    for seed in 0..64 {
        let mut g = company(seed);
        let ordinary = g.board().unwrap().to_vec();
        let mut other = g.clone();
        other.hero.origin = base
            .guide
            .background(&data.recommend("goblin", &class.id, None).unwrap());
        assert!(other.postings(&both).is_empty());
        g.apply(&both, Talk(1)).unwrap();
        assert_eq!(g.postings(&both).len(), 1);
        g.apply(&both, Reply("survey".into())).unwrap();
        g.apply(&both, Leave).unwrap();
        assert_eq!(ordinary, g.board().unwrap());
        let offers = g.postings(&both);
        assert_eq!(offers.len(), 2);
        let a = offers[0].spec.quest.as_ref().unwrap();
        let b = &offers[1].spec;
        assert_ne!(a.all, b.quest.as_ref().unwrap().all);
        assert!(
            offers
                .iter()
                .all(|e| e.spec.sites.iter().any(|k| k == "survey"))
        );
        compositions.insert(b.sites.clone());
        assert!(b.quest.as_ref().unwrap().request.contains("Edric Vale"));
        g.apply(&both, Depart(offers[1].id)).unwrap();
        assert!(g.valid_world(&both));
    }
    assert!(compositions.len() > 1);
    for (key, bad) in [
        ("source", json!(100)),
        ("npc", json!(999)),
        ("when", json!({"all":[{"resolved":12},{"active":12}]})),
        ("all", json!([{"Collected":"workers"}])),
        ("finish", json!([30, 1])),
    ] {
        let mut row = request("unavailable", 102, json!({}));
        row[key] = bad;
        add(row);
        assert!(read().is_err());
        tree.edit(path, |v| {
            v.as_array_mut().unwrap().pop();
        });
    }
}

#[test]
fn chapters_extend_only_with_new_quests() {
    use termyra_content::compatible_play;
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let read = || json!(termyra_content::load_play(&tree.0, creation.data()).unwrap());
    let old = read();
    let path = "play/campaigns/roads.json";
    tree.edit("play/quests/roads.json", |v| {
        for id in [80, 81] {
            v.as_array_mut().unwrap().push(
                json!({"id":id,"title":"Visit the works.","outcomes":[{"id":1,"text":"Visited."}]}),
            );
        }
    });
    tree.edit(path, |v| {
        v[0]["chapters"][1]["quests"]
            .as_array_mut()
            .unwrap()
            .push(json!(80));
        v[0]["chapters"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":6,"title":"Works","quests":[81]}));
    });
    let expanded = read();
    assert_eq!(compatible_play(old.clone(), expanded.clone()), Some(true));
    assert_eq!(compatible_play(expanded, old.clone()), None);
    tree.edit(path, |v| v[0]["chapters"][1]["quests"] = json!([80, 40]));
    assert_eq!(compatible_play(old.clone(), read()), None);
    tree.edit(path, |v| v[0]["chapters"][1]["quests"] = json!([40, 30]));
    assert_eq!(compatible_play(old, read()), None);
}

#[test]
fn opening_is_complete_and_editorial() {
    use game_rules::combat::Hero;
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let d = creation.data();
    let b = termyra_content::load_play(&tree.0, d).unwrap();
    let mut combinations = std::collections::BTreeSet::new();
    for race in &d.races {
        for background in &d.backgrounds {
            for c in &b.classes {
                let build = d.recommend(&race.id, &c.id, Some(&background.id)).unwrap();
                let (actor, grants) = d.resolve(&build).unwrap();
                let mut h = Hero::initialize(&actor, &grants, 1, c, &b).unwrap();
                h.origin = b.guide.background(&build);
                let lines = b.guide.opening(&h).unwrap();
                assert_eq!(lines[0], race.opening);
                assert_eq!(lines[1], background.opening);
                assert!(lines[2].contains("Tin Bell"));
                let story = lines.join("\n\n");
                assert!(
                    (145..=250).contains(&story.split_whitespace().count()),
                    "{story}"
                );
                assert!(combinations.insert(story));
            }
        }
    }
    assert_eq!(combinations.len(), 864);
    for file in [
        "races/elf.json",
        "backgrounds/scholar.json",
        "classes/mage/class.json",
    ] {
        tree.edit(file, |v| v["opening"] = json!("A new first page."));
    }
    let revised = load(&tree.0).unwrap();
    assert_eq!(
        serde_json::to_vec(&creation).unwrap(),
        serde_json::to_vec(&revised).unwrap()
    );
    let new = termyra_content::load_play(&tree.0, revised.data()).unwrap();
    assert_eq!(
        serde_json::to_value(&b).unwrap(),
        serde_json::to_value(new).unwrap()
    );
    tree.edit("races/elf.json", |v| v["opening"] = json!(" "));
    assert!(load(&tree.0).unwrap_err().contains("opening"));
}

#[test]
fn author_controls_training_mastery_resources_and_guild_price() {
    use game_rules::combat::{Development, Hero};
    let tree = Tree::new();
    tree.edit("play/progression.json", |v| {
        v["mastery"] = json!([7, 9, 14, 18]);
        v["expert"] = json!([6, 13]);
        v["retraining_per_level"] = json!(4);
        v["schools"][0]["paths"][0]["directions"] = json!(["Spell", "Strike"]);
    });
    tree.edit("play/disciplines/starting.json", |v| {
        v[0]["growth"] = json!([[4, 2]]);
        v[0]["skills"][1]["mastery"] = json!([{"Damage":"d10"}]);
    });
    let creation = load(&tree.0).unwrap();
    let d = creation.data();
    let b = termyra_content::load_play(&tree.0, d).unwrap();
    let build = d.recommend("human", "warrior", None).unwrap();
    let (actor, grants) = d.resolve(&build).unwrap();
    let c = b.classes.iter().find(|c| c.id == "warrior").unwrap();
    let h = Hero::initialize(&actor, &grants, 1, c, &b).unwrap();
    let kit = game_rules::adventure::Inventory::starting(
        &b,
        &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
        &h,
    )
    .unwrap();
    let (mut promoted, review) = b
        .progression
        .project(&h, &kit, 4000, &b, 20, Default::default())
        .unwrap();
    assert_eq!(review.steps[2].capacity, [3, 5]);
    assert!(review.steps[4].options[0].contains("Expert"));
    assert_eq!(
        review.steps[5].techniques[1].damage.as_ref().unwrap().0,
        "d10"
    );
    assert!(review.steps[13].options[0].contains("ability"));
    assert_eq!(
        c.skills[1].effective(&promoted).unwrap().damage.as_deref(),
        Some("d10")
    );
    promoted.retrained = true;
    let (_, review) = b
        .progression
        .project(
            &promoted,
            &kit,
            4000,
            &b,
            20,
            Development {
                retrain: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(review.fee, 80);
}

#[test]
fn memories_follow_the_speaker_across_edits_and_reload() {
    use game_rules::{
        adventure::{Command::*, Game},
        combat::Hero,
    };
    let tree = Tree::new();
    let registry = load(&tree.0).unwrap();
    let data = registry.data();
    let read = || termyra_content::load_play(&tree.0, data);
    let original = read().unwrap();
    fs::write(tree.0.join("play/npcs/binder.json"),r#"[{"id":990,"name":"Binder","description":"A bench of books.","dialogue":"binder","home":true}]"#).unwrap();
    let file = tree.0.join("play/dialogue/binder.yaml");
    let source = r#"with: binder
start: [later, first]
nodes:
  first:
    say: Which one?
    options:
      - id: blue
        say: The blue book.
        when: class_bard
        remember: [blue]
        go: bound
  bound:
    say: One moment.
    lines:
      - {speaker: player, say: Thank you.}
      - {speaker: action, say: The binder opens the book.}
      - {speaker: player_action, say: You take it.}
      - {speaker: narration, say: Rain starts.}
      - {speaker: edric, say: Mind the pages.}
    next: end
  later:
    when: remembers(binder, blue)
    say:
      - {key: visits, mode: cycle, variants: ["Still blue?", "Blue again?"]}
    options:
      - {id: again, say: Again., remember: [repeated], go: later}
      - id: promise
        say: Keep it.
        when: not remembers(binder, promised)
        remember: [promised]
        then: [{gold: 1}]
        go: later
"#;
    fs::write(&file, source).unwrap();
    let b = read().unwrap();
    assert_eq!(
        termyra_content::compatible_play(json!(original), json!(b)),
        Some(true)
    );
    let class = b.classes.iter().find(|c| c.id == "bard").unwrap();
    let build = data.recommend("human", &class.id, None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    let mut g = Game::new(hero, 43, &b);
    let mut other = g.clone();
    g.apply(&b, Talk(990)).unwrap();
    g.apply(&b, Reply("blue".into())).unwrap();
    let lines = g.conversation(&b).unwrap().lines;
    assert_eq!(lines.len(), 6);
    assert_eq!(
        json!(lines[5]),
        json!({"guest":{"speaker":"Edric Vale","text":"Mind the pages."}})
    );
    g.apply(&b, Leave).unwrap();
    g.apply(&b, Talk(990)).unwrap();
    assert_eq!(g.conversation(&b).unwrap().lines[0].text(), "Still blue?");
    for _ in 0..2 {
        g.apply(&b, Reply("again".into())).unwrap();
    }
    let bytes = serde_json::to_vec(&g).unwrap();
    let mut corrupt = json!(g);
    corrupt["story"]["progress"]["990"]["owners"][0]["owner"] = json!("missing.0");
    assert!(
        !serde_json::from_value::<Game>(corrupt)
            .unwrap()
            .valid_world(&b)
    );
    let expanded = source
        .replace(
            "  first:\n",
            "  extra:\n    say: Another.\n    next: end\n  first:\n",
        )
        .replace(
            "  bound:\n",
            "      - {id: extra, say: Another., remember: [extra], go: extra}\n  bound:\n",
        );
    fs::write(&file, &expanded).unwrap();
    let updated = read().unwrap();
    assert_eq!(
        termyra_content::compatible_play(json!(b), json!(updated)),
        Some(false)
    );
    let mut g: Game = serde_json::from_slice(&bytes).unwrap();
    assert!(g.valid_world(&updated));
    assert_eq!(
        g.conversation(&updated).unwrap().lines[0].text(),
        "Still blue?"
    );
    let mut full = g.clone();
    full.gold = u64::MAX;
    let before = full.clone();
    assert!(full.apply(&updated, Reply("promise".into())).is_err());
    assert_eq!(full, before);
    g.apply(&updated, Reply("promise".into())).unwrap();
    assert_eq!(g.gold, 1);
    assert_eq!(
        g.conversation(&updated).unwrap().lines[0].text(),
        "Blue again?"
    );
    let before = g.clone();
    assert!(g.apply(&updated, Reply("promise".into())).is_err());
    assert_eq!(g, before);
    other.apply(&updated, Talk(990)).unwrap();
    assert_eq!(
        other.conversation(&updated).unwrap().lines[0].text(),
        "Which one?"
    );
    other.apply(&updated, Reply("extra".into())).unwrap();
    // Drop a branch during a visit, split a speech and reorder a menu.
    let edited = source
        .replace("say: One moment.", "say: Please wait.")
        .replace(
            "      - {speaker: player,",
            "      - {speaker: edric, say: Sit here.}\n      - {speaker: player,",
        );
    fs::write(&file, edited).unwrap();
    tree.edit("play/dialogue/binder.yaml", |v| {
        v["nodes"]["later"]["options"]
            .as_array_mut()
            .unwrap()
            .reverse()
    });
    let revised = read().unwrap();
    assert_eq!(
        termyra_content::compatible_play(json!(updated), json!(revised)),
        Some(false)
    );
    let mut restored: Game = serde_json::from_value(json!(other)).unwrap();
    restored.refresh_dialogue(&revised);
    assert!(restored.story.conversation.is_none() && restored.valid_world(&revised));
    g.refresh_dialogue(&revised);
    assert!(g.story.conversation.is_some() && g.valid_world(&revised));
    assert!(g.apply(&revised, Reply("promise".into())).is_err());
    assert_eq!(g.gold, 1);
    for bad in [
        "with: [",
        "with: binder\nstart: [loop]\nnodes: {loop: {say: Trouble, next: loop}}",
        "with: binder\nstart: [empty]\nnodes: {empty: {say: '', next: end}}",
        "with: binder\nstart: [missing]\nnodes: {}",
    ] {
        fs::write(&file, bad).unwrap();
        assert!(read().unwrap_err().contains("binder.yaml"));
    }
}

#[path = "fixtures/sky.rs"]
mod sky;

#[test]
fn formation_role_does_not_select_or_require_an_action() {
    use game_rules::combat::{Intent, Role};
    let tree = Tree::new();
    tree.edit("play/enemies/crypt.json", |v| {
        v[0]["role"] = json!("Scout");
        v[0]["pattern"] = json!(["Burrow", "Sing", "Mend", "Surface"]);
    });
    let data = load(&tree.0).unwrap();
    let book = termyra_content::load_play(&tree.0, data.data()).unwrap();
    let e = book.enemies.iter().find(|e| e.id == "moth").unwrap();
    assert_eq!(e.role, Role::Scout);
    assert_eq!(
        e.pattern,
        [Intent::Burrow, Intent::Sing, Intent::Mend, Intent::Surface]
    );
}

#[test]
fn combat_item_capacity_is_independent_of_techniques_and_field_items() {
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let read = || termyra_content::load_play(&tree.0, creation.data());
    let original = read().unwrap();
    let available = game_rules::combat::MAX_COMBAT_ITEMS
        - original.goods.iter().filter(|g| g.usage.is_some()).count();
    tree.edit("play/goods/supplies.json",|v|{
        let items=v.as_array_mut().unwrap();
        for i in 0..available {
            items.push(json!({"id":format!("salt_{i}"), "name":format!("Salt {i}"), "usage":{"restore":1,"combat":"Main"},"weight":1}));
        }
        items.push(json!({"id":"salve","name":"Salve","usage":{"healing":2},"weight":1}));
    });
    let changed = read().unwrap();
    assert!(
        changed
            .good("salve")
            .unwrap()
            .usage
            .as_ref()
            .unwrap()
            .combat
            .is_none()
    );
    assert_eq!(
        serde_json::to_value(&changed.classes).unwrap(),
        serde_json::to_value(&original.classes).unwrap()
    );
    tree.edit("play/goods/supplies.json", |v| {
        v.as_array_mut().unwrap().last_mut().unwrap()["usage"]["combat"] = json!("Quick")
    });
    assert!(read().unwrap_err().contains("combat-usable items"));
}
