//! Register compatible definitions and pin persistent references atomically.
use super::*;
use serde_json::Value;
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
        let previous = old["release"]["version"]
            .as_i64()
            .ok_or(Error::Unavailable)?;
        let mut bonuses = serde_json::Map::new();
        if previous != i64::from(book.release.version) {
            for prior in old["adventures"].as_array().ok_or(Error::Unavailable)? {
                let id = prior["id"].as_u64().ok_or(Error::Unavailable)?;
                if book
                    .adventures
                    .iter()
                    .any(|a| u64::from(a.id) == id && prior["bonus_xp"] != a.bonus_xp)
                {
                    bonuses.insert(id.to_string(), prior["bonus_xp"].clone());
                }
            }
        }
        let repin = game_content::compatible_play(old, new).ok_or_else(|| {
            Error::Content("Incompatible play definitions. Restore the matching catalogue.".into())
        })?;
        if repin {
            // Pin the new catalogue before use. Both sides of
            // the immediate foreign key must change in the same statement.
            digest = sqlx::query_scalar(
                "WITH updated AS (
                    UPDATE play_releases SET definitions=d, digest=sha256(convert_to(d::text,'UTF8'))
                    FROM (SELECT $2::text::jsonb d) source WHERE realm=$1 RETURNING digest
                 ), repinned AS (
                    UPDATE play_states SET release=updated.digest,
                         state=CASE WHEN $3::bigint=$4::bigint THEN state
                            WHEN state #>> '{context,Dungeon,spec,source}' = 'Story'
                              AND state #> '{context,Dungeon,agreed_bonus}' IS NULL
                              AND $5::text::jsonb ? (state #>> '{context,Dungeon,spec,id}')
                            THEN jsonb_set(jsonb_set(state,'{release}',to_jsonb($4::bigint)),
                                '{context,Dungeon,agreed_bonus}',
                                $5::text::jsonb -> (state #>> '{context,Dungeon,spec,id}'))
                            ELSE jsonb_set(state,'{release}',to_jsonb($4::bigint)) END
                     FROM updated WHERE realm=$1 AND state->'release'=to_jsonb($3::bigint)
                 ) SELECT digest FROM updated",
            ).bind(realm).bind(&definitions).bind(previous).bind(i64::from(book.release.version)).bind(Value::Object(bonuses).to_string()).fetch_one(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(digest)
}
