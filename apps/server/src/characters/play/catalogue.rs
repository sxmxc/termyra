//! Compare validated play books at startup. Unknown fields and ordered generation
//! pools remain significant by default. The database digest identifies the
//! compatibility baseline, while live narration comes from the loaded book.
use super::*;
use serde_json::Value;
use std::collections::BTreeSet;

fn mechanical(mut book: Value) -> Option<Value> {
    book["guide"].as_object_mut()?.remove("trait_text");
    for c in book["guide"]["conditions"].as_array_mut()? {
        c.as_object_mut()?.remove("description");
        c.as_object_mut()?.remove("name");
    }
    for entity in book["entities"].as_array_mut()? {
        for field in [
            "observation",
            "blocked",
            "trapped_dialogue",
            "after",
            "dialogue",
            "reply",
            "reading",
            "forced",
        ] {
            entity.as_object_mut()?.remove(field);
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
        site.as_object_mut()?.remove("proposal");
        for e in site["employers"].as_array_mut()? {
            e.as_object_mut()?.remove("request");
        }
    }
    for family in book["families"].as_array_mut()? {
        for field in ["title", "passage", "objective"] {
            family.as_object_mut()?.remove(field);
        }
        // Presence of an accord enables a second floor.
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
    for group in ["goods", "locations"] {
        for item in book[group].as_array_mut()? {
            item.as_object_mut()?.remove("description");
            if group == "locations" {
                item.as_object_mut()?.remove("name");
            }
        }
    }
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

// Only new lookup keys may be ignored. Keep relative enemy order because
// weighted draws iterate the filtered book. Never add effects to owned goods.
fn compatible(old: Value, new: Value) -> Option<bool> {
    let old = mechanical(old)?;
    let mut new = mechanical(new)?;
    let mut added = false;
    for group in ["enemies", "goods", "gear", "locations"] {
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
        added |= rows.len() != len;
    }
    (old == new).then_some(added)
}

pub(super) async fn register(pool: &PgPool, realm: &str, book: &Book) -> Result<Vec<u8>, Error> {
    let definitions = json(book)?;
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO play_releases(realm,digest,definitions)
         SELECT $1,sha256(convert_to(d::text,'UTF8')),d FROM (SELECT $2::text::jsonb d) source
         ON CONFLICT(realm) DO NOTHING",
    )
    .bind(realm)
    .bind(&definitions)
    .execute(&mut *tx)
    .await?;
    let (mut digest, prior): (Vec<u8>, Option<String>) = sqlx::query_as(
        "SELECT digest, CASE WHEN definitions <> $2::text::jsonb THEN definitions::text END
         FROM play_releases WHERE realm=$1 FOR UPDATE",
    )
    .bind(realm)
    .bind(&definitions)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(prior) = prior {
        let old: Value = decode(&prior)?;
        let new: Value = decode(&definitions)?;
        let added = compatible(old, new).ok_or_else(|| {
            Error::Content("Incompatible play definitions. Restore the matching catalogue.".into())
        })?;
        if added {
            // Pin new IDs before any save can reference them. Both sides of
            // the immediate foreign key must change in the same statement.
            digest = sqlx::query_scalar(
                "WITH updated AS (
                    UPDATE play_releases SET definitions=d, digest=sha256(convert_to(d::text,'UTF8'))
                    FROM (SELECT $2::text::jsonb d) source WHERE realm=$1 RETURNING digest
                 ), repinned AS (
                    UPDATE play_states SET release=updated.digest FROM updated WHERE realm=$1
                 ) SELECT digest FROM updated",
            ).bind(realm).bind(&definitions).fetch_one(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(digest)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prose_prices_and_unused_keys_preserve_existing_mechanics() {
        let creation = game_content::load("../../content").unwrap();
        let book = game_content::load_play("../../content", creation.data()).unwrap();
        let original = serde_json::to_value(book).unwrap();
        let mut edited = original.clone();
        edited["guide"]["trait_text"]["restless"][0] = "New wording.".into();
        edited["guide"]["conditions"][0]["description"] = "New wording.".into();
        edited["entities"][0]["dialogue"] = "Revised dialogue.".into();
        edited["families"][0]["rooms"][0]["description"] = "Rain falls.".into();
        edited["recruitment"]["policy"]["fee"] = 123.into();
        edited["market"]["listings"][0]["price"] = 123.into();
        assert_eq!(compatible(original.clone(), edited.clone()), Some(false));
        let mut extra = edited["enemies"][0].clone();
        extra["id"] = "new_enemy".into();
        edited["enemies"].as_array_mut().unwrap().insert(0, extra);
        assert_eq!(compatible(original.clone(), edited.clone()), Some(true));
        for path in [
            "/families/0/names/0",
            "/families/0/rooms/0/id",
            "/enemies/1/hp",
            "/guide/conditions/0/attack",
            "/entities/0/portable",
            "/sites/0/members/0/choose",
            "/release/version",
        ] {
            let mut invalid = edited.clone();
            *invalid.pointer_mut(path).unwrap() = Value::Null;
            assert_eq!(compatible(original.clone(), invalid), None);
        }
        assert_eq!(compatible(edited, original), None);
    }
}
