use crate::{
    App,
    credentials::{digest, token},
    registration::payload,
};
use accounts::identity::Login as Identifier;
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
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

const REMEMBER: &str = "__Host-remember=";
fn issued(secret: &str, remember: &str, seconds: i64) -> Response {
    let mut response = cookie(secret);
    let value = format!(
        "{REMEMBER}{remember}; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age={seconds}"
    );
    if let Ok(header) = HeaderValue::from_str(&value) {
        response.headers_mut().append(header::SET_COOKIE, header);
    }
    response
}
pub(super) fn session(headers: &HeaderMap) -> Result<Vec<u8>, StatusCode> {
    credential(headers, COOKIE)
}
fn credential(headers: &HeaderMap, prefix: &str) -> Result<Vec<u8>, StatusCode> {
    let mut values = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| s.split(';'))
        .filter_map(|pair| pair.trim().strip_prefix(prefix));
    let value = values.next().ok_or(DENIED)?;
    if values.next().is_some() || value.len() != 32 || !value.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(DENIED);
    }
    Ok(digest(value))
}

pub async fn login(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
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
    let remember = headers
        .get("x-remember")
        .is_some_and(|v| v == "1")
        .then(token)
        .transpose()?;
    let secret = token()?;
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
 ((remember_until IS NULL AND (expires_at<=now() OR last_used<=now()-interval '30 minutes')) OR remember_until<=now())",
    )
    .bind(owner)
    .execute(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    let created = sqlx::query(
        "INSERT INTO sessions(account_id,digest,remember_digest,remember_until)
 SELECT $1,$2,$3::bytea,CASE WHEN $3 IS NOT NULL THEN now()+interval '720 hours' END WHERE (SELECT count(*) FROM sessions WHERE account_id=$1)<32",
    )
    .bind(owner)
    .bind(digest(&secret))
    .bind(remember.as_deref().map(digest))
    .execute(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    if created.rows_affected() != 1 {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    tx.commit().await.map_err(|_| DOWN)?;
    Ok(issued(
        &secret,
        remember.as_deref().unwrap_or(""),
        if remember.is_some() { 2592000 } else { 0 },
    ))
}

pub async fn current(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    authenticated_username(&app, &headers).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn authenticated_username(
    app: &App,
    headers: &HeaderMap,
) -> Result<String, StatusCode> {
    sqlx::query_scalar(
        "UPDATE sessions s SET last_used=clock_timestamp() FROM credentials c JOIN accounts a ON a.id=c.account_id
 WHERE s.account_id=c.account_id AND s.digest=$1 AND c.suspended_at IS NULL
 AND c.verified_at IS NOT NULL AND s.expires_at>clock_timestamp()
 AND s.last_used>clock_timestamp()-interval '30 minutes' RETURNING a.username",
    )
    .bind(session(headers)?)
    .fetch_optional(&app.pool)
    .await
    .map_err(|_| DOWN)?.ok_or(DENIED)
}

pub(super) fn csrf(headers: &HeaderMap) -> Result<(), StatusCode> {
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
    {
        sqlx::query("DELETE FROM sessions WHERE digest=$1 OR remember_digest=$2")
            .bind(session(&headers).ok())
            .bind(credential(&headers, REMEMBER).ok())
            .execute(&app.pool)
            .await
            .map_err(|_| DOWN)?;
    }
    Ok(issued("", "", 0))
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
    Ok(issued("", "", 0))
}

// One row owns both credentials. Keep spent digests until revocation so replay
// also invalidates the replacement, even when two clients race a refresh.
pub async fn refresh(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    csrf(&headers)?;
    let old = credential(&headers, REMEMBER)?;
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
    let row: Option<(i64, i64)> = sqlx::query_as(
        "SELECT s.id, floor(extract(epoch FROM s.remember_until-clock_timestamp()))::bigint
 FROM sessions s JOIN credentials c USING(account_id)
 WHERE s.remember_digest=$1 AND c.suspended_at IS NULL AND c.verified_at IS NOT NULL
 AND s.remember_until>clock_timestamp() FOR UPDATE OF s",
    )
    .bind(&old)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    let Some((id, seconds)) = row else {
        sqlx::query(
            "DELETE FROM sessions WHERE id=(SELECT session_id FROM spent_logins WHERE digest=$1)",
        )
        .bind(old)
        .execute(&mut *tx)
        .await
        .map_err(|_| DOWN)?;
        tx.commit().await.map_err(|_| DOWN)?;
        return Err(DENIED);
    };
    if seconds <= 0 {
        return Err(DENIED);
    }
    let access = token()?;
    let next = token()?;
    sqlx::query("INSERT INTO spent_logins(digest,session_id) VALUES ($1,$2)")
        .bind(old)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|_| DOWN)?;
    sqlx::query(
        "UPDATE sessions SET digest=$1,remember_digest=$2,last_used=now(),
 expires_at=least(remember_until,now()+interval '12 hours') WHERE id=$3",
    )
    .bind(digest(&access))
    .bind(digest(&next))
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    tx.commit().await.map_err(|_| DOWN)?;
    Ok(issued(&access, &next, seconds))
}
