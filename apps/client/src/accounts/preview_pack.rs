use super::*;
use play::{
    ScreenMode,
    pack::{Dialog::*, Pack},
};
use protocol::inventory::Bag;
pub(super) fn fixture(n: usize) -> Form {
    let (base, equipped, secured, rescue, sheet): (
        Bag,
        Bag,
        Bag,
        Bag,
        protocol::inspection::Report,
    ) = serde_json::from_str(include_str!("../../../../tests/support/inventory.json")).unwrap();
    let mut f = preview::fixture(if n == 18 {
        "fight-02"
    } else if matches!(n, 20 | 21) {
        "tavern"
    } else {
        "exploration"
    });
    let roster = f.roster.as_mut().unwrap();
    let row = &mut roster.page.rows[0];
    row.name = "Mira Vale".into();
    row.class = Some("Warrior".into());
    let roster::Mode::Play(p) = &mut roster.mode else {
        unreachable!()
    };
    let mut u = Pack::new(match n {
        6 | 17 => equipped,
        20 => secured,
        21 => rescue,
        _ => base,
    });
    p.scene.hp = if n == 21 { 1 } else { 8 };
    p.scene.max_hp = sheet.combat.as_ref().unwrap().max_hp as u16;
    p.scene.capacity = 3;
    p.scene.points = 0;
    p.scene.resource = "Rage".into();
    if !matches!(n, 20 | 21) {
        u.rows[0] = u
            .list()
            .iter()
            .position(|r| r.is_some_and(|r| r.name == "Gravebound Blade"))
            .expect("preview blade");
    }
    match n {
        1 | 24 => {
            u.tab = 6;
        }
        3 | 18 => {
            u.dialog = Some(Actions);
            if n == 18 {
                u.data.combat = true;
                u.data.exit = false;
                p.battle.popup = None
            }
        }
        4 => u.dialog = Some(Inspect),
        5 => u.dialog = Some(Compare),
        6 => u.message = "Gravebound Blade equipped. Still at risk.".into(),
        7 => u.tab = 5,
        8 | 9 | 23 => {
            u.tab = 1;
            u.rows[1] = match n {
                8 => 3,
                9 => 5,
                _ => 6,
            };
            u.dialog = Some(Compare)
        }
        10 | 11 => {
            u.tab = 2;
            u.rows[2] = 0;
            if n == 11 {
                u.dialog = Some(Use)
            }
        }
        12 | 13 => {
            u.tab = 3;
            if n == 13 {
                u.dialog = Some(Drop);
                u.quantity = 2
            }
        }
        14 => {
            u.tab = 4;
            u.dialog = Some(Inspect)
        }
        15 => {
            u.tab = 6;
            u.rows[6] = 1;
            u.dialog = Some(Full)
        }
        16 => u.resolve("inspect blade"),
        17 => {
            let mut l = inspection::Live::new(sheet);
            l.rows[0] = 2;
            roster.live = Some(Box::new(l))
        }
        19 => u.dialog = Some(Extract),
        20 | 21 => u.dialog = Some(Receipt),
        22 => {
            u.tab = 3;
            u.data.rows.retain(|r| r.category != 3);
            u.data.load -= 8
        }
        _ => {}
    }
    p.pack = Some(u);
    p.mode = ScreenMode::Inventory;
    if n == 24 {
        for c in ":take gravebound blade".chars() {
            p.input(KeyCode::Char(c));
        }
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::{inventory::InventoryAction as Op, play::Move, roster::CharacterCommand};
    #[test]
    fn use_selects_one_stack_and_obeys_its_timing() {
        use KeyCode::*;
        let mut form = fixture(11);
        let ui = form.play_mut().unwrap().pack.as_mut().unwrap();
        ui.input(Esc);
        ui.resolve("use 2 rowan");
        assert!(ui.dialog.is_none());
        ui.resolve("use rowan");
        assert!(matches!(ui.dialog, Some(Choose)));
        ui.input(Down);
        ui.input(Enter);
        assert!(matches!(ui.dialog, Some(Use)));
        let stack = ui.selected().unwrap();
        assert!(stack.risk > 0);
        let key = stack.key;
        ui.data.combat = true;
        ui.data.spent = true;
        let index = ui.data.rows.iter().position(|row| row.key == key).unwrap();
        ui.data.rows[index].quick_use = true;
        assert!(ui.input(Enter).is_none());
        ui.data.rows[index].quick_use = false;
        ui.input(Char('u'));
        assert!(matches!(ui.input(Enter), Some(Move::Inventory(Op::Use(k, None))) if k == key));
    }

    #[test]
    fn inspection_and_confirmations() {
        use KeyCode::*;
        for (n, expected) in [
            (5, Some(Op::Equip(100, false))),
            (8, Some(Op::Equip(101, false))),
            (9, None),
            (13, Some(Op::Drop(106, 2))),
            (15, None),
            (23, Some(Op::Equip(104, false))),
        ] {
            let mut form = fixture(n);
            let play = form.play_mut().unwrap();
            let action = match play.input(Enter) {
                Some(CharacterCommand::Play {
                    action: Some(Move::Inventory(op)),
                    ..
                }) => Some(op),
                None => None,
                _ => panic!("unexpected inventory operation"),
            };
            assert_eq!(action, expected, "scene {n}");
        }
        let mut cache = fixture(24);
        let p = cache.play_mut().unwrap();
        assert!(p.typing());
        assert_eq!(p.prompt.line(), "take gravebound blade");
        p.input(Enter);
        assert!(matches!(p.pack.as_ref().unwrap().dialog, Some(Take)));
        assert!(matches!(
            p.input(Enter),
            Some(CharacterCommand::Play {
                action: Some(Move::Inventory(Op::Collect(109, 1))),
                ..
            })
        ));
        for key in [Esc, Char(':'), Up] {
            p.input(key);
        }
        assert_eq!(p.prompt.line(), "take gravebound blade");
        p.input(Esc);
        for c in ":take gra".chars() {
            p.input(Char(c));
        }
        p.input(Tab);
        assert_eq!(p.prompt.line(), "take gravebound blade");
        let mut form = fixture(2);
        let p = form.play_mut().unwrap();
        for k in [Char('c'), Esc, Right, Right, Left, Left] {
            assert!(p.input(k).is_none())
        }
        let bag = p.pack.as_ref().unwrap();
        assert_eq!(bag.selected().unwrap().name, "Gravebound Blade");
        assert!(bag.dialog.is_none());
    }

    #[test]
    fn merchant_confirmation_and_typed_quantity() {
        use KeyCode::*;
        use protocol::inventory::{Quote, Shop, Trade};
        let mut form = fixture(20);
        let p = form.play_mut().unwrap();
        let u = p.pack.as_mut().unwrap();
        u.dialog = None;
        u.data.shop = Some(Shop {
            equipped: vec![],
            fitting: None,
            name: "Orla".into(),
            slots: 30,
            used: 0,
            upgrade: Some(20),
        });
        u.data.gold = 30;
        u.data.load = 2;
        u.data.rows.truncate(1);
        let r = &mut u.data.rows[0];
        r.name = "Rowan cordial".into();
        r.weight = 1;
        r.key = 0;
        r.quantity = 8;
        r.quote = Some(Quote {
            kind: Trade::Buy,
            unit: 6,
            favorite: false,
            deposit_limit: 0,
        });
        let mut sale = u.clone();
        sale.tab = 1;
        let row = &mut sale.data.rows[0];
        row.worn = None;
        row.quote.as_mut().unwrap().kind = Trade::Sell;
        for (key, kind) in [('s', Trade::Sell), ('d', Trade::Deposit)] {
            assert!(sale.input(Char(key)).is_none());
            assert!(matches!(sale.dialog,Some(Exchange(k)) if k==kind));
            sale.input(Esc);
        }
        sale.data.rows[0].quote.as_mut().unwrap().favorite = true;
        for key in ['s', 'd'] {
            assert!(sale.input(Char(key)).is_none());
            assert!(sale.dialog.is_none());
        }
        for c in ":buy 2 rowan".chars() {
            assert!(p.input(Char(c)).is_none());
        }
        assert!(p.input(Enter).is_none());
        assert!(matches!(
            p.pack.as_ref().unwrap().dialog,
            Some(Exchange(Trade::Buy))
        ));
        for key in [Esc, Enter, Down, Enter, Right] {
            assert!(p.input(key).is_none())
        }
        assert!(matches!(
            p.input(Enter),
            Some(CharacterCommand::Play {
                action: Some(Move::Inventory(Op::Trade(Trade::Buy, 0, 2, 6))),
                ..
            })
        ));
    }
}
