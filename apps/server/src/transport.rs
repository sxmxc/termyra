use super::*;
use futures_util::SinkExt;
use std::net::SocketAddrV4;

pub(super) struct Transport {
    pub address: SocketAddrV4,
    pub origins: Vec<String>,
}

impl Transport {
    pub fn load() -> Result<Self> {
        fn setting(name: &str, default: &str) -> Result<String> {
            match env::var(name) {
                Err(env::VarError::NotPresent) => Ok(default.to_owned()),
                value => Ok(value?),
            }
        }
        Self::parse_network(
            env::var("PRIVATE_BRIDGE").as_deref() == Ok("1"),
            &setting("LISTEN_ADDR", "127.0.0.1:8080")?,
            &setting(
                "ALLOWED_ORIGINS",
                "http://localhost:5173,http://127.0.0.1:5173",
            )?,
        )
    }

    #[cfg(test)]
    pub fn parse(address: &str, origins: &str) -> Result<Self> {
        Self::parse_network(false, address, origins)
    }
    fn parse_network(private: bool, address: &str, origins: &str) -> Result<Self> {
        let address: SocketAddrV4 = address.parse()?;
        ensure!(
            (private || address.ip().is_loopback()) && address.port() != 0,
            "expected IPv4 loopback and nonzero port"
        );
        let origins = origins.split(',').map(str::to_owned).collect::<Vec<_>>();
        for origin in &origins {
            if origin.starts_with("https://") {
                let url = url::Url::parse(origin)?;
                ensure!(
                    url.origin().ascii_serialization() == *origin,
                    "Expected exact HTTPS origin"
                );
                continue;
            }
            let Some((host, port)) = origin.rsplit_once(':') else {
                anyhow::bail!("invalid origin")
            };
            ensure!(
                matches!(host, "http://localhost" | "http://127.0.0.1")
                    && port
                        .parse::<std::num::NonZeroU16>()
                        .is_ok_and(|p| p.get() != 80 && p.to_string() == port),
                "expected local HTTP origin with explicit non-default port"
            );
        }
        Ok(Self { address, origins })
    }
}

const IO: Duration = Duration::from_secs(5);

// Keep control traffic inside the original deadline for each phase.
async fn receive(socket: &mut WebSocket, limit: Duration) -> Result<Option<Message>> {
    let result = timeout(limit, async {
        loop {
            match socket.recv().await.transpose()? {
                Some(Message::Ping(_)) => socket.flush().await?,
                Some(Message::Pong(_)) => continue,
                message => return Ok::<_, axum::Error>(message),
            }
        }
    })
    .await;
    match result {
        Ok(message) => Ok(message?),
        Err(_) => {
            tracing::info!("receive deadline expired");
            timeout(IO, socket.send(Message::Close(None))).await??;
            Ok(None)
        }
    }
}

pub(super) fn frame(text: String) -> Result<Message> {
    ensure!(
        text.len() <= protocol::MAX_SERVER_MESSAGE_BYTES,
        "oversized realm response"
    );
    Ok(Message::Text(text.into()))
}

pub(super) async fn session(socket: &mut WebSocket, app: &App) -> Result<()> {
    let realm = &app.realm;
    let idle = app.idle;
    let request = match receive(socket, IO).await? {
        Some(Message::Text(raw)) => {
            if let Ok(input) = serde_json::from_str::<protocol::Entry>(&raw) {
                return entry::enter(socket, app, input).await;
            }
            serde_json::from_str::<Client>(&raw).ok()
        }
        Some(Message::Close(_)) => {
            timeout(IO, socket.flush()).await??;
            return Ok(());
        }
        None => return Ok(()),
        _ => None,
    };
    let Some(Client::Hello { version }) = request else {
        timeout(IO, socket.send(Message::Close(None))).await??;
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
    timeout(IO, socket.send(frame(serde_json::to_string(&reply)?)?)).await??;
    tracing::info!(version, compatible = version == VERSION, "handshake");
    if version == VERSION {
        match receive(socket, idle).await? {
            Some(Message::Close(_)) => {
                timeout(IO, socket.flush()).await??;
                tracing::debug!("peer disconnected");
                return Ok(());
            }
            None => return Ok(()),
            _ => {}
        }
    }
    timeout(IO, socket.send(Message::Close(None))).await??;
    Ok(())
}
