//! The same Serde and domain checks protect both client targets.
use super::{
    creation::Context,
    play::Scene,
    roster::{RosterPage, Sheet},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn rejects<T: DeserializeOwned>(
    base: &Value,
    check: impl Fn(&T) -> bool,
    changes: &[(&str, Value)],
) {
    for (pointer, change) in changes {
        let mut value = base.clone();
        let (parent, field) = pointer.rsplit_once('/').unwrap();
        value.pointer_mut(parent).unwrap()[field] = change.clone();
        assert!(
            !serde_json::from_value::<T>(value).is_ok_and(|v| check(&v)),
            "accepted {pointer}"
        );
    }
}

#[test]
fn roster_order_scope_and_summaries() {
    let row = json!({"id":"47","name":"Aren","level":1,"state":"active",
   "summary":{"items":1,"package":"Rope"}});
    let page = json!({"slots":5,"used":1,"archive":false,"more":false,"rows":[row]});
    let parsed: RosterPage = serde_json::from_value(page.clone()).unwrap();
    assert!(parsed.valid(false, "46"));
    assert!(!parsed.valid(false, "47"));
    assert!(!parsed.valid(true, ""));
    rejects(
        &page,
        |p: &RosterPage| p.valid(false, ""),
        &[
            ("/rows", json!([row, row])),
            ("/rows/0/state", json!("retired")),
            ("/rows/0/id", json!("01")),
            ("/owner", json!(2)),
            ("/rows/0/level", json!(0)),
            ("/rows/0/race", json!("界".repeat(80))),
            ("/rows/0/summary/package", json!("\x1b")),
            ("/rows/0/summary/items", json!(-1)),
        ],
    );
}

#[test]
fn character_choices_and_equipment() {
    let race = json!({"kind":"race","lore":"Oaths","training":[],"extra":1});
    assert!(
        serde_json::from_value::<Context>(race.clone())
            .unwrap()
            .valid()
    );
    rejects(
        &race,
        Context::valid,
        &[
            ("/extra", json!(2)),
            ("/lore", json!("\x1b")),
            ("/eligible", json!(false)),
        ],
    );
    let build = json!({"race":"Human","class_id":"mage","class":"Mage","background":"Sage","package":"Staff",
 "attributes":[10,12,10,14,17,8],"purchased":[10,12,10,13,15,8],"remaining":0,
 "modifiers":[0,1,0,2,3,-1],"bonuses":[0,0,0,1,2,0],"costs":[2,4,3,7,9,0],
 "skills":["Insight"],"choices":["Insight"],"traits":[],"items":["Lantern"],"proficiencies":[],"pending":[],
 "details":{"training":[],"tradeoffs":[],"knowledge":"History","equipment":[],"possessions":[],"inventory":["Lantern"]}});
    let sheet =
        json!({"profile":build,"id":"47","attributes":build["attributes"],"items":1,"trained":1});
    assert!(
        serde_json::from_value::<Sheet>(sheet.clone())
            .unwrap()
            .valid()
    );
    rejects(
        &sheet,
        Sheet::valid,
        &[
            ("/pronouns", json!("a\n")),
            ("/id", json!("+1")),
            ("/profile/traits", json!(["a", "b", "c"])),
            ("/profile/remaining", json!(-1)),
            ("/profile/attributes", json!([22])),
            ("/profile/items", json!(["\x1b"])),
            ("/profile/other", json!(4)),
            ("/profile/details/inventory", json!(["\n"])),
        ],
    );
}

#[test]
fn unsafe_and_ambiguous_scenes() {
    let scene: Value =
        serde_json::from_str(include_str!("../../../tests/support/tavern.json")).unwrap();
    let action = json!({"label":"North","action":"north"});
    let trip = json!({"kind":"expedition","exploration":{"risks":[],"completion_xp":0,"bonus_xp":0,"dungeon":"Test","objective":"Win","keys":[],"objects":[],"carried":0,"links":[],"rooms":[["Test",null]],"markers":[],"outcome":null},"map":[[0,0]],"details":[],"choices":[action]});
    let mut view = scene.clone();
    view["state"] = trip;
    assert!(
        serde_json::from_value::<Scene>(view.clone())
            .unwrap()
            .valid()
    );
    rejects(
        &view,
        Scene::valid,
        &[
            ("/state/choices", json!([action, action])),
            ("/state/map", json!([])),
            (
                "/state/exploration/links",
                json!([[[0, 0], [1, 1], "Open"]]),
            ),
            ("/state/exploration/dungeon", json!("\u{1b}")),
            ("/state/map", json!([[32767, 0]])),
            ("/state/choices/0/action", json!("reroll")),
            ("/revision", json!("01")),
            ("/xp", json!("18446744073709551616")),
            ("/seed", json!(0)),
            ("/points", json!(-1)),
            ("/log", json!(["\x1b[2J"])),
            ("/hp", json!(9)),
        ],
    );
    rejects(
        &scene,
        Scene::valid,
        &[
            ("/state/services", json!(["board", "board"])),
            ("/state/services", json!(["reroll"])),
            ("/state/board/destinations/0/boss", json!("\x1b")),
            ("/state/board/contracts/0/seed", json!(123)),
        ],
    );
}
