use crate::{
    App,
    credentials::{digest, token},
};
use accounts::{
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

type Reply = axum::response::Result<StatusCode>;
const DOWN: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
fn invalid(field: &'static str) -> Response {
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
        .map_err(|_| StatusCode::BAD_GATEWAY.into_response())?;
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
    let input = payload(data)?;
    let name = Username::parse(&input.username).map_err(|_| invalid("username"))?;
    let email = Email::parse(&input.email).map_err(|_| invalid("email"))?;
    if !(15..=128).contains(&input.password.chars().count())
        || input.password.chars().any(char::is_control)
    {
        return Err(invalid("password").into());
    }
    app.limits
        .admit("register", &input.email.to_lowercase(), 5)?;
    let hash = app.passwords.create(input.password).await?;
    let code = token();
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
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
    let code = token();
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
