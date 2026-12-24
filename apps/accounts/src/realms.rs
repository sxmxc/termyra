//! Only the configured realm identity may convert its one-use grant to a lease.
use crate::{
    App,
    credentials::{digest, token},
    sessions,
};
use axum::{
    Json,
    extract::{ConnectInfo, Path, State},
    http::{HeaderMap, StatusCode},
};
use protocol::{Lease, RealmInfo, Ruleset};
use service_transport::Peer;
use std::sync::Arc;
const DOWN: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
const DENIED: StatusCode = StatusCode::UNAUTHORIZED;

pub async fn list(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<impl axum::response::IntoResponse, StatusCode> {
    let username = sessions::authenticated_username(&app, &headers).await?;
    let after = headers
        .get("x-after-realm")
        .map(|v| v.to_str().map_err(|_| StatusCode::BAD_REQUEST))
        .transpose()?
        .unwrap_or("");
    if after.len() > 48
        || !after
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let metadata = headers.get("x-termyra-software").is_some_and(|v| v == "1");
    let rows=sqlx::query_as::<_,(String,String,String,String,Option<String>,String,i32,Option<i32>,Option<String>,Option<i64>,Option<String>)>(
 "SELECT id,slug,display_name,ruleset,public_url,availability,capacity,population,version,content,(SELECT contracts FROM realm_instances i WHERE i.realm=d.id) FROM realm_directory d WHERE id>$1 ORDER BY id LIMIT 7")
 .bind(after).fetch_all(&app.pool).await.map_err(|_|DOWN)?;
    let mut out = Vec::new();
    let mut response = HeaderMap::new();
    response.insert("x-account-username", username.parse().map_err(|_| DOWN)?);
    for (
        id,
        slug,
        name,
        ruleset,
        endpoint,
        status,
        capacity,
        players,
        version,
        content,
        contracts,
    ) in rows
    {
        if out.len() == if metadata { 4 } else { 6 } {
            response.insert("x-more-realms", axum::http::HeaderValue::from_static("1"));
            break;
        }
        let endpoint =
            endpoint.unwrap_or_else(|| format!("wss://{}/realms/{slug}/ws", &app.public[8..]));
        let url = url::Url::parse(&endpoint).map_err(|_| DOWN)?;
        if !protocol::valid_label(&name)
            || endpoint.len() > 240
            || url.scheme() != "wss"
            || url.as_str() != endpoint
            || url.port() == Some(0)
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || matches!(
                url.host_str(),
                None | Some("0.0.0.0" | "[::]" | "accounts" | "db" | "caddy" | "web" | "mailpit")
            )
        {
            return Err(DOWN);
        }
        let ruleset = match ruleset.as_str() {
            "normal_v1" => Ruleset::NormalV1,
            "hardcore_v1" => Ruleset::HardcoreV1,
            _ => return Err(DOWN),
        };
        let details = if headers.get("x-directory-version").is_some_and(|v| v == "2") {
            Some(protocol::RealmStatus {
                software: if metadata {
                    Some(protocol::Software {
                        accounts: env!("APP_BUILD").into(),
                        server: version,
                        content: content.map(u32::try_from).transpose().map_err(|_| DOWN)?,
                        contracts: contracts
                            .as_deref()
                            .map(serde_json::from_str)
                            .transpose()
                            .map_err(|_| DOWN)?,
                    })
                } else {
                    None
                },
                status: serde_json::from_value(status.clone().into()).map_err(|_| DOWN)?,
                capacity: u16::try_from(capacity)
                    .ok()
                    .and_then(std::num::NonZeroU16::new)
                    .ok_or(DOWN)?,
                players: players.map(u16::try_from).transpose().map_err(|_| DOWN)?,
            })
        } else {
            None
        };
        let item = RealmInfo {
            endpoint,
            id,
            name,
            ruleset,
            available: status == "online",
            details,
        };
        out.push(item);
    }
    if serde_json::to_vec(&out).map_err(|_| DOWN)?.len() > protocol::MAX_ACCOUNT_RESPONSE_BYTES {
        return Err(DOWN);
    }
    Ok((response, Json(out)))
}

pub async fn issue(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<String, StatusCode> {
    sessions::csrf(&headers)?;
    let session = sessions::session(&headers)?;

    let ticket = token()?;
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
    let status: String = sqlx::query_scalar("SELECT availability FROM realm_directory WHERE id=$1")
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| DOWN)?
        .ok_or(StatusCode::NOT_FOUND)?;
    if status != "online" {
        return Err(DOWN);
    }
    sqlx::query("DELETE FROM realm_grants WHERE expires_at<=now()")
        .execute(&mut *tx)
        .await
        .map_err(|_| DOWN)?;
    let inserted = sqlx::query(
        "INSERT INTO realm_grants(digest,realm,session_id,expires_at)
 SELECT $1,$2,s.id,least(s.expires_at,now()+interval '30 seconds')
 FROM sessions s JOIN credentials c USING(account_id)
 WHERE s.digest=$3 AND s.expires_at>now() AND s.last_used>now()-interval '30 minutes'
 AND c.verified_at IS NOT NULL AND c.suspended_at IS NULL",
    )
    .bind(digest(&ticket))
    .bind(id)
    .bind(session)
    .execute(&mut *tx)
    .await
    .map_err(|_| DOWN)?;
    if inserted.rows_affected() != 1 {
        return Err(DENIED);
    }
    tx.commit().await.map_err(|_| DOWN)?;
    Ok(ticket)
}

pub async fn redeem(
    ConnectInfo(Peer(peer, _)): ConnectInfo<Peer>,
    State(app): State<Arc<App>>,
    Path((id, action)): Path<(String, String)>,
    headers: HeaderMap,
    secret: String,
) -> Result<Json<Lease>, StatusCode> {
    let renew = match action.as_str() {
        "redeem" => false,
        "renew" => true,
        _ => return Err(StatusCode::NOT_FOUND),
    };
    let instance = headers
        .get("x-realm-instance")
        .and_then(|v| v.to_str().ok())
        .ok_or(DENIED)?;
    let ruleset = headers
        .get("x-ruleset")
        .and_then(|v| v.to_str().ok())
        .ok_or(DENIED)?;
    let peer = peer.ok_or(DENIED)?;
    if !protocol::valid_secret(&secret) || !protocol::valid_secret(instance) {
        return Err(DENIED);
    }
    let next = token()?;
    // Conditional replacement serializes concurrent redemptions. Lease deadlines
    // can never outlive the parent session, including its idle deadline.
    const SQL:&str="UPDATE realm_grants g SET digest=$1,leased=true,
 expires_at=least(clock_timestamp()+interval '30 seconds',i.deadline,s.expires_at,s.last_used+interval '30 minutes')
 FROM sessions s JOIN credentials c USING(account_id) JOIN accounts a ON a.id=s.account_id
 JOIN realm_registry r ON r.id=$2 AND r.fingerprint=$5 AND r.ruleset=$6
 JOIN realm_instances i ON i.realm=r.id AND i.instance=$7
 WHERE (r.status='enabled' OR ($4 AND r.status='draining'))
 AND i.deadline>clock_timestamp()+interval '10 seconds'
 AND ($4 OR (i.ready AND i.heartbeat>clock_timestamp()-interval '30 seconds' AND i.population<r.capacity))
 AND g.session_id=s.id AND g.realm=$2 AND g.digest=$3 AND g.leased=$4
 AND g.expires_at>clock_timestamp() AND s.expires_at>clock_timestamp()+interval '1 second'
 AND s.last_used>clock_timestamp()-interval '1799 seconds'
 AND c.suspended_at IS NULL AND c.verified_at IS NOT NULL
 RETURNING s.account_id,a.username,floor(extract(epoch FROM g.expires_at-clock_timestamp()))::int";
    let (account, username, seconds): (i64, String, i32) = sqlx::query_as(SQL)
        .bind(digest(&next))
        .bind(id)
        .bind(digest(&secret))
        .bind(renew)
        .bind(peer.as_slice())
        .bind(ruleset)
        .bind(instance)
        .fetch_optional(&app.pool)
        .await
        .map_err(|_| DOWN)?
        .ok_or(DENIED)?;
    Ok(Json(Lease {
        username,
        account,
        secret: next,
        seconds: seconds.try_into().map_err(|_| DOWN)?,
    }))
}
