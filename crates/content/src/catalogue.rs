//! Compare validated books. Preserve ordered draws and unknown fields by default.
use serde_json::Value;
use std::collections::BTreeSet;

fn mechanical(mut book: Value) -> Option<Value> {
    story_prose(&mut book)?;
    for school in book["progression"]["schools"].as_array_mut()? {
        for path in school["paths"].as_array_mut()? {
            path.as_object_mut()?.remove("description");
        }
    }
    book["guide"].as_object_mut()?.remove("trait_text");
    for c in book["guide"]["conditions"].as_array_mut()? {
        c.as_object_mut()?.remove("description");
        c.as_object_mut()?.remove("name");
    }
    for entity in book["entities"].as_array_mut()? {
        entity.as_object_mut()?.remove("name");
        // Availability depends on the existence of material, never its wording
        // or the number of cosmetic variants.
        for field in [
            "observation",
            "blocked",
            "trapped_dialogue",
            "after",
            "dialogue",
            "reply",
        ] {
            entity[field] = Value::Bool(!entity[field].as_array()?.is_empty());
        }
        for field in ["reading", "forced"] {
            entity[field] = Value::Bool(entity[field].is_string());
        }
        for v in entity["accounts"].as_object_mut()?.values_mut() {
            *v = Value::Bool(true)
        }
        for action in ["shift", "calm", "disarm", "investigate", "persuade"] {
            if let Some(test) = entity[action].as_object_mut() {
                test.remove("success");
                test.remove("failure");
            }
        }
    }
    for incident in book["incidents"].as_array_mut()? {
        incident.as_object_mut()?.remove("title");
        for c in incident["causes"].as_array_mut()? {
            c.as_object_mut()?.remove("conclusion");
        }
        incident.as_object_mut()?.remove("report");
    }
    for site in book["sites"].as_array_mut()? {
        site["proposal"] = Value::Bool(site["proposal"].is_string());
        for e in site["employers"].as_array_mut()? {
            e.as_object_mut()?.remove("request");
        }
    }
    for family in book["families"].as_array_mut()? {
        for field in ["title", "passage", "objective"] {
            family.as_object_mut()?.remove(field);
        }
        // The negotiation option and floor layout are independent.
        if family["accord"].is_string() {
            family["accord"] = Value::Bool(true);
        }
        for room in family["rooms"].as_array_mut()? {
            room.as_object_mut()?.remove("description");
            room.as_object_mut()?.remove("name");
        }
        for object in family["objects"].as_array_mut()? {
            object.as_object_mut()?.remove("observation");
            object.as_object_mut()?.remove("detail");
            if object["inscription"].is_string() {
                object["inscription"] = true.into();
            }
            if let Some(technique) = object["technique"].as_object_mut() {
                technique.remove("success");
                technique.remove("failure");
            }
        }
    }
    for item in book["goods"].as_array_mut()? {
        item.as_object_mut()?.remove("description");
    }
    let tavern = book["tavern"].as_object_mut()?;
    tavern.remove("name");
    tavern.remove("description");
    for class in book["classes"].as_array_mut()? {
        class.as_object_mut()?.remove("menu");
        class.as_object_mut()?.remove("ability");
        for skill in class["skills"].as_array_mut()? {
            skill.as_object_mut()?.remove("name");
        }
    }
    // Quotes are checked at purchase. Buyback stores the actual sale price.
    book["recruitment"]["policy"].as_object_mut()?.remove("fee");
    let market = book["market"].as_object_mut()?;
    market.remove("name");
    market.remove("upgrade");
    for listing in market.get_mut("listings")?.as_array_mut()? {
        listing.as_object_mut()?.remove("price");
        listing.as_object_mut()?.remove("resale");
    }
    Some(book)
}

fn fingerprint(v: &Value) -> Option<String> {
    use sha2::{Digest, Sha256};
    serde_json::to_vec(v).ok().map(|bytes| {
        Sha256::digest(bytes)
            .as_slice()
            .iter()
            .map(|n| format!("{n:02x}"))
            .collect::<String>()
    })
}

const CAMPAIGN_RELEASE: &str = "51d10be17a0a3e9e782bb30ce0818a97318f383935e0effd1afe39b0dffb93f6";

