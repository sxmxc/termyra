//! Shared, service-free controller states over realm-exported projections.
use super::*;
use play::{
    ScreenMode,
    battle::{Panel, Popup},
    company::CompanyUi,
    pack::{Dialog, Pack},
};
use protocol::play::Skill;
use serde_json::Value;
pub(super) fn fixture(n: u8) -> Form {
    use KeyCode::*;
    let data: Value =
        serde_json::from_str(include_str!("../../../../tests/support/company.json")).unwrap();
    let mut f = preview::fixture("tavern");
    let roster = f.roster.as_mut().unwrap();
    let row = &mut roster.page.rows[0];
    row.name = "Rowan Vale".into();
    row.class = Some("Warrior".into());
    let roster::Mode::Play(p) = &mut roster.mode else {
        unreachable!()
    };
    let state = match n {
        1..=4 | 39 => "solo",
        5 => "home1",
        6 => "home3",
        7..=15 | 38 => "home4",
        16 | 17 | 55 => "entry",
        56 => "trap",
        18 | 19 | 35 => "battle",
        20 | 21 => "heal",
        22 | 23 => "down",
        24 => "aid",
        25 => "victory",
        26 => "victory",
        27 => "return",
        28 | 29 | 34 => "settled",
        30 => "level",
        31..=33 => "trade",
        36 => "rescue",
        37 => "memorial",
        40 => "assist",
        41..=45 => "mythic",
        46 => "return",
        47 => "witness",
        48 | 53 => "danger",
        49 | 54 => "obstacle",
        50 | 51 => "rescue_site",
        52 => "field_return",
        _ => unreachable!(),
    };
    p.scene = serde_json::from_value(data[state].clone()).unwrap();
    p.identify_player(&row.name);
    p.reveal = 3;
    row.level = Some(p.scene.level);
    if n == 55 {
        let mut pack = Pack::new(serde_json::from_value(data["treatment"].clone()).unwrap());
        pack.resolve("drink pearl brine");
        pack.input(Right);
        p.mode = ScreenMode::Inventory;
        p.pack = Some(pack);
    }
    if matches!(n, 50..=52) {
        let mut pack = Pack::new(
            serde_json::from_value(data[if n == 52 { "field_record" } else { "finds" }].clone())
                .unwrap(),
        );
        if n != 52 {
            pack.rows[0] = pack
                .list()
                .iter()
                .position(|r| r.is_some_and(|row| data["find_key"] == row.key))
                .unwrap();
        }
        pack.dialog = Some(match n {
            50 => Dialog::Inspect,
            51 => Dialog::Compare,
            _ => Dialog::Journal,
        });
        p.mode = ScreenMode::Inventory;
        p.pack = Some(pack);
    }
    if n == 43 {
        let mut ui = CompanyUi::new(
            serde_json::from_value(data["catchup"].clone()).unwrap(),
            None,
        );
        ui.recruits = false;
        p.mode = ScreenMode::Inventory;
        p.company = Some(ui);
    }
    if n == 44 {
        let mut pack = Pack::new(serde_json::from_value(data["harness"].clone()).unwrap());
        pack.rows[0] = pack
            .list()
            .iter()
            .position(|r| r.is_some_and(|r| r.name == "Derrick Harness"))
            .unwrap();
        pack.dialog = Some(Dialog::Compare);
        p.mode = ScreenMode::Inventory;
        p.pack = Some(pack)
    }
    if matches!(n, 2..=11 | 29 | 30 | 38) {
        let k = match n {
            2..=4 => "free",
            5 => "roster1",
            6 => "roster3",
            29 => "growth",
            30 => "paths",
            _ => "roster4",
        };
        let mut ui = CompanyUi::new(serde_json::from_value(data[k].clone()).unwrap(), None);
        ui.recruits = n <= 6;
        p.mode = ScreenMode::Inventory;
        p.company = Some(ui);
    }
    if matches!(n,12|13|26..=28|31..=34) {
        let key = match n {
            12 | 13 => "gear",
            26 => "loot",
            27 => "haul",
            31..=33 => "market",
            _ => "paid",
        };
        // The exported market is the assembled client view. Decode its
        // complete rows in bounded pages just like a connected session.
        let mut page = data[key].clone();
        let rows = page["rows"].take();
        let mut bag = None::<protocol::inventory::Bag>;
        for chunk in rows.as_array().unwrap().chunks(protocol::inventory::PAGE) {
            page["rows"] = Value::Array(chunk.to_vec());
            let next: protocol::inventory::Bag = serde_json::from_value(page.clone()).unwrap();
            if let Some(current) = &mut bag {
                current.rows.extend(next.rows);
            } else {
                bag = Some(next);
            }
        }
        let mut pack = Pack::new(bag.unwrap());
        match n {
            12 | 13 => {
                pack.rows[0] = pack
                    .list()
                    .iter()
                    .position(|r| r.is_some_and(|row| row.name == "Gravebound Blade"))
                    .unwrap();
                if n == 13 {
                    pack.dialog = Some(Dialog::Compare)
                }
            }
            26 => pack.tab = 6,
            27 => pack.dialog = Some(Dialog::Extract),
            28 => pack.dialog = Some(Dialog::Receipt),
            31 => {
                pack.rows[0] = pack
                    .list()
                    .iter()
                    .position(|r| r.is_some_and(|item| item.name == "Shortbow"))
                    .unwrap()
            }
            32 => pack.resolve("sell silver grave goods"),
            33 => pack.tab = 3,
            34 => pack.dialog = Some(Dialog::Journal),
            _ => {}
        }
        p.mode = ScreenMode::Inventory;
        p.pack = Some(pack)
    }
    let keys: &[KeyCode] = match n {
        4..=6 => &[Enter],
        8 => &[Char('x'), End, Enter],
        9 => &[Down],
        10 => &[Char('r')],
        53 | 54 => {
            let protocol::play::PlayState::Expedition { exploration: e, .. } = &p.scene.state
            else {
                unreachable!()
            };
            p.prompt.replace(format!(
                "force {}",
                e.objects[e.risks[0].slot as usize].name
            ));
            &[Enter]
        }
        14 => &[Char('b')],
        15 | 39 => &[Char('b'), Enter],
        17 => {
            p.prompt.replace("lead".into());
            &[Enter, Down]
        }
        19 => &[Char('1')],
        20 => &[Char('2'), Down, Down],
        23 => &[Char('h')],

        35 => {
            p.battle.panel = Panel::More;
            p.battle.row = 2;
            &[Enter]
        }
        45 => &[Char('b'), End],
        46 => {
            p.prompt.replace("abandon".into());
            &[Enter]
        }
        38 => &[Char('d')],
        _ => &[],
    };
    for key in keys {
        p.input(*key);
    }
    match n {
        18 => p.battle.popup = None,
        21 => {
            p.battle.panel = Panel::Enemies;
            p.battle.action = Some(Skill::Ability(2));
            p.battle.popup = Some(Popup::Confirm);
            p.battle.ally = 1
        }
        24 => p.battle.feedback = 3,
        25 | 36 | 37 => {
            let mut old = p.clone();
            old.scene =
                serde_json::from_value(data[if n == 25 { "before" } else { "wipe" }].clone())
                    .unwrap();
            p.resume_battle(&old)
        }
        _ => {}
    }
    if matches!(n, 7..=10 | 38) {
        let mut live =
            inspection::Live::new(serde_json::from_value(data["advanced"].clone()).unwrap());
        live.data.name = p.player.clone();
        live.party = Some(inspection::Party {
            ui: p.company.take().unwrap(),
            member: None,
        });
        live.tab = 8;
        roster.live = Some(Box::new(live));
    }
    if matches!(n, 3 | 11 | 43) {
        let key = if n == 3 { "candidate" } else { "member" };
        let mut live = inspection::Live::new(serde_json::from_value(data[key].clone()).unwrap());
        if n != 3 {
            let ui = p.company.as_ref().unwrap();
            let m = ui.selected_member().unwrap();
            live.data.name = m.name.clone();
            live.data.level = m.growth.level;
            live.data.combat.as_mut().unwrap().xp = m.xp;
            live.party = Some(inspection::Party {
                ui: ui.clone(),
                member: Some(m.key),
            });
        }
        if n == 43 {
            live.data.advancement =
                Some(serde_json::from_value(data["member_preview"].clone()).unwrap());
            live.tab = 6;
        }
        roster.live = Some(Box::new(live));
    }
    if matches!(n, 29 | 30) {
        let mut live =
            inspection::Live::new(serde_json::from_value(data["advanced"].clone()).unwrap());
        let directory = p.company.take().unwrap().data;
        live.data.level = directory.founder.level;
        if n == 30 {
            live.data.advancement =
                Some(serde_json::from_value(data["path_preview"].clone()).unwrap());
        }
        live.data.name = p.player.clone();
        live.data.combat.as_mut().unwrap().xp = p.scene.xp.parse().unwrap();
        live.party = Some(inspection::Party {
            ui: CompanyUi::new(directory, None),
            member: None,
        });
        live.tab = 6;
        roster.live = Some(Box::new(live));
    }
    if n == 41 || n == 42 {
        let mut live =
            inspection::Live::new(serde_json::from_value(data["advanced"].clone()).unwrap());
        live.tab = if n == 41 { 1 } else { 3 };
        if n == 42 {
            live.input(End);
        }
        roster.live = Some(Box::new(live));
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::roster::CharacterCommand;
    #[test]
    fn hire_confirmation_survives_candidate_selection_change() {
        let mut f = fixture(4);
        let old = f.play_mut().unwrap().company.as_ref().unwrap();
        let hired = &old.selected_member().unwrap().name;
        let directory = fixture(5).play_mut().unwrap().company.take().unwrap().data;
        let next = CompanyUi::new(directory, Some(old));
        assert_ne!(&next.selected_member().unwrap().name, hired);
        assert_eq!(next.message, format!("Hired {hired} · Deployed"));
    }
    #[test]
    fn merchant_sell_precedes_sheet_and_requires_confirmation() {
        use KeyCode::*;
        use protocol::inventory::{InventoryAction, Trade};
        let mut f = fixture(32);
        assert!(matches!(f.dispatch(Esc), Action::Stay));
        for key in ['s', 'S'] {
            assert!(matches!(f.dispatch(Char(key)), Action::Stay));
            let pack = f.play_mut().unwrap().pack.as_ref().unwrap();
            assert!(matches!(pack.dialog, Some(Dialog::Exchange(Trade::Sell))));
            assert!(matches!(f.dispatch(Esc), Action::Stay));
        }
        f.dispatch(Char('s'));
        assert!(matches!(
            f.dispatch(Enter),
            Action::Send(CharacterCommand::Play {
                action: Some(protocol::play::Move::Inventory(InventoryAction::Trade(
                    Trade::Sell,
                    _,
                    1,
                    _
                ))),
                ..
            })
        ));
        let mut f = fixture(26);
        assert!(matches!(
            f.dispatch(Char('s')),
            Action::Send(CharacterCommand::Character { .. })
        ));
    }

    #[test]
    fn reveal_keys_never_open_review_or_submit_the_plan() {
        for key in [KeyCode::Enter, KeyCode::Char('x'), KeyCode::Char(' ')] {
            let mut form = fixture(30);
            let roster::Mode::Play(p) = &mut form.roster.as_mut().unwrap().mode else {
                panic!()
            };
            p.revealing = true;
            p.reveal = 2;
            assert!(matches!(form.route(key), Action::Stay));
            let roster = form.roster.as_ref().unwrap();
            let roster::Mode::Play(p) = &roster.mode else {
                panic!()
            };
            assert_eq!(p.reveal, 3);
            assert!(!roster.live.as_ref().unwrap().popup);
        }
    }

    #[test]
    fn automatic_training_applies_in_one_action() {
        let mut f = fixture(30);
        let r = f.roster.as_mut().unwrap();
        let roster::Mode::Play(p) = &r.mode else {
            panic!()
        };
        let l = r.live.as_mut().unwrap();
        let a = l.data.advancement.as_mut().unwrap();
        a.steps.truncate(1);
        a.steps[0].options.clear();
        assert!(l.automatic());
        assert!(matches!(
            l.management(KeyCode::Enter, p),
            Some(CharacterCommand::Play {
                action: Some(protocol::play::Move::Company(
                    protocol::company::CompanyAction::Advance(0, _, _)
                )),
                ..
            })
        ));
    }
    #[test]
    fn advancement_is_private_and_requires_review() {
        let mut f = fixture(30);
        let r = f.roster.as_mut().unwrap();
        let roster::Mode::Play(p) = &r.mode else {
            panic!()
        };
        let l = r.live.as_mut().unwrap();
        assert!(l.can_advance());
        l.data.advancement.as_mut().unwrap().plan.picks[0] = 1;
        assert!(matches!(
            l.management(KeyCode::Char('r'), p),
            Some(CharacterCommand::Character { plan: Some(plan), .. })
                if plan.base.picks.iter().all(|&pick| pick == 0)
        ));
        let party = l.party.as_ref().unwrap();
        assert!(party.members().flatten().all(|id| {
            party
                .ui
                .data
                .rows
                .iter()
                .any(|m| m.key == id && !m.candidate)
        }));
        assert!(l.management(KeyCode::Enter, p).is_none());
        l.input(KeyCode::Enter);
        assert!(matches!(
            l.management(KeyCode::Enter, p),
            Some(CharacterCommand::Play {
                action: Some(protocol::play::Move::Company(
                    protocol::company::CompanyAction::Advance(0, _, _)
                )),
                ..
            })
        ));
        l.party.as_mut().unwrap().ui.field = true;
        l.input(KeyCode::Enter);
        assert!(l.management(KeyCode::Enter, p).is_none());
    }
    #[test]
    fn replacing_an_occupied_slot_and_equipping_from_inventory_agree() {
        use KeyCode::*;
        use protocol::inventory::InventoryAction;
        let mut f = fixture(12);
        let inventory = f.play_mut().unwrap().pack.as_mut().unwrap();
        let mut slot = inventory.clone();
        slot.tab = 5;
        assert!(slot.worn(0).is_some());
        for key in [Enter, Down, Enter, Enter] {
            assert!(slot.input(key).is_none());
        }
        assert!(inventory.input(Char('c')).is_none());
        for pack in [&slot, &*inventory] {
            assert!(pack.dialog == Some(Dialog::Compare));
            assert_eq!(pack.selected().unwrap().name, "Gravebound Blade");
            assert!(pack.selected().unwrap().proposed.is_some());
        }
        let wearer = slot.data.member.as_ref().unwrap().0;
        let op = slot.input(Enter);
        assert_eq!(op, inventory.input(Enter));
        assert!(
            matches!(op,Some(protocol::play::Move::Inventory(InventoryAction::Outfit(id,_,Some(false)))) if id==wearer)
        );
    }

    #[test]
    fn member_navigation_skips_candidates_and_keeps_the_tab() {
        let mut f = fixture(30);
        let r = f.roster.as_mut().unwrap();
        let roster::Mode::Play(p) = &r.mode else {
            panic!()
        };
        let l = r.live.as_mut().unwrap();
        let data: Value =
            serde_json::from_str(include_str!("../../../../tests/support/company.json")).unwrap();
        l.party.as_mut().unwrap().ui.data =
            serde_json::from_value(data["roster4"].clone()).unwrap();
        l.tab = 4;
        let expected = l.party.as_ref().unwrap().members().last().unwrap();
        assert!(expected.is_some());
        assert!(
            matches!(l.management(KeyCode::Char('q'),p),Some(CharacterCommand::Character{member,..}) if member==expected)
        );
        let mut party = l.party.clone().unwrap();
        party.member = expected;
        l.refresh(l.data.clone(), party);
        assert_eq!(l.tab, 4);
        assert!(matches!(
            l.management(KeyCode::Char('e'), p),
            Some(CharacterCommand::Character { member: None, .. })
        ));
    }
}
