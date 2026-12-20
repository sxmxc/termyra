use crate::{
    App,
    credentials::{digest, token},
};
use crate::{
    email::Purpose,
    identity::{self, Email, StorageError, Username},
};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use protocol::account::{Register, Resend, Verify};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Open,
    Invite,
    Closed,
}
impl Mode {
    pub fn load() -> anyhow::Result<Self> {
        match std::env::var("REGISTRATION_MODE").as_deref() {
            Ok("open") | Err(std::env::VarError::NotPresent) => Ok(Self::Open),
            Ok("invite") => Ok(Self::Invite),
            Ok("closed") => Ok(Self::Closed),
            _ => anyhow::bail!("Invalid REGISTRATION_MODE"),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Invite => "invite",
            Self::Closed => "closed",
        }
    }
}

pub(super) async fn admin(pool: &sqlx::PgPool, revoke: Option<&String>) -> anyhow::Result<()> {
    use anyhow::Context;
    if let Some(id) = revoke {
        let result = sqlx::query("DELETE FROM invitations WHERE id=$1")
            .bind(id.parse::<i64>()?)
            .execute(pool)
            .await
            .ok()
            .context("Cannot revoke invitation")?;
        anyhow::ensure!(
            result.rows_affected() == 1,
            "No outstanding invitation with that ID"
        );
        return Ok(());
    }
    let secret = token().ok().context("Cannot generate invitation")?;
    let id:i64=sqlx::query_scalar("INSERT INTO invitations(digest,expires_at) VALUES ($1,clock_timestamp()+interval '48 hours') RETURNING id")
        .bind(digest(&secret)).fetch_one(pool).await.ok().context("Cannot issue invitation")?;
    // Only the invite CLI reaches this point. Compose exec connects stdout to
    // the requesting administrator. Keep the secret out of tracing and errors.
    println!("Invitation {id} (48 hours, one use): {secret}");
    Ok(())
}

type Reply = axum::response::Result<StatusCode>;
const DOWN: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
pub(super) fn invalid(field: &'static str) -> Response {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        [("x-invalid-field", field)],
    )
        .into_response()
}

async fn deliver(app: &App, email: &str, code: &str) -> Reply {
    app.mailer
        .send(email, Purpose::VerifyEmail, code)
        .await
        .map_err(|_| StatusCode::ACCEPTED.into_response())?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) fn payload<T>(data: Result<Json<T>, JsonRejection>) -> Result<T, StatusCode> {
    data.map(|Json(v)| v).map_err(|e| {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            e.status()
        } else {
            StatusCode::BAD_REQUEST
        }
    })
}

pub async fn register(
    State(app): State<Arc<App>>,
    data: Result<Json<Register>, JsonRejection>,
) -> Reply {
    if app.registration == Mode::Closed {
        return Err(StatusCode::FORBIDDEN.into());
    }
    let input = payload(data)?;
    let name = Username::parse(&input.username).map_err(|_| invalid("username"))?;
    let email = Email::parse(&input.email).map_err(|_| invalid("email"))?;
    if !crate::credentials::valid_password(&input.password) {
        return Err(invalid("password").into());
    }
    app.limits
        .admit("register", &input.email.to_lowercase(), 5)?;
    if app.registration == Mode::Invite
        && !input
            .invitation
            .as_deref()
            .is_some_and(protocol::valid_secret)
    {
        return Err(invalid("invitation").into());
    }
    let hash = app.passwords.create(input.password).await?;
    let code = token()?;
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
    // DELETE locks the row. A conflict or any later error rolls redemption back.
    if app.registration == Mode::Invite {
        let result =
            sqlx::query("DELETE FROM invitations WHERE digest=$1 AND expires_at>clock_timestamp()")
                .bind(digest(input.invitation.as_deref().unwrap_or_default()))
                .execute(&mut *tx)
                .await
                .map_err(|_| DOWN)?;
        if result.rows_affected() != 1 {
            return Err(invalid("invitation").into());
        }
    }
    let id = identity::insert(&mut tx, &name, &email)
        .await
        .map_err(|e| match e {
            StorageError::Conflict => StatusCode::CONFLICT,
            StorageError::Unavailable => DOWN,
        })?;
    sqlx::query(
        "INSERT INTO credentials(account_id,password_hash,verification_digest,verification_expires)
 VALUES ($1,$2,$3,clock_timestamp()+interval '30 minutes')",
    )
    .bind(id.value())
    .bind(hash)
    .bind(digest(&code))
    .execute(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    tx.commit().await.map_err(|_| DOWN)?;
    deliver(&app, &input.email, &code).await
}

// Check the password outside a transaction. Fence subsequent writes with the hash
// we actually checked so a concurrent password change invalidates this attempt.
async fn pending(
    app: &App,
    email: &str,
    password: String,
) -> Result<(i64, String, String), StatusCode> {
    Email::parse(email).map_err(|_| StatusCode::UNAUTHORIZED)?;
    app.limits.admit("pending", &email.to_lowercase(), 10)?;
    let row: Option<(i64, String, String)> = sqlx::query_as(
        r#"SELECT id,email,password_hash FROM accounts
 JOIN credentials ON account_id=id WHERE verified_at IS NULL AND
 email_key=lower($1::text COLLATE "pg_unicode_fast") COLLATE "C""#,
    )
    .bind(email)
    .fetch_optional(&app.pool)
    .await
    .map_err(|_| DOWN)?;
    app.passwords
        .check(password, row.as_ref().map(|v| v.2.clone()))
        .await?;
    row.ok_or(StatusCode::UNAUTHORIZED)
}

pub async fn resend(
    State(app): State<Arc<App>>,
    data: Result<Json<Resend>, JsonRejection>,
) -> Reply {
    let input = payload(data)?;
    let (id, email, hash) = pending(&app, &input.email, input.password).await?;
    app.limits.admit("resend", &email, 3)?;
    let code = token()?;
    let updated = sqlx::query(
        "UPDATE credentials SET verification_digest=$1,
 verification_expires=clock_timestamp()+interval '30 minutes'
 WHERE account_id=$2 AND password_hash=$3 AND verified_at IS NULL",
    )
    .bind(digest(&code))
    .bind(id)
    .bind(hash)
    .execute(&app.pool)
    .await
    .map_err(|_| DOWN)?;
    if updated.rows_affected() != 1 {
        return Err(StatusCode::UNAUTHORIZED.into());
    }
    deliver(&app, &email, &code).await
}

pub async fn verify(
    State(app): State<Arc<App>>,
    data: Result<Json<Verify>, JsonRejection>,
) -> Reply {
    let input = payload(data)?;
    let (id, _, hash) = pending(&app, &input.email, input.password).await?;
    let updated = sqlx::query(
        "UPDATE credentials SET verified_at=clock_timestamp(),
 verification_digest=NULL, verification_expires=NULL
 WHERE account_id=$1 AND password_hash=$2 AND verified_at IS NULL
 AND verification_digest=$3 AND verification_expires>clock_timestamp()",
    )
    .bind(id)
    .bind(hash)
    .bind(digest(&input.code))
    .execute(&app.pool)
    .await
    .map_err(|_| DOWN)?;
    if updated.rows_affected() != 1 {
        return Err(StatusCode::UNAUTHORIZED.into());
    }
    Ok(StatusCode::NO_CONTENT)
}
