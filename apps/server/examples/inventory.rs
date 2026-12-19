//! Export production comparisons for the shared preview fixtures.
use engine::{CharacterId, adventure::*, combat::*, creation::Draft};
use termyra_server::characters::{
    Inspection, Status,
    play::{bag, report},
};
fn main() {
    let content = game_content::load("content").unwrap();
    let d = content.data();
    let b = game_content::load_play("content", d).unwrap();
    let build = d.recommend("human", "warrior", None).unwrap();
    let (actor, grants) = d.resolve(&build).unwrap();
    let class = b.classes.iter().find(|c| c.id == "warrior").unwrap();
    let h = Hero::initialize(&actor, &grants, 1, class, &b.gear).unwrap();
    let mut g = Game::new(b.release.starting_location.clone(), h, 13, &b);
    g.gold = 24;
    g.hero.hp = 8;
    let ids = ["sword", "round_shield"].map(str::to_string);
    g.initialize_inventory(&b, &ids, &actor).unwrap();
    g.pack = vec!["rowan".into(), "brine".into()];
    g.apply(&b, Command::Depart(0)).unwrap();
    g.pack.push("rowan".into());
    if let Context::Dungeon(r) = &mut g.context {
        r.gold = 14;
        r.rooms[1].visited = true;
        r.keys.push(Key::Brass)
    }
    let i = g.inventory.as_mut().unwrap();
    for (j, item) in [
        "graveblade",
        "warhammer",
        "dirk",
        "longbow",
        "mail_coat",
        "ring",
        "iron",
        "wax",
        "silver",
        "graveblade",
        "mail_coat",
        "ring",
    ]
    .iter()
    .enumerate()
    {
        i.stacks.push(Stack {
            roll: None,
            key: 100 + j as u32,
            item: item.to_string(),
            count: if *item == "iron" { 3 } else { 1 },
            found: true,
            worn: None,
            room: (j >= 9).then_some(0),
        })
    }
    let mut maximum = 0;
    let mut export = |game: &Game| {
        let mut data = bag(game, &b, "1", 0, false).unwrap();
        let mut page = data.clone();
        loop {
            assert!(page.valid());
            eprintln!("{} rows", page.rows.len());
            maximum = maximum.max(measure(page));
            if !data.more {
                break;
            }
            page = bag(game, &b, "1", data.rows.len(), false).unwrap();
            data.more = page.more;
            data.rows.extend_from_slice(&page.rows);
        }
        data
    };
    let base = export(&g);
    g.apply(&b, Command::Inventory(InventoryAction::Equip(100, false)))
        .unwrap();
    let equipped = export(&g);
    let s = Inspection {
        id: CharacterId(1.try_into().unwrap()),
        status: Status::Active,
        draft: Draft {
            name: "Mira Vale".into(),
            pronouns: None,
            build,
        },
        level: 1,
        actor,
        inventory: ids.to_vec(),
        grants,
        release: None,
        current_release: true,
    };
    let sheet = report(&s, Some(d), &b, Some(&g)).unwrap();
    // An earlier, secured copy must never inherit the found blade's effect.
    let mut duplicate = g.clone();
    let inv = duplicate.inventory.as_mut().unwrap();
    let mut spare = inv.worn(Slot::Main).unwrap().clone();
    spare.key = 300;
    spare.found = false;
    spare.worn = None;
    inv.stacks.insert(0, spare);
    for key in [100, 300] {
        if key == 300 {
            duplicate
                .apply(&b, Command::Inventory(InventoryAction::Equip(key, false)))
                .unwrap();
        }
        let resumed: Game =
            serde_json::from_slice(&serde_json::to_vec(&duplicate).unwrap()).unwrap();
        let inspected = report(&s, Some(d), &b, Some(&resumed)).unwrap();
        let blades: Vec<_> = inspected
            .items
            .iter()
            .filter(|i| i.0 == "Gravebound Blade")
            .collect();
        assert_eq!(blades.len(), 2);
        for blade in blades {
            assert_eq!(blade.4.is_some(), blade.1.contains(&format!("#{key} ")));
        }
    }
    duplicate
        .apply(&b, Command::Inventory(InventoryAction::Drop(100, 1)))
        .unwrap();
    let mut resumed: Game =
        serde_json::from_slice(&serde_json::to_vec(&duplicate).unwrap()).unwrap();
    resumed.apply(&b, Command::Extract).unwrap();
    let inventory = resumed.inventory.as_ref().unwrap();
    assert_eq!(inventory.worn(Slot::Main).unwrap().key, 300);
    assert!(!inventory.stacks.iter().any(|stack| stack.key == 100));
    let settled = report(&s, Some(d), &b, Some(&resumed)).unwrap();
    let blades: Vec<_> = settled
        .items
        .iter()
        .filter(|i| i.0 == "Gravebound Blade")
        .collect();
    assert_eq!(blades.len(), 1);
    assert!(blades[0].1.contains("#300 ") && blades[0].4.is_some());
    let mut loss = g.clone();
    loss.hero.hp = 0;
    while matches!(loss.context, Context::Dungeon(_)) {
        loss.apply(&b, Command::DeathSave).unwrap();
    }
    if matches!(loss.context, Context::Fallen) {
        loss.revive(&b).unwrap()
    }
    g.apply(&b, Command::Extract).unwrap();
    let result = (base, equipped, export(&g), export(&loss), sheet);
    // Fill every available weight unit with independent accessories.
    let mut crowded = g.clone();
    crowded.pack.clear();
    let limit = crowded.capacity();
    let inv = crowded.inventory.as_mut().unwrap();
    let receipts = inv.receipt.as_ref().unwrap().finds.len();
    inv.stacks = (1..=limit)
        .map(|n| Stack {
            roll: None,
            key: u32::from(n),
            item: "ring".into(),
            count: 1,
            found: false,
            worn: None,
            room: None,
        })
        .collect();
    inv.apply(&b, &mut crowded.hero).unwrap();
    let full = export(&crowded);
    assert_eq!(full.load, full.capacity);
    assert_eq!(full.rows.len(), usize::from(limit) + receipts);
    eprintln!("{limit} rings and {receipts} receipts");

    let mut long = bag(&crowded, &b, "9223372036854775807", 0, false).unwrap();
    long.rows.truncate(5);
    for row in &mut long.rows {
        row.name = "R".repeat(48);
        row.description = "D".repeat(120);
    }
    let long_bytes = measure(long);
    eprintln!("Largest sampled envelope {maximum}, extended labels {long_bytes}");
    println!("{}", serde_json::to_string(&result).unwrap())
}

fn measure(page: protocol::inventory::Bag) -> usize {
    let bytes = serde_json::to_vec(&protocol::roster::CharacterReply::Bag {
        request: u32::MAX,
        data: Box::new(page),
    })
    .unwrap()
    .len();
    assert!(bytes <= protocol::LIMIT, "{bytes} byte inventory reply");
    bytes
}
