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
#[derive(Clone)]
pub(super) struct ChatLine {
    pub id: Option<String>,
    pub sender: Option<Player>,
    pub text: String,
    pub minute: u16,
}
impl From<&str> for ChatLine {
    fn from(s: &str) -> Self {
        Self {
            id: None,
            sender: None,
            text: s.into(),
            minute: 0,
        }
    }
}
impl ChatLine {
    pub fn show(&self, c: &Social, s: settings::Settings, compact: bool) -> String {
        let Some(p) = &self.sender else {
            return self.text.clone();
        };
        let time = if compact {
            String::new()
        } else {
            format!("{:02}:{:02} ", self.minute / 60, self.minute % 60)
        };
        format!(
            "{time}{}{}  {}",
            p.role.badge(),
            c.display_name(p, s),
            self.text
        )
    }
}
#[derive(Clone, Default)]
pub(super) struct History {
    pub lines: VecDeque<ChatLine>,
    pub draft: TextArea<'static>,
    pub unread: bool,
    pub offset: std::cell::Cell<usize>,
    pub width: std::cell::Cell<u16>,
    pub compact: std::cell::Cell<bool>,
}
#[derive(Clone, Default)]
pub(super) struct Social {
    pub role: protocol::social::Role,
    pub panel: Option<staff::Panel>,
    pub report: Option<Report>,
    pub history_index: Option<usize>,
    pub version: bool,
    pub participation: Option<protocol::social::Participation>,
    // Slash focuses chat without inserting a slash. Retain the prior draft
    // so a local command typed over it cannot send or erase private text.
    slash_focus: Option<(String, TextArea<'static>)>,
    pub focus: Focus,
    pub online: Option<u16>,
    pub players: Vec<Player>,
    pub selected: String,
    me: String,
    pub action: usize,
    pub blocked: BTreeMap<String, Player>,
    pub contacts: BTreeMap<String, Player>,
    pub peer: String,
    pub tab: usize,
    pub histories: BTreeMap<String, History>,
    serial: u32,
    last_sender: String,
    pub targets: std::cell::RefCell<Vec<(ratatui::layout::Rect, String, String)>>,
}
#[derive(Clone)]
pub(super) struct Report {
    pub target: Player,
    pub message: Option<String>,
    pub reason: usize,
    pub block: bool,
    pub text: String,
    pub confirm: bool,
}
impl Social {
    fn start_report(&mut self, target: Player, message: Option<String>) {
        self.report = Some(Report {
            target,
            message,
            reason: 0,
            block: false,
            text: String::new(),
            confirm: false,
        });
    }
    pub fn selected_message(&self) -> Option<&ChatLine> {
        self.history()?
            .lines
            .iter()
            .rev()
            .filter(|v| v.sender.as_ref().is_some_and(|s| s.id != self.me))
            .nth(self.history_index?)
    }
    fn report_input(&mut self, k: KeyCode) -> Action {
        use KeyCode::*;
        let Some(d) = self.report.as_mut() else {
            return Action::Stay;
        };
        match k {
            Esc if d.confirm => d.confirm = false,
            Esc => self.report = None,
            Enter if d.confirm => {
                let Some(d) = self.report.take() else {
                    return Action::Stay;
                };
                self.serial = self.serial.wrapping_add(1).max(1);
                let request = SendChat {
                    social_version: 1,
                    request: self.serial,
                    channel: Channel::Report {
                        character: d.target.id,
                        message: d.message,
                        reason: d.reason as u8,
                        block: d.block,
                    },
                    body: d.text,
                };
                self.history_index = None;
                self.focus = Focus::Tabs;
                return Action::Chat(request);
            }
            _ if d.confirm => {}
            Up | Down => {
                selection::navigate(k, &mut d.reason, protocol::social::REASONS.len());
            }
            Tab => d.block = !d.block,
            Char(ch) if !ch.is_control() && d.text.len() + ch.len_utf8() <= 320 => d.text.push(ch),
            Backspace => {
                d.text.pop();
            }
            Enter => d.confirm = true,
            _ => {}
        }
        Action::Stay
    }

