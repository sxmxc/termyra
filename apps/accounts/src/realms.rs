//! Only the configured realm identity may convert its one-use grant to a lease.
use crate::{
    App,
    credentials::{digest, token},
    sessions,
};
use anyhow::{Result, ensure};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use protocol::{Lease, RealmInfo, Ruleset};
use std::{env, sync::Arc, time::Duration};
use subtle::ConstantTimeEq;
const DOWN: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
const DENIED: StatusCode = StatusCode::UNAUTHORIZED;
struct Realm {
    info: RealmInfo,
    address: String,
    key: String,
}
pub struct Directory {
    http: reqwest::Client,
    entries: Vec<Realm>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    name: String,
    service: String,
    path: String,
}

// Read the same identity and ruleset as the realm. Slots remain realm-owned.
#[derive(serde::Deserialize)]
struct Binding {
    realm: String,
    ruleset: Ruleset,
}

impl Directory {
    pub fn load(public: &str) -> Result<Self> {
        let file = env::var("REALM_DIRECTORY").unwrap_or_else(|_| "config/directory.json".into());
        let definitions: Vec<Definition> = serde_json::from_slice(&std::fs::read(&file)?)?;
        ensure!(
            (1..=9).contains(&definitions.len()),
            "Expected one to nine directory entries"
        );
        let mut entries: Vec<Realm> = Vec::new();
        for Definition {
            name,
            service,
            path,
        } in definitions
        {
            ensure!(
                (1..=32).contains(&service.len())
                    && service.starts_with(|c: char| c.is_ascii_lowercase())
                    && service
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'),
                "Invalid service name"
            );
            let binding = std::path::Path::new(&file)
                .with_file_name("realms")
                .join(format!("{service}.json"));
            let Binding { realm: id, ruleset } = serde_json::from_slice(&std::fs::read(binding)?)?;
            let service = service.to_ascii_uppercase();
            ensure!(
                (1..=48).contains(&id.len())
                    && id
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                    && protocol::valid_label(&name),
                "Invalid realm identity"
            );
            ensure!(
                path.starts_with('/') && !path.starts_with("//"),
                "Invalid public path"
            );
            let address = env::var(format!("{service}_INTERNAL_URL"))?;
            let internal = url::Url::parse(&address)?;
            ensure!(
                internal.origin().ascii_serialization() == address
                    && (internal.scheme() == "https"
                        || (internal.scheme() == "http"
                            && (internal.host_str() == Some("127.0.0.1")
                                || env::var("PRIVATE_BRIDGE").as_deref() == Ok("1")))),
                "Use HTTPS outside the private network"
            );
            let endpoint = env::var(format!("{service}_PUBLIC_URL"))
                .unwrap_or_else(|_| format!("wss://{}{path}", &public[8..]));
            let url = url::Url::parse(&endpoint)?;
            ensure!(
                endpoint.len() <= 240
                    && url.scheme() == "wss"
                    && url.as_str() == endpoint
                    && url.port() != Some(0)
                    && url.username().is_empty()
                    && url.password().is_none()
                    && url.query().is_none()
                    && url.fragment().is_none()
                    && !(internal.host_str() == url.host_str()
                        && internal.host_str().is_some_and(|h| !h.contains('.')))
                    && !matches!(
                        url.host_str(),
                        None | Some(
                            "0.0.0.0"
                                | "[::]"
                                | "edge"
                                | "web"
                                | "caddy"
                                | "accounts"
                                | "db"
                                | "mailpit"
                        )
                    ),
                "Invalid public WSS endpoint"
            );
            let key = env::var(format!("{service}_SERVICE_KEY"))?;
            ensure!(
                key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit()),
                "Invalid realm credential"
            );
            ensure!(
                !entries
                    .iter()
                    .any(|r| r.info.id == id || r.key == key || r.info.endpoint == endpoint),
                "Duplicate directory entry or key"
            );
            entries.push(Realm {
                info: RealmInfo {
                    id,
                    name,
                    ruleset,
                    endpoint,
                    available: false,
                },
                address,
                key,
            });
        }
        let public_entries: Vec<_> = entries.iter().map(|realm| &realm.info).collect();
        ensure!(
            serde_json::to_vec(&public_entries)?.len() <= protocol::LIMIT,
            "Realm directory exceeds client byte limit"
        );
        let http = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(2))
            .build()?;
        Ok(Self { entries, http })
    }
    fn find(&self, id: &str) -> Result<&Realm, StatusCode> {
        self.entries
            .iter()
            .find(|r| r.info.id == id)
            .ok_or(StatusCode::NOT_FOUND)
    }
    async fn probe(&self, realm: &Realm) -> RealmInfo {
        let mut info = realm.info.clone();
        info.available = self
            .http
            .get(format!("{}/ready", realm.address))
            .send()
            .await
            .is_ok_and(|r| {
                r.status() == 200
                    && r.headers()
                        .get("x-realm-id")
                        .is_some_and(|h| h == info.id.as_str())
                    && r.headers()
                        .get("x-ruleset")
                        .is_some_and(|h| h == info.ruleset.key())
            });
        info
    }
}

