mod credentials;
mod email;
mod identity;
mod limits;
mod realms;
mod recovery;
mod registration;
mod registry;
mod sessions;
use anyhow::{Context, Result, ensure};
use axum::routing::post;
use axum::{
    Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use protocol::account::{Register, Resend, Verify};
use sqlx::PgPool;
use std::{env, net::SocketAddrV4, sync::Arc, time::Duration};
use tokio::sync::Semaphore;

struct App {
    registration: registration::Mode,
    bridge: bool,
    public: String,
    title: String,
    abbreviation: String,
    mailer: Arc<crate::email::Mailer>,
    recovery: tokio::sync::mpsc::Sender<String>,
    passwords: credentials::Passwords,
    limits: limits::Limits,
    pool: PgPool,
    origin: HeaderValue,
    permits: Semaphore,
}

// Trust a single address from the immediate gateway only. Resolve for each
// public write so a replaced Caddy container cannot leave a trusted IP behind.
async fn gateway_peer(
    peer: Option<axum::extract::ConnectInfo<service_transport::Peer>>,
    bridge: bool,
) -> bool {
    let Some(axum::extract::ConnectInfo(service_transport::Peer(None, ip))) = peer else {
        return false;
    };
    if !bridge {
        return ip.is_loopback();
    }
    let Ok(Ok(mut addresses)) = tokio::time::timeout(
        Duration::from_secs(2),
        tokio::net::lookup_host(("caddy", 443)),
    )
    .await
    else {
        return false;
    };
    addresses.any(|a| a.ip().to_canonical() == ip)
}

fn source(headers: &axum::http::HeaderMap) -> Option<std::net::IpAddr> {
    let mut values = headers.get_all("x-forwarded-for").iter();
    let ip: std::net::IpAddr = values.next()?.to_str().ok()?.parse().ok()?;
    values.next().is_none().then_some(ip.to_canonical())
}

async fn protect(State(app): State<Arc<App>>, req: Request, next: Next) -> Response {
    let mut origins = req.headers().get_all("origin").iter();
    if origins.next().is_some_and(|o| o != app.origin)
        || origins.next().is_some()
        || req.uri().query().is_some()
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(_permit) = app.permits.try_acquire() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    if req.method() == axum::http::Method::POST && !req.uri().path().starts_with("/internal/") {
        if !gateway_peer(req.extensions().get().copied(), app.bridge).await {
            return StatusCode::FORBIDDEN.into_response();
        }
        let Some(source) = source(req.headers()) else {
            return StatusCode::FORBIDDEN.into_response();
        };
        if let Err(status) = app.limits.admit("source", &source.to_string(), 30) {
            return status.into_response();
        }
    }
    let mut response = tokio::time::timeout(Duration::from_secs(15), next.run(req))
        .await
        .unwrap_or_else(|_| StatusCode::SERVICE_UNAVAILABLE.into_response());
    response
        .headers_mut()
        .insert("cache-control", HeaderValue::from_static("no-store"));
    response
}

async fn ready(State(app): State<Arc<App>>) -> Response {
    if sqlx::query("SELECT id FROM accounts LIMIT 0")
        .execute(&app.pool)
        .await
        .is_ok()
    {
        (
            StatusCode::NO_CONTENT,
            [("x-registration-mode", app.registration.name())],
        )
            .into_response()
    } else {
        StatusCode::SERVICE_UNAVAILABLE.into_response()
    }
}

fn router(app: Arc<App>) -> Router {
    Router::new()
        .route(
            "/api/v1/title",
            get(|State(app): State<Arc<App>>| async move {
                (
                    [
                        ("x-game-abbr", app.abbreviation.clone()),
                        ("x-registration-mode", app.registration.name().to_owned()),
                    ],
                    app.title.clone(),
                )
            }),
        )
        .route(
            "/api/v1/health",
            get(|| async {
                (
                    StatusCode::NO_CONTENT,
                    [("x-termyra-version", env!("APP_BUILD"))],
                )
            }),
        )
        .route("/api/v1/ready", get(ready))
        .route("/api/v1/realms", get(realms::list))
        .route("/api/v1/realms/{id}/ticket", post(realms::issue))
        .route("/internal/realms/{id}/{action}", post(realms::redeem))
        .route(
            "/internal/instances/{id}/{operation}",
            post(registry::report),
        )
        .route("/api/v1/auth/refresh", post(sessions::refresh))
        .route(protocol::account::Login::PATH, post(sessions::login))
        .route("/api/v1/account", get(sessions::current))
        .route("/api/v1/auth/logout", post(sessions::logout))
        .route(
            "/api/v1/account/sessions",
            axum::routing::delete(sessions::revoke),
        )
        .route(protocol::account::Forgot::PATH, post(recovery::forgot))
        .route(protocol::account::Reset::PATH, post(recovery::reset))
        .route(Register::PATH, post(registration::register))
        .route(Verify::PATH, post(registration::verify))
        .route(Resend::PATH, post(registration::resend))
        .layer(DefaultBodyLimit::max(4096))
        .layer(middleware::from_fn_with_state(app.clone(), protect))
        .with_state(app)
}

fn origin(value: &str) -> Result<HeaderValue> {
    let url = url::Url::parse(value)?;
    ensure!(
        url.scheme() == "https"
            && url.port() != Some(0)
            && !matches!(
                url.host_str(),
                Some("0.0.0.0" | "[::]" | "db" | "edge" | "web" | "caddy" | "mailpit" | "accounts")
            )
            && url.origin().ascii_serialization() == value,
        "Expected canonical HTTPS origin"
    );
    Ok(value.parse()?)
}

#[tokio::main]
async fn main() -> Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!(
            "Termyra Accounts {}\nRevision: {}\nTarget: {}",
            env!("APP_BUILD"),
            env!("APP_REVISION"),
            env!("APP_TARGET")
        );
        return Ok(());
    }
    if env::args().nth(1).as_deref() == Some("healthcheck") {
        let addr: std::net::SocketAddr = env::var("ACCOUNT_LISTEN")?.parse()?;
        service_transport::probe(addr, "/api/v1/ready").await?;
        return Ok(());
    }
    let args = env::args().skip(1).collect::<Vec<_>>();
    ensure!(
        args.is_empty()
            || args == ["migrate"]
            || args == ["invite"]
            || matches!(args.as_slice(),[op,id] if op=="revoke" && id.parse::<i64>().is_ok()),
        "Expected migrate, invite or revoke ID"
    );
    let database = env::var("ACCOUNT_DATABASE_URL")
        .ok()
        .context("Missing account database")?;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(2))
        .connect_with(service_transport::database(&database)?)
        .await
        .ok()
        .context("Account database unavailable")?;
    let separate: bool = sqlx::query_scalar(
        "SELECT to_regclass('public.realms') IS NULL AND NOT rolsuper AND NOT rolcreatedb
         AND NOT rolcreaterole FROM pg_roles WHERE rolname=current_user",
    )
    .fetch_one(&pool)
    .await
    .ok()
    .context("Account role check failed")?;
    ensure!(
        separate,
        "Requires dedicated account database and limited role"
    );
    if matches!(args.first().map(String::as_str), Some("invite" | "revoke")) {
        return registration::admin(&pool, args.get(1)).await;
    }
    crate::identity::migrate(&pool)
        .await
        .ok()
        .context("Account migration failed")?;
    if !args.is_empty() {
        return Ok(());
    }
    let address: SocketAddrV4 = env::var("ACCOUNT_LISTEN")
        .unwrap_or_else(|_| "127.0.0.1:8090".into())
        .parse()?;
    ensure!(
        address.port() != 0
            && (address.ip().is_loopback() || env::var("PRIVATE_BRIDGE").as_deref() == Ok("1")),
        "Nonlocal listener needs a trusted private network"
    );
    let mailer = Arc::new(
        crate::email::Mailer::from_env()
            .ok()
            .context("Invalid SMTP settings")?,
    );
    let (recovery, inbox) = tokio::sync::mpsc::channel(32);
    let worker = recovery::worker(inbox, pool.clone(), mailer.clone());
    let public = env::var("PUBLIC_ORIGIN")?;
    origin(&public)?;
    let title = env::var("GAME_TITLE").unwrap_or_else(|_| "Termyra".into());
    ensure!(protocol::valid_label(&title), "Invalid GAME_TITLE");
    let abbreviation = protocol::abbreviation(&title, env::var("GAME_ABBR").ok().as_deref())
        .ok_or_else(|| anyhow::anyhow!("Invalid GAME_ABBR"))?;
    let app = Arc::new(App {
        registration: registration::Mode::load()?,
        bridge: !address.ip().is_loopback(),
        title,
        abbreviation,
        public: public.clone(),
        mailer,
        recovery,
        passwords: credentials::Passwords::new().await?,
        limits: limits::Limits::new(),
        pool,
        origin: origin(&env::var("BROWSER_ORIGIN").unwrap_or(public))?,
        permits: Semaphore::new(32),
    });
    let listener = tokio::net::TcpListener::bind(address).await?;
    eprintln!("Termyra Accounts {} listening", env!("APP_BUILD"));
    let server = service_transport::Identity::load()?.serve(listener, router(app), async {
        let _ = tokio::signal::ctrl_c().await;
    });
    tokio::select! {
        result = server => result?,
        () = worker => (), // The router dropped its last sender during shutdown.
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn native_gateway_only_accepts_local_non_service_peers() {
        use axum::extract::ConnectInfo;
        use service_transport::Peer;
        let local = std::net::Ipv4Addr::LOCALHOST.into();
        assert!(gateway_peer(Some(ConnectInfo(Peer(None, local))), false).await);
        assert!(!gateway_peer(Some(ConnectInfo(Peer(Some([0; 32]), local))), false).await);
        assert!(
            !gateway_peer(
                Some(ConnectInfo(Peer(
                    None,
                    std::net::Ipv4Addr::new(192, 0, 2, 1).into()
                ))),
                false
            )
            .await
        );
        assert!(!gateway_peer(None, true).await);
    }

    #[test]
    fn gateway_sources_are_single_and_independently_limited() {
        let mut h = axum::http::HeaderMap::new();
        assert!(source(&h).is_none());
        h.insert("x-forwarded-for", HeaderValue::from_static("192.0.2.9"));
        let limits = limits::Limits::new();
        for (value, allowed) in [
            ("192.0.2.9", true),
            ("::ffff:192.0.2.9", false),
            ("2001:db8::1", true),
        ] {
            h.insert("x-forwarded-for", HeaderValue::from_static(value));
            assert_eq!(
                limits
                    .admit("source", &source(&h).unwrap().to_string(), 1)
                    .is_ok(),
                allowed
            );
        }
        h.append("x-forwarded-for", HeaderValue::from_static("192.0.2.9"));
        assert!(source(&h).is_none());
        h.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.0.2.9, 192.0.2.8"),
        );
        assert!(source(&h).is_none());
    }

    #[test]
    fn canonical_origin_only() {
        assert!(origin("https://localhost:8443").is_ok());
        assert!(origin("https://game.example:9243").is_ok());
        assert!(origin("https://192.0.2.1").is_ok());
        for private in [
            "https://0.0.0.0",
            "https://[::]",
            "https://accounts:8090",
            "https://game.example:0",
        ] {
            assert!(origin(private).is_err());
        }
        for invalid in [
            "http://localhost",
            "https://host/path",
            "https://a@host",
            "https://host?token",
            "*",
        ] {
            assert!(origin(invalid).is_err());
        }
    }
}
