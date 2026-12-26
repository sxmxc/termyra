//! One directory per realm process. A socket owns its membership and inbox.
use protocol::social::{Channel, Event, Player, SendChat, safe};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::{mpsc, watch};

use protocol::social::Participation;
use sqlx::PgConnection;
#[derive(Clone, Default)]
pub(super) struct Profile {
    role: protocol::social::Role,
    owner: i64,
    settings: Participation,
    blocked: BTreeMap<i64, Player>,
}
impl Profile {
    pub async fn load(db: &mut PgConnection, realm: &str, owner: i64) -> anyhow::Result<Self> {
        sqlx::query(
            "INSERT INTO social_preferences(realm,owner) VALUES ($1,$2) ON CONFLICT DO NOTHING",
        )
        .bind(realm)
        .bind(owner)
        .execute(&mut *db)
        .await?;
        let (enabled,chat,whispers)=sqlx::query_as("SELECT enabled,realm_chat,whispers FROM social_preferences WHERE realm=$1 AND owner=$2 FOR UPDATE").bind(realm).bind(owner).fetch_one(&mut *db).await?;
        let rows: Vec<(i64, String)> = sqlx::query_as(
            "SELECT subject,identity_snapshot::text FROM social_blocks WHERE realm=$1 AND owner=$2",
        )
        .bind(realm)
        .bind(owner)
        .fetch_all(&mut *db)
        .await?;
        let mut blocked = BTreeMap::new();
        for (id, s) in rows {
            blocked.insert(id, serde_json::from_str(&s)?);
        }
        Ok(Self {
            role: super::staff::role(db, realm, owner).await?,
            owner,
            settings: Participation {
                enabled,
                realm: chat,
                whispers,
            },
            blocked,
        })
    }
    fn allows(&self, other: &Self) -> bool {
        self.settings.enabled
            && other.settings.enabled
            && !self.blocked.contains_key(&other.owner)
            && !other.blocked.contains_key(&self.owner)
    }
}
type Members = BTreeMap<String, Peer>;
#[derive(Default, Clone)]
pub(super) struct Hub(
    Arc<Mutex<Members>>,
    Arc<Mutex<std::collections::VecDeque<Evidence>>>,
    Arc<Mutex<BTreeMap<i64, (std::time::Instant, u8)>>>,
);
struct Evidence {
    id: String,
    created: std::time::Instant,
    subject: i64,
    sender: Player,
    recipients: Vec<i64>,
    original: serde_json::Value,
}
impl Hub {
    // The socket limiter alone resets when a player reconnects.
    fn allow_send(&self, owner: i64) -> bool {
        let mut windows = self.2.lock().expect("send windows");
        if windows.len() >= 4096 {
            windows.retain(|_, (start, _)| start.elapsed().as_secs() == 0);
            if windows.len() >= 4096 && !windows.contains_key(&owner) {
                return false;
            }
        }
        let now = std::time::Instant::now();
        let window = windows.entry(owner).or_insert((now, 0));
        if window.0.elapsed().as_secs() > 0 {
            *window = (now, 0);
        }
        if window.1 >= 3 {
            return false;
        }
        window.1 += 1;
        true
    }
    pub fn expire(&self) {
        let mut queue = self.1.lock().expect("evidence");
        while queue
            .front()
            .is_some_and(|e| e.created.elapsed().as_secs() >= 1800)
        {
            queue.pop_front();
        }
    }
    fn evidence(
        &self,
        id: &str,
        owner: i64,
        target: &str,
    ) -> Option<(i64, Player, serde_json::Value)> {
        self.expire();
        self.1
            .lock()
            .expect("evidence")
            .iter()
            .find(|e| e.id == id && e.sender.id == target && e.recipients.contains(&owner))
            .map(|e| (e.subject, e.sender.clone(), e.original.clone()))
    }
}
struct Peer {
    profile: Profile,
    player: Player,
    at_tavern: bool,
    tx: mpsc::Sender<Event>,
    changed: watch::Sender<()>,
}
pub(super) struct Membership {
    hub: Hub,
    id: String,
    token: mpsc::Sender<Event>,
    rx: mpsc::Receiver<Event>,
    changes: watch::Receiver<()>,
}
fn refresh(peers: &Members) {
    for peer in peers.values() {
        peer.changed.send_replace(());
    }
}
impl Hub {
    pub fn join(&self, mut player: Player, at_tavern: bool, profile: Profile) -> Membership {
        player.role = profile.role;
        let (tx, rx) = mpsc::channel(32);
        let (changed, changes) = watch::channel(());
        let id = player.id.clone();
        let mut peers = self.0.lock().expect("directory");
        peers.insert(
            id.clone(),
            Peer {
                profile,
                player,
                at_tavern,
                tx: tx.clone(),
                changed,
            },
        );
        refresh(&peers);
        Membership {
            hub: self.clone(),
            id,
            token: tx,
            rx,
            changes,
        }
    }
    pub fn update_role(&self, owner: i64, role: protocol::social::Role) {
        let mut peers = self.0.lock().expect("directory");
        for p in peers.values_mut().filter(|p| p.profile.owner == owner) {
            p.player.role = role;
        }
        refresh(&peers)
    }
    pub fn revoke(&self, id: &str) {
        let mut peers = self.0.lock().expect("directory");
        if peers.remove(id).is_some() {
            refresh(&peers)
        }
    }
}
impl Drop for Membership {
    fn drop(&mut self) {
        let mut peers = self.hub.0.lock().expect("directory");
        if peers
            .get(&self.id)
            .is_some_and(|p| p.tx.same_channel(&self.token))
        {
            peers.remove(&self.id);
            refresh(&peers)
        }
    }
}
impl Membership {
    pub fn update_presence(&self, at_tavern: bool, level: u8) {
        let mut peers = self.hub.0.lock().expect("directory");
        if let Some(me) = peers.get_mut(&self.id)
            && me.tx.same_channel(&self.token)
            && (me.at_tavern != at_tavern || me.player.level != level)
        {
            me.at_tavern = at_tavern;
            me.player.level = level;
            refresh(&peers)
        }
    }
    pub async fn next(&mut self) -> Option<Vec<Event>> {
        tokio::select! {
               biased;
               result=self.changes.changed()=>{
               result.ok()?;
               let peers=self.hub.0.lock().expect("directory");
               let me=peers.get(&self.id)?;
               let online=peers.values().filter(|p|p.profile.settings.enabled).count() as u16;
               let players:Vec<_>=peers.values().filter(|p|me.at_tavern && p.at_tavern&& me.profile.allows(&p.profile)).map(|p|p.player.clone()).collect();
               let mut chunks=vec![];
               for (n,group) in players.chunks(12).enumerate(){chunks.push(Event::Presence{online,players:group.to_vec(),first:n==0})}
               if chunks.is_empty(){chunks.push(Event::Presence{online,players,first:true})}
               chunks.push(Event::Preferences{role:me.player.role,settings:me.profile.settings,blocked:me.profile.blocked.values().cloned().collect()});
        Some(chunks)
               }
               event=self.rx.recv()=>Some(vec![event?])
               }
    }
    pub async fn handle(
        &self,
        app: &super::App,
        owner: i64,
        input: SendChat,
    ) -> anyhow::Result<bool> {
        if input.social_version != 1 || input.request == 0 {
            return Ok(false);
        }
        if matches!(
            input.channel,
            Channel::Tavern | Channel::Realm | Channel::Whisper(_)
        ) {
            if !self.hub.allow_send(owner) {
                return Ok(false);
            }
            if let Some(text) = super::staff::restriction(app, owner, true).await? {
                let _ = self.token.try_send(Event::Notice { text });
                return Ok(false);
            }
            return Ok(self.route(input));
        }
        if !input.body.is_empty()
            && !(matches!(input.channel, Channel::Report { .. }) && safe(&input.body))
        {
            return Ok(false);
        }
        let realm = &app.realm.realm;
        let mut tx = app.pool.begin().await?;
        let mut profile = Profile::load(&mut tx, realm, owner).await?;
        let mut response = None;
        let channel = if let Channel::Report {
            character,
            message,
            reason,
            block,
        } = input.channel
        {
            if usize::from(reason) >= protocol::social::REASONS.len()
                || message
                    .as_ref()
                    .is_some_and(|s| s.len() != 32 || !s.bytes().all(|b| b.is_ascii_hexdigit()))
            {
                return Ok(false);
            }
            let verified = message
                .as_ref()
                .and_then(|id| self.hub.evidence(id, owner, &character));
            let (subject, player, evidence) = if let Some((id, p, e)) = verified {
                (id, p, Some(e))
            } else {
                if message.is_some() && input.body.trim().is_empty() {
                    return Ok(false);
                }
                let Some((id, p)) = self.target(&character) else {
                    return Ok(false);
                };
                (id, p, None)
            };
            if owner == subject {
                return Ok(false);
            }
            let reference:Option<i64>=sqlx::query_scalar("INSERT INTO social_reports(realm,reporter,subject,identity_snapshot,reason,explanation,message_id,evidence)
 SELECT $1,$2,$3,$4::jsonb,$5,$6,$7,$8::jsonb
 WHERE (SELECT count(*) FROM social_reports WHERE realm=$1 AND reporter=$2 AND created_at>now()-interval '1 hour')<10
 AND NOT EXISTS(SELECT FROM social_reports WHERE realm=$1 AND reporter=$2 AND subject=$3 AND created_at>now()-interval '1 minute')
 ON CONFLICT DO NOTHING RETURNING id")
 .bind(realm).bind(owner).bind(subject).bind(serde_json::to_string(&player)?).bind(i16::from(reason)).bind(&input.body).bind(message).bind(evidence.as_ref().map(ToString::to_string)).fetch_optional(&mut *tx).await?;
            let Some(reference) = reference else {
                return Ok(false);
            };
            response = Some(Event::Reported {
                reference: reference.to_string(),
                verified: evidence.is_some(),
            });
            if block && !profile.blocked.contains_key(&subject) {
                if profile.blocked.len() >= 128 {
                    return Ok(false);
                }
                sqlx::query("INSERT INTO social_blocks VALUES($1,$2,$3,$4::jsonb)")
                    .bind(realm)
                    .bind(owner)
                    .bind(subject)
                    .bind(serde_json::to_string(&player)?)
                    .execute(&mut *tx)
                    .await?;
                profile.blocked.insert(subject, player);
            }
            None
        } else {
            Some(input.channel)
        };
        match channel {
            None => {}
            Some(channel) => match channel {
                Channel::Preferences(s) => {
                    sqlx::query("UPDATE social_preferences SET enabled=$3,realm_chat=$4,whispers=$5 WHERE realm=$1 AND owner=$2").bind(realm).bind(owner).bind(s.enabled).bind(s.realm).bind(s.whispers).execute(&mut *tx).await?;
                    profile.settings = s;
                }
                Channel::Block(id) => {
                    let Some((subject, snapshot)) = self.target(&id) else {
                        return Ok(false);
                    };
                    if subject == owner || profile.blocked.len() >= 128 {
                        return Ok(false);
                    }
                    sqlx::query(
                    "INSERT INTO social_blocks VALUES ($1,$2,$3,$4::jsonb) ON CONFLICT DO NOTHING",
                )
                .bind(realm)
                .bind(owner)
                .bind(subject)
                .bind(serde_json::to_string(&snapshot)?)
                .execute(&mut *tx)
                .await?;
                    profile.blocked.insert(subject, snapshot);
                }
                Channel::Unblock(id) => {
                    let Some(subject) = profile
                        .blocked
                        .iter()
                        .find(|(_, p)| p.id == id)
                        .map(|(n, _)| *n)
                    else {
                        return Ok(false);
                    };
                    sqlx::query(
                        "DELETE FROM social_blocks WHERE realm=$1 AND owner=$2 AND subject=$3",
                    )
                    .bind(realm)
                    .bind(owner)
                    .bind(subject)
                    .execute(&mut *tx)
                    .await?;
                    profile.blocked.remove(&subject);
                }
                _ => return Ok(false),
            },
        }
        tx.commit().await?;
        if let Some(reply) = response {
            self.token.send(reply).await.ok();
        }
        let mut peers = self.hub.0.lock().expect("directory");
        for p in peers.values_mut().filter(|p| p.profile.owner == owner) {
            p.profile = profile.clone();
        }
        refresh(&peers);
        Ok(true)
    }
    fn target(&self, id: &str) -> Option<(i64, Player)> {
        let peers = self.hub.0.lock().expect("directory");
        let me = peers.get(&self.id)?;
        let other = peers.get(id)?;
        (me.tx.same_channel(&self.token) && me.profile.allows(&other.profile))
            .then(|| (other.profile.owner, other.player.clone()))
    }
    fn route(&self, mut input: SendChat) -> bool {
        if input.social_version != 1 || input.request == 0 || !safe(&input.body) {
            return false;
        }
        let peers = self.hub.0.lock().expect("directory");
        let Some(me) = peers.get(&self.id) else {
            return false;
        };
        if !me.profile.settings.enabled || !me.tx.same_channel(&self.token) || me.tx.capacity() == 0
        {
            return false;
        }
        if let Channel::Whisper(key) = &mut input.channel
            && (key.starts_with('@') || key.starts_with('"'))
        {
            let mut found = peers.values().filter(|p| {
                me.profile.allows(&p.profile)
                    && if let Some(user) = key.strip_prefix('@') {
                        p.player.username.eq_ignore_ascii_case(user)
                    } else {
                        p.player.name.eq_ignore_ascii_case(key.trim_matches('"'))
                    }
            });
            let Some(p) = found.next() else { return false };
            if found.next().is_some() {
                return false;
            }
            *key = p.player.id.clone();
        }
        use rand::{TryRng, rngs::SysRng};
        let Ok(random) = SysRng.try_next_u64() else {
            return false;
        };
        let Ok(second) = SysRng.try_next_u64() else {
            return false;
        };
        let id = format!("{random:016x}{second:016x}");
        let mut recipients = Vec::new();
        let event = Event::Message {
            id: id.clone(),
            sender: me.player.clone(),
            channel: input.channel.clone(),
            body: input.body,
            minute: (SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                / 60
                % 1440) as u16,
            request: input.request,
        };
        match &input.channel {
            Channel::Whisper(id) => {
                if !me.profile.settings.whispers
                    || id == &self.id
                    || !peers.get(id).is_some_and(|p| {
                        p.profile.settings.whispers
                            && me.profile.allows(&p.profile)
                            && p.tx.try_send(event.clone()).is_ok()
                            && {
                                recipients.push(p.profile.owner);
                                true
                            }
                    })
                {
                    return false;
                }
            }
            channel @ (Channel::Realm | Channel::Tavern) => {
                if *channel == Channel::Realm && !me.profile.settings.realm {
                    return false;
                }
                if *channel == Channel::Tavern && !me.at_tavern {
                    return false;
                }
                for p in peers.values().filter(|p| {
                    p.player.id != self.id
                        && me.profile.allows(&p.profile)
                        && if *channel == Channel::Realm {
                            p.profile.settings.realm
                        } else {
                            p.at_tavern
                        }
                }) {
                    if p.tx.try_send(event.clone()).is_ok() {
                        recipients.push(p.profile.owner);
                    }
                }
            }
            _ => return false,
        }
        if !recipients.is_empty() {
            let original = serde_json::json!({"sent":SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),"message":event});
            let mut queue = self.hub.1.lock().expect("evidence");
            if queue.len() == 512 {
                queue.pop_front();
            }
            queue.push_back(Evidence {
                id,
                created: std::time::Instant::now(),
                subject: me.profile.owner,
                sender: me.player.clone(),
                recipients,
                original,
            });
        }
        me.tx.try_send(event).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reconnect_keeps_the_account_send_window() {
        let hub = Hub::default();
        for _ in 0..3 {
            assert!(hub.clone().allow_send(31));
        }
        assert!(!hub.allow_send(31));
        assert!(hub.allow_send(32));
        hub.2.lock().unwrap().get_mut(&31).unwrap().0 -= std::time::Duration::from_secs(1);
        assert!(hub.allow_send(31));
    }
    fn player(id: &str) -> Player {
        Player {
            role: Default::default(),
            username: format!("user{id}"),
            id: id.into(),
            name: id.into(),
            level: 1,
            class: "Mage".into(),
        }
    }
    fn say(channel: Channel) -> SendChat {
        SendChat {
            social_version: 1,
            request: 1,
            channel,
            body: "test".into(),
        }
    }
    #[tokio::test]
    async fn only_recipients_can_attach_whispers_before_expiry() {
        let hub = Hub::default();
        let sender = hub.join(
            player("1"),
            true,
            Profile {
                owner: 1,
                ..Default::default()
            },
        );
        let mut recipient = hub.join(
            player("2"),
            true,
            Profile {
                owner: 2,
                ..Default::default()
            },
        );
        assert!(sender.route(say(Channel::Whisper("2".into()))));
        let Event::Message { id, .. } = recipient.rx.try_recv().unwrap() else {
            panic!()
        };
        assert!(hub.evidence(&id, 3, "1").is_none());
        assert!(hub.evidence(&id, 2, "3").is_none());
        assert_eq!(
            hub.evidence(&id, 2, "1").unwrap().2["message"]["body"],
            "test"
        );
        hub.1.lock().unwrap()[0].created -= std::time::Duration::from_secs(1800);
        assert!(hub.evidence(&id, 2, "1").is_none());
    }
    #[tokio::test]
    async fn account_boundaries_cover_all_characters_in_both_directions() {
        let hub = Hub::default();
        let alice = hub.join(
            player("1"),
            true,
            Profile {
                owner: 1,
                blocked: BTreeMap::from([(2, player("2"))]),
                ..Default::default()
            },
        );
        let mut alt = hub.join(
            player("3"),
            true,
            Profile {
                owner: 2,
                ..Default::default()
            },
        );
        assert!(alice.route(say(Channel::Realm)));
        assert!(alt.rx.try_recv().is_err());
        assert!(!alt.route(say(Channel::Whisper("1".into()))));
        assert!(!alice.route(say(Channel::Whisper("@user3".into()))));
        assert!(
            matches!(&alt.next().await.unwrap()[0],Event::Presence{players,..} if players.len()==1&&players[0].id=="3")
        );
        let mut private = hub.join(
            player("4"),
            true,
            Profile {
                owner: 4,
                settings: Participation {
                    enabled: false,
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        assert!(!private.route(say(Channel::Tavern)));
        assert!(
            matches!(&private.next().await.unwrap()[0],Event::Presence{players,online:2,..} if players.is_empty())
        );
        let limited = hub.join(
            player("5"),
            true,
            Profile {
                owner: 5,
                settings: Participation {
                    realm: false,
                    whispers: false,
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        assert!(!limited.route(say(Channel::Realm)));
        assert!(limited.route(say(Channel::Tavern)));
        assert!(!alt.route(say(Channel::Whisper("5".into()))));
    }
    #[tokio::test]
    async fn location_privacy_transfer_and_disconnect() {
        let hub = Hub::default();
        let old = hub.join(
            player("1"),
            true,
            Profile {
                owner: 1,
                ..Default::default()
            },
        );
        let mut peer = hub.join(
            player("2"),
            true,
            Profile {
                owner: 2,
                ..Default::default()
            },
        );
        let mut away = hub.join(
            player("3"),
            false,
            Profile {
                owner: 3,
                ..Default::default()
            },
        );
        let mut outsider = Hub::default().join(
            player("4"),
            true,
            Profile {
                owner: 4,
                ..Default::default()
            },
        );
        assert!(old.route(say(Channel::Tavern)));
        assert!(peer.rx.try_recv().is_ok());
        assert!(away.rx.try_recv().is_err());
        assert!(!away.route(say(Channel::Tavern)));
        assert!(away.route(say(Channel::Whisper("2".into()))));
        assert!(peer.rx.try_recv().is_ok());
        assert!(away.rx.try_recv().is_ok());
        assert!(!away.route(say(Channel::Whisper("4".into()))));
        let new = hub.join(
            player("1"),
            true,
            Profile {
                owner: 1,
                ..Default::default()
            },
        );
        assert!(!old.route(say(Channel::Realm)));
        old.update_presence(false, 9);
        assert!(
            matches!(&peer.next().await.unwrap()[0],Event::Presence{players,..}
            if players.iter().any(|p|p.id=="1" && p.level==1))
        );
        drop(old);
        assert!(new.route(say(Channel::Realm)));
        assert!(outsider.rx.try_recv().is_err());
        assert!(away.rx.try_recv().is_ok());
        assert!(peer.rx.try_recv().is_ok());
        drop(new);
        assert!(
            matches!(&peer.next().await.unwrap()[0],Event::Presence{online:2,players,..} if players.len()==1)
        );
        away.update_presence(true, 1);
        assert!(peer.route(say(Channel::Tavern)));
        assert!(away.rx.try_recv().is_ok());
        assert!(
            matches!(&peer.next().await.unwrap()[0],Event::Presence{online:2,players,..} if players.len()==2)
        );
        away.update_presence(true, 11);
        assert!(
            matches!(&peer.next().await.unwrap()[0],Event::Presence{players,..}
            if players.iter().any(|p|p.id=="3" && p.level==11))
        );
        away.update_presence(false, 11);
        assert!(!away.route(say(Channel::Tavern)));
        assert!(peer.route(say(Channel::Tavern)));
        assert!(away.rx.try_recv().is_err());
        hub.revoke("3");
        assert!(!away.route(say(Channel::Realm)));
        assert!(!peer.route(say(Channel::Whisper("3".into()))));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn blocks_reports_and_reconnect(pool: sqlx::PgPool) -> anyhow::Result<()> {
    let cfg = super::Realm::parse(include_bytes!("../../../config/realms/normal.json"))?;
    cfg.register(&pool).await?;
    let app = super::App::new(pool.clone(), cfg, Vec::new());
    let realm = &app.realm.realm;
    let player = |id: &str| Player {
        role: Default::default(),
        id: id.into(),
        username: format!("player{id}"),
        name: format!("Name{id}"),
        level: 1,
        class: "Mage".into(),
    };
    let request = |channel, body: &str| SendChat {
        social_version: 1,
        request: 1,
        channel,
        body: body.into(),
    };
    let hub = Hub::default();
    let a = hub.join(
        player("1"),
        true,
        Profile {
            owner: 1,
            ..Default::default()
        },
    );
    let mut b = hub.join(
        player("2"),
        true,
        Profile {
            owner: 2,
            ..Default::default()
        },
    );
    assert!(
        a.handle(
            &app,
            1,
            request(Channel::Whisper("@player2".into()), "selected message")
        )
        .await?
    );
    let Event::Message { id, .. } = b.rx.try_recv()? else {
        panic!()
    };
    let report = || {
        request(
            Channel::Report {
                character: "1".into(),
                message: Some(id.clone()),
                reason: 0,
                block: true,
            },
            "explanation",
        )
    };
    assert!(b.handle(&app, 2, report()).await?);
    assert!(matches!(
        b.rx.try_recv()?,
        Event::Reported { verified: true, .. }
    ));
    assert!(!b.handle(&app, 2, report()).await?);
    assert_eq!(
        sqlx::query_scalar::<_, String>(
            "SELECT evidence->'message'->>'body' FROM social_reports WHERE realm=$1"
        )
        .bind(realm)
        .fetch_one(&pool)
        .await?,
        "selected message"
    );
    assert!(!a.route(request(Channel::Whisper("2".into()), "blocked")));
    drop(hub);
    drop(a);
    drop(b);
    let hub = Hub::default();
    let mut db = pool.acquire().await?;
    let a = hub.join(player("3"), true, Profile::load(&mut db, realm, 1).await?);
    let b = hub.join(player("4"), true, Profile::load(&mut db, realm, 2).await?);
    assert!(!b.route(request(Channel::Whisper("3".into()), "blocked")));
    assert!(
        b.handle(&app, 2, request(Channel::Unblock("1".into()), ""))
            .await?
    );
    assert!(a.route(request(Channel::Whisper("4".into()), "available")));
    let disabled = Participation {
        enabled: false,
        ..Default::default()
    };
    assert!(
        a.handle(&app, 1, request(Channel::Preferences(disabled), ""))
            .await?
    );
    assert!(!a.route(request(Channel::Realm, "hidden")));
    assert_eq!(Profile::load(&mut db, realm, 1).await?.settings, disabled);
    Ok(())
}
