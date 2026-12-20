//! Export arranged positions through the production projection for preview builds.
use engine::{adventure::*, combat::*, creation::Draft, encounter::Encounter, resolution::Stream};
use std::collections::BTreeMap;
use termyra_server::characters::play::project;
fn main() {
    let creation = game_content::load("content").unwrap();
    let data = creation.data();
    let book = game_content::load_play("content", data).unwrap();
    let mut scenes = BTreeMap::new();
    for (key, id, lead, family) in [
        ("combat", "mage", "moth", "crypt"),
        ("boss", "mage", "widow", "crypt"),
        ("four", "mage", "widow", "crypt"),
        ("split", "ranger", "rat", "mine"),
        ("borer", "warrior", "borer", "mine"),
        ("chief", "paladin", "chief", "warren"),
    ] {
        let class = book.classes.iter().find(|c| c.id == id).unwrap();
        let p = data
            .review(Draft {
                name: "Sable".into(),
                pronouns: None,
                build: data.recommend("human", id, None).unwrap(),
            })
            .unwrap();
        let hero = Hero::initialize(p.actor(), p.grants(), 1, class, &book.gear).unwrap();
        let (mut g, offer) = (0..100)
            .find_map(|seed| {
                let g = Game::new(
                    book.release.starting_location.clone(),
                    hero.clone(),
                    seed,
                    &book,
                );
                let n = g
                    .board()?
                    .iter()
                    .find(|o| o.spec.family == family && o.spec.threat == 3)?
                    .id;
                Some((g, n))
            })
            .unwrap();
        g.pack = vec!["rowan".into(), "brine".into()];
        g.apply(&book, Command::Depart(offer)).unwrap();
        let Context::Dungeon(r) = &mut g.context else {
            panic!()
        };
        r.spec.threat = 3;
        let e = book.enemies.iter().find(|e| e.id == lead).unwrap();
        let boss = lead == r.spec.boss(&book).unwrap();
        let mut b = (0..100)
            .find_map(|seed| {
                let mut h = g.hero.clone();
                let b = Encounter::begin(1, 0, e, 3, boss, &mut h, &book, &mut Stream::new(seed))
                    .unwrap();
                (b.foes.len() == 3 && h.hp > 0).then_some(b)
            })
            .unwrap();
        b.round = 2;
        if key == "combat" {
            b.foes[2].hp = 3;
            b.foes[1].hp = 4;
            b.foes[1].intent = Intent::Crush;
            b.foes[2].intent = Intent::Mend;
            b.foes[2].target = 2;
            b.log.extend([
                Record(1, 1, 0, Fact::Hit(14, 2, 11, false, 2)),
                Record(1, 2, 0, Fact::Intent(Intent::Crush)),
                Record(2, 3, 2, Fact::Intent(Intent::Mend)),
                Record(2, 0, 0, Fact::Ready),
            ]);
        }
        if key == "boss" {
            b.foes[0].intent = Intent::Toll
        }
        if key == "four" {
            let mut echo = b.foes[1].clone();
            echo.id = 4;
            echo.kind = "echo".into();
            echo.hp = 3;
            echo.intent = Intent::Prepare;
            echo.ready = 3;
            b.foes[0].delayed = Some(3);
            echo.target = 0;
            echo.dex = 8;
            echo.effects = Default::default();
            b.foes.push(echo);
        }
        b.sequence = b.log.len() as u64;
        r.position = 1;
        r.rooms[1].visited = true;
        r.rooms[1].enemy = Some(lead.into());
        r.encounter = Some(Box::new(b));
        g.hero.hp = g.hero.max_hp - 2;
        if id == "mage" {
            g.hero.points = 2
        }
        let s = project(&book, &g, 2, &[], false).unwrap();
        assert!(s.valid());
        scenes.insert(key, s);
    }
    println!("{}", serde_json::to_string(&scenes).unwrap())
}