    pub fn blocks(&mut self) -> Action {
        if let Some(p) = self.blocked.values().next() {
            self.selected = p.id.clone();
            self.focus = Focus::Actions;
            self.action = 2;
        } else {
            self.system("No blocked players.");
            self.tab = 3;
            self.focus = Focus::Tabs;
        }
        Action::Stay
    }
    pub fn control(&mut self, channel: Channel) -> Action {
        self.serial = self.serial.wrapping_add(1).max(1);
        Action::Chat(SendChat {
            request: self.serial,
            channel,
            social_version: 1,
            body: String::new(),
        })
    }
    pub fn display_name(&self, p: &Player, s: settings::Settings) -> String {
        use settings::Names;
        let short = |name: &str| {
            let mut parts = name.split_whitespace();
            let first = parts.next().unwrap_or_default();
            if let Some(initial) = parts.next_back().and_then(|v| v.chars().next()) {
                format!("{first} {initial}.")
            } else {
                name.to_owned()
            }
        };
        let name = if s.short {
            short(&p.name)
        } else {
            p.name.clone()
        };
        let collision = self
            .players
            .iter()
            .chain(self.contacts.values())
            .any(|other| {
                other.id != p.id
                    && if s.names == Names::Username {
                        other.username == p.username
                    } else {
                        s.short && short(&other.name) == name
                    }
            });
        match s.names {
            Names::Character if !collision => name,
            Names::Username if !collision => format!("@{}", p.username),
            _ => format!(
                "{} (@{})",
                if collision { &p.name } else { &name },
                p.username
            ),
        }
    }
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
            .or_else(|| self.blocked.get(&self.selected))
    }
    fn append(&mut self, tab: usize, key: String, text: ChatLine) {
        let reading = self.tab == tab
            && self.key(tab) == key
            && matches!(self.focus, Focus::Edit | Focus::Tabs);
        let line = text.show(
            self,
            Default::default(),
            self.histories.get(&key).is_some_and(|h| h.compact.get()),
        );
        let h = self.histories.entry(key).or_default();
        if h.offset.get() > 0 {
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
            Event::Notice { text } if text.len() <= 1024 && !text.chars().any(char::is_control) => {
                self.system(&format!("[SERVER] {text}"));
                if self.focus == Focus::Game {
                    self.tab = 3;
                }
            }
            Event::Staff { output }
                if output.len() <= 60000
                    && !output.chars().any(|c| c.is_control() && c != '\n') =>
            {
                if let Some(p) = &mut self.panel {
                    p.output = output;
                    p.scroll.set(0);
                }
            }
            Event::Preferences {
                role,
                settings,
                blocked,
            } if blocked.len() <= 128 && blocked.iter().all(Player::valid) => {
                if role != self.role {
                    self.panel = None;
                    self.role = role;
                }
                if self.focus == Focus::Players
                    && let Some(new) = blocked.iter().find(|p| !self.blocked.contains_key(&p.id))
                {
                    self.selected = new.id.clone();
                }
                self.participation = Some(settings);
                self.blocked = blocked.into_iter().map(|p| (p.id.clone(), p)).collect();
            }
            Event::Reported {
                reference,
                verified,
            } if reference.parse::<u64>().is_ok() => {
                self.system(&format!(
                    "Report #{reference} received. {}",
                    if verified {
                        "Message verified."
                    } else {
                        "No verified message attached."
                    }
                ));
                self.tab = 3;
                self.focus = Focus::Tabs;
            }
            Event::Message {
                id,
                sender,
                channel,
                body,
                minute,
                ..
            } if sender.valid()
                && safe(&body)
                && minute < 1440
                && !self.blocked.contains_key(&sender.id) =>
            {
                if sender.id != me && matches!(channel, Channel::Realm | Channel::Tavern) {
                    self.remember(sender.clone())
                }
                let (tab, key) = match channel {
                    Channel::Report { .. }
                    | Channel::Preferences(_)
                    | Channel::Block(_)
                    | Channel::Unblock(_) => return,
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
                    ChatLine {
                        id: Some(id),
                        sender: Some(sender),
                        text: body,
                        minute,
                    },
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
        if self.report.is_some() {
            return Some(self.report_input(k));
        }
        if let Some(index) = self.history_index {
            match k {
                Esc => self.history_index = None,
                Up | Down => {
                    let count = self.history().map_or(0, |h| {
                        h.lines
                            .iter()
                            .filter(|v| v.sender.as_ref().is_some_and(|p| p.id != self.me))
                            .count()
                    });
                    self.history_index = Some(if k == Up {
                        (index + 1).min(count.saturating_sub(1))
                    } else {
                        index.saturating_sub(1)
                    });
                }
                Char('m' | 'M') if self.role != protocol::social::Role::Player => {
                    if let Some(p) = self.selected_message().and_then(|m| m.sender.as_ref()) {
                        self.open_staff(false, Some(p.username.clone()));
                    }
                }
                Enter | Char('b' | 'B') => {
                    if let Some(line) = self.selected_message().cloned()
                        && let Some(p) = line.sender
                    {
                        if k == Enter {
                            self.start_report(p, line.id)
                        } else {
                            self.history_index = None;
                            return Some(self.control(Channel::Block(p.id)));
                        }
                    }
                }
                _ => {}
            }
            return Some(Action::Stay);
        }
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
                (Tabs, Char('h' | 'H')) => {
                    self.history_index = Some(0);
                    if self.selected_message().is_none() {
                        self.history_index = None;
                        self.system("No messages from other players.");
                        self.tab = 3;
                    }
                }
                (Edit, Esc) => self.focus = Tabs,
                (Inspect, Esc) => self.focus = Actions,
                (Actions, Esc) => self.focus = Players,
                (_, Esc) => self.focus = Game,
                (Actions, Up | Down) => {
                    let count = if self.role == protocol::social::Role::Player {
                        4
                    } else {
                        5
                    };
                    self.action = (self.action + if k == Up { count - 1 } else { 1 }) % count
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
                            3 => self.start_report(p, None),
                            4 => self.open_staff(false, Some(p.username)),
                            _ => {
                                let channel = if self.blocked.contains_key(&p.id) {
                                    Channel::Unblock(p.id)
                                } else {
                                    Channel::Block(p.id)
                                };
                                self.focus = Players;
                                return Some(self.control(channel));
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
                            self.blocked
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
                    // The shortcut that opened an empty composer consumed the slash.
                    // Keep staff input out of ordinary messages, even if unauthorized.
                    if prior
                        .as_ref()
                        .is_some_and(|(_, draft)| draft.lines()[0].is_empty())
                        && staff::command(&body)
                    {
                        *self.draft() = TextArea::default();
                        return Some(self.staff_command(body.trim()));
                    }
                    if body.starts_with('/') {
                        *self.draft() = TextArea::default();
                        return Some(self.slash(&body));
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
fn social_names_and_addresses_keep_full_identity() {
    let mut c = Social::default();
    let mut s = settings::Settings {
        short: true,
        ..Default::default()
    };
    let p = Player {
        role: Default::default(),
        id: "2".into(),
        name: "Brunn von Élan".into(),
        username: "flint".into(),
        class: "Mage".into(),
        level: 2,
    };
    assert_eq!(c.display_name(&p, s), "Brunn É.");
    s.names = settings::Names::Both;
    assert_eq!(c.display_name(&p, s), "Brunn É. (@flint)");
    assert!(
        matches!(c.slash("/w @flint hello"),Action::Chat(m) if m.channel==Channel::Whisper("@flint".into())&&m.body=="hello")
    );
    assert!(matches!(c.slash("/w \"Brunn von Élan\" hello"),Action::Chat(m) if m.body=="hello"));
}
#[test]
fn staff_shortcuts_never_broadcast_arguments() {
    for command in ["admin login", "admin login extra", "/admin login extra"] {
        let mut c = Social::default();
        c.input(KeyCode::Char('/'), true, true);
        for ch in command.chars() {
            c.input(KeyCode::Char(ch), true, true);
        }
        assert!(matches!(
            c.input(KeyCode::Enter, true, true),
            Some(Action::Stay)
        ));
        assert!(c.draft().lines()[0].is_empty());
    }
}

#[test]
fn drafts_block_and_shortcuts() {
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
        role: Default::default(),
        username: "vale".into(),
        id: "2".into(),
        name: "Vale".into(),
        level: 1,
        class: "Mage".into(),
    };
    assert!(sender.valid());
    c.blocked.insert(sender.id.clone(), sender.clone());
    c.receive(
        Event::Message {
            id: "0".repeat(32),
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
            .chain(self.blocked.values())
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
            _ if staff::command(line) => return self.staff_command(line),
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
            "/block" | "/unblock" => {
                let remove = verb.eq_ignore_ascii_case("/unblock");
                if args.is_empty() {
                    return self.blocks();
                }
                let found = self
                    .players
                    .iter()
                    .chain(self.contacts.values())
                    .chain(self.blocked.values())
                    .find(|p| {
                        p.id != self.me
                            && (p.name.eq_ignore_ascii_case(args.trim_matches('"'))
                                || args
                                    .strip_prefix('@')
                                    .is_some_and(|u| u.eq_ignore_ascii_case(&p.username)))
                    });
                if let Some(p) = found {
                    return self.control(if remove {
                        Channel::Unblock(p.id.clone())
                    } else {
                        Channel::Block(p.id.clone())
                    });
                }
                None
            }
            "/realm" => Some((Channel::Realm, args)),
            "/reply" | "/r" if !self.last_sender.is_empty() => {
                Some((Channel::Whisper(self.last_sender.clone()), args))
            }
            "/whisper" | "/w" if args.starts_with('@') => args
                .split_once(' ')
                .map(|(id, body)| (Channel::Whisper(id.into()), body.trim())),
            "/whisper" | "/w" if args.starts_with('"') => args[1..]
                .split_once("\" ")
                .map(|(id, body)| (Channel::Whisper(format!("\"{id}\"")), body.trim())),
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
        self.system("Check player and message. Use /realm, /w, /r, /who or /block.");
        self.focus = Focus::Tabs;
        self.tab = 3;
        Action::Stay
    }
}
