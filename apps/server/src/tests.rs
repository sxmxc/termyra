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
    let task = tokio::spawn(async move { axum::serve(listener, router(pool, cfg)).await.unwrap() });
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
    ws.send(Frame::text(" ".repeat(LIMIT + 1))).await.unwrap();
    assert!(!matches!(ws.next().await, Some(Ok(Frame::Text(_)))));
}

#[sqlx::test(migrations = "../../migrations")]
async fn readiness_tracks_registered_realm_and_database(pool: PgPool) {
    let cfg = Realm::parse(NORMAL).unwrap();
    let app = Arc::new(App::new(pool, cfg));
    assert_eq!(
        ready(State(app.clone())).await,
        StatusCode::SERVICE_UNAVAILABLE
    );
    app.realm.register(&app.pool).await.unwrap();
    assert_eq!(ready(State(app.clone())).await, StatusCode::OK);
    app.pool.close().await;
    assert_eq!(ready(State(app)).await, StatusCode::SERVICE_UNAVAILABLE);
}
