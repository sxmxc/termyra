//! Compare validated books. Preserve ordered draws and unknown fields by default.
use serde_json::Value;
use std::collections::BTreeSet;

/// Reviewed target for the play 29 to 30 transition.
pub const PLAY_30_PIN: &str = "bebc1c0e57c5b2a409ffa296e53b6742880620bc8b1f33bc9d5ec11a7dfde499";

/// Normalize the published mechanical pin. Preserve the exact historical
/// fingerprint for verifying the input to a one-time database transition.
pub fn mechanical(mut book: Value) -> Option<Value> {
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
    tavern.remove("descriptions");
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

#[cfg(test)]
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

// Only new lookup keys may be ignored. Keep relative enemy order because
// weighted draws iterate the filtered book. Never add effects to owned goods.
/// None rejects a change. True requires repinning the catalogue before use.
pub fn compatible_play(old: Value, new: Value) -> Option<bool> {
    let mut old = mechanical(old)?;
    let mut new = mechanical(new)?;
    if old["release"]["version"] != new["release"]["version"] {
        return None;
    }
    // Active hazards use local IDs, and recovery uses typed rules. These
    // display labels no longer participate in current-release comparisons.
    for book in [&mut old, &mut new] {
        for family in book["families"].as_array_mut()? {
            for hazard in family["exploration"]["traps"].as_array_mut()? {
                hazard.as_object_mut()?.remove("name");
            }
        }
        for class in book["classes"].as_array_mut()? {
            class.as_object_mut()?.remove("resource");
        }
    }
    let mut repin = extend_narrative(&old, &mut new)?;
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

#[cfg(test)]
const FIELD_RELEASE: &str = "cce3ac73b3eafba073e391db7e8bdc84c2865e79cb90b8f72531f154de765da2";

// Match stable IDs at their original owner. Removing the additions must
// reproduce the earlier ordering and every existing mechanical field.
fn extend_narrative(old: &Value, new: &mut Value) -> Option<bool> {
    // Every input has already passed uniqueness and link validation.
    // Remove only fresh IDs and require exact equality of the remaining book.
    fn retain_existing(old: &Value, new: &mut Value, kind: &str) -> Option<bool> {
        let previous = old[kind].as_array()?;
        let rows = new[kind].as_array_mut()?;
        let len = rows.len();
        rows.retain(|v| previous.iter().any(|p| v["id"] == p["id"]));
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
        let prior = before["operations"].as_object()?;
        let operations = after["operations"].as_object_mut()?;
        added |= operations.len() != prior.len();
        operations.retain(|key, _| prior.contains_key(key));
    }
    Some(added)
}

/// IDs and traversal order remain significant. Strip only prose on known
/// definition shapes, never requirements, checks, effects or future fields.
fn story_prose(s: &mut Value) -> Option<()> {
    for a in s["adventures"].as_array_mut()? {
        for k in ["name", "description", "objective", "unfinished"] {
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
                    // Field commands use the placement slot and verb. Only the
                    // decision ID persists, never the displayed target name.
                    w.as_object_mut()?.remove("name");
                    w.as_object_mut()?.remove("hint");
                    w.as_object_mut()?.remove("result");
                }
            }
            room.as_object_mut()?.remove("name");
            room.as_object_mut()?.remove("descriptions");
            room.as_object_mut()?.remove("description");
        }
    }
    for p in s["npcs"].as_array_mut()? {
        for k in ["name", "introduction", "description", "title", "journal"] {
            p.as_object_mut()?.remove(k);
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
            super::PLAY_30_PIN,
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
        edited["families"][0]["exploration"]["traps"][0]["name"] = "New warning".into();
        edited["classes"][0]["resource"] = "Resolve".into();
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
            "/families/0/exploration/traps/0/id",
            "/families/0/populations/0/disposition",
            "/classes/0/gain/amount",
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
