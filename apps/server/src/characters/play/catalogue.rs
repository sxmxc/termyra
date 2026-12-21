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
        let added = game_content::compatible_play(old, new).ok_or_else(|| {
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
