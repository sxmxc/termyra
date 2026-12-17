use crate::{
    App,
    credentials::{digest, token},
    registration::payload,
};
use accounts::identity::Login as Identifier;
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use protocol::account::Login;
use std::sync::Arc;
const DENIED: StatusCode = StatusCode::UNAUTHORIZED;
const DOWN: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
const COOKIE: &str = "__Host-session=";

fn cookie(value: &str) -> Response {
    let expiry = if value.is_empty() { "; Max-Age=0" } else { "" };
    (
        StatusCode::NO_CONTENT,
        [(
            header::SET_COOKIE,
            format!("{COOKIE}{value}; Path=/; Secure; HttpOnly; SameSite=Strict{expiry}"),
        )],
    )
        .into_response()
}

fn session(headers: &HeaderMap) -> Result<Vec<u8>, StatusCode> {
    let mut values = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| s.split(';'))
        .filter_map(|pair| pair.trim().strip_prefix(COOKIE));
    let value = values.next().ok_or(DENIED)?;
    if values.next().is_some() || value.len() != 32 || !value.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(DENIED);
    }
    Ok(digest(value))
}

pub async fn login(
    State(app): State<Arc<App>>,
    data: Result<Json<Login>, JsonRejection>,
) -> Result<Response, StatusCode> {
    let input = payload(data)?;
    app.limits
        .admit("login", &input.identifier.to_lowercase(), 8)?;
    let id = match Identifier::parse(&input.identifier) {
        Ok(identifier) => identifier
            .lookup(&app.pool)
            .await
            .map_err(|_| DOWN)?
            .map(|id| id.value()),
        Err(_) => None,
    };
    let row: Option<(String, bool)> = sqlx::query_as(
        "SELECT password_hash, verified_at IS NOT NULL
 FROM credentials WHERE account_id=$1 AND suspended_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&app.pool)
    .await
    .map_err(|_| DOWN)?;
    app.passwords
        .check(input.password, row.as_ref().map(|r| r.0.clone()))
        .await?;
    let (hash, verified) = row.ok_or(DENIED)?;
    if !verified {
        return Err(StatusCode::FORBIDDEN);
    }
    let secret = token();
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
    // Serialize new sessions with suspension and password replacement.
    let owner: i64 = sqlx::query_scalar(
        "SELECT account_id FROM credentials WHERE account_id=$1
 AND password_hash=$2 AND verified_at IS NOT NULL AND suspended_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .bind(hash)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| DOWN)?
    .ok_or(DENIED)?;
    sqlx::query(
        "DELETE FROM sessions WHERE account_id=$1 AND
 (expires_at<=now() OR last_used<=now()-interval '30 minutes')",
    )
    .bind(owner)
    .execute(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    let created = sqlx::query(
        "INSERT INTO sessions(account_id,digest)
 SELECT $1,$2 WHERE (SELECT count(*) FROM sessions WHERE account_id=$1)<32",
    )
    .bind(owner)
    .bind(digest(&secret))
    .execute(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    if created.rows_affected() != 1 {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    tx.commit().await.map_err(|_| DOWN)?;
    Ok(cookie(&secret))
}

pub async fn current(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    let updated = sqlx::query(
        "UPDATE sessions s SET last_used=clock_timestamp() FROM credentials c
 WHERE s.account_id=c.account_id AND s.digest=$1 AND c.suspended_at IS NULL
 AND c.verified_at IS NOT NULL AND s.expires_at>clock_timestamp()
 AND s.last_used>clock_timestamp()-interval '30 minutes'",
    )
    .bind(session(&headers)?)
    .execute(&app.pool)
    .await
    .map_err(|_| DOWN)?;
    if updated.rows_affected() == 1 {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(DENIED)
    }
}

fn csrf(headers: &HeaderMap) -> Result<(), StatusCode> {
    if headers.get("x-account-request").is_some_and(|v| v == "1") {
        Ok(())
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}

pub async fn logout(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    csrf(&headers)?;
    if let Ok(key) = session(&headers) {
        sqlx::query("DELETE FROM sessions WHERE digest=$1")
            .bind(key)
            .execute(&app.pool)
            .await
            .map_err(|_| DOWN)?;
    }
    Ok(cookie(""))
}

pub async fn revoke(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    csrf(&headers)?;
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
    let key = session(&headers)?;
    let id: i64 = sqlx::query_scalar(
        "SELECT c.account_id FROM credentials c JOIN sessions s USING(account_id)
 WHERE s.digest=$1 AND c.suspended_at IS NULL FOR UPDATE OF c",
    )
    .bind(&key)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| DOWN)?
    .ok_or(DENIED)?;
    let deleted = sqlx::query(
        "DELETE FROM sessions WHERE account_id=$1 AND EXISTS (
 SELECT 1 FROM sessions WHERE digest=$2 AND account_id=$1 AND expires_at>clock_timestamp()
 AND last_used>clock_timestamp()-interval '30 minutes')",
    )
    .bind(id)
    .bind(key)
    .execute(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    if deleted.rows_affected() == 0 {
        return Err(DENIED);
    }
    tx.commit().await.map_err(|_| DOWN)?;
    Ok(cookie(""))
}
