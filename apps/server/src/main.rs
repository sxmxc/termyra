use anyhow::{Result, ensure};
use axum::{
    Router,
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use protocol::{Client, LIMIT, Ruleset, Server, VERSION};
use serde::Deserialize;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{
    env, fs,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{sync::Semaphore, time::timeout};

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Realm {
    realm: String,
    title: String,
    ruleset: Ruleset,
    slots: std::num::NonZeroU8,
}
impl Realm {
    fn parse(bytes: &[u8]) -> Result<Self> {
        let cfg: Self = serde_json::from_slice(bytes)?;
        ensure!(protocol::valid_label(&cfg.title), "invalid title");
        ensure!(
            (1..=48).contains(&cfg.realm.len())
                && cfg
                    .realm
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "invalid realm id"
        );
        Ok(cfg)
    }
    async fn register(&self, pool: &PgPool) -> Result<()> {
        let mut tx = pool.begin().await?;
        sqlx::query("INSERT INTO realms(id,ruleset) VALUES ($1,$2) ON CONFLICT (id) DO NOTHING")
            .bind(&self.realm)
            .bind(self.ruleset.key())
            .execute(&mut *tx)
            .await?;
        let saved: String = sqlx::query_scalar("SELECT ruleset FROM realms WHERE id=$1 FOR UPDATE")
            .bind(&self.realm)
            .fetch_one(&mut *tx)
            .await?;
        ensure!(
            saved == self.ruleset.key(),
            "realm ruleset mismatch, explicit migration required"
        );
        tx.commit().await?;
        Ok(())
    }
}

struct App {
    pool: PgPool,
    realm: Realm,
    capacity: Arc<Semaphore>,
    window: Mutex<(Instant, u32)>,
}
impl App {
    fn new(pool: PgPool, realm: Realm) -> Self {
        Self {
            pool,
            realm,
            capacity: Arc::new(Semaphore::new(64)),
            window: Mutex::new((Instant::now(), 0)),
        }
    }

    fn allow(&self) -> bool {
        let Ok(mut window) = self.window.lock() else {
            return false;
        };
        if window.0.elapsed() >= Duration::from_secs(1) {
            *window = (Instant::now(), 0)
        }
        if window.1 >= 32 {
            return false;
        }
        window.1 += 1;
        true
    }
}
fn router(pool: PgPool, realm: Realm) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/ready", get(ready))
        .route("/ws", get(upgrade))
        .with_state(Arc::new(App::new(pool, realm)))
}
async fn ready(State(app): State<Arc<App>>) -> StatusCode {
    if matches!(
        timeout(
            Duration::from_secs(2),
            sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM realms WHERE id=$1 AND ruleset=$2)"
            )
            .bind(&app.realm.realm)
            .bind(app.realm.ruleset.key())
            .fetch_one(&app.pool)
        )
        .await,
        Ok(Ok(true))
    ) {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}
async fn upgrade(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let mut origins = headers.get_all("origin").iter();
    if origins
        .next()
        .is_some_and(|o| o != "http://localhost:5173" && o != "http://127.0.0.1:5173")
        || origins.next().is_some()
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if !app.allow() {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Ok(permit) = app.capacity.clone().try_acquire_owned() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    ws.max_frame_size(LIMIT)
        .max_message_size(LIMIT)
        .on_upgrade(move |socket| async move {
            let _permit = permit;
            if let Err(error) = session(socket, &app.realm).await {
                tracing::debug!(%error, "session ended")
            }
        })
}
async fn session(mut socket: WebSocket, realm: &Realm) -> Result<()> {
    let deadline = Duration::from_secs(5);
    let hello = timeout(deadline, socket.recv()).await?;
    let request = match hello {
        Some(Ok(Message::Text(raw))) => serde_json::from_str::<Client>(&raw).ok(),
        _ => None,
    };
    let Some(Client::Hello { version }) = request else {
        timeout(deadline, socket.send(Message::Close(None))).await??;
        return Ok(());
    };
    let reply = if version == VERSION {
        Server::Welcome {
            version,
            title: realm.title.clone(),
            realm: realm.realm.clone(),
            ruleset: realm.ruleset,
        }
    } else {
        Server::Incompatible { version: VERSION }
    };
    timeout(
        deadline,
        socket.send(Message::Text(serde_json::to_string(&reply)?.into())),
    )
    .await??;
    tracing::info!(version, compatible = version == VERSION, "handshake");
    if version == VERSION {
        // No application frames are legal after hello in v1.
        match timeout(Duration::from_secs(300), socket.recv()).await? {
            Some(Ok(Message::Close(_))) => {
                use futures_util::SinkExt;
                timeout(deadline, socket.flush()).await??;
                return Ok(());
            }
            None => return Ok(()),
            _ => {}
        }
    }
    timeout(deadline, socket.send(Message::Close(None))).await??;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().json().init();
    let cfg = Realm::parse(&fs::read(
        env::var("REALM_CONFIG").unwrap_or_else(|_| "config/realms/normal.json".into()),
    )?)?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&env::var("DATABASE_URL")?)
        .await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    if env::args().nth(1).as_deref() == Some("migrate") {
        return Ok(());
    }
    cfg.register(&pool).await?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    tracing::info!(
        realm = %cfg.realm,
        ruleset = cfg.ruleset.key(),
        slots = %cfg.slots,
        address = %listener.local_addr()?,
        "listening"
    );
    axum::serve(listener, router(pool, cfg))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests;
