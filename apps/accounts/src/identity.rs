//! Global login identities. Never use these rules for realm character names.
use lettre::Address;
use sqlx::{PgPool, Postgres, Transaction};

/// Run only on the dedicated account database.
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!().run(pool).await
}

pub struct Username(String);
pub struct Email(pub(crate) Address);

#[derive(Debug, PartialEq, Eq)]
pub enum InvalidIdentifier {
    UsernameLength,
    InitialLetterRequired,
    UnsupportedCharacter,
    ConsecutiveOrTrailingUnderscore,
    ReservedUsername,
    InvalidEmail,
}

impl Username {
    pub fn parse(raw: &str) -> Result<Self, InvalidIdentifier> {
        use InvalidIdentifier::*;
        if !(3..=24).contains(&raw.len()) {
            return Err(UsernameLength);
        }
        if !raw.as_bytes()[0].is_ascii_alphabetic() {
            return Err(InitialLetterRequired);
        }
        if !raw.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(UnsupportedCharacter);
        }
        if raw.ends_with('_') || raw.contains("__") {
            return Err(ConsecutiveOrTrailingUnderscore);
        }
        if matches!(
            raw.to_ascii_lowercase().as_str(),
            "admin"
                | "administrator"
                | "moderator"
                | "system"
                | "server"
                | "gamemaster"
                | "support"
        ) {
            return Err(ReservedUsername);
        }
        Ok(Self(raw.to_owned()))
    }
}

impl Email {
    pub fn parse(raw: &str) -> Result<Self, InvalidIdentifier> {
        if raw.len() > 254 || raw.chars().any(char::is_control) {
            return Err(InvalidIdentifier::InvalidEmail);
        }
        raw.parse()
            .map(Self)
            .map_err(|_| InvalidIdentifier::InvalidEmail)
    }
}

pub enum Login {
    Username(Username),
    Email(Email),
}

impl Login {
    pub fn parse(raw: &str) -> Result<Self, InvalidIdentifier> {
        if raw.contains('@') {
            Email::parse(raw).map(Self::Email)
        } else {
            Username::parse(raw).map(Self::Username)
        }
    }

    /// Lookup alone never authorizes access. Match the collation of each generated key.
    pub async fn lookup(&self, pool: &PgPool) -> Result<Option<AccountId>, StorageError> {
        let (sql, value) = match self {
            Self::Username(name) => (
                r#"SELECT id FROM accounts WHERE username_key = lower($1::text COLLATE "C")"#,
                name.0.as_str(),
            ),
            Self::Email(email) => (
                r#"SELECT id FROM accounts WHERE email_key = lower($1::text COLLATE "pg_unicode_fast") COLLATE "C""#,
                email.0.as_ref(),
            ),
        };
        sqlx::query_scalar(sql)
            .bind(value)
            .fetch_optional(pool)
            .await
            .map(|id| id.map(AccountId))
            .map_err(|_| StorageError::Unavailable)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct AccountId(i64);
impl AccountId {
    pub fn value(&self) -> i64 {
        self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum StorageError {
    Conflict,
    Unavailable,
}

/// Part of the caller's registration transaction. Never return database details to clients.
pub async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    username: &Username,
    email: &Email,
) -> Result<AccountId, StorageError> {
    sqlx::query_scalar(
        "INSERT INTO accounts(username, email) VALUES($1, $2) ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(&username.0)
    .bind(email.0.as_ref() as &str)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| StorageError::Unavailable)?
    .map(AccountId)
    .ok_or(StorageError::Conflict)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation() {
        for valid in ["Ab1", "One_2_Three", "A12345678901234567890123"] {
            assert!(Username::parse(valid).is_ok());
        }
        for invalid in [
            "ab",
            "A123456789012345678901234",
            "_me",
            "9me",
            "A__b",
            "Joe_",
            "A bé",
            "abé",
            "a@b",
            "a.b",
            "a\nb",
        ] {
            assert!(Username::parse(invalid).is_err());
        }
        for reserved in [
            "Admin",
            "ADMINISTRATOR",
            "Moderator",
            "SYSTEM",
            "server",
            "GameMaster",
            "Support",
        ] {
            assert!(matches!(
                Username::parse(reserved),
                Err(InvalidIdentifier::ReservedUsername)
            ));
        }
        for invalid in ["user@", "a@b@c", "a\n@b.com", "@example.org"] {
            assert!(Login::parse(invalid).is_err());
        }
    }

    async fn create(pool: &PgPool, name: &str, address: &str) -> Result<AccountId, StorageError> {
        let mut tx = pool.begin().await.unwrap();
        let id = insert(
            &mut tx,
            &Username::parse(name).unwrap(),
            &Email::parse(address).unwrap(),
        )
        .await?;
        tx.commit().await.unwrap();
        Ok(id)
    }

    #[sqlx::test(migrations = false)]
    async fn canonical_identity(pool: PgPool) {
        migrate(&pool).await.unwrap();
        let id = create(&pool, "MiX_1", "A.B+Tag@Example.org").await.unwrap();
        migrate(&pool).await.unwrap();
        for login in ["mix_1", "MIX_1", "a.b+TAG@example.ORG"] {
            assert_eq!(
                Login::parse(login)
                    .unwrap()
                    .lookup(&pool)
                    .await
                    .unwrap()
                    .as_ref(),
                Some(&id)
            );
        }
        let row: (String, String) = sqlx::query_as("SELECT username,email FROM accounts")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(row, ("MiX_1".into(), "A.B+Tag@Example.org".into()));
        assert_eq!(
            create(&pool, "Other", "a.b+tag@example.org").await,
            Err(StorageError::Conflict)
        );
        create(&pool, "Other", "a.b@example.org").await.unwrap();
        create(&pool, "Third", "ab+tag@example.org").await.unwrap();
        let mut tx = pool.begin().await.unwrap();
        insert(
            &mut tx,
            &Username::parse("Undo").unwrap(),
            &Email::parse("undo@example.org").unwrap(),
        )
        .await
        .unwrap();
        tx.rollback().await.unwrap();
        assert!(
            Login::parse("Undo")
                .unwrap()
                .lookup(&pool)
                .await
                .unwrap()
                .is_none()
        );
        for (left, right) in [
            (("RaCe", "one@example.org"), ("race", "two@example.org")),
            (("Alpha", "Same@example.org"), ("Beta", "same@EXAMPLE.ORG")),
        ] {
            let (a, b) = tokio::join!(
                create(&pool, left.0, left.1),
                create(&pool, right.0, right.1)
            );
            assert!(matches!(
                (a, b),
                (Ok(_), Err(StorageError::Conflict)) | (Err(StorageError::Conflict), Ok(_))
            ));
        }
    }
}
