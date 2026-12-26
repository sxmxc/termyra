//! Offline conversion of the Alpha.2 snapshot. Schema, definition pins,
//! current states and admission checkpoints commit together.
mod source;
#[cfg(test)]
mod tests;
use super::Realm;
use anyhow::{Context, Result, bail, ensure};
use engine::adventure::{Book, Event, Game};
use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use std::path::Path;

pub(super) async fn migrate(pool: &PgPool, realm: &Realm, root: &Path) -> Result<()> {
    let mut migrations = sqlx::migrate!("../../migrations");
    migrations.run_to(18, pool).await?;
    let mut tx = pool.begin().await?;
    // Recheck after any concurrent launcher commits.
    sqlx::query("LOCK TABLE _sqlx_migrations IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    migrations.set_locking(false);
    let version: i64 = sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations")
        .fetch_one(&mut *tx)
        .await?;
    if version < 21 {
        sqlx::query("LOCK TABLE play_releases, play_states, play_history IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *tx)
            .await?;
        let old: Vec<(String,String,String)> = sqlx::query_as(
            "SELECT realm,r.ruleset,definitions::text FROM play_releases p JOIN realms r ON p.realm=r.id",
        ).fetch_all(&mut *tx).await?;
        if !old.is_empty() {
            let [(id, rules, prior)] = old.as_slice() else {
                bail!("Expected one realm per database");
            };
            ensure!(
                id == &realm.realm && rules == realm.ruleset.key(),
                "Realm identity or ruleset mismatch"
            );
            let creation = game_content::load(root).map_err(anyhow::Error::msg)?;
            ensure!(sqlx::query_scalar::<_,bool>(
                "SELECT NOT EXISTS(SELECT FROM creation_releases WHERE realm=$1 AND definitions <> $2::text::jsonb)"
            ).bind(id).bind(serde_json::to_string(&creation)?).fetch_one(&mut *tx).await?,
                "Restore the matching creation catalogue before upgrading");
            let book =
                game_content::load_play(root, creation.data()).map_err(anyhow::Error::msg)?;
            ensure!(version == 20, "Upgrade populated realms to Alpha.2 first");
            convert(&mut tx, id, prior, &book).await?;
        }
    }
    migrations.run(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

async fn convert(
    tx: &mut Transaction<'_, Postgres>,
    realm: &str,
    prior: &str,
    book: &Book,
) -> Result<()> {
    let prior: Value = serde_json::from_str(prior)?;
    let previous = source::mechanical(prior.clone()).context("Malformed previous catalogue")?;
    let target = game_content::mechanical(serde_json::to_value(book)?)
        .context("Malformed target catalogue")?;
    let (hash, target_hash): (String, String) = sqlx::query_as(
        "SELECT encode(sha256(convert_to($1,'UTF8')), 'hex'), encode(sha256(convert_to($2,'UTF8')), 'hex')")
        .bind(serde_json::to_string(&previous)?)
        .bind(serde_json::to_string(&target)?)
        .fetch_one(&mut **tx)
        .await?;
    ensure!(
        hash == source::PIN
            && target_hash == game_content::PLAY_31_PIN
            && book.release.version == 31
            && Game::SAVE_VERSION == 17,
        "Unsupported catalogue for save 16 conversion. Restore the matching release and backup."
    );
    // Migration 21 installs the new constraint before this transaction commits.
    sqlx::query("ALTER TABLE play_states DROP CONSTRAINT play_states_state_check")
        .execute(&mut **tx)
        .await?;
    let mut last = 0_i64;
    while let Some((owner, id, active, mut state, events, start)) = sqlx::query_as::<_,(i64,i64,bool,Value,Value,Option<Value>)>(
        "SELECT s.owner,s.character_id,c.adventure_id IS NOT NULL,s.state,s.events,
                (SELECT h.initial_state #> '{context,Dungeon}'
                 FROM play_history h
                 WHERE (h.realm,h.owner,h.character_id)=(s.realm,s.owner,s.character_id)
                   AND h.revision BETWEEN c.adventure_id AND s.revision AND h.initial_state IS NOT NULL
                 ORDER BY h.revision DESC LIMIT 1)
         FROM play_states s JOIN characters c ON (c.realm,c.owner,c.id)=(s.realm,s.owner,s.character_id)
         WHERE s.realm=$1 AND s.character_id>$2 ORDER BY s.character_id LIMIT 1"
    ).bind(realm).bind(last).fetch_optional(&mut **tx).await? {
        ensure!(state["version"] == 16 && state["release"] == 30, "Incompatible character snapshot");
        ensure!(active == state["context"]["Dungeon"].is_object(), "Inconsistent expedition ownership");
        state["version"] = Game::SAVE_VERSION.into();
        state["release"] = book.release.version.into();
        for offer in state["board"]["entries"].as_array_mut().context("Missing board")? {
            source::offer(&prior, &mut offer["spec"], None)?;
        }
        if let Some(run) = state["context"].get_mut("Dungeon") { source::expedition(&prior,run)?; }
        let mut events: Vec<Event> = serde_json::from_value(events)?;
        let mut game: Game = serde_json::from_value(state)?;
        game.refresh_dialogue(book);
        ensure!(game.company.is_some() && game.valid_world(book), "Converted snapshot failed validation");
        if let engine::adventure::Context::Dungeon(run) = &game.context {
            let mut start = start.context("Missing expedition checkpoint")?;
            source::expedition(&prior, &mut start)?;
            ensure!(run.matches_checkpoint(&serde_json::from_value(start)?), "Expedition differs from checkpoint");
        }
        if let Some(victory) = game.resolve_pending_victory(book)
            .map_err(|_| anyhow::anyhow!("Invalid pending victory"))? {
            events.insert(0, victory);
            ensure!(game.valid_world(book), "Invalid resolved expedition");
        }
        sqlx::query(
            "WITH changed AS (
                UPDATE play_states SET revision=revision+1,state=$4,events=$5
                WHERE realm=$1 AND owner=$2 AND character_id=$3
                RETURNING realm,owner,character_id,revision,events,state
             )
             INSERT INTO play_history (realm,owner,character_id,revision,command,events,initial_state)
             SELECT realm,owner,character_id,revision,'null',events,state FROM changed"
        ).bind(realm).bind(owner).bind(id).bind(serde_json::to_value(&game)?).bind(serde_json::to_value(events)?).execute(&mut **tx).await?;
        last=id;
    }
    // Immediate FK requires both digest changes in one statement.
    sqlx::query(
        "WITH updated AS (
            UPDATE play_releases SET definitions=d,digest=sha256(convert_to(d::text,'UTF8'))
            FROM (SELECT $2::text::jsonb d) source WHERE realm=$1 RETURNING digest
         ) UPDATE play_states SET release=updated.digest FROM updated WHERE realm=$1",
    )
    .bind(realm)
    .bind(serde_json::to_string(book)?)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