pub async fn list(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<impl axum::response::IntoResponse, StatusCode> {
    let username = sessions::authenticated_username(&app, &headers).await?;
    let directory = &app.directory;
    Ok((
        [("x-account-username", username)],
        Json(
            futures_util::future::join_all(
                directory.entries.iter().map(|realm| directory.probe(realm)),
            )
            .await,
        ),
    ))
}

pub async fn issue(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<String, StatusCode> {
    sessions::csrf(&headers)?;
    let session = sessions::session(&headers)?;
    let realm = app.directory.find(&id)?;
    if !app.directory.probe(realm).await.available {
        return Err(DOWN);
    }
    let ticket = token()?;
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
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
    State(app): State<Arc<App>>,
    Path((id, action)): Path<(String, String)>,
    headers: HeaderMap,
    secret: String,
) -> Result<Json<Lease>, StatusCode> {
    let realm = app.directory.find(&id)?;
    let renew = match action.as_str() {
        "redeem" => false,
        "renew" => true,
        _ => return Err(StatusCode::NOT_FOUND),
    };
    let key = headers.get("x-realm-key").ok_or(DENIED)?;
    if !bool::from(key.as_bytes().ct_eq(realm.key.as_bytes()))
        || !protocol::valid_secret(&secret)
        || headers
            .get("x-ruleset")
            .is_none_or(|v| v != realm.info.ruleset.key())
    {
        return Err(DENIED);
    }
    let next = token()?;
    // Conditional replacement serializes concurrent redemptions. Lease deadlines
    // can never outlive the parent session, including its idle deadline.
    const SQL:&str="UPDATE realm_grants g SET digest=$1,leased=true,
 expires_at=least(clock_timestamp()+interval '30 seconds',s.expires_at,s.last_used+interval '30 minutes')
 FROM sessions s JOIN credentials c USING(account_id)
 WHERE g.session_id=s.id AND g.realm=$2 AND g.digest=$3 AND g.leased=$4
 AND g.expires_at>clock_timestamp() AND s.expires_at>clock_timestamp()+interval '1 second'
 AND s.last_used>clock_timestamp()-interval '1799 seconds'
 AND c.suspended_at IS NULL AND c.verified_at IS NOT NULL
 RETURNING s.account_id,floor(extract(epoch FROM g.expires_at-clock_timestamp()))::int";
    let (account, seconds): (i64, i32) = sqlx::query_as(SQL)
        .bind(digest(&next))
        .bind(id)
        .bind(digest(&secret))
        .bind(renew)
        .fetch_optional(&app.pool)
        .await
        .map_err(|_| DOWN)?
        .ok_or(DENIED)?;
    Ok(Json(Lease {
        account,
        secret: next,
        seconds: seconds.try_into().map_err(|_| DOWN)?,
    }))
}
