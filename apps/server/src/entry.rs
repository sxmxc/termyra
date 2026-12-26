//! Realm identity is fixed by local configuration. Only a private, authenticated
//! exchange supplies an account identity. No caller-supplied owner is accepted.
use super::*;
use protocol::{Admission, Entry, Lease};

use tokio::time::{Instant as Deadline, sleep_until};

pub struct Authority {
    pub(super) passwords: credentials::Passwords,
    pub(super) updates: tokio::sync::broadcast::Sender<crate::staff::Notice>,
    pub(super) hub: crate::social::Hub,
    address: String,
    instance: String,
    content: u32,
    players: Semaphore,
    capacity: usize,
    http: reqwest::Client,
}
impl Authority {
    pub async fn load(tls: &service_transport::Identity, content: u32) -> Result<Self> {
        use rand::{TryRng, rngs::SysRng};
        let address = env::var("ACCOUNT_INTERNAL_URL")?;
        let url = url::Url::parse(&address)?;
        ensure!(
            url.scheme() == "https" && url.origin().ascii_serialization() == address,
            "Expected private account HTTPS origin"
        );
        let mut bytes = [0; 16];
        SysRng
            .try_fill_bytes(&mut bytes)
            .map_err(|_| anyhow::anyhow!("No system entropy"))?;
        let instance = format!("{:032x}", u128::from_be_bytes(bytes));
        let capacity = env::var("PLAYER_CAPACITY")?.parse::<std::num::NonZeroU16>()?;
        Ok(Self {
            passwords: credentials::Passwords::new().await?,
            updates: tokio::sync::broadcast::channel(128).0,
            hub: Default::default(),
            http: tls.client()?,
            address,
            instance,
            content,
            players: Semaphore::new(usize::from(capacity.get())),
            capacity: usize::from(capacity.get()),
        })
    }
    pub async fn report(&self, app: &Arc<App>, operation: &str) -> Result<reqwest::StatusCode> {
        let ready = operation != "stop" && super::database_ready(app).await == StatusCode::OK;
        let r = &app.realm;
        let response = self
            .http
            .post(format!(
                "{}/internal/instances/{}/{}",
                self.address, r.realm, operation
            ))
            .header(
                "x-termyra-contracts",
                serde_json::to_string(&protocol::CONTRACTS)?,
            )
            .json(&serde_json::json!({
                "instance": self.instance,
                "population": self.capacity - self.players.available_permits(),
                "version": env!("APP_BUILD"),
                "protocol": protocol::ENTRY_VERSION,
                "content": self.content,
                "ruleset": r.ruleset.key(),
                "slots": r.slots,
                "ready": ready
            }))
            .send()
            .await?;
        Ok(response.status())
    }
    pub async fn maintain(&self, app: &Arc<App>) {
        let mut operation = "register";
        let mut delay = 1;
        loop {
            self.hub.expire();
            match self.report(app, operation).await {
                Ok(StatusCode::NO_CONTENT) => {
                    operation = "heartbeat";
                    delay = 10;
                }
                Ok(StatusCode::CONFLICT) if operation == "register" => {
                    operation = "heartbeat";
                    delay = 1;
                }
                Ok(StatusCode::CONFLICT) => {
                    operation = "register";
                    delay = 10;
                }
                _ => {
                    delay = (delay * 2).min(15);
                    tracing::warn!("registry unavailable or refused service identity");
                }
            }
            tokio::time::sleep(Duration::from_secs(delay)).await;
        }
    }
    async fn exchange(
        &self,
        realm: &Realm,
        action: &str,
        secret: String,
        activity: Option<Deadline>,
    ) -> Result<(Lease, Deadline), Admission> {
        let start = Deadline::now();
        let mut request = self
            .http
            .post(format!(
                "{}/internal/realms/{}/{action}",
                self.address, realm.realm
            ))
            .header("x-realm-instance", &self.instance)
            .header("x-ruleset", realm.ruleset.key());
        if let Some(last) = activity {
            // Use elapsed time so the two services need no shared wall clock.
            request = request.header(
                "x-player-activity-ms",
                (start - last).as_millis().to_string(),
            );
        }
        let response = request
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
        if !protocol::social::public_username(&lease.username) {
            return Err(Admission::Unavailable);
        }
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
        socket.send(transport::frame(serde_json::to_string(&message)?)?),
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
    let Ok(_player) = authority.players.try_acquire() else {
        return reply(socket, Admission::Unavailable).await;
    };
    let realm = &app.realm;
    let (mut lease, mut deadline) = match authority
        .exchange(realm, "redeem", input.ticket, None)
        .await
    {
        Ok(result) => result,
        Err(error) => return reply(socket, error).await,
    };
    let owner = lease.account;
    let mut changes = authority.updates.subscribe();
    if !crate::staff::admitted(app, owner, &lease.username).await? {
        if let Some(notice) = crate::staff::restriction(app, owner, false).await? {
            return reply(socket, Admission::Restricted { notice }).await;
        }
        return reply(socket, Admission::Unavailable).await;
    }
    let mut staff = crate::staff::Session::default();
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
    connection.username = lease.username.clone();
    let mut window = Deadline::now();
    let mut requests = 0;
    let mut chats = 0;
    loop {
        // A final, capped lease can have the same deadline as the old one.
        // Wait out that lease without spinning. New input can still extend
        // the idle deadline, subject to the original authorization.
        let renew_at = if lease.seconds > 10 {
            deadline - Duration::from_secs(10)
        } else if connection.activity.is_some() {
            deadline - Duration::from_secs(1)
        } else {
            deadline
        };
        let raw = tokio::select! {
                   biased;
        _ = sleep_until(deadline) => return reply(socket, Admission::Rejected).await,
                   notice=changes.recv()=>{
        let Ok(notice)=notice else{return Ok(())};
        if notice.subject.is_none_or(|id|id==owner){
        if let Some(text)=notice.text{
        let event=protocol::social::Event::Notice{text};
        tokio::time::timeout_at(deadline.min(Deadline::now()+Duration::from_secs(3)),socket.send(transport::frame(serde_json::to_string(&event)?)?)).await??;
        }
        if notice.close{return Ok(())}
        }
        continue
        }
                   _ = sleep_until(renew_at) => {
                       let renewal = authority.exchange(realm, "renew", lease.secret, connection.activity.take());
                       match tokio::time::timeout_at(deadline, renewal).await {
                           Ok(Ok((next, until))) if next.account == owner && next.username==connection.username => {
                               lease = next;
                               deadline = until;
                               tokio::time::timeout_at(deadline.min(Deadline::now()+Duration::from_secs(5)),connection.current(app)).await??;
                               continue;
                           }
                           Ok(Err(reason)) => return reply(socket, reason).await,
                           _ => return reply(socket, Admission::Unavailable).await,
                       }
                   }
                   events=async{connection.member.as_mut()?.next().await},if connection.member.is_some()=>{
                       let Some(events)=events else{return Ok(())};
                       tokio::time::timeout_at(deadline.min(Deadline::now()+Duration::from_secs(5)),async{
                       connection.current(app).await?;
                       for event in events{socket.send(transport::frame(serde_json::to_string(&event)?)?).await?;}
                       Ok::<_,anyhow::Error>(())
                       }).await??;
                       continue
                   }
                   msg = socket.recv() => match msg.transpose()? {
                       Some(Message::Ping(_) | Message::Pong(_)) => continue,
                       Some(Message::Text(raw)) if raw.len()<=MAX_CLIENT_MESSAGE_BYTES=>raw,
                       _=>return Ok(())
                   },
               };
        if window.elapsed() >= Duration::from_secs(1) {
            window = Deadline::now();
            chats = 0;
            requests = 0
        }

        if let Ok(input) = serde_json::from_str::<protocol::social::StaffRequest>(&raw) {
            requests += 1;
            if requests > 8 || connection.member.is_none() {
                return Ok(());
            }
            tokio::time::timeout_at(
                deadline.min(Deadline::now() + Duration::from_secs(5)),
                async {
                    connection.current(app).await?;
                    let response = match input {
                        protocol::social::StaffRequest::Login { credential } => {
                            staff
                                .login(app, &authority.passwords, owner, credential)
                                .await
                        }
                        protocol::social::StaffRequest::Command { line } => {
                            let mut result = crate::staff::execute(
                                &app.pool,
                                &realm.realm,
                                Some(owner),
                                &mut staff,
                                &line,
                            )
                            .await;
                            if matches!(line.as_str(), "admin status" | "status")
                                && let Ok(text) = &mut result
                            {
                                text.push_str(&format!(
                                    " · {}/{} connected",
                                    authority.capacity - authority.players.available_permits(),
                                    authority.capacity
                                ));
                            }
                            result
                        }
                    };
                    if response.is_ok() {
                        connection.activity = Some(Deadline::now());
                    }
                    let output = response.unwrap_or_else(|_| {
                        "Operation unavailable. Check permissions, input and restrictions.".into()
                    });
                    let event = protocol::social::Event::Staff { output };
                    socket
                        .send(transport::frame(serde_json::to_string(&event)?)?)
                        .await?;
                    Ok::<_, anyhow::Error>(())
                },
            )
            .await??;
            continue;
        }
        if let Ok(chat) = serde_json::from_str::<protocol::social::SendChat>(&raw) {
            let Some(member) = connection.member.as_ref() else {
                return Ok(());
            };
            chats += 1;
            if chats > 10 {
                return Ok(());
            }
            let request = chat.request;
            let accepted = tokio::time::timeout_at(
                deadline.min(Deadline::now() + Duration::from_secs(3)),
                async {
                    connection.current(app).await?;
                    if chats <= 3 && member.handle(app, owner, chat).await? {
                        return Ok::<_, anyhow::Error>(true);
                    }
                    socket
                        .send(transport::frame(serde_json::to_string(
                            &protocol::social::Event::Failed { request },
                        )?)?)
                        .await?;
                    Ok(false)
                },
            )
            .await??;
            if accepted {
                connection.activity = Some(Deadline::now());
            }
            continue;
        }
        requests += 1;
        if requests > 17 {
            return Ok(());
        }
        let Ok(input) = serde_json::from_str::<protocol::roster::CharacterRequest>(&raw) else {
            return Ok(());
        };
        let exchange = async {
            let response =
                crate::management::handle(app, &mut connection, owner, input, requests > 16)
                    .await?;
            socket.send(transport::frame(response)?).await?;
            Ok::<_, anyhow::Error>(())
        };
        tokio::time::timeout_at(
            deadline.min(Deadline::now() + Duration::from_secs(5)),
            exchange,
        )
        .await??;
    }
}
