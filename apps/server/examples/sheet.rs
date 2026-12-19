//! Export the same private projection consumed by both preview targets.
use engine::{CharacterId, adventure::*, combat::*, creation::Draft};
use termyra_server::characters::{Inspection, Status, play::report};
fn main() {
    let catalog = game_content::load("content").unwrap();
    let d = catalog.data();
    let book = game_content::load_play("content", d).unwrap();
    let mut examples = std::collections::BTreeMap::new();
    for (label, id) in [
        ("sheet", "warlock"),
        ("martial", "warrior"),
        ("caster", "mage"),
    ] {
        let class = book.classes.iter().find(|c| c.id == id).unwrap();
        let mut build = d.recommend("tiefling", id, None).unwrap();
        if id == "warlock" {
            build.skills = vec!["intimidation".into()];
            build.traits.push("iron_memory".into());
        }
        let (actor, grants) = d.resolve(&build).unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
        let draft = Draft {
            name: if id == "warlock" {
                "Azra Oathscar"
            } else {
                "Alexandra Winterthorn"
            }
            .into(),
            pronouns: Some("they/them".into()),
            build,
        };
        d.review(draft.clone()).unwrap();
        let s = Inspection {
            id: CharacterId(1.try_into().unwrap()),
            status: Status::Active,
            draft,
            level: 1,
            actor,
            inventory: grants.iter().map(|g| g.item.clone()).collect(),
            grants,
            release: None,
            current_release: true,
        };
        let mut game = Game::new(book.release.starting_location.clone(), hero, 13, &book);
        game.gold = 24;
        game.pack.push("rowan".into());
        if id == "warlock" {
            examples.insert("rested", report(&s, Some(d), &book, Some(&game)).unwrap());
        }
        game.apply(&book, Command::Depart(3)).unwrap();
        if let Context::Dungeon(r) = &mut game.context {
            r.gold = 3;
        }
        game.hero.hp = 6;
        game.hero.points = u8::from(id == "warlock");
        examples.insert(label, report(&s, Some(d), &book, Some(&game)).unwrap());
        if id == "warlock" {
            let Context::Dungeon(r) = &mut game.context else {
                panic!()
            };
            let enemy = book.enemies.iter().find(|e| e.id == "moth").unwrap();
            let mut b = engine::encounter::Encounter::begin(
                1,
                0,
                enemy,
                1,
                false,
                &mut game.hero,
                &book,
                &mut engine::resolution::Stream::new(4),
            )
            .unwrap();
            b.effects.0 = vec![(Condition::Burn, 2)];
            r.encounter = Some(Box::new(b));
            game.hero.hp = 3;
            game.hero.points = 0;
            examples.insert("depleted", report(&s, Some(d), &book, Some(&game)).unwrap());
            let mut legacy = s;
            legacy.grants.clear();
            legacy.inventory.clear();
            examples.insert("legacy", report(&legacy, None, &book, None).unwrap());
        }
    }
    assert!(examples.values().all(|r| r.valid()));
    println!("{}", serde_json::to_string(&examples).unwrap());
}
