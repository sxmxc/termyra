use engine::{
    Rank,
    content::Registry,
    creation::{Draft, Invalid},
    name_key,
};
use std::collections::BTreeSet;
const SOURCE: &str = "content/creation-v1.json";
const DATA: &[u8] = include_bytes!("../../../content/creation-v1.json");
fn load() -> Registry {
    Registry::parse(SOURCE, DATA).unwrap()
}
#[test]
fn all_recommendations_and_combinations() {
    let r = load();
    let d = r.data();
    assert_eq!((d.skills.len(), d.specializations.len()), (19, 27));
    let (mut pairs, mut triples) = (0, 0);
    for race in &d.races {
        for draw in 0..(race.names.len() * race.surnames.len()) {
            assert!(name_key(&r.suggest(&race.id, draw as u64).unwrap()).is_ok());
        }
        for class in &d.classes {
            let name = r.suggest(&race.id, 42).unwrap();
            let quick = r.recommend(&race.id, &class.id, None).unwrap();
            assert_eq!(quick.allocation.remaining(), Ok(0));
            let draft = Draft {
                name,
                pronouns: None,
                build: quick,
            };
            let a = r.review(draft.clone()).unwrap();
            assert_eq!(a.level(), 1);
            assert_eq!(a, r.review(draft.clone()).unwrap());
            pairs += 1;
            for background in &d.backgrounds {
                let mut build = r
                    .recommend(&race.id, &class.id, Some(&background.id))
                    .unwrap();
                for package in &class.packages {
                    build.package = package.clone();
                    let player = r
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
                        race.trained.len() + usize::from(race.extra) + class.trained.len() + 3
                    );
                    assert_eq!(
                        player.grants().len(),
                        background.possessions.len()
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
    assert_eq!((pairs, triples), (72, 864));
}
#[test]
fn invalid_data() {
    let original: serde_json::Value = serde_json::from_slice(DATA).unwrap();
    for (field, bad) in [
        ("/version", serde_json::json!(2)),
        ("/classes/0/id", serde_json::json!("rogue")),
        ("/classes/0/packages/0", serde_json::json!("missing")),
        ("/items/0/requires", serde_json::json!("arcane")),
        ("/classes/0/recommended/purchased/0", serde_json::json!(16)),
        ("/races/0/names/0", serde_json::json!("GM")),
    ] {
        let mut copy = original.clone();
        *copy.pointer_mut(field).unwrap() = bad;
        assert!(
            Registry::parse(SOURCE, &serde_json::to_vec(&copy).unwrap())
                .unwrap_err()
                .contains(SOURCE),
            "{field}"
        );
    }
}
#[test]
fn reject_invalid_customization() {
    let r = load();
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