// Only new lookup keys may be ignored. Keep relative enemy order because
// weighted draws iterate the filtered book. Never add effects to owned goods.
/// None rejects a change. True requires repinning the catalogue before use.
pub fn compatible_play(old: Value, new: Value) -> Option<bool> {
    let old = mechanical(old)?;
    let mut new = mechanical(new)?;
    if old["release"]["version"] == 25 && new["release"]["version"] == 26 {
        // Only the reviewed pair of mechanical catalogues may change existing
        // gates. Editorial differences are already normalized on both sides.
        return (fingerprint(&old)?
            == "d75a4aa185e05d08e1ea0e34de7f9fc85bbe85f16d475c45895050043c397ed2"
            && fingerprint(&new)? == CAMPAIGN_RELEASE)
            .then_some(true);
    }
    let mut repin = extend_narrative(&old, &mut new)?;
    if old["release"]["version"] != new["release"]["version"] {
        // The campaign baseline is the first release with persistent field work.
        // A changed release still has to reproduce every pinned definition below.
        if fingerprint(&old)? != CAMPAIGN_RELEASE || new["release"]["version"] != 27 {
            return None;
        }
        extend_generation(&old, &mut new)?;
        new["release"]["version"] = old["release"]["version"].clone();
        repin = true;
    }
    // Independent postings never participate in the ordinary employer draw.
    // Keep the original owner and every existing posting intact.
    for (prior, site) in old["sites"]
        .as_array()?
        .iter()
        .zip(new["sites"].as_array_mut()?)
    {
        let existing = prior["employers"].as_array()?;
        let rows = site["employers"].as_array_mut()?;
        let count = rows.len();
        rows.retain(|e| {
            !e["source"].is_u64() || existing.iter().any(|v| v["source"] == e["source"])
        });
        repin |= count != rows.len();
    }
    for group in ["enemies", "goods", "gear", "entities"] {
        let mut ids = BTreeSet::new();
        for row in old[group].as_array()? {
            ids.insert(row["id"].as_str()?);
        }
        if group == "gear" {
            for row in old["goods"].as_array()? {
                ids.insert(row["id"].as_str()?);
            }
        }
        let rows = new[group].as_array_mut()?;
        let len = rows.len();
        rows.retain(|row| row["id"].as_str().is_some_and(|id| ids.contains(id)));
        repin |= rows.len() != len;
    }
    (old == new).then_some(repin)
}

// A saved contract names its setting, incident and source. Selection weights
// are not consulted on resume. Keep every previously legal combination.
fn extend_generation(old: &Value, new: &mut Value) -> Option<()> {
    let sites = old["sites"].as_array()?;
    new["sites"]
        .as_array_mut()?
        .retain(|s| sites.iter().any(|v| v["id"] == s["id"]));
    let incidents = old["incidents"].as_array()?;
    new["incidents"]
        .as_array_mut()?
        .retain(|c| incidents.iter().any(|v| v["id"] == c["id"]));
    for (before, after) in old["settings"]
        .as_array()?
        .iter()
        .zip(new["settings"].as_array_mut()?)
    {
        let families = after["families"].as_array()?;
        if !before["families"]
            .as_array()?
            .iter()
            .all(|f| families.contains(f))
        {
            return None;
        }
        for k in ["families", "availability_percent"] {
            if let Some(value) = before.get(k) {
                after[k] = value.clone();
            } else {
                after.as_object_mut()?.remove(k);
            }
        }
    }
    // Extra inhabitants may join future patrols, never edit an existing foe.
    for (group, field) in [("families", "inhabitants"), ("enemies", "allies")] {
        for v in new[group].as_array_mut()? {
            v[field].as_array_mut()?.retain(|id| {
                old["enemies"]
                    .as_array()
                    .is_some_and(|es| es.iter().any(|e| e["id"] == *id))
            });
        }
    }
    // Resolved workmanship is stored in full. Only the draw changes.
    for (group, field) in [
        ("pools", "uncommon"),
        ("pools", "rare"),
        ("pools", "source"),
        ("tuning", "cache"),
        ("tuning", "keeper"),
    ] {
        new["forge"][group][field] = old["forge"][group][field].clone();
    }
    // Keep all prior placements, verbs, effects, decisions and failed checks.
    // New approaches append slots. The reviewed campaign gates are checked
    // independently so arbitrary restrictions cannot strand a saved character.
    if fingerprint(&new["adventures"])? != FIELD_RELEASE {
        return None;
    }
    for (a, n) in old["adventures"]
        .as_array()?
        .iter()
        .zip(new["adventures"].as_array_mut()?)
    {
        n["bonus_xp"] = a["bonus_xp"].clone();
        for (r, t) in a["rooms"]
            .as_array()?
            .iter()
            .zip(n["rooms"].as_array_mut()?)
        {
            t["access"] = r["access"].clone();
            let work = r["work"].as_array()?;
            let updated = t["work"].as_array_mut()?;
            updated.truncate(work.len());
            for (w, v) in work.iter().zip(updated) {
                v["when"] = w["when"].clone();
            }
        }
    }
    Some(())
}
const FIELD_RELEASE: &str = "7442a536847fd6cff6476979f5e8702c2b6ba26f07d8bbb128dc23a007293d8e";

