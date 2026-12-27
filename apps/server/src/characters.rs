//! Scope every operation to a trusted realm configuration and redeemed lease.
mod read;
pub use read::{Inspection, Page, Status, Summary};
pub mod play;
mod session;
use game_content::Registry;
use game_rules::{
    CharacterId,
    content::Definitions,
    creation::{Draft, Invalid},
};
use serde::Serialize;
pub use session::Session;
use sqlx::{PgPool, Postgres, Transaction};
use std::num::{NonZeroU8, NonZeroU128};

#[derive(Debug)]
pub enum Error {
    Invalid(Invalid),
    Content(String),
    NameTaken,
    NoSlot,
    Unavailable,
    ActionUnavailable,
    RequestConflict,
    Storage(sqlx::Error),
}
impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        Self::Storage(err)
    }
}

pub struct Store {
    pool: PgPool,
    realm: String,
    slots: NonZeroU8,
    catalog: Registry,
    release: Vec<u8>,
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    Delete,
    Restore,
    Retire,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Action<'a> {
    Create(&'a Draft),
    Manage(Change, CharacterId),
    // Only a trusted adventure resolution may supply this event.
    Death(CharacterId, i64),
}
type Tx<'a> = Transaction<'a, Postgres>;

fn character_id(id: i64) -> Result<CharacterId, Error> {
    u64::try_from(id)
        .ok()
        .and_then(std::num::NonZeroU64::new)
        .map(CharacterId)
        .ok_or(Error::Unavailable)
}
impl Store {
    /// Validate before publishing. Existing snapshots always refer to the exact release.
    pub async fn load(
        tx: &mut Tx<'_>,
        pool: PgPool,
        realm: String,
        slots: NonZeroU8,
        catalog: Registry,
    ) -> Result<Self, Error> {
        let json = serde_json::to_string(&catalog).map_err(|e| Error::Content(e.to_string()))?;
        let release = sqlx::query_scalar(
            "INSERT INTO creation_releases(realm,digest,definitions)
            SELECT $1,sha256(convert_to(d::text,'UTF8')),d FROM (SELECT $2::text::jsonb d) source
            ON CONFLICT(realm) DO UPDATE SET realm=excluded.realm
            WHERE creation_releases.definitions=excluded.definitions RETURNING digest",
        )
        .bind(&realm)
        .bind(json)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| {
            Error::Content(
                "Incompatible creation definitions. Restore matching software and data or initialize a fresh installation.".into(),
            )
        })?;
        Ok(Self {
            pool,
            realm,
            slots,
            catalog,
            release,
        })
    }
    pub fn catalog(&self) -> &Definitions {
        self.catalog.data()
    }
    pub fn for_account(&self, account: i64) -> Result<Roster<'_>, Error> {
        if account <= 0 {
            return Err(Error::Unavailable);
        }
        Ok(Roster {
            store: self,
            owner: account,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Roster<'a> {
    store: &'a Store,
    owner: i64,
}

impl Roster<'_> {
    pub async fn create(&self, request: NonZeroU128, draft: &Draft) -> Result<CharacterId, Error> {
        self.apply(request, Action::Create(draft), None).await
    }
    pub async fn manage(
        &self,
        request: NonZeroU128,
        id: CharacterId,
        change: Change,
    ) -> Result<CharacterId, Error> {
        self.apply(request, Action::Manage(change, id), None).await
    }
    /// Internal only. Requires the matching active adventure on a Hardcore realm.
    pub async fn finalize_death(
        &self,
        request: NonZeroU128,
        id: CharacterId,
        adventure: i64,
    ) -> Result<CharacterId, Error> {
        self.apply(request, Action::Death(id, adventure), None)
            .await
    }
    async fn apply(
        &self,
        request: NonZeroU128,
        action: Action<'_>,
        expected_epoch: Option<i64>,
    ) -> Result<CharacterId, Error> {
        let realm = &self.store.realm;
        let key = format!("{request:032x}");
        let input = serde_json::to_string(&action).map_err(|e| Error::Content(e.to_string()))?;
        let mut tx = self.store.pool.begin().await?;
        // Serialize slot accounting and receipt lookups across processes. Different
        // owners contend only on a held name, enforced by the partial unique index.
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,$2))")
            .bind(realm)
            .bind(self.owner)
            .execute(&mut *tx)
            .await?;
        let previous: Option<(i64, bool)> = sqlx::query_as(
            "SELECT character_id,action=$4::text::jsonb
            FROM character_history WHERE realm=$1 AND owner=$2 AND request_id=$3::text::uuid",
        )
        .bind(realm)
        .bind(self.owner)
        .bind(&key)
        .bind(&input)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some((id, same)) = previous {
            tx.rollback().await?;
            return if same {
                character_id(id)
            } else {
                Err(Error::RequestConflict)
            };
        }
        let id = match action {
            Action::Create(draft) => self.insert(&mut tx, draft).await?,
            Action::Manage(change, id) => {
                self.transition(&mut tx, id, Some(change), None, expected_epoch)
                    .await?
            }
            Action::Death(id, adventure) => {
                self.transition(&mut tx, id, None, Some(adventure), None)
                    .await?
            }
        };
        sqlx::query(
            "INSERT INTO character_history(realm,owner,request_id,character_id,action)
            VALUES($1,$2,$3::text::uuid,$4,$5::text::jsonb)",
        )
        .bind(realm)
        .bind(self.owner)
        .bind(key)
        .bind(id)
        .bind(input)
        .execute(&mut *tx)
        .await?;
        let result = character_id(id)?;
        tx.commit().await?;
        Ok(result)
    }
    async fn slot(&self, tx: &mut Tx<'_>) -> Result<(), Error> {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM characters WHERE realm=$1 AND owner=$2 AND status='active'",
        )
        .bind(&self.store.realm)
        .bind(self.owner)
        .fetch_one(&mut **tx)
        .await?;
        if count >= i64::from(self.store.slots.get()) {
            return Err(Error::NoSlot);
        }
        Ok(())
    }
    async fn insert(&self, tx: &mut Tx<'_>, draft: &Draft) -> Result<i64, Error> {
        let realm = &self.store.realm;
        let character = self
            .store
            .catalog()
            .review(draft.clone())
            .map_err(Error::Invalid)?;
        let snapshot =
            serde_json::to_string(&character).map_err(|e| Error::Content(e.to_string()))?;
        self.slot(tx).await?;
        sqlx::query(
            "UPDATE characters SET holds_name=false WHERE realm=$1 AND name_key=$2 AND holds_name
            AND (reserved_until <= clock_timestamp() OR (status='deceased' AND owner=$3))",
        )
        .bind(realm)
        .bind(draft.name.to_ascii_lowercase())
        .bind(self.owner)
        .execute(&mut **tx)
        .await?;
        let id=sqlx::query_scalar("INSERT INTO characters(realm,owner,name,release,creation)
            VALUES ($1,$2,$3,$4,$5::text::jsonb) ON CONFLICT (realm,name_key) WHERE holds_name DO NOTHING RETURNING id")
            .bind(realm).bind(self.owner).bind(&draft.name).bind(&self.store.release).bind(snapshot)
            .fetch_optional(&mut **tx).await?.ok_or(Error::NameTaken)?;
        sqlx::query("INSERT INTO companies(realm,founder) VALUES ($1,$2)")
            .bind(realm)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("INSERT INTO owned_items(realm,character_id,item,creation_index)
            SELECT $1,$2,item,ordinality-1 FROM unnest($3::text[]) WITH ORDINALITY AS kit(item,ordinality)")
            .bind(realm).bind(id).bind(character.grants().iter().map(|grant|grant.item.as_str()).collect::<Vec<_>>())
            .execute(&mut **tx).await?;
        Ok(id)
    }
    async fn transition(
        &self,
        tx: &mut Tx<'_>,
        id: CharacterId,
        change: Option<Change>,
        adventure: Option<i64>,
        expected_epoch: Option<i64>,
    ) -> Result<i64, Error> {
        let id = i64::try_from(id.0.get()).map_err(|_| Error::Unavailable)?;
        let status = match change {
            Some(Change::Restore) => {
                self.slot(tx).await?;
                "active"
            }
            Some(Change::Delete) => "deleted",
            Some(Change::Retire) => "retired",
            None => "deceased",
        };
        let result=sqlx::query("UPDATE characters SET status=$4, adventure_id=NULL,
            reserved_until=CASE $4 WHEN 'active' THEN NULL WHEN 'retired' THEN clock_timestamp()+interval '720 hours'
            ELSE clock_timestamp()+interval '168 hours' END
            WHERE realm=$1 AND owner=$2 AND id=$3 AND holds_name AND ($6::bigint IS NULL OR session_epoch=$6) AND
            CASE $4 WHEN 'active' THEN status='deleted' AND reserved_until>clock_timestamp()
            WHEN 'deceased' THEN status='active' AND adventure_id=$5 AND EXISTS
                (SELECT FROM realms WHERE id=$1 AND ruleset='hardcore_v1')
            ELSE status='active' AND adventure_id IS NULL END")
            .bind(&self.store.realm).bind(self.owner).bind(id).bind(status).bind(adventure).bind(expected_epoch).execute(&mut **tx).await?;
        if result.rows_affected() != 1 {
            return Err(Error::Unavailable);
        }
        Ok(id)
    }
}

/// A review cannot be transferred to another owner or a later incarnation
/// of the same character. Receipt replay is checked before the epoch guard.
pub struct Review<'a> {
    roster: Roster<'a>,
    id: CharacterId,
    change: Change,
    epoch: i64,
}
impl<'a> Roster<'a> {
    pub async fn prepare(&self, id: CharacterId, change: Change) -> Result<Review<'a>, Error> {
        let epoch=sqlx::query_scalar("SELECT session_epoch FROM characters
          WHERE realm=$1 AND owner=$2 AND id=$3 AND holds_name AND adventure_id IS NULL AND
          CASE WHEN $4 THEN status='deleted' AND reserved_until>clock_timestamp() ELSE status='active' END")
          .bind(&self.store.realm).bind(self.owner).bind(i64::try_from(id.0.get()).map_err(|_|Error::Unavailable)?)
          .bind(matches!(change,Change::Restore)).fetch_optional(&self.store.pool).await?.ok_or(Error::Unavailable)?;
        Ok(Review {
            roster: *self,
            id,
            change,
            epoch,
        })
    }
}
impl Review<'_> {
    pub async fn confirm(&self, key: NonZeroU128) -> Result<CharacterId, Error> {
        self.roster
            .apply(key, Action::Manage(self.change, self.id), Some(self.epoch))
            .await
    }
}
