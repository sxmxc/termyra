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
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        fn copy(from: &Path, to: &Path) {
            fs::create_dir(to).unwrap();
            for entry in fs::read_dir(from).unwrap() {
                let entry = entry.unwrap();
                let dest = to.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copy(&entry.path(), &dest)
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
        copy(Path::new("../../content"), &dir);
        Self(dir)
    }
    fn edit(&self, path: &str, change: impl FnOnce(&mut Value)) {
        let path = self.0.join(path);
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
fn invalid_family_references_and_sizes() {
    for (file, path, value) in [
        (
            "play/families/mine.json",
            "/0/exploration/traps/0/consequence/Damage",
            json!(0),
        ),
        (
            "play/families/crypt.json",
            "/0/objects/7/technique/neutralizes",
            json!("unknown"),
        ),
        (
            "play/families/warren.json",
            "/0/exploration/cache_gold",
            json!([6, 2]),
        ),
        ("play/families/mine.json", "/0/lair", json!("missing")),
        ("play/families/warren.json", "/0/boss", json!("scout")),
        (
            "play/families/crypt.json",
            "/0/objects/1/aliases",
            json!(["\u{1b}"]),
        ),
        ("play/director.json", "/causes/0/skill", json!("missing")),
        ("play/director.json", "/guard_limit", json!(4)),
        ("play/director.json", "/budget/0", json!(0)),
        ("play/director.json", "/keeper_divisor", json!(0)),
        ("play/director.json", "/frenzy_percent", json!(101)),
        ("play/director.json", "/mend_limit", json!(0)),
        ("play/market.json", "/resale_percent", json!(101)),
        (
            "play/disciplines/starting.json",
            "/0/skills/2/strength",
            json!(0),
        ),
        (
            "play/disciplines/starting.json",
            "/0/skills/3/mastery",
            json!([5, 5]),
        ),
        ("play/disciplines/starting.json", "/0/recovery", json!(20)),
        ("play/field.json", "/conditions/0/attack", json!(-10)),
        ("play/field.json", "/force/condition", json!(2)),
        ("play/field.json", "/traits/pack_mule/travel/0", json!(0)),
        (
            "play/progression.json",
            "/difficulty/attack_levels",
            json!(0),
        ),
        ("play/enemies/crypt.json", "/0/levels", json!([15, 3])),
        ("play/enemies/crypt.json", "/0/role", json!("Scout")),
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
            "/relics/0/effects",
            json!(["Frail", "Guard"]),
        ),
        ("play/field.json", "/cases/0/skill", json!("missing")),
        ("play/field.json", "/hazards/0/warning", json!("\u{1b}")),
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
fn content_only_danger_toggle_changes_available_actions() {
    use engine::{adventure::*, combat::Hero};
    let tree = Tree::new();
    let creation = load(&tree.0).unwrap();
    let data = creation.data();
    let build = data.recommend("human", "mage", None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    for chance in [0, 100] {
        tree.edit("play/director.json", |v| {
            v["danger_percent"] = json!(chance)
        });
        let book = termyra_content::load_play(&tree.0, data).unwrap();
        let class = book.classes.iter().find(|c| c.id == "mage").unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
        let mut game = Game::new("tin_bell".into(), hero, 5, &book);
        game.apply(&book, Command::Depart(0)).unwrap();
        let Context::Dungeon(r) = game.context else {
            panic!()
        };
        let field = r.field.as_ref().unwrap();
        assert_eq!(
            (0..r.rooms.len()).any(|i| field
                .contact(&book, &r.spec, i)
                .is_some_and(|c| c.actions.contains(&Verb::Secure))),
            chance == 100
        );
    }
}

#[test]
fn authored_condition_treatment_training_and_enemy_overrides() {
    use engine::{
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
        v["force"] = json!({"condition":2});
    });
    tree.edit("play/loot/tonics.json", |v| {
        v[1]["healing"] = json!(0);
        v[1]["treats"] = json!(2);
    });
    tree.edit("play/disciplines/starting.json", |v| {
        v[0]["skills"][2]["strength"] = json!(7);
        v[0]["skills"][3]["mastery"] = json!([4]);
        v[0]["recovery"] = json!(2);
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
    let mut h = Hero::initialize(&actor, &grants, 1, c, &b.gear).unwrap();
    h.level = 4;
    let actions = Choice::list(&h, c, &b, &[]).unwrap();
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
    let t = b.tonics.iter().find(|t| t.id == "brine").unwrap();
    let before = h.attack_bonus();
    h.health.contract(&b, 1).unwrap();
    assert!(!t.usable(&h, c));
    h.health.contract(&b, 2).unwrap();
    assert_eq!(h.attack_bonus(), before - 2);
    assert!(t.usable(&h, c));
    assert!(t.description(&b.guide).contains("Chill"));
    tree.edit("play/loot/tonics.json", |v| v[1]["treats"] = json!(3));
    assert!(
        termyra_content::load_play(&tree.0, d)
            .unwrap_err()
            .contains("invalid tonic")
    );
}
