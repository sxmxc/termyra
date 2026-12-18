//! One directory per realm process. A socket owns its membership and inbox.
use protocol::social::{Channel, Event, Player, SendChat, safe};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::{mpsc, watch};

type Members = BTreeMap<String, Peer>;
#[derive(Default, Clone)]
pub(super) struct Hub(Arc<Mutex<Members>>);
struct Peer {
    player: Player,
    home: Option<String>,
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
    pub fn join(&self, player: Player, home: Option<String>) -> Membership {
        let (tx, rx) = mpsc::channel(32);
        let (changed, changes) = watch::channel(());
        let id = player.id.clone();
        let mut peers = self.0.lock().expect("directory");
        peers.insert(
            id.clone(),
            Peer {
                player,
                home,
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
    pub fn move_to(&self, home: Option<String>) {
        let mut peers = self.hub.0.lock().expect("directory");
        if let Some(me) = peers.get_mut(&self.id)
            && me.tx.same_channel(&self.token)
            && me.home != home
        {
            me.home = home;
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
        let online=peers.len() as u16;
        let players:Vec<_>=peers.values().filter(|p|me.home.is_some()&&p.home==me.home).map(|p|p.player.clone()).collect();
        let mut chunks=vec![];
        for (n,group) in players.chunks(12).enumerate(){chunks.push(Event::Presence{online,players:group.to_vec(),first:n==0})}
        if chunks.is_empty(){chunks.push(Event::Presence{online,players,first:true})}
        Some(chunks)
        }
        event=self.rx.recv()=>Some(vec![event?])
        }
    }
    pub fn route(&self, input: SendChat) -> bool {
        if input.social_version != 1 || input.request == 0 || !safe(&input.body) {
            return false;
        }
        let peers = self.hub.0.lock().expect("directory");
        let Some(me) = peers.get(&self.id) else {
            return false;
        };
        if !me.tx.same_channel(&self.token) || me.tx.capacity() == 0 {
            return false;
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
                if id == &self.id
                    || !peers
                        .get(id)
                        .is_some_and(|p| p.tx.try_send(event.clone()).is_ok())
                {
                    return false;
                }
            }
            channel => {
                if *channel == Channel::Tavern && me.home.is_none() {
                    return false;
                }
                for p in peers.values().filter(|p| {
                    p.player.id != self.id && (*channel == Channel::Realm || p.home == me.home)
                }) {
                    let _ = p.tx.try_send(event.clone());
                }
            }
        }
        me.tx.try_send(event).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn player(id: &str) -> Player {
        Player {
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
    async fn location_privacy_transfer_and_disconnect() {
        let hub = Hub::default();
        let home = Some("Inn".to_string());
        let old = hub.join(player("1"), home.clone());
        let mut peer = hub.join(player("2"), home.clone());
        let mut away = hub.join(player("3"), None);
        let mut outsider = Hub::default().join(player("4"), home.clone());
        assert!(old.route(say(Channel::Tavern)));
        assert!(peer.rx.try_recv().is_ok());
        assert!(away.rx.try_recv().is_err());
        assert!(!away.route(say(Channel::Tavern)));
        assert!(away.route(say(Channel::Whisper("2".into()))));
        assert!(peer.rx.try_recv().is_ok());
        assert!(away.rx.try_recv().is_ok());
        assert!(!away.route(say(Channel::Whisper("4".into()))));
        let new = hub.join(player("1"), home.clone());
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
        away.move_to(home);
        assert!(
            matches!(&peer.next().await.unwrap()[0],Event::Presence{online:2,players,..} if players.len()==2)
        );
    }
}
