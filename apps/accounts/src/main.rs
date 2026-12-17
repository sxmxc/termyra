mod credentials;
mod limits;
mod recovery;
mod registration;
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
    mailer: Arc<accounts::email::Mailer>,
    recovery: tokio::sync::mpsc::Sender<String>,
    passwords: credentials::Passwords,
    limits: limits::Limits,
    pool: PgPool,
    origin: HeaderValue,
    permits: Semaphore,
}

async fn protect(State(app): State<Arc<App>>, req: Request, next: Next) -> Response {
    let mut origins = req.headers().get_all("origin").iter();
    if origins.next().is_some_and(|o| o != app.origin)
        || origins.next().is_some()
        || req.uri().query().is_some()
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if req.method() == axum::http::Method::POST {
        let source = req
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<std::net::IpAddr>().ok())
            .map(|ip| ip.to_string())
            .unwrap_or_default();
        if let Err(status) = app.limits.admit("source", &source, 30) {
            return status.into_response();
        }
    }
    let Ok(_permit) = app.permits.try_acquire() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let mut response = tokio::time::timeout(Duration::from_secs(15), next.run(req))
        .await
        .unwrap_or_else(|_| StatusCode::SERVICE_UNAVAILABLE.into_response());
    response
        .headers_mut()
        .insert("cache-control", HeaderValue::from_static("no-store"));
    response
}

async fn ready(State(app): State<Arc<App>>) -> StatusCode {
    if sqlx::query("SELECT id FROM accounts LIMIT 0")
        .execute(&app.pool)
        .await
        .is_ok()
    {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}

fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/api/v1/ready", get(ready))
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
        url.scheme() == "https" && url.origin().ascii_serialization() == value,
        "Expected canonical HTTPS origin"
    );
    Ok(value.parse()?)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    ensure!(
        args.is_empty() || args == ["migrate"],
        "Expected optional migrate"
    );
    let database = env::var("ACCOUNT_DATABASE_URL")
        .ok()
        .context("Missing account database")?;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(2))
        .connect(&database)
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
    accounts::identity::migrate(&pool)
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
        address.ip().is_loopback() && address.port() != 0,
        "Expected loopback listener"
    );
    let mailer = Arc::new(
        accounts::email::Mailer::from_env()
            .ok()
            .context("Invalid SMTP settings")?,
    );
    let (recovery, inbox) = tokio::sync::mpsc::channel(32);
    let worker = recovery::worker(inbox, pool.clone(), mailer.clone());
    let app = Arc::new(App {
        mailer,
        recovery,
        passwords: credentials::Passwords::new().await?,
        limits: limits::Limits::new(),
        pool,
        origin: origin(&env::var("ACCOUNT_ORIGIN")?)?,
        permits: Semaphore::new(32),
    });
    let listener = tokio::net::TcpListener::bind(address).await?;
    let server = axum::serve(listener, router(app))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .into_future();
    tokio::select! {
        result = server => result?,
        () = worker => (), // The router dropped its last sender during shutdown.
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_origin_only() {
        assert!(origin("https://localhost:8443").is_ok());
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