// Match stable IDs at their original owner. Removing the additions must
// reproduce the earlier ordering and every existing mechanical field.
fn extend_narrative(old: &Value, new: &mut Value) -> Option<bool> {
    // Every input has already passed uniqueness and link validation.
    // Remove only fresh IDs and require exact equality of the remaining book.
    fn retain_existing(old: &Value, new: &mut Value, kind: &str) -> Option<bool> {
        let previous = old[kind].as_array()?;
        let rows = new[kind].as_array_mut()?;
        let len = rows.len();
        rows.retain(|v| {
            previous.iter().any(|p| {
                if kind == "dialogue" {
                    v["conversation"] == p["conversation"]
                } else {
                    v["id"] == p["id"]
                }
            })
        });
        Some(rows.len() != len)
    }
    let mut added = false;
    // Campaign membership confers eligibility. Only newly defined quests
    // may be appended, including in entirely new chapters or campaigns.
    let quests = old["quests"].as_array()?;
    for campaign in new["campaigns"].as_array_mut()? {
        let prior = old["campaigns"]
            .as_array()?
            .iter()
            .find(|c| c["id"] == campaign["id"]);
        let existing = match prior {
            Some(c) => c["chapters"].as_array()?.as_slice(),
            None => &[],
        };
        let chapters = campaign["chapters"].as_array_mut()?;
        for (i, ch) in chapters.iter_mut().enumerate() {
            let n = match existing.get(i) {
                Some(prev) => prev["quests"].as_array()?.len(),
                None => 0,
            };
            let members = ch["quests"].as_array_mut()?;
            if members
                .get(n..)?
                .iter()
                .any(|id| quests.iter().any(|q| q["id"] == *id))
            {
                return None;
            }
            added |= members.len() != n;
            members.truncate(n);
        }
        added |= chapters.len() != existing.len();
        chapters.truncate(existing.len());
    }
    for kind in ["npcs", "dialogue", "adventures", "quests", "campaigns"] {
        added |= retain_existing(old, new, kind)?;
    }
    for category in ["quests", "adventures"] {
        for (before, after) in old[category]
            .as_array()?
            .iter()
            .zip(new[category].as_array_mut()?)
        {
            added |= retain_existing(before, after, "discoveries")?;
        }
    }
    for (before, after) in old["dialogue"]
        .as_array()?
        .iter()
        .zip(new["dialogue"].as_array_mut()?)
    {
        added |= retain_existing(before, after, "nodes")?;
        for (prior, node) in before["nodes"]
            .as_array()?
            .iter()
            .zip(after["nodes"].as_array_mut()?)
        {
            let previous = prior["responses"].as_array()?;
            let choices = node["responses"].as_array_mut()?;
            // Play 25 corrected one unconsumed eligibility check. Match the
            // entire mechanical response at its original owner and position.
            // Repin so an older server cannot silently restore the former gate.
            if old["release"]["version"] == 25
                && before["conversation"] == "tern"
                && prior["id"] == "start"
            {
                let gate = |quest: u32| {
                    serde_json::json!({
                        "id":4590, "next":"relief", "service":null, "check":null,
                        "effects":[{"decide":"relief_crews"}],
                        "when":{"all":[{"read":"brakes"},{"read":"ration"},{"visited":"taps"}],
                            "any":[{"outcome":[42,1]},{"outcome":[quest,1]},{"cleared":"nest"}],"none":[]}
                    })
                };
                for (prev, next) in previous.iter().zip(choices.iter_mut()) {
                    if prev != next && *prev == gate(68) && *next == gate(69) {
                        *next = prev.clone();
                        added = true;
                    }
                }
            }
            if !choices.starts_with(previous) {
                return None;
            }
            added |= choices.len() != previous.len();
            choices.truncate(previous.len());
        }
    }
    Some(added)
}

