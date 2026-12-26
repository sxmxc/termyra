mod entry;
mod management;
mod social;
mod staff;
mod transport;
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
use protocol::{Client, MAX_CLIENT_MESSAGE_BYTES, Ruleset, Server, VERSION};
use serde::Deserialize;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{
    env, fs,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{sync::Semaphore, time::timeout};
use transport::Transport;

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

const SOCKETS: u32 = 64;
struct App {
    play: Option<termyra_server::characters::play::World>,
    characters: Option<termyra_server::characters::Store>,
    authority: Option<entry::Authority>,
    origins: Vec<String>,
    stopping: tokio::sync::watch::Sender<bool>,
    probes: Semaphore,
    idle: Duration,
    pool: PgPool,
    realm: Realm,
    capacity: Arc<Semaphore>,
    window: Mutex<(Instant, u32)>,
}
impl App {
    fn new(pool: PgPool, realm: Realm, origins: Vec<String>) -> Self {
        Self {
            characters: None,
            play: None,
            authority: None,
            pool,
            realm,
            origins,
            stopping: tokio::sync::watch::channel(false).0,
            probes: Semaphore::new(4),
            idle: Duration::from_secs(300),
            capacity: Arc::new(Semaphore::new(SOCKETS as usize)),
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
fn router(app: Arc<App>) -> Router {
    Router::new()
        .route(
            "/health",
            get(|| async { ([("x-termyra-version", env!("APP_BUILD"))], "ok") }),
        )
        .route("/ready", get(identified_ready))
        .route("/ws", get(upgrade))
        .with_state(app)
}
async fn identified_ready(State(app): State<Arc<App>>) -> Response {
    let status = ready(State(app.clone())).await;
    (
        status,
        [
            ("x-realm-id", app.realm.realm.as_str()),
            ("x-ruleset", app.realm.ruleset.key()),
        ],
    )
        .into_response()
}
async fn ready(State(app): State<Arc<App>>) -> StatusCode {
    let Ok(_permit) = app.probes.try_acquire() else {
        return StatusCode::SERVICE_UNAVAILABLE;
    };
    database_ready(&app).await
}

// One registration task per process checks the same binding independently
// of the bounded pool of HTTP probes.
async fn database_ready(app: &App) -> StatusCode {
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
        .is_some_and(|o| !app.origins.iter().any(|allowed| o == allowed.as_str()))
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
    let mut stopping = app.stopping.subscribe();
    ws.max_frame_size(MAX_CLIENT_MESSAGE_BYTES)
        .max_message_size(MAX_CLIENT_MESSAGE_BYTES)
        .on_upgrade(move |mut socket| async move {
            let _permit = permit;
            tokio::select! {
                _ = async { let _ = stopping.wait_for(|stop| *stop).await; } => {
                    if !matches!(timeout(Duration::from_secs(1), socket.send(Message::Close(None))).await, Ok(Ok(()))) {
                        tracing::debug!("shutdown close failed");
                    }
                }
                result = transport::session(&mut socket, &app) => {
                    if result.is_err() {
                        tracing::debug!("socket transport error");
                    }
                }
            }
        })
}

fn registration_error(error: termyra_server::characters::Error) -> anyhow::Error {
    match error {
        termyra_server::characters::Error::Content(_) => anyhow::anyhow!(
            "Incompatible realm content. Restore the matching build and catalogue, or back up and explicitly reset this realm with just db-reset SLUG."
        ),
        _ => anyhow::anyhow!(
            "Could not register realm content. Check database connectivity and permissions."
        ),
    }
}

async fn initialize_schema(pool: &PgPool) -> Result<()> {
    use sqlx::migrate::MigrateError;
    // Preserve SQLx bookkeeping. Never print database errors containing private rows.
    sqlx::migrate!("../../migrations").run(pool).await.map_err(|error| match error {
        MigrateError::VersionMissing(_) | MigrateError::VersionMismatch(_) => anyhow::anyhow!(
            "Incompatible realm schema. Restore the matching build or back up and explicitly reset this realm with just db-reset SLUG. Reset deletes all data in the selected realm."
        ),
        _ => anyhow::anyhow!("Realm schema initialization failed. Check database, migration history and permissions."),
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!(
            "Termyra Realm Server {}\nRevision: {}\nTarget: {}",
            env!("APP_BUILD"),
            env!("APP_REVISION"),
            env!("APP_TARGET")
        );
        return Ok(());
    }
    if env::args().nth(1).as_deref() == Some("healthcheck") {
        let addr: std::net::SocketAddr = env::var("LISTEN_ADDR")?.parse()?;
        service_transport::probe(addr, "/ready").await?;
        return Ok(());
    }
    tracing_subscriber::fmt().json().init();
    let transport = Transport::load()?;
    let cfg = Realm::parse(&fs::read(
        env::var("REALM_CONFIG").unwrap_or_else(|_| "config/realms/normal.json".into()),
    )?)?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(service_transport::database(&env::var("DATABASE_URL")?)?)
        .await?;
    if env::args().nth(1).as_deref() == Some("operator") {
        return staff::operator(&pool, &cfg.realm).await.map_err(|_| {
            anyhow::anyhow!("Operator request rejected. Check realm, role, target and arguments.")
        });
    }
    initialize_schema(&pool).await?;
    if env::args().nth(1).as_deref() == Some("migrate") {
        return Ok(());
    }
    let catalog = game_content::load("content").map_err(anyhow::Error::msg)?;
    let book = game_content::load_play("content", catalog.data()).map_err(anyhow::Error::msg)?;
    let content = book.release.version;
    cfg.register(&pool).await?;
    let mut tx = pool.begin().await?;
    let characters = termyra_server::characters::Store::load(
        &mut tx,
        pool.clone(),
        cfg.realm.clone(),
        cfg.slots,
        catalog,
    )
    .await
    .map_err(registration_error)?;
    let world = termyra_server::characters::play::World::load(&mut tx, &cfg.realm, book)
        .await
        .map_err(registration_error)?;
    tx.commit().await?;
    let listener = tokio::net::TcpListener::bind(transport.address).await?;
    tracing::info!(
        build=env!("APP_BUILD"),
        realm = %cfg.realm,
        ruleset = cfg.ruleset.key(),
        slots = %cfg.slots,
        address = %listener.local_addr()?,
        "listening"
    );
    let mut app = App::new(pool, cfg, transport.origins);
    app.play = Some(world);
    app.characters = Some(characters);
    let tls = service_transport::Identity::load()?;
    app.authority = Some(entry::Authority::load(&tls, content).await?);
    let app = Arc::new(app);
    let mut stopping = app.stopping.subscribe();
    let authority = app
        .authority
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("Missing authority"))?;
    let server = tls.serve(listener, router(app.clone()), async move {
        let _ = stopping.changed().await;
    });
    let serving = std::future::IntoFuture::into_future(server);
    tokio::pin!(serving);
    tokio::select! {
        result = &mut serving => return result,
        result=staff::monitor(&app,authority)=>result?,
        ()=authority.maintain(&app)=>anyhow::bail!("Registration stopped"),
        signal = tokio::signal::ctrl_c() => signal?,
    }
    tracing::info!("draining connections");
    app.stopping.send_replace(true);
    timeout(Duration::from_secs(4), async {
        serving.await?;
        // Axum stops HTTP before upgraded connections necessarily finish.
        let _all = app.capacity.acquire_many(SOCKETS).await?;
        Ok::<_, anyhow::Error>(())
    })
    .await??;
    if !matches!(
        authority.report(&app, "stop").await,
        Ok(StatusCode::NO_CONTENT)
    ) {
        tracing::warn!("registry stop unavailable, waiting for lease expiry");
    }
    Ok(())
}

#[cfg(test)]
mod tests;
