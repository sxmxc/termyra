//! Server-held capabilities. Never accept an epoch from a client.
use super::{CharacterId, Error, Roster, Tx};

pub struct Session<'a> {
    pub(super) roster: Roster<'a>,
    pub(super) id: i64,
    pub(super) epoch: i64,
}

impl<'a> Roster<'a> {
    /// Last committed entry wins. A lost socket never blocks a new admission.
    pub async fn enter(&self, id: CharacterId) -> Result<Session<'a>, Error> {
        let id = i64::try_from(id.0.get()).map_err(|_| Error::Unavailable)?;
        let epoch = sqlx::query_scalar(
            "UPDATE characters SET session_epoch=session_epoch+1
            WHERE realm=$1 AND owner=$2 AND id=$3 AND status='active' RETURNING session_epoch",
        )
        .bind(&self.store.realm)
        .bind(self.owner)
        .bind(id)
        .fetch_optional(&self.store.pool)
        .await?
        .ok_or(Error::Unavailable)?;
        Ok(Session {
            roster: *self,
            id,
            epoch,
        })
    }
}

impl Session<'_> {
    /// Hold the row until the caller commits or aborts the gameplay transaction.
    /// Replacement waits for in-flight work. Never cache the result across commands.
    pub async fn lock(&self, tx: &mut Tx<'_>) -> Result<(), Error> {
        sqlx::query(
            "SELECT id FROM characters WHERE realm=$1 AND owner=$2 AND id=$3
            AND session_epoch=$4 AND status='active' FOR UPDATE",
        )
        .bind(&self.roster.store.realm)
        .bind(self.roster.owner)
        .bind(self.id)
        .bind(self.epoch)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(Error::Unavailable)?;
        Ok(())
    }

    /// A late disconnect must never revoke a newer connection.
    pub async fn leave(self) -> Result<(), Error> {
        sqlx::query(
            "UPDATE characters SET session_epoch=session_epoch+1
            WHERE realm=$1 AND owner=$2 AND id=$3 AND session_epoch=$4",
        )
        .bind(&self.roster.store.realm)
        .bind(self.roster.owner)
        .bind(self.id)
        .bind(self.epoch)
        .execute(&self.roster.store.pool)
        .await?;
        Ok(())
    }
}
