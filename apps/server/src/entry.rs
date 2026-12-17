//! Realm identity is fixed by local configuration. Only a private, authenticated
//! exchange supplies an account identity. No caller-supplied owner is accepted.
use super::*;
use protocol::{Admission, Entry, Lease};

use tokio::time::{Instant as Deadline, sleep_until};

pub struct Authority {
    address: String,
    key: String,
    http: reqwest::Client,
}
impl Authority {
    pub fn load() -> Result<Option<Self>> {
        let Some(value) = env::var_os("REALM_SERVICE_KEY") else {
            return Ok(None);
        };
        let key = value
            .into_string()
            .map_err(|_| anyhow::anyhow!("Invalid service credential"))?;
        let address = env::var("ACCOUNT_INTERNAL_URL")?;
        let url = url::Url::parse(&address)?;
        ensure!(
            url.origin().ascii_serialization() == address
                && (url.scheme() == "https"
                    || (url.scheme() == "http"
                        && (url.host_str() == Some("127.0.0.1")
                            || env::var("PRIVATE_BRIDGE").as_deref() == Ok("1"))))
                && key.len() == 64
                && key.bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid private authorization configuration"
        );
        let http = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .build()?;
        Ok(Some(Self { address, key, http }))
    }
    async fn exchange(
        &self,
        realm: &Realm,
        action: &str,
        secret: String,
    ) -> Result<(Lease, Deadline), Admission> {
        let start = Deadline::now();
        let response = self
            .http
            .post(format!(
                "{}/internal/realms/{}/{action}",
                self.address, realm.realm
            ))
            .header("x-realm-key", &self.key)
            .header("x-ruleset", realm.ruleset.key())
            .body(secret)
            .send()
            .await
            .map_err(|_| Admission::Unavailable)?;
        if response.status() == 401 {
            return Err(Admission::Rejected);
        }
        if response.status() != 200 || response.content_length().is_none_or(|n| n > 512) {
            return Err(Admission::Unavailable);
        }
        let lease: Lease = response.json().await.map_err(|_| Admission::Unavailable)?;
        let deadline = start + Duration::from_secs(lease.seconds.into());
        if lease.account <= 0
            || lease.seconds > 30
            || deadline <= Deadline::now()
            || !protocol::valid_secret(&lease.secret)
        {
            return Err(Admission::Rejected);
        }
        Ok((lease, deadline))
    }
}
async fn reply(socket: &mut WebSocket, message: Admission) -> Result<()> {
    timeout(
        Duration::from_secs(3),
        socket.send(Message::Text(serde_json::to_string(&message)?.into())),
    )
    .await??;
    Ok(())
}
pub async fn enter(socket: &mut WebSocket, app: &App, input: Entry) -> Result<()> {
    if input.version != protocol::ENTRY_VERSION {
        return reply(
            socket,
            Admission::Incompatible {
                version: protocol::ENTRY_VERSION,
            },
        )
        .await;
    }
    if !protocol::valid_secret(&input.ticket) {
        return reply(socket, Admission::Rejected).await;
    }
    let Some(authority) = &app.authority else {
        return reply(socket, Admission::Unavailable).await;
    };
    let realm = &app.realm;
    let (mut lease, mut deadline) = match authority.exchange(realm, "redeem", input.ticket).await {
        Ok(result) => result,
        Err(error) => return reply(socket, error).await,
    };
    let owner = lease.account;
    tokio::time::timeout_at(
        deadline,
        reply(
            socket,
            Admission::Entered {
                realm: realm.realm.clone(),
                ruleset: realm.ruleset,
            },
        ),
    )
    .await??;
    let mut connection = crate::management::Connection::default();
    let mut window = Deadline::now();
    let mut requests = 0;
    loop {
        let raw = tokio::select! {
            biased;
            _ = sleep_until(deadline) => return Ok(()),
            _ = sleep_until(deadline - Duration::from_secs(10)) => {
                let renewal = authority.exchange(realm, "renew", lease.secret);
                match tokio::time::timeout_at(deadline, renewal).await {
                    Ok(Ok((next, until))) if next.account == owner && until > deadline => {
                        lease = next;
                        deadline = until;
                        timeout(Duration::from_secs(5),connection.current(app)).await??;
                        continue;
                    }
                    Ok(Err(reason)) => return reply(socket, reason).await,
                    _ => return Ok(()),
                }
            }
            msg = socket.recv() => match msg.transpose()? {
                Some(Message::Ping(_) | Message::Pong(_)) => continue,
                Some(Message::Text(raw)) if raw.len()<=LIMIT=>raw,
                _=>return Ok(())
            },
        };
        let Ok(input) = serde_json::from_str::<protocol::roster::CharacterRequest>(&raw) else {
            return Ok(());
        };
        if window.elapsed() >= Duration::from_secs(1) {
            window = Deadline::now();
            requests = 0
        }
        requests += 1;
        if requests > 17 {
            return Ok(());
        }
        let exchange = async {
            let response =
                crate::management::handle(app, &mut connection, owner, input, requests > 16)
                    .await?;
            socket.send(Message::Text(response.into())).await?;
            Ok::<_, anyhow::Error>(())
        };
        tokio::time::timeout_at(
            deadline.min(Deadline::now() + Duration::from_secs(5)),
            exchange,
        )
        .await??;
    }
}
