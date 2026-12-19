//! Social input is consumed before roster, navigation or game shortcuts.
use super::*;
use protocol::social::{Channel, Event, Player, SendChat, safe};
use ratatui_textarea::{CursorMove, TextArea};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) enum Focus {
    #[default]
    Game,
    Players,
    Actions,
    Inspect,
    Tabs,
    Edit,
}
#[derive(Clone, Default)]
pub(super) struct History {
    pub lines: VecDeque<String>,
    pub draft: TextArea<'static>,
    pub unread: bool,
    pub offset: std::cell::Cell<usize>,
    pub width: std::cell::Cell<u16>,
    pub compact: std::cell::Cell<bool>,
}
#[derive(Clone, Default)]
pub(super) struct Social {
    pub version: bool,
    // Slash focuses chat without inserting a slash. Retain the prior draft
    // so a local command typed over it cannot send or erase private text.
    slash_focus: Option<(String, TextArea<'static>)>,
    pub focus: Focus,
    pub online: Option<u16>,
    pub players: Vec<Player>,
    pub selected: String,
    me: String,
    pub action: usize,
    pub muted: BTreeMap<String, Player>,
    pub contacts: BTreeMap<String, Player>,
    pub peer: String,
    pub tab: usize,
    pub histories: BTreeMap<String, History>,
    serial: u32,
    last_sender: String,
    pub targets: std::cell::RefCell<Vec<(ratatui::layout::Rect, String, String)>>,
}
impl Social {
    pub fn key(&self, tab: usize) -> String {
        match tab {
            0 => "tavern".into(),
            1 => "realm".into(),
            2 => format!("@{}", self.peer),
            _ => "system".into(),
        }
    }
    pub fn history(&self) -> Option<&History> {
        self.histories.get(&self.key(self.tab))
    }
    pub fn draft(&mut self) -> &mut TextArea<'static> {
        &mut self.histories.entry(self.key(self.tab)).or_default().draft
    }
    pub fn chosen(&self) -> Option<&Player> {
        self.players
            .iter()
            .find(|p| p.id == self.selected)
            .or_else(|| self.muted.get(&self.selected))
    }
    fn append(&mut self, tab: usize, key: String, text: String) {
        let reading = self.tab == tab
            && self.key(tab) == key
            && matches!(self.focus, Focus::Edit | Focus::Tabs);
        let h = self.histories.entry(key).or_default();
        if h.offset.get() > 0 {
            let line = if h.compact.get() {
                text.get(6..).unwrap_or(&text)
            } else {
                &text
            };
            let rows = ratatui::widgets::Paragraph::new(line)
                .wrap(ratatui::widgets::Wrap { trim: false })
                .line_count(h.width.get().max(1));
            h.offset.set(h.offset.get().saturating_add(rows));
        }
        h.unread |= !reading || h.offset.get() > 0;
        if h.lines.len() >= 100 {
            h.lines.pop_front();
        }
        h.lines.push_back(text);
    }
    pub fn system(&mut self, text: &str) {
        self.append(3, self.key(3), text.into())
    }
    fn remember(&mut self, p: Player) {
        if self.contacts.len() >= 32
            && !self.contacts.contains_key(&p.id)
            && let Some(id) = self.contacts.keys().find(|k| **k != self.peer).cloned()
        {
            self.histories.remove(&format!("@{id}"));
            self.contacts.remove(&id);
        }
        self.contacts.insert(p.id.clone(), p);
    }
    pub fn receive(&mut self, event: Event, me: &str) {
        match event {
            Event::Presence {
                online,
                players,
                first,
            } if players.iter().all(Player::valid) => {
                self.me = me.into();
                if let Some(old) = self.online
                    && online != old
                {
                    self.system(&format!("{online} adventurers online."));
                }
                self.online = Some(online);
                if first {
                    self.players.clear()
                }
                if self.players.len() + players.len() <= online as usize {
                    self.players.extend(players)
                }
                if self.selected.is_empty()
                    || (self.chosen().is_none()
                        && !matches!(self.focus, Focus::Actions | Focus::Inspect))
                {
                    self.selected = self
                        .players
                        .iter()
                        .find(|p| p.id != me)
                        .map(|p| p.id.clone())
                        .unwrap_or_default()
                }
            }
            Event::Message {
                sender,
                channel,
                body,
                minute,
                ..
            } if sender.valid()
                && safe(&body)
                && minute < 1440
                && !self.muted.contains_key(&sender.id) =>
            {
                if sender.id != me && matches!(channel, Channel::Realm | Channel::Tavern) {
                    self.remember(sender.clone())
                }
                let (tab, key) = match channel {
                    Channel::Realm => (1, self.key(1)),
                    Channel::Tavern => (0, self.key(0)),
                    Channel::Whisper(id) => {
                        let other = if sender.id == me {
                            id
                        } else if id == me {
                            self.last_sender = sender.id.clone();
                            self.remember(sender.clone());
                            sender.id.clone()
                        } else {
                            return;
                        };
                        if self.peer.is_empty() {
                            self.peer = other.clone()
                        }
                        (2, format!("@{other}"))
                    }
                };
                self.append(
                    tab,
                    key,
                    format!(
                        "{:02}:{:02} {}  {}",
                        minute / 60,
                        minute % 60,
                        sender.name,
                        body
                    ),
                );
            }
            Event::Failed { request } => {
                self.system(&format!("Message {request} could not be delivered."));
                self.tab = 3;
                self.focus = Focus::Tabs;
            }
            _ => {}
        }
    }
    pub fn input(&mut self, k: KeyCode, home: bool, lobby: bool) -> Option<Action> {
        use Focus::*;
        use KeyCode::*;
        if self.focus == Game {
            match k {
                Char('/') | Tab if lobby || k == Char('/') => {
                    if !home && self.tab == 0 {
                        self.tab = 1
                    }
                    self.slash_focus =
                        (k == Char('/')).then(|| (self.key(self.tab), self.draft().clone()));
                    self.focus = if k == Tab { Tabs } else { Edit };
                }
                Char('p' | 'P') | BackTab if lobby => self.focus = Players,
                _ => return None,
            }
        } else {
            match (&self.focus, k) {
                (Edit, Esc) => self.focus = Tabs,
                (Inspect, Esc) => self.focus = Actions,
                (Actions, Esc) => self.focus = Players,
                (_, Esc) => self.focus = Game,
                (Actions, Up | Down) => {
                    self.action = (self.action + if k == Up { 2 } else { 1 }) % 3
                }
                (Actions, Enter) => {
                    if let Some(p) = self.chosen().cloned() {
                        match self.action {
                            0 => {
                                self.peer = p.id.clone();
                                self.remember(p);
                                self.tab = 2;
                                self.focus = Edit
                            }
                            1 => self.focus = Inspect,
                            _ => {
                                if self.muted.remove(&p.id).is_none() && self.muted.len() < 128 {
                                    self.muted.insert(p.id.clone(), p);
                                }
                                self.focus = Players
                            }
                        }
                    }
                }
                (Players, Enter) if self.selected != self.me && self.chosen().is_some() => {
                    self.focus = Actions;
                    self.action = 0
                }
                (Players, Up | Down) => {
                    let ids: Vec<_> = self
                        .players
                        .iter()
                        .map(|p| &p.id)
                        .chain(
                            self.muted
                                .keys()
                                .filter(|id| !self.players.iter().any(|p| p.id == **id)),
                        )
                        .collect();
                    let n = ids.len();
                    if n > 0 {
                        let i = ids
                            .iter()
                            .position(|id| ***id == self.selected)
                            .unwrap_or(0);
                        self.selected = ids[(i + if k == Up { n - 1 } else { 1 }) % n].clone();
                    }
                }
                (Players, Tab) => self.focus = Game,
                (Players, BackTab) => self.focus = Tabs,
                (Tabs, Tab) if lobby => self.focus = Players,
                (Tabs, BackTab) if lobby => self.focus = Game,
                (Tabs, Left | Right | Tab | BackTab) | (Edit, Tab | BackTab) => {
                    let start = usize::from(!home);
                    let count = 4 - start;
                    self.tab = start
                        + (self.tab.max(start) - start
                            + if matches!(k, Left | BackTab) {
                                count - 1
                            } else {
                                1
                            })
                            % count;
                }
                (Tabs | Edit, Up | Down) if self.tab == 2 && !self.contacts.is_empty() => {
                    let n = self.contacts.len();
                    let i = self
                        .contacts
                        .keys()
                        .position(|id| id == &self.peer)
                        .unwrap_or(0);
                    if let Some(id) = self
                        .contacts
                        .keys()
                        .nth((i + if k == Up { n - 1 } else { 1 }) % n)
                    {
                        self.peer = id.clone()
                    }
                }
                (Tabs, Enter | Char('/')) => self.focus = Edit,
                (Tabs, End) => self
                    .histories
                    .entry(self.key(self.tab))
                    .or_default()
                    .offset
                    .set(0),
                (Tabs | Edit, PageUp | PageDown) => {
                    let h = self.histories.entry(self.key(self.tab)).or_default();
                    h.offset.set(if k == PageUp {
                        h.offset.get().saturating_add(4)
                    } else {
                        h.offset.get().saturating_sub(4)
                    });
                }
                (Edit, Enter) if self.tab != 3 => {
                    let body = self.draft().lines()[0].clone();
                    let prior = self
                        .slash_focus
                        .take()
                        .filter(|(key, _)| *key == self.key(self.tab));
                    let local = prior.as_ref().is_some_and(|(_, draft)| {
                        let mut expected = draft.clone();
                        expected.insert_str("version");
                        expected.lines()[0].eq_ignore_ascii_case(&body)
                    });
                    if local || body.trim().eq_ignore_ascii_case("/version") {
                        *self.draft() = prior.map(|(_, draft)| draft).unwrap_or_default();
                        self.focus = Game;
                        return Some(self.slash("/version"));
                    }
                    let channel = match self.tab {
                        0 if home => Channel::Tavern,
                        1 => Channel::Realm,
                        2 if !self.peer.is_empty() => Channel::Whisper(self.peer.clone()),
                        _ => return Some(Action::Stay),
                    };
                    if safe(&body) {
                        *self.draft() = TextArea::default();
                        self.serial = self.serial.wrapping_add(1).max(1);
                        return Some(Action::Chat(SendChat {
                            social_version: 1,
                            request: self.serial,
                            channel,
                            body,
                        }));
                    }
                }
                (Edit, _) if self.tab != 3 => {
                    let d = self.draft();
                    match k {
                        Char(c) if !c.is_control() && d.lines()[0].len() + c.len_utf8() <= 320 => {
                            d.insert_char(c)
                        }
                        Backspace => {
                            d.delete_char();
                        }
                        Delete => {
                            d.delete_next_char();
                        }
                        Left => d.move_cursor(CursorMove::Back),
                        Right => d.move_cursor(CursorMove::Forward),
                        Home => d.move_cursor(CursorMove::Head),
                        End => d.move_cursor(CursorMove::End),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        if matches!(self.focus, Edit | Tabs)
            && let Some(h) = self.histories.get_mut(&self.key(self.tab))
            && h.offset.get() == 0
        {
            h.unread = false
        }
        Some(Action::Stay)
    }
}
impl Form {
    pub(super) fn play_mut(&mut self) -> Option<&mut play::Play> {
        if let roster::Mode::Play(p) = &mut self.roster.as_mut()?.mode {
            Some(p)
        } else {
            None
        }
    }
    pub(super) fn social_event(&mut self, text: &str) -> bool {
        let Ok(event) = serde_json::from_str::<Event>(text) else {
            return false;
        };
        if let Some(p) = self.play_mut() {
            p.social.receive(event, &p.sheet.id)
        }
        true
    }
}

#[test]
fn drafts_mute_and_shortcuts() {
    let mut c = Social::default();
    c.input(KeyCode::Char('/'), true, true);
    for ch in "BRCID123".chars() {
        assert!(matches!(
            c.input(KeyCode::Char(ch), true, true),
            Some(Action::Stay)
        ))
    }
    c.input(KeyCode::Tab, true, true);
    assert_eq!(c.draft().lines()[0], "");
    c.input(KeyCode::BackTab, true, true);
    assert!(
        matches!(c.input(KeyCode::Enter,true,true),Some(Action::Chat(msg)) if msg.body=="BRCID123")
    );
    let sender = Player {
        id: "2".into(),
        name: "Vale".into(),
        level: 1,
        class: "Mage".into(),
    };
    assert!(sender.valid());
    c.muted.insert(sender.id.clone(), sender.clone());
    c.receive(
        Event::Message {
            sender,
            minute: 10,
            request: 2,
            body: "hello".into(),
            channel: Channel::Realm,
        },
        "1",
    );
    assert!(c.histories.get("realm").is_none_or(|h| h.lines.is_empty()));
}

impl Social {
    pub fn slash(&mut self, line: &str) -> Action {
        let (verb, args) = line.split_once(' ').unwrap_or((line, ""));
        let args = args.trim();
        let player = self
            .players
            .iter()
            .chain(self.contacts.values())
            .chain(self.muted.values())
            .filter(|p| {
                p.id != self.me
                    && args
                        .get(..p.name.len())
                        .is_some_and(|a| a.eq_ignore_ascii_case(&p.name))
                    && args[p.name.len()..].starts_with([' '])
            })
            .max_by_key(|p| p.name.len())
            .cloned();
        let channel = match verb.to_ascii_lowercase().as_str() {
            "/version" => {
                self.version = true;
                return Action::Stay;
            }
            "/" => {
                self.focus = Focus::Edit;
                self.tab = 1;
                return Action::Stay;
            }
            "/who" => {
                self.system(&format!(
                    "{} online. /w uses names you know from chat.",
                    self.online.unwrap_or_default()
                ));
                self.tab = 3;
                self.focus = Focus::Tabs;
                return Action::Stay;
            }
            "/mute" | "/unmute" => {
                if let Some(p) = self
                    .players
                    .iter()
                    .chain(self.contacts.values())
                    .chain(self.muted.values())
                    .find(|p| p.id != self.me && p.name.eq_ignore_ascii_case(args))
                    .cloned()
                {
                    if verb.eq_ignore_ascii_case("/unmute") {
                        self.muted.remove(&p.id);
                        self.system("Unmuted.")
                    } else if self.muted.len() < 128 {
                        self.muted.insert(p.id.clone(), p);
                        self.system("Muted.")
                    } else {
                        self.system("Mute list full.")
                    }
                } else {
                    self.system("Unknown player.")
                }
                self.tab = 3;
                self.focus = Focus::Tabs;
                return Action::Stay;
            }
            "/realm" => Some((Channel::Realm, args)),
            "/reply" | "/r" if !self.last_sender.is_empty() => {
                Some((Channel::Whisper(self.last_sender.clone()), args))
            }
            "/whisper" | "/w" => player.map(|p| {
                let body = args[p.name.len()..].trim();
                (Channel::Whisper(p.id), body)
            }),
            _ => None,
        };
        if let Some((channel, body)) = channel
            && safe(body)
        {
            self.serial = self.serial.wrapping_add(1).max(1);
            return Action::Chat(SendChat {
                social_version: 1,
                request: self.serial,
                channel,
                body: body.into(),
            });
        }
        self.system("Check player and message. Use /realm, /w, /r, /who or /mute.");
        self.focus = Focus::Tabs;
        self.tab = 3;
        Action::Stay
    }
}
