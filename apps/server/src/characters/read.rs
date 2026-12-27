//! Reads are scoped to a redeemed owner and realm, including archived characters.
use super::{CharacterId, Draft, Error, Roster, character_id};
use game_rules::combat::Discipline;
use game_rules::creation::{Actor, Grant};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Active,
    Recoverable,
    Expired,
    Retired,
    Deceased,
}

#[derive(Debug, Deserialize)]
pub struct Readiness {
    pub hp: u16,
    pub max_hp: u16,
    pub armor: u16,
    pub resource: String,
    pub points: u8,
    pub capacity: u8,
    pub expedition: bool,
}
#[derive(Debug)]
pub struct Summary {
    pub readiness: Option<Readiness>,
    pub id: CharacterId,
    pub name: String,
    pub race: String,
    pub class: String,
    pub level: Option<u8>,
    /// Authored labels from the creation release. Pre-split releases have no
    /// display names. Never substitute a content ID or a later release's label.
    pub background: Option<String>,
    pub package: Option<String>,
    pub attributes: Option<[u8; 6]>,
    pub trained: Option<u32>,
    pub items: u32,
    pub recover_until: Option<String>,
    pub race_name: Option<String>,
    pub class_name: Option<String>,
    pub status: Status,
}

pub struct Page {
    pub used: u32,
    pub entries: Vec<Summary>,
    pub more: bool,
}

/// Original grants are provenance, independent of the current owned inventory.
#[derive(Debug)]
pub struct Inspection {
    pub id: CharacterId,
    pub status: Status,
    pub draft: Draft,
    pub level: u8,
    pub actor: Actor,
    pub grants: Vec<Grant>,

