//! Export the same private projection consumed by both preview targets.
use game_rules::{CharacterId, adventure::*, combat::*, creation::Draft};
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
        let hero = Hero::initialize(&actor, &grants, 1, class, &book).unwrap();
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
        };
        let mut game = Game::new(hero, 13, &book);
        game.initialize_inventory(&book, &s.inventory).unwrap();
        game.gold = 24;
        game.inventory.grant(&book, "rowan", 1, false).unwrap();
        if id == "warlock" {
            let mut sick = game.clone();
            sick.hero.health.condition = Some((1, -1));
            examples.insert("fever", report(&s, d, &book, Some(&sick)).unwrap());
            examples.insert("rested", report(&s, d, &book, Some(&game)).unwrap());
        }
        game.apply(&book, Command::Depart(3)).unwrap();
        if let Context::Dungeon(r) = &mut game.context {
            r.gold = 3;
        }
        game.hero.hp = 6;
        game.hero.points = u8::from(id == "warlock");
        examples.insert(label, report(&s, d, &book, Some(&game)).unwrap());
        if id == "warlock" {
            let Context::Dungeon(r) = &mut game.context else {
                panic!()
            };
            let enemy = book.enemies.iter().find(|e| e.id == "moth").unwrap();
            let mut b = game_rules::encounter::Encounter::begin(
                1,
                0,
                enemy,
                1,
                &mut game.hero,
                &book,
                &mut game_rules::resolution::Stream::new(4),
            )
            .unwrap();
            b.effects = Default::default();
            b.effects.set(game_rules::combat::Condition::Burn, 2);
            r.encounter = Some(Box::new(b));
            game.hero.hp = 3;
            game.hero.points = 0;
            examples.insert("depleted", report(&s, d, &book, Some(&game)).unwrap());
        }
    }
    assert!(examples.values().all(|r| r.valid()));
    println!("{}", serde_json::to_string(&examples).unwrap());
}
