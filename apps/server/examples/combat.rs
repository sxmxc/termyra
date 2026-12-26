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
                let g = Game::new(hero.clone(), seed, &book);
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
        let engine::adventure::Destination::Generated(offer) = &mut r.spec else {
            unreachable!()
        };
        offer.threat = 3;
        let e = book.enemies.iter().find(|e| e.id == lead).unwrap();
        let boss = lead == r.spec.boss(&book).unwrap();
        let mut b = (0..100)
            .find_map(|seed| {
                let mut h = g.hero.clone();
                let b = Encounter::begin(
                    1,
                    0,
                    e,
                    if boss { 3 } else { 4 },
                    &mut h,
                    &book,
                    &mut Stream::new(seed),
                )
                .unwrap();
                (b.foes.len() == 3 && h.hp > 0 && (key != "combat" || b.foes[1].kind == "sentry"))
                    .then_some(b)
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
        r.place_group(&book, 1, lead).unwrap();
        r.engaged = Some(r.groups.len() - 1);
        r.groups.last_mut().unwrap().members.clear();
        r.encounter = Some(Box::new(b));
        g.hero.hp = g.hero.max_hp - 2;
        if id == "mage" {
            g.hero.points = 2
        }
        let s = project(&book, &g, 2, &[], false).unwrap();
        assert!(s.valid());
        scenes.insert(key, s);
    }
    // Select generated first contacts. Only progression and deployment are arranged.
    for (key, xp, size) in [
        ("fight-01", 0, 1),
        ("fight-cover", 970, 2),
        ("fight-elite", 2070, 1),
        ("fight-company", 3220, 4),
    ] {
        let class = book.classes.iter().find(|c| c.id == "mage").unwrap();
        let (actor, grants) = data
            .resolve(&data.recommend("human", "mage", None).unwrap())
            .unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
        let scene = (1..=1000)
            .find_map(|seed| {
                let mut g = Game::new(hero.clone(), seed, &book);
                g.initialize_company(&book, engine::CharacterId(1.try_into().unwrap()))
                    .unwrap();
                g.initialize_inventory(
                    &book,
                    &grants.iter().map(|v| v.item.clone()).collect::<Vec<_>>(),
                )
                .unwrap();
                g.gold = 50;
                for _ in 1..size {
                    let t = g.company.as_ref().unwrap();
                    g.apply(
                        &book,
                        Command::Company(CompanyAction::Hire(
                            t.candidates[0].key(),
                            t.fee(&book).unwrap(),
                        )),
                    )
                    .unwrap();
                }
                if xp > 0 {
                    let mut ids = vec![0];
                    g.xp = xp;
                    for m in &mut g.company.as_mut().unwrap().members {
                        m.xp = xp;
                        ids.push(m.key())
                    }
                    for id in ids {
                        for lv in 2..=6 {
                            g.apply(
                                &book,
                                Command::Company(CompanyAction::Advance(
                                    id,
                                    if lv == 6 {
                                        book.progression.earned(xp)
                                    } else {
                                        lv
                                    },
                                    Default::default(),
                                )),
                            )
                            .unwrap();
                        }
                    }
                    g.apply(&book, Command::Rest).unwrap();
                    // Issue a fresh board at the developed level.
                    g.apply(&book, Command::Depart(0)).unwrap();
                    let Context::Dungeon(r) = &g.context else {
                        unreachable!()
                    };
                    let dir = r
                        .passages(0)
                        .into_iter()
                        .find(|l| {
                            r.can_walk(l.dir)
                                && r.rooms.iter().any(|room| {
                                    room.at == r.rooms[0].at.step(l.dir)
                                        && r.groups
                                            .iter()
                                            .all(|g| r.rooms[g.location].at != room.at)
                                })
                        })?
                        .dir;
                    g.apply(&book, Command::Walk(dir)).ok()?;
                    g.apply(&book, Command::Abandon).ok()?;
                }
                let id = if xp == 0 {
                    g.board()?.get(1)?.id
                } else {
                    g.board()?.last()?.id
                };
                g.apply(&book, Command::Depart(id)).unwrap();
                let Context::Dungeon(r) = &g.context else {
                    unreachable!()
                };
                for link in r.passages(0) {
                    let mut contact = g.clone();
                    if contact.apply(&book, Command::Walk(link.dir)).is_err() {
                        continue;
                    }
                    let Context::Dungeon(run) = &contact.context else {
                        unreachable!()
                    };
                    let Some(b) = &run.encounter else { continue };
                    let lead = book.enemies.iter().find(|e| e.id == b.foes[0].kind)?;
                    let selected = match key {
                        "fight-01" => b.foes.len() == 1 && contact.hero.hp > 0,
                        "fight-cover" => b.foes[0].intent == Intent::Cover && b.foes[0].target != 0,
                        "fight-elite" => lead.rank == Rank::Elite && b.foes[0].variant.is_some(),
                        _ => {
                            b.foes.len() >= 3
                                && b.foes
                                    .iter()
                                    .any(|f| f.intent.channel() || f.intent.heavy())
                        }
                    };
                    if selected {
                        let scene = project(&book, &contact, 2, &[], false).unwrap();
                        assert!(scene.valid());
                        return Some(scene);
                    }
                }
                None
            })
            .unwrap_or_else(|| panic!("no {key} contact"));
        scenes.insert(key, scene);
    }
    println!("{}", serde_json::to_string(&scenes).unwrap())
}
