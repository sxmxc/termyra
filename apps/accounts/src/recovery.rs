//! Queue before lookup so account existence and SMTP latency do not affect responses.
use crate::{
    App,
    credentials::{digest, token},
    registration::payload,
};
use accounts::{
    email::{Mailer, Purpose},
    identity::Email,
};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use protocol::account::{Forgot, Reset};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::mpsc::Receiver;

const DOWN: StatusCode = StatusCode::SERVICE_UNAVAILABLE;

pub async fn forgot(
    State(app): State<Arc<App>>,
    data: Result<Json<Forgot>, JsonRejection>,
) -> Result<StatusCode, StatusCode> {
    let input = payload(data)?;
    if Email::parse(&input.email).is_ok()
        && app
            .limits
            .admit("forgot", &input.email.to_lowercase(), 3)
            .is_ok()
    {
        app.recovery.try_send(input.email).map_err(|_| DOWN)?;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn worker(mut inbox: Receiver<String>, pool: PgPool, mailer: Arc<Mailer>) {
    while let Some(address) = inbox.recv().await {
        let Ok(code) = token() else {
            eprintln!("Recovery token generation unavailable");
            continue;
        };
        let recipient: Result<Option<String>, _> = sqlx::query_scalar(
            r#"UPDATE credentials c SET reset_digest=$1,
 reset_expires=clock_timestamp()+interval '15 minutes'
 FROM accounts a WHERE a.id=c.account_id AND c.verified_at IS NOT NULL
 AND c.suspended_at IS NULL AND a.email_key=lower($2::text COLLATE "pg_unicode_fast") COLLATE "C"
 RETURNING a.email"#,
        )
        .bind(digest(&code))
        .bind(address)
        .fetch_optional(&pool)
        .await;
        match recipient {
            Ok(Some(email)) => {
                if mailer
                    .send(&email, Purpose::ResetPassword, &code)
                    .await
                    .is_err()
                {
                    eprintln!("Recovery delivery unavailable")
                }
            }
            Ok(None) => {}
            Err(_) => eprintln!("Recovery store unavailable"),
        }
    }
}

pub async fn reset(
    State(app): State<Arc<App>>,
    data: Result<Json<Reset>, JsonRejection>,
) -> axum::response::Result<StatusCode> {
    let input = payload(data)?;
    if !crate::credentials::valid_password(&input.password) {
        return Err(crate::registration::invalid("password").into());
    }
    app.limits.admit("reset", &input.email.to_lowercase(), 8)?;
    let hash = app.passwords.create(input.password).await?;
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
    const REPLACE: &str = r#"UPDATE credentials c SET password_hash=$1,reset_digest=NULL,reset_expires=NULL
 FROM accounts a WHERE a.id=c.account_id AND a.email_key=lower($2::text COLLATE "pg_unicode_fast") COLLATE "C"
 AND c.suspended_at IS NULL AND c.verified_at IS NOT NULL
 AND c.reset_digest=$3 AND c.reset_expires>clock_timestamp() RETURNING c.account_id"#;
    let id: i64 = sqlx::query_scalar(REPLACE)
        .bind(hash)
        .bind(input.email)
        .bind(digest(&input.code))
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| DOWN)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    sqlx::query("DELETE FROM sessions WHERE account_id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|_| DOWN)?;
    tx.commit().await.map_err(|_| DOWN)?;
    Ok(StatusCode::NO_CONTENT)
}