    pub inventory: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CreationRecord {
    pub(super) version: u32,
    pub(super) draft: Draft,
    pub(super) level: u8,
    pub(super) actor: Actor,
    pub(super) grants: Vec<Grant>,
}

fn status(value: &str, expired: bool) -> Result<Status, Error> {
    match value {
        "active" => Ok(Status::Active),
        "deleted" if expired => Ok(Status::Expired),
        "deleted" => Ok(Status::Recoverable),
        "retired" => Ok(Status::Retired),
        "deceased" => Ok(Status::Deceased),
        _ => Err(Error::Unavailable),
    }
}

impl Roster<'_> {
    /// Use the last visible ID as the cursor. Keep archived names distinguishable
    /// after reuse and do not require a count over unbounded history.
    pub async fn list(&self, archive: bool, after: Option<CharacterId>) -> Result<Page, Error> {
        const SIZE: usize = 8;
        let cursor =
            i64::try_from(after.map_or(0, |n| n.0.get())).map_err(|_| Error::Unavailable)?;
        #[derive(Deserialize)]
        struct PinnedReadiness {
            #[serde(flatten)]
            stats: Readiness,
            growth: Vec<(u8, u8)>,
            level: u8,
        }
        #[derive(sqlx::FromRow)]
        struct Row {
            id: i64,
            name: String,
            race_id: String,
            class_id: String,
            level: Option<i32>,
            background: Option<String>,
            package: Option<String>,
            attributes: Option<String>,
            trained: Option<i32>,
            items: i64,
            recover_until: Option<String>,
            race_name: Option<String>,
            class_name: Option<String>,
            status: String,
            expired: bool,
            readiness: Option<String>,
        }
        // Page before expanding release JSON. Only send the requested labels
        // across the database boundary, even when each row pins a different release.
        // Capacity and entries must describe the same snapshot even during a
        // concurrent archive or restore. Count only the bounded active roster.
        let mut tx = self.store.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        let used: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM characters WHERE realm=$1 AND owner=$2 AND status='active'",
        )
        .bind(&self.store.realm)
        .bind(self.owner)
        .fetch_one(&mut *tx)
        .await?;
        let rows = sqlx::query_as::<_, Row>(
            "WITH page AS (
                SELECT id, realm, name, release, status, (creation->>'level')::integer AS level,
                       creation#>>'{draft,build,background}' AS bg_id,creation#>>'{draft,build,package}' AS kit_id,
                       creation#>>'{actor,attributes}' AS attributes,jsonb_array_length(creation#>'{actor,training}') AS trained,
                       CASE WHEN status='deleted' AND reserved_until>statement_timestamp() THEN to_char(reserved_until AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI UTC') END AS recover_until,
                       creation#>>'{draft,build,race}' AS race_id,
                       creation#>>'{draft,build,class}' AS class_id,
                       coalesce(reserved_until<=statement_timestamp(),false) AS expired
                FROM characters
                WHERE realm=$1 AND owner=$2 AND (status<>'active')=$3 AND id>$4
                ORDER BY id LIMIT $5
             )
             SELECT p.id, p.name,coalesce((live.state#>>'{hero,level}')::integer,p.level) AS level, p.race_id, p.class_id, p.status, p.expired,
                coalesce(nullif(live.state#>'{hero,attributes}','[0,0,0,0,0,0]'::jsonb)::text,p.attributes) AS attributes,p.trained,p.recover_until,
                CASE WHEN p.status='active' AND live.character_id IS NOT NULL THEN jsonb_build_object(
                        'hp',live.state#>'{hero,hp}','max_hp',live.state#>'{hero,max_hp}',
                        'armor',live.state#>'{hero,ac}','points',live.state#>'{hero,points}',
                        'level',live.state#>'{hero,level}','expedition',(live.state->'context') ? 'Dungeon',
                        'resource',c->'resource','capacity',c->'capacity','growth',c->'growth')::text END AS readiness,
                COALESCE((SELECT jsonb_array_length(s.state->'pack')::bigint +
                    (SELECT count(*) FROM jsonb_array_elements(s.state#>'{inventory,stacks}') x WHERE x->>'room' IS NULL)
                    FROM play_states s WHERE s.realm=p.realm AND s.character_id=p.id AND s.owner=$2 AND s.state#>'{inventory,stacks}' IS NOT NULL),
                    (SELECT count(*) FROM owned_items i WHERE i.realm=p.realm AND i.character_id=p.id)) AS items,
                (SELECT b->>'display_name' FROM jsonb_array_elements(r.definitions#>'{definitions,backgrounds}') b WHERE b->>'id'=p.bg_id) AS background,
                (SELECT k->>'display_name' FROM jsonb_array_elements(r.definitions#>'{definitions,packages}') k WHERE k->>'id'=p.kit_id) AS package,
                (SELECT race->>'display_name'
                 FROM jsonb_array_elements(r.definitions#>'{definitions,races}') race
                 WHERE race->>'id'=p.race_id) AS race_name,
                (SELECT class->>'display_name'
                 FROM jsonb_array_elements(r.definitions#>'{definitions,classes}') class
                 WHERE class->>'id'=p.class_id) AS class_name
             FROM page p JOIN creation_releases r ON r.realm=p.realm AND r.digest=p.release
             LEFT JOIN play_states live ON live.realm=p.realm AND live.owner=$2 AND live.character_id=p.id
             LEFT JOIN play_releases pr ON pr.realm=live.realm AND pr.digest=live.release AND p.status='active'
             LEFT JOIN LATERAL jsonb_array_elements(pr.definitions->'classes') c
                ON c->>'id'=live.state#>>'{hero,class}'
             ORDER BY p.id",
        )
        .bind(&self.store.realm)
        .bind(self.owner)
        .bind(archive)
        .bind(cursor)
        .bind((SIZE + 1) as i64)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let more = rows.len() > SIZE;
        let mut entries = Vec::new();
        for row in rows.into_iter().take(SIZE) {
            entries.push(Summary {
                readiness: row
                    .readiness
                    .as_deref()
                    .map(serde_json::from_str::<PinnedReadiness>)
                    .transpose()
                    .map_err(|_| Error::Unavailable)?
                    .map(|mut pinned| {
                        pinned.stats.capacity = Discipline::capacity_at(
                            pinned.stats.capacity,
                            &pinned.growth,
                            pinned.level,
                        );
                        pinned.stats
                    }),
                id: character_id(row.id)?,
                name: row.name,
                race: row.race_id,
                class: row.class_id,
                level: row
                    .level
                    .map(u8::try_from)
                    .transpose()
                    .map_err(|_| Error::Unavailable)?,
                background: row.background,
                package: row.package,
                recover_until: row.recover_until,
                attributes: row.attributes.and_then(|s| serde_json::from_str(&s).ok()),
                trained: row.trained.and_then(|n| n.try_into().ok()),
                items: row.items.try_into().map_err(|_| Error::Unavailable)?,
                race_name: row.race_name,
                class_name: row.class_name,
                status: status(&row.status, row.expired)?,
            });
        }
        Ok(Page {
            used: u32::try_from(used).map_err(|_| Error::Unavailable)?,
            entries,
            more,
        })
    }

    /// Inspect the immutable creation snapshot without replaying today’s grants.
    pub async fn inspect(&self, id: CharacterId) -> Result<Inspection, Error> {
        let mut connection = self.store.pool.acquire().await?;
        self.snapshot(id, &mut connection).await
    }
    pub(super) async fn snapshot(
        &self,
        id: CharacterId,
        connection: &mut sqlx::PgConnection,
    ) -> Result<Inspection, Error> {
        type Snapshot = (String, bool, String, Vec<String>);
        let (state,expired,json,inventory):Snapshot=sqlx::query_as(
            "SELECT c.status,coalesce(c.reserved_until<=statement_timestamp(),false),c.creation::text,
                ARRAY(SELECT item FROM owned_items i WHERE i.realm=c.realm AND i.character_id=c.id ORDER BY i.id)
             FROM characters c WHERE c.realm=$1 AND c.owner=$2 AND c.id=$3 AND c.release=$4")
            .bind(&self.store.realm).bind(self.owner)
            .bind(i64::try_from(id.0.get()).map_err(|_|Error::Unavailable)?)
            .bind(&self.store.release).fetch_optional(connection).await?.ok_or(Error::Unavailable)?;
        let record: CreationRecord =
            serde_json::from_str(&json).map_err(|e| Error::Content(e.to_string()))?;
        if record.version != 1 {
            return Err(Error::Content("unsupported creation snapshot".into()));
        }
        Ok(Inspection {
            id,
            status: status(&state, expired)?,
            draft: record.draft,
            level: record.level,
            actor: record.actor,
            grants: record.grants,
            inventory,
        })
    }

    /// A suggestion does not claim a name. Creation always rechecks under the unique index.
    pub async fn suggest(&self, race: &str, draw: u64) -> Result<Option<String>, Error> {
        let candidates: Vec<_> = self
            .store
            .catalog()
            .suggestions(race, draw)
            .map_err(Error::Invalid)?
            .collect();
        Ok(sqlx::query_scalar(
            "SELECT candidate FROM unnest($1::text[]) WITH ORDINALITY AS pool(candidate,n)
             WHERE NOT EXISTS (
                 SELECT FROM characters WHERE realm=$2 AND holds_name
                   AND name_key=lower(candidate COLLATE \"C\")
                   AND (reserved_until IS NULL OR reserved_until>statement_timestamp())
                   AND NOT (status='deceased' AND owner=$3))
             ORDER BY n LIMIT 1",
        )
        .bind(candidates)
        .bind(&self.store.realm)
        .bind(self.owner)
        .fetch_optional(&self.store.pool)
        .await?)
    }
}
