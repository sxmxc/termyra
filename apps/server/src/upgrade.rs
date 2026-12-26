//! Offline boundary between save 14 and 15. No prior-format readers are available
//! to player sessions. An interrupted upgrade rolls back both DDL and game data.
use super::Realm;
use anyhow::{Context, Result, bail, ensure};
use engine::{
    adventure::{
        Attitude, Barrier, Book, Destination, Event, Expedition, Family, Game, GroupResolution,
        Kind, Passage, Room, RoomPlan, connections,
    },
    encounter::Encounter,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};
use std::path::Path;

// The normalized rules of the shipped play 29 book, including ordering. A label,
// dialogue prose or price edit permitted by that release does not change the pin.
const PREVIOUS: &str = "d8cbe49dad7e7491a3071e01931080c2a151e3156fe811f9c319dddf066e475b";

pub(super) async fn migrate(pool: &PgPool, realm: &Realm, root: &Path) -> Result<()> {
    let mut migrations = sqlx::migrate!("../../migrations");
    migrations.run_to(18, pool).await?;
    let mut tx = pool.begin().await?;
    // A concurrent launcher must recheck 19 *after* this transaction commits.
    sqlx::query("LOCK TABLE _sqlx_migrations IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    migrations.set_locking(false);
    if !sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT FROM _sqlx_migrations WHERE version=19)",
    )
    .fetch_one(&mut *tx)
    .await?
    {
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
    let previous = game_content::mechanical(serde_json::from_str(prior)?)
        .context("Malformed previous catalogue")?;
    let target = game_content::mechanical(serde_json::to_value(book)?)
        .context("Malformed target catalogue")?;
    let (hash, target_hash): (String, String) = sqlx::query_as(
        "SELECT encode(sha256(convert_to($1,'UTF8')), 'hex'), encode(sha256(convert_to($2,'UTF8')), 'hex')")
        .bind(serde_json::to_string(&previous)?)
        .bind(serde_json::to_string(&target)?)
        .fetch_one(&mut **tx)
        .await?;
    ensure!(
        hash == PREVIOUS
            && target_hash == game_content::PLAY_30_PIN
            && book.release.version == 30
            && Game::SAVE_VERSION == 15,
        "Unsupported catalogue for save 14 conversion. Restore the matching release and backup."
    );
    // Only inside this exclusive transaction; SQL migration 19 checks every
    // row against the new shape before the transaction can commit.
    sqlx::query("ALTER TABLE play_states DROP CONSTRAINT play_states_state_check")
        .execute(&mut **tx)
        .await?;
    let mut last = 0_i64;
    while let Some((owner, id, active, mut state, mut events, start)) = sqlx::query_as::<_,(i64,i64,bool,Value,Value,Option<Value>)>(
        "SELECT s.owner, s.character_id, c.adventure_id IS NOT NULL, s.state, s.events,
                h.initial_state #> '{context,Dungeon,rooms}'
         FROM play_states s JOIN characters c ON (c.realm,c.owner,c.id)=(s.realm,s.owner,s.character_id)
         LEFT JOIN play_history h ON (h.realm,h.owner,h.character_id,h.revision) =
                                     (s.realm,s.owner,s.character_id,c.adventure_id)
         WHERE s.realm=$1 AND s.character_id>$2 ORDER BY s.character_id LIMIT 1"
    ).bind(realm).bind(last).fetch_optional(&mut **tx).await? {
        ensure!(active == state["context"]["Dungeon"].is_object(), "Inconsistent expedition ownership");
        convert_snapshot(&mut state,&mut events,book,start)?;
        sqlx::query(
            "WITH changed AS (
                UPDATE play_states SET revision=revision+1,state=$4,events=$5
                WHERE realm=$1 AND owner=$2 AND character_id=$3
                RETURNING realm,owner,character_id,revision,events,state
             )
             INSERT INTO play_history (realm,owner,character_id,revision,command,events,initial_state)
             SELECT realm,owner,character_id,revision,'null',events,state FROM changed"
        ).bind(realm).bind(owner).bind(id).bind(state).bind(events).execute(&mut **tx).await?;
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

fn convert_snapshot(
    state: &mut Value,
    events: &mut Value,
    book: &Book,
    start: Option<Value>,
) -> Result<()> {
    ensure!(
        state["version"] == 14 && state["release"] == 29,
        "Incompatible character snapshot"
    );
    state["version"] = Game::SAVE_VERSION.into();
    state["release"] = book.release.version.into();
    if let Some(run) = state["context"].get_mut("Dungeon") {
        *run = serde_json::to_value(expedition(run.take(), book, start)?)?;
    }
    for event in events
        .as_array_mut()
        .context("Invalid last gameplay result")?
    {
        if let Some(fight) = event.get_mut("Victory") {
            upgrade_battle(fight)?;
        }
    }
    let last: Vec<Event> = serde_json::from_value(events.clone())?;
    let mut game: Game = serde_json::from_value(state.take())?;
    if last.iter().any(|e| {
        matches!(
            e,
            Event::Combat(Some(engine::combat::BattleResult::Escaped), _)
        )
    }) && let engine::adventure::Context::Dungeon(run) = &mut game.context
    {
        // The previous processor appended the most recent escape last.
        ensure!(!run.activity.is_empty(), "Missing last escape");
    } else if let engine::adventure::Context::Dungeon(run) = &mut game.context {
        run.activity.clear();
    }
    game.refresh_dialogue(book);
    ensure!(
        game.company.is_some() && game.valid_world(book),
        "Converted snapshot failed validation"
    );
    *state = serde_json::to_value(game)?;
    Ok(())
}

fn upgrade_battle(fight: &mut Value) -> Result<()> {
    let object = fight.as_object_mut().context("Invalid fight")?;
    object.remove("boss");
    object.remove("reclaim_for");
    for foe in fight["foes"].as_array_mut().context("Invalid formation")? {
        let source = foe
            .as_object_mut()
            .context("Invalid opponent")?
            .remove("curse_source")
            .context("Missing condition source")?;
        let cursed = foe["effects"]
            .as_array()
            .context("Missing effects")?
            .iter()
            .any(|e| e[0] == "Curse" && e[1].as_u64().is_some_and(|n| n > 0));
        foe["sources"] = if cursed {
            json!([["Curse", source]])
        } else {
            json!([])
        };
    }
    Ok(())
}

#[derive(Deserialize)]
struct PreviousRoom {
    #[serde(flatten)]
    room: Room,
    links: Vec<Passage>,
    enemy: Option<String>,
    cleared: Option<String>,
}

// Save 14 changed a locked edge to an ordinary open edge, erasing its
// identity. A departure snapshot retains the original direction. Without it,
// only a single eligible cache leaf can safely identify the former gate.
fn unlocked_gate(
    i: usize,
    plan: &[RoomPlan],
    family: &Family,
    start: Option<&[PreviousRoom]>,
) -> Option<usize> {
    let room = &plan[i];
    let locked = start
        .and_then(|rooms| rooms.get(i))
        .filter(|old| old.room.at == room.at)
        .and_then(|old| old.links.iter().find(|l| l.barrier == Barrier::Locked));
    let mut targets = room
        .links
        .iter()
        .flatten()
        .filter(|p| p.barrier == Barrier::Open && locked.is_none_or(|l| l.dir == p.dir))
        .filter_map(|p| plan.iter().position(|r| r.at == room.at.step(p.dir)))
        .filter(|&j| {
            // The previous generator gated only optional single-exit treasure rooms.
            let dest = &plan[j];
            j != 0
                && dest.archetype != family.lair
                && dest.links.as_ref().is_some_and(|links| links.len() == 1)
                && dest.objects.iter().any(|o| {
                    family
                        .objects
                        .iter()
                        .any(|d| d.id == o.id && d.kind == Kind::Chest)
                })
        });
    let target = targets.next()?;
    targets.next().is_none().then_some(target)
}

fn expedition(mut value: Value, book: &Book, start: Option<Value>) -> Result<Expedition> {
    let source = value
        .pointer_mut("/spec/source")
        .context("Missing expedition source")?;
    *source = match source.as_str() {
        Some("Contract") => "Generated",
        Some("Story") => "Authored",
        _ => bail!("Unknown expedition source"),
    }
    .into();
    let destination: Destination = serde_json::from_value(value["spec"].clone())?;
    let family = destination.definition(book);
    let mut rooms: Vec<PreviousRoom> = serde_json::from_value(value["rooms"].take())?;
    ensure!((1..=22).contains(&rooms.len()), "Invalid dungeon size");
    let start: Option<Vec<PreviousRoom>> = start.map(serde_json::from_value).transpose()?;
    let mut placements = vec![];
    let mut plan = vec![];
    for (i, r) in rooms.iter_mut().enumerate() {
        ensure!(
            r.cleared.is_none() || r.enemy.is_none(),
            "Contradictory encounter"
        );
        if let Some(lead) = r.cleared.as_ref().or(r.enemy.as_ref()) {
            placements.push((i, lead.clone(), r.cleared.is_some()));
        }
        for object in &mut r.room.objects {
            if let Some(label) = &mut object.hazard {
                *label = family
                    .and_then(|f| f.exploration.traps.iter().find(|h| h.name == *label))
                    .context("Unknown saved hazard")?
                    .id
                    .clone();
            }
        }
        plan.push(RoomPlan {
            room: r.room.clone(),
            links: Some(std::mem::take(&mut r.links)),
            enemy: r.enemy.take(),
        });
    }
    let paths =
        connections(&plan, family).map_err(|_| anyhow::anyhow!("Invalid saved passages"))?;
    for (i, r) in rooms.iter_mut().enumerate() {
        for o in &mut r.room.objects {
            let barrier = match family
                .and_then(|f| f.objects.iter().find(|def| def.id == o.id))
                .map(|def| def.kind)
            {
                Some(Kind::Gate) if o.locked => Barrier::Locked,
                Some(Kind::Gate) => {
                    o.open = true;
                    o.passage_to =
                        family.and_then(|f| unlocked_gate(i, &plan, f, start.as_deref()));
                    continue;
                }
                Some(Kind::Lever) if o.open => Barrier::Secret,
                Some(Kind::Lever) => Barrier::Hidden,
                _ => continue,
            };
            o.passage_to = Some(
                paths
                    .iter()
                    .find(|p| p.barrier == barrier && p.ends.contains(&i))
                    .and_then(|p| p.other(i))
                    .context("Orphaned passage control")?,
            );
        }
    }
    value["rooms"] = serde_json::to_value(rooms.into_iter().map(|r| r.room).collect::<Vec<_>>())?;
    value["paths"] = serde_json::to_value(paths)?;
    value["groups"] = json!([]);
    value["engaged"] = Value::Null;
    value["activity"] = json!([]);
    value["reactions"] = (destination.seed() ^ 0x1ac4).into();
    let mut active = value["encounter"].take();
    let mut escaped = value["escaped"].take();
    let peace = value["accord"].as_bool().unwrap_or(false);
    let victory = value["boss_defeated"]
        .as_bool()
        .context("Missing saved outcome")?;
    let mut run: Expedition = serde_json::from_value(value)?;
    // A negotiated departure used to remove the guardian from its lair.
    if peace {
        let f = family.context("Missing family for saved accord")?;
        let home = run
            .rooms
            .iter()
            .position(|r| r.archetype == f.lair)
            .context("Missing lair for saved accord")?;
        ensure!(
            !placements.iter().any(|(i, _, _)| *i == home),
            "Occupied lair after accord"
        );
        run.place_group(book, home, &f.boss)
            .map_err(|_| anyhow::anyhow!("Invalid saved guardian"))?;
        let group = run.groups.last_mut().context("Missing guardian")?;
        group.resolution = GroupResolution::Peace;
        group.members.clear();
    }
    for (i, lead, cleared) in placements {
        run.place_group(book, i, &lead)
            .map_err(|_| anyhow::anyhow!("Invalid saved opponent"))?;
        let group = run.groups.last_mut().context("Missing converted group")?;
        group.population = None;
        group.attitude = Attitude::Hostile;
        if cleared {
            group.resolution = GroupResolution::Victory;
            group.members.clear();
        }
    }
    ensure!(
        run.guardian_defeated() == victory && run.accord() == peace,
        "Contradictory guardian outcome"
    );
    let mut transfer = |v: &mut Value, engaged: bool| -> Result<()> {
        upgrade_battle(v)?;
        let battle: Box<Encounter> = serde_json::from_value(v.take())?;
        let (i, group) = run
            .groups
            .iter_mut()
            .enumerate()
            .find(|(_, g)| g.home == usize::from(battle.room))
            .context("Missing battle participants")?;
        ensure!(
            group.present() && !group.members.is_empty(),
            "Duplicate saved opponent"
        );
        group.members.clear();
        if engaged {
            ensure!(
                run.position == group.location,
                "Invalid active encounter location"
            );
            run.engaged = Some(i);
            run.encounter = Some(battle);
        } else {
            group.suspended = Some(battle);
            run.activity = vec![engine::adventure::Activity::Escaped(i)];
        }
        Ok(())
    };
    if !active.is_null() {
        transfer(&mut active, true)?
    }
    for battle in escaped.as_array_mut().context("Invalid saved encounters")? {
        transfer(battle, false)?;
    }
    Ok(run)
}

#[cfg(test)]
mod tests;
