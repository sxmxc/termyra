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
        .fetch_all(db)
        .await?;
        let mut blocked = BTreeMap::new();
        for (id, s) in rows {
            blocked.insert(id, serde_json::from_str(&s)?);
        }
        Ok(Self {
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
pub(super) struct Hub(Arc<Mutex<Members>>);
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
    pub fn join(&self, player: Player, at_tavern: bool, profile: Profile) -> Membership {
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
    pub fn set_at_tavern(&self, at_tavern: bool) {
        let mut peers = self.hub.0.lock().expect("directory");
        if let Some(me) = peers.get_mut(&self.id)
            && me.tx.same_channel(&self.token)
            && me.at_tavern != at_tavern
        {
            me.at_tavern = at_tavern;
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
               chunks.push(Event::Preferences{settings:me.profile.settings,blocked:me.profile.blocked.values().cloned().collect()});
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
            return Ok(self.route(input));
        }
        if !input.body.is_empty() {
            return Ok(false);
        }
        let realm = &app.realm.realm;
        let mut tx = app.pool.begin().await?;
        let mut profile = Profile::load(&mut tx, realm, owner).await?;
        match input.channel {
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
                sqlx::query("DELETE FROM social_blocks WHERE realm=$1 AND owner=$2 AND subject=$3")
                    .bind(realm)
                    .bind(owner)
                    .bind(subject)
                    .execute(&mut *tx)
                    .await?;
                profile.blocked.remove(&subject);
            }
            _ => return Ok(false),
        }
        tx.commit().await?;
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
        let event = Event::Message {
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
                    let _ = p.tx.try_send(event.clone());
                }
            }
            _ => return false,
        }
        me.tx.try_send(event).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn player(id: &str) -> Player {
        Player {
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
        drop(old);
        assert!(new.route(say(Channel::Realm)));
        assert!(outsider.rx.try_recv().is_err());
        assert!(away.rx.try_recv().is_ok());
        assert!(peer.rx.try_recv().is_ok());
        drop(new);
        assert!(
            matches!(&peer.next().await.unwrap()[0],Event::Presence{online:2,players,..} if players.len()==1)
        );
        away.set_at_tavern(true);
        assert!(peer.route(say(Channel::Tavern)));
        assert!(away.rx.try_recv().is_ok());
        assert!(
            matches!(&peer.next().await.unwrap()[0],Event::Presence{online:2,players,..} if players.len()==2)
        );
        away.set_at_tavern(false);
        assert!(!away.route(say(Channel::Tavern)));
        assert!(peer.route(say(Channel::Tavern)));
        assert!(away.rx.try_recv().is_err());
        hub.revoke("3");
        assert!(!away.route(say(Channel::Realm)));
        assert!(!peer.route(say(Channel::Whisper("3".into()))));
    }
}
