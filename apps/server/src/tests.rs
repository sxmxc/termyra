use super::*;
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Message as Frame, client::IntoClientRequest},
};

const NORMAL: &[u8] = include_bytes!("../../../config/realms/normal.json");
#[test]
fn closed_configuration() {
    let mut cfg: serde_json::Value = serde_json::from_slice(NORMAL).unwrap();
    for (key, value) in [
        ("starting_location", "tin_bell"),
        ("ruleset", "normal_v2"),
        ("ruleset", "creative"),
        ("realm", "../shared"),
        ("title", "\x1b[2J"),
    ] {
        let mut bad = cfg.clone();
        bad[key] = value.into();
        assert!(Realm::parse(bad.to_string().as_bytes()).is_err());
    }
    cfg["permanent_death"] = false.into();
    assert!(Realm::parse(cfg.to_string().as_bytes()).is_err());
}
#[sqlx::test(migrations = "../../migrations")]
async fn realm_identity(pool: PgPool) {
    let mut normal = Realm::parse(NORMAL).unwrap();
    normal.register(&pool).await.unwrap();
    normal.register(&pool).await.unwrap();
    let hardcore = Realm::parse(include_bytes!("../../../config/realms/hardcore.json")).unwrap();
    hardcore.register(&pool).await.unwrap();
    normal.ruleset = Ruleset::HardcoreV1;
    assert!(normal.register(&pool).await.is_err());
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT id,ruleset FROM realms ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        rows,
        vec![
            ("local-hardcore".into(), "hardcore_v1".into()),
            ("local-normal".into(), "normal_v1".into())
        ]
    );
}
#[sqlx::test(migrations = "../../migrations")]
async fn websocket(pool: PgPool) {
    let cfg = Realm::parse(NORMAL).unwrap();
    cfg.register(&pool).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}/ws", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        axum::serve(listener, router(Arc::new(App::new(pool, cfg, vec![]))))
            .await
            .unwrap()
    });
    timeout(Duration::from_secs(8), exercise_handshake(&url))
        .await
        .unwrap();
    task.abort();
}

async fn exercise_handshake(url: &str) {
    let mut bad = url.into_client_request().unwrap();
    bad.headers_mut()
        .insert("origin", "https://example.org".parse().unwrap());
    let error = connect_async(bad).await.unwrap_err();
    assert!(matches!(error, tokio_tungstenite::tungstenite::Error::Http(r) if r.status()==403));

    for version in [VERSION, 0] {
        let (mut ws, _) = connect_async(url).await.unwrap();
        let hello = Frame::text(serde_json::to_string(&Client::Hello { version }).unwrap());
        ws.send(hello.clone()).await.unwrap();
        let reply = ws.next().await.unwrap().unwrap().into_text().unwrap();
        let expected = if version == VERSION {
            Server::Welcome {
                version,
                title: "Development server".into(),
                realm: "local-normal".into(),
                ruleset: Ruleset::NormalV1,
            }
        } else {
            Server::Incompatible { version: VERSION }
        };
        assert_eq!(serde_json::from_str::<Server>(&reply).unwrap(), expected);
        if version == VERSION {
            ws.send(hello).await.unwrap();
        }
        assert!(matches!(ws.next().await, Some(Ok(Frame::Close(_)))));
    }

    let (mut ws, _) = connect_async(url).await.unwrap();
    ws.send(Frame::text("invalid")).await.unwrap();
    assert!(matches!(ws.next().await, Some(Ok(Frame::Close(_)))));

    let (mut ws, _) = connect_async(url).await.unwrap();
    let hello = serde_json::to_string(&Client::Hello { version: VERSION }).unwrap();
    let at_limit = format!("{hello:width$}", width = MAX_CLIENT_MESSAGE_BYTES);
    ws.send(Frame::text(at_limit.clone())).await.unwrap();
    assert!(matches!(ws.next().await, Some(Ok(Frame::Text(_)))));

    use tokio_tungstenite::tungstenite::protocol::frame::{
        Frame as Fragment,
        coding::{Data, OpCode},
    };
    for fragmented in [false, true] {
        let (mut ws, _) = connect_async(url).await.unwrap();
        if fragmented {
            ws.send(Frame::Frame(Fragment::message(
                at_limit.clone(),
                OpCode::Data(Data::Text),
                false,
            )))
            .await
            .unwrap();
            ws.send(Frame::Frame(Fragment::message(
                " ",
                OpCode::Data(Data::Continue),
                true,
            )))
            .await
            .unwrap();
        } else {
            ws.send(Frame::text(format!("{at_limit} "))).await.unwrap();
        }
        assert!(!matches!(ws.next().await, Some(Ok(Frame::Text(_)))));
    }
}

