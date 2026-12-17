//! Reads are scoped to a redeemed owner and realm, including archived characters.
use super::{CharacterId, Draft, Error, Roster, character_id};
use engine::creation::{Actor, Grant};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Active,
    Recoverable,
    Expired,
    Retired,
    Deceased,
}

#[derive(Debug)]
pub struct Summary {
    pub id: CharacterId,
    pub name: String,
    pub race: String,
    pub class: String,
    pub status: Status,
}

pub struct Page {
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
struct CreationRecord {
    version: u32,
    draft: Draft,
    level: u8,
    actor: Actor,
    grants: Vec<Grant>,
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
        let rows:Vec<(i64,String,String,String,String,bool)>=sqlx::query_as(
            "SELECT id,name,creation#>>'{draft,build,race}',creation#>>'{draft,build,class}',status,
                    coalesce(reserved_until<=statement_timestamp(),false)
             FROM characters WHERE realm=$1 AND owner=$2 AND (status<>'active')=$3 AND id>$4
             ORDER BY id LIMIT $5")
            .bind(&self.store.realm).bind(self.owner).bind(archive).bind(cursor).bind((SIZE+1) as i64)
            .fetch_all(&self.store.pool).await?;
        let more = rows.len() > SIZE;
        let mut entries = Vec::new();
        for (id, name, race, class, state, expired) in rows.into_iter().take(SIZE) {
            entries.push(Summary {
                id: character_id(id)?,
                name,
                race,
                class,
                status: status(&state, expired)?,
            });
        }
        Ok(Page { entries, more })
    }

    /// Inspect the immutable creation snapshot without replaying today’s grants.
    pub async fn inspect(&self, id: CharacterId) -> Result<Inspection, Error> {
        let (state,expired,json,inventory):(String,bool,String,Vec<String>)=sqlx::query_as(
            "SELECT c.status,coalesce(c.reserved_until<=statement_timestamp(),false),c.creation::text,
                ARRAY(SELECT item FROM owned_items i WHERE i.realm=c.realm AND i.character_id=c.id ORDER BY i.id)
             FROM characters c WHERE c.realm=$1 AND c.owner=$2 AND c.id=$3")
            .bind(&self.store.realm).bind(self.owner)
            .bind(i64::try_from(id.0.get()).map_err(|_|Error::Unavailable)?)
            .fetch_optional(&self.store.pool).await?.ok_or(Error::Unavailable)?;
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