/// IDs and traversal order remain significant. Strip only prose on known
/// definition shapes, never requirements, checks, effects or future fields.
fn story_prose(s: &mut Value) -> Option<()> {
    for a in s["adventures"].as_array_mut()? {
        for k in ["name", "description", "objective"] {
            a.as_object_mut()?.remove(k);
        }
        if let Some(lines) = a.get_mut("return_lines").and_then(Value::as_array_mut) {
            for l in lines {
                l.as_object_mut()?.remove("text");
            }
        }
        if let Some(endings) = a.get_mut("endings").and_then(Value::as_array_mut) {
            for e in endings {
                e.as_object_mut()?.remove("text");
            }
        }
        for room in a["rooms"].as_array_mut()? {
            if let Some(actions) = room.get_mut("work").and_then(Value::as_array_mut) {
                for w in actions {
                    if let Some(c) = w.get_mut("check").and_then(Value::as_object_mut) {
                        c.remove("failure");
                    }
                    w.as_object_mut()?.remove("hint");
                    w.as_object_mut()?.remove("result");
                }
            }
            room.as_object_mut()?.remove("name");
            room.as_object_mut()?.remove("description");
        }
    }
    for p in s["npcs"].as_array_mut()? {
        for k in ["name", "introduction", "description", "title", "journal"] {
            p.as_object_mut()?.remove(k);
        }
    }
    for dialogue in s["dialogue"].as_array_mut()? {
        for n in dialogue["nodes"].as_array_mut()? {
            n.as_object_mut()?.remove("text");
            for v in n["variants"].as_array_mut()? {
                v.as_object_mut()?.remove("text");
            }
            for r in n["responses"].as_array_mut()? {
                r.as_object_mut()?.remove("label");
            }
        }
    }
    for c in s["campaigns"].as_array_mut()? {
        c.as_object_mut()?.remove("title");
        for ch in c["chapters"].as_array_mut()? {
            ch.as_object_mut()?.remove("title");
        }
    }
    for q in s["quests"].as_array_mut()? {
        q.as_object_mut()?.remove("title");
        for e in q["outcomes"].as_array_mut()? {
            e.as_object_mut()?.remove("text");
        }
    }
    for category in ["quests", "adventures"] {
        for owner in s[category].as_array_mut()? {
            let ds = owner["discoveries"].as_array_mut()?;
            ds.sort_by_key(|d| d["id"].as_u64());
            for d in ds {
                d.as_object_mut()?.remove("text");
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prose_prices_and_unused_keys_preserve_existing_mechanics() {
        let creation = crate::load("../../content").unwrap();
        let book = crate::load_play("../../content", creation.data()).unwrap();
        let original = serde_json::to_value(book).unwrap();
        assert_eq!(
            fingerprint(&mechanical(original.clone()).unwrap()).unwrap(),
            "5fdd6230474f83e5a9f97b1da9b9d38cbff1cfbd34e6d0f37fc943769085c6b2",
            "review the populated upgrade before changing the shipped mechanics"
        );
        assert_eq!(
            fingerprint(&mechanical(original.clone()).unwrap()["adventures"]).unwrap(),
            FIELD_RELEASE
        );
        let mut edited = original.clone();
        edited["guide"]["trait_text"]["restless"][0] = "New wording.".into();
        edited["guide"]["conditions"][0]["description"] = "New wording.".into();
        edited["tavern"]["name"] = "The quiet hearth".into();
        edited["entities"][0]["name"] = "New name".into();
        for field in [
            "blocked",
            "dialogue",
            "trapped_dialogue",
            "reply",
            "reading",
        ] {
            let mut changed = original.clone();
            let n = changed["entities"]
                .as_array()
                .unwrap()
                .iter()
                .position(|v| {
                    v[field].is_string() || v[field].as_array().is_some_and(|a| !a.is_empty())
                })
                .unwrap();
            let material = &mut changed["entities"][n][field];
            if field == "reading" {
                *material = Value::Null;
                edited["entities"][n][field] = "New text".into();
            } else {
                *material = serde_json::json!([]);
                edited["entities"][n][field] = serde_json::json!(["New text"]);
            }
            assert_eq!(
                compatible_play(original.clone(), changed.clone()),
                None,
                "{field}"
            );
            assert_eq!(compatible_play(changed, original.clone()), None, "{field}");
        }
        edited["families"][0]["rooms"][0]["description"] = "Rain falls.".into();
        edited["recruitment"]["policy"]["fee"] = 123.into();
        edited["market"]["listings"][0]["price"] = 123.into();
        assert_eq!(
            compatible_play(original.clone(), edited.clone()),
            Some(false)
        );
        let mut extra = edited["enemies"][0].clone();
        extra["id"] = "new_enemy".into();
        edited["enemies"].as_array_mut().unwrap().insert(0, extra);
        assert_eq!(
            compatible_play(original.clone(), edited.clone()),
            Some(true)
        );
        for path in [
            "/families/0/names/0",
            "/families/0/rooms/0/id",
            "/enemies/1/hp",
            "/guide/conditions/0/attack",
            "/entities/0/portable",
            "/sites/0/members/0/choose",
            "/tavern/id",
            "/release/version",
        ] {
            let mut invalid = edited.clone();
            *invalid.pointer_mut(path).unwrap() = Value::Null;
            assert_eq!(compatible_play(original.clone(), invalid), None);
        }
        assert_eq!(compatible_play(edited, original), None);
    }
}