#[test]
fn server_frame_checks_utf8_bytes() {
    let limit = protocol::MAX_SERVER_MESSAGE_BYTES;
    let message = serde_json::to_string(&"é".repeat(limit / 2 - 1)).unwrap();
    assert!(transport::frame(message.clone()).is_ok());
    assert!(transport::frame(format!("{message} ")).is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn readiness_tracks_registered_realm_and_database(pool: PgPool) {
    let cfg = Realm::parse(NORMAL).unwrap();
    let app = Arc::new(App::new(pool, cfg, vec![]));
    assert_eq!(
        ready(State(app.clone())).await,
        StatusCode::SERVICE_UNAVAILABLE
    );
    app.realm.register(&app.pool).await.unwrap();
    assert_eq!(ready(State(app.clone())).await, StatusCode::OK);
    app.pool.close().await;
    assert_eq!(ready(State(app)).await, StatusCode::SERVICE_UNAVAILABLE);
}

#[test]
fn closed_configuration_transport() {
    let local = "127.0.0.1:8081";
    let origin = "http://localhost:5174";
    assert!(Transport::parse(local, origin).is_ok());
    assert!(Transport::parse(local, "https://localhost:8443").is_ok());
    assert!(Transport::parse(local, "https://example.org/path").is_err());
    for bad in ["0.0.0.0:8080", "127.0.0.1:0", "192.0.2.1:80"] {
        assert!(Transport::parse(bad, origin).is_err());
    }
    for bad in [
        "*",
        "http://localhost:0",
        "http://localhost:99999",
        "http://localhost:80",
        "http://localhost:5174/",
        "http://localhost.example:5174",
        "",
    ] {
        assert!(Transport::parse(local, bad).is_err());
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn admission_and_expiry(pool: PgPool) {
    let mut app = App::new(
        pool,
        Realm::parse(NORMAL).unwrap(),
        vec!["http://localhost:5174".into()],
    );
    app.idle = Duration::from_millis(250);
    app.capacity = Arc::new(Semaphore::new(1));
    let app = Arc::new(app);
    app.realm.register(&app.pool).await.unwrap();
    let probes = app.probes.acquire_many(4).await.unwrap();
    assert_eq!(
        ready(State(app.clone())).await,
        StatusCode::SERVICE_UNAVAILABLE
    );
    drop(probes);
    assert_eq!(ready(State(app.clone())).await, StatusCode::OK);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}/ws", listener.local_addr().unwrap());
    let routes = router(app.clone());
    let task = tokio::spawn(async move { axum::serve(listener, routes).await.unwrap() });
    let exercise = async {
        let mut req = url.as_str().into_client_request().unwrap();
        for _ in 0..2 {
            req.headers_mut()
                .append("origin", "http://localhost:5174".parse().unwrap());
        }
        assert!(
            matches!(connect_async(req).await,Err(tokio_tungstenite::tungstenite::Error::Http(r)) if r.status()==403)
        );
        let (mut ws, _) = connect_async(&url).await.unwrap();
        assert!(
            matches!(connect_async(&url).await,Err(tokio_tungstenite::tungstenite::Error::Http(r)) if r.status()==503)
        );
        ws.send(Frame::text("bad")).await.unwrap();
        assert!(matches!(ws.next().await, Some(Ok(Frame::Close(_)))));
        let _released = app.capacity.acquire().await.unwrap();
        drop(_released);
        let (mut ws, _) = connect_async(&url).await.unwrap();
        ws.send(Frame::text(
            serde_json::to_string(&Client::Hello { version: VERSION }).unwrap(),
        ))
        .await
        .unwrap();
        assert!(matches!(ws.next().await, Some(Ok(Frame::Text(_)))));
        ws.send(Frame::Ping(vec![1].into())).await.unwrap();
        assert!(matches!(ws.next().await, Some(Ok(Frame::Pong(_)))));
        assert!(matches!(ws.next().await, Some(Ok(Frame::Close(_)))));
        let _released = app.capacity.acquire().await.unwrap();
        *app.window.lock().unwrap() = (Instant::now(), 32);
        assert!(
            matches!(connect_async(&url).await,Err(tokio_tungstenite::tungstenite::Error::Http(r)) if r.status()==429)
        );
    };
    timeout(Duration::from_secs(5), exercise).await.unwrap();
    task.abort();
}

#[sqlx::test(migrations = false)]
async fn current_schema_reopens_and_rejects_unrecognized_bookkeeping(pool: PgPool) {
    initialize_schema(&pool).await.unwrap();
    let cfg = Realm::parse(NORMAL).unwrap();
    cfg.register(&pool).await.unwrap();
    initialize_schema(&pool).await.unwrap();
    // Model an unsupported development database without shipping its schema.
    sqlx::query("UPDATE _sqlx_migrations SET version=22 WHERE version=23")
        .execute(&pool)
        .await
        .unwrap();
    let error = initialize_schema(&pool).await.unwrap_err();
    assert!(error.to_string().contains("just db-reset SLUG"));
    let rows: Vec<(i64, String, String)> =
        sqlx::query_as("SELECT version,id,ruleset FROM _sqlx_migrations CROSS JOIN realms")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(rows, [(22, cfg.realm, cfg.ruleset.key().to_owned())]);
}
