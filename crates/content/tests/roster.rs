use game_rules::{
    Rank,
    creation::{Draft, Invalid},
    name_key,
};
use std::collections::BTreeSet;
const ROOT: &str = "../../content";
fn load() -> termyra_content::Registry {
    termyra_content::load(ROOT).unwrap()
}
#[test]
fn all_recommendations_and_combinations() {
    let registry = load();
    let d = registry.data();
    assert!(d.skills.len() >= 19 && d.specializations.len() >= 27);
    let (mut pairs, mut triples) = (0, 0);
    for race in &d.races {
        let pool = d.names.iter().find(|n| n.id == race.name_pool).unwrap();
        let mut distinct = BTreeSet::new();
        for draw in 0..(pool.given_names.len() * pool.surnames.len()) {
            assert!(distinct.insert(name_key(&d.suggest(&race.id, draw as u64).unwrap()).unwrap()));
        }
        for class in &d.classes {
            let name = d.suggest(&race.id, 42).unwrap();
            let quick = d.recommend(&race.id, &class.id, None).unwrap();
            assert_eq!(quick.allocation.remaining(), Ok(0));
            let draft = Draft {
                name,
                pronouns: None,
                build: quick,
            };
            let a = d.review(draft.clone()).unwrap();
            assert_eq!(a.level(), 1);
            assert_eq!(a, d.review(draft.clone()).unwrap());
            pairs += 1;
            for background in &d.backgrounds {
                let mut build = d
                    .recommend(&race.id, &class.id, Some(&background.id))
                    .unwrap();
                for package in &class.starting_packages {
                    build.package = package.clone();
                    let player = d
                        .review(Draft {
                            build: build.clone(),
                            ..draft.clone()
                        })
                        .unwrap();
                    assert!(
                        player
                            .actor()
                            .attributes
                            .iter()
                            .all(|v| (8..=17).contains(v))
                    );
                    let training = &player.actor().training;
                    assert!(training.iter().all(|g| g.rank == Rank::Trained));
                    assert_eq!(
                        training.len(),
                        training
                            .iter()
                            .map(|g| &g.skill)
                            .collect::<BTreeSet<_>>()
                            .len()
                    );
                    assert_eq!(
                        training.len(),
                        race.trained_skills.len()
                            + usize::from(race.additional_trained_skill_choices)
                            + class.trained_skills.len()
                            + 3
                    );
                    assert_eq!(
                        player.grants().len(),
                        background.starting_possessions.len()
                            + d.packages
                                .iter()
                                .find(|k| k.id == *package)
                                .unwrap()
                                .items
                                .len()
                    );
                }
                triples += 1;
            }
        }
    }
    assert_eq!(pairs, d.races.len() * d.classes.len());
    assert_eq!(triples, pairs * d.backgrounds.len());
    assert!(pairs >= 72 && triples >= 864);
}
#[test]
fn reject_invalid_customization() {
    let registry = load();
    let r = registry.data();
    let mut draft = Draft {
        name: "Lyn".into(),
        pronouns: Some("she/her".into()),
        build: r.recommend("human", "warrior", Some("soldier")).unwrap(),
    };
    draft.build.traits = vec!["restless".into(), "deep_sleeper".into()];
    assert_eq!(r.review(draft.clone()), Err(Invalid::Conflict));
    draft.build.traits.pop();
    assert!(r.review(draft.clone()).is_ok());
    draft.build.skills[0] = "athletics".into();
    assert_eq!(r.review(draft.clone()), Err(Invalid::Skills));
    draft.build = r.recommend("elf", "mage", None).unwrap();
    draft.build.package = "warrior_sword".into();
    assert_eq!(r.review(draft), Err(Invalid::Package));
}

#[test]
fn approved_roster_is_present_even_after_extensions() {
    let registry = load();
    let d = registry.data();
    for id in [
        "human", "elf", "dwarf", "halfling", "orc", "gnome", "goblin", "tiefling",
    ] {
        assert!(d.races.iter().any(|r| r.id == id), "missing race {id}");
    }
    for id in [
        "soldier",
        "criminal",
        "scholar",
        "merchant",
        "hermit",
        "noble",
        "sailor",
        "gravekeeper",
        "hunter",
        "artisan",
        "acolyte",
        "charlatan",
    ] {
        assert!(
            d.backgrounds.iter().any(|b| b.id == id),
            "missing background {id}"
        );
    }
    for (id, mut paths) in [
        ("warrior", ["guardian", "berserker", "duelist"]),
        ("rogue", ["assassin", "thief", "trickster"]),
        ("ranger", ["hunter", "marksman", "beastmaster"]),
        ("mage", ["elementalist", "illusionist", "battlemage"]),
        ("cleric", ["life", "judgment", "death"]),
        ("paladin", ["devotion", "vengeance", "conquest"]),
        ("druid", ["shapeshifter", "stormcaller", "warden"]),
        ("warlock", ["infernal", "eldritch", "necromancer"]),
        ("bard", ["lorekeeper", "troubadour", "bladesinger"]),
    ] {
        let class = d
            .classes
            .iter()
            .find(|c| c.id == id)
            .unwrap_or_else(|| panic!("missing class {id}"));
        let mut actual = class.specializations.clone();
        actual.sort();
        paths.sort();
        assert_eq!(actual, paths, "{id}");
    }
}
