//! Compare validated play books at startup. Unknown fields and ordered generation
//! pools remain significant by default. The database digest identifies the
//! compatibility baseline, while live narration comes from the loaded book.
use super::*;
use serde_json::Value;
use std::collections::BTreeSet;

fn mechanical(mut book: Value) -> Option<Value> {
    for case in book["guide"]["cases"].as_array_mut()? {
        for field in [
            "title",
            "premise",
            "subject",
            "forced",
            "site",
            "introduction",
            "testimony",
            "evidence",
            "result",
            "audit",
            "perimeter",
        ] {
            case.as_object_mut()?.remove(field);
        }
    }
    for hazard in book["guide"]["hazards"].as_array_mut()? {
        hazard.as_object_mut()?.remove("warning");
    }
    for cause in book["director"]["causes"].as_array_mut()? {
        cause.as_object_mut()?.remove("name");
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

// A settled release 12 save contains no generated opponents. Only the
// encounter tables and Split Shot damage may change across this boundary. Retain every referenced
// identity and all non-combat mechanics, including equipment and case terms.
fn settled_upgrade(mut old: Value, new: &Value) -> Option<()> {
    if old["release"]["version"] != 12 || new["release"]["version"] != 13 {
        return None;
    }
    for enemy in old["enemies"].as_array()? {
        if !new["enemies"]
            .as_array()?
            .iter()
            .any(|e| e["id"] == enemy["id"])
        {
            return None;
        }
    }
    // Only the ranger's third starting skill changes across settled boards.
    let ranger = old["classes"]
        .as_array_mut()?
        .iter_mut()
        .find(|c| c["id"] == "ranger")?;
    let split = ranger["skills"]
        .as_array_mut()?
        .iter_mut()
        .find(|s| s["id"] == 3)?;
    if split["damage"] != "d4" {
        return None;
    }
    split["damage"] = "2d8".into();
    old["enemies"] = new["enemies"].clone();
    for (before, after) in old["families"]
        .as_array_mut()?
        .iter_mut()
        .zip(new["families"].as_array()?)
    {
        before["inhabitants"] = after["inhabitants"].clone();
    }
    for key in [
        "budget",
        "elite_percent",
        "variant_percent",
        "companion_percent",
    ] {
        old["director"][key] = new["director"][key].clone();
    }
    old["progression"]["difficulty"] = new["progression"]["difficulty"].clone();
    old["release"]["version"] = 13.into();
    (mechanical(old)? == mechanical(new.clone())?).then_some(())
}

fn settle_board(mut state: Value) -> Option<Value> {
    if state["release"] != 12 || !matches!(state["context"].as_str()?, "Home" | "Fallen") {
        return None;
    }
    let level = u8::try_from(state["hero"]["level"].as_u64()?).ok()?;
    if !(1..=20).contains(&level) {
        return None;
    }
    for entry in state["board"]["entries"].as_array_mut()? {
        let spec = &mut entry["spec"];
        let tier = u8::try_from(spec["threat"].as_u64()?).ok()?;
        if spec.get("level").is_some() {
            return None;
        }
        spec["level"] = Offer::issued_level(level, tier).into();
    }
    state["release"] = 13.into();
    let game: Game = serde_json::from_value(state.clone()).ok()?;
    game.company?;
    Some(state)
}

// Hold the catalogue lock through validation, conversion and repinning.
// Bound memory even for a realm with many inactive characters.
async fn upgrade_boards(tx: &mut Tx<'_>, realm: &str) -> Result<(), Error> {
    let mut last = None;
    loop {
        let rows:Vec<(i64,String,String,bool)>=sqlx::query_as(
            "SELECT s.character_id,s.state::text,s.events::text,c.adventure_id IS NULL
             FROM play_states s JOIN characters c ON c.realm=s.realm AND c.id=s.character_id AND c.owner=s.owner
             WHERE s.realm=$1 AND ($2::bigint IS NULL OR s.character_id>$2)
             ORDER BY s.character_id LIMIT 32 FOR UPDATE OF s")
            .bind(realm).bind(last).fetch_all(&mut **tx).await?;
        if rows.is_empty() {
            return Ok(());
        }
        for (id, state, events, idle) in rows {
            let invalid = || {
                Error::Content("Play 13 needs settled play 12 characters. Finish or abandon every expedition on the previous build and verify the backup.".into())
            };
            if !idle {
                return Err(invalid());
            }
            let _: Vec<Event> = decode(&events)?;
            let updated = settle_board(decode(&state)?).ok_or_else(invalid)?;
            sqlx::query(
                "UPDATE play_states SET state=$3::text::jsonb WHERE realm=$1 AND character_id=$2",
            )
            .bind(realm)
            .bind(id)
            .bind(json(&updated)?)
            .execute(&mut **tx)
            .await?;
            last = Some(id);
        }
    }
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
        let added = if settled_upgrade(old.clone(), &new).is_some() {
            upgrade_boards(&mut tx, realm).await?;
            true
        } else {
            compatible(old, new).ok_or_else(|| {
                Error::Content(
                    "Incompatible play definitions. Restore the matching catalogue.".into(),
                )
            })?
        };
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
        // Persisted catalogue 12 predates these observations.
        let mut prior = original.clone();
        for case in prior["guide"]["cases"].as_array_mut().unwrap() {
            for key in ["premise", "subject", "forced", "site", "introduction"] {
                case.as_object_mut().unwrap().remove(key);
            }
        }
        for family in prior["families"].as_array_mut().unwrap() {
            for object in family["objects"].as_array_mut().unwrap() {
                object.as_object_mut().unwrap().remove("observation");
            }
        }
        assert_eq!(compatible(prior, original.clone()), Some(false));
        edited["guide"]["cases"][0]["testimony"] = "Revised dialogue.".into();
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
            "/release/version",
        ] {
            let mut invalid = edited.clone();
            *invalid.pointer_mut(path).unwrap() = Value::Null;
            assert_eq!(compatible(original.clone(), invalid), None);
        }
        assert_eq!(compatible(edited, original), None);
    }
}
