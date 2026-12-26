mod creation;
mod inspection;
mod navigation;
mod play;
#[cfg(feature = "preview")]
pub(crate) mod preview;
#[cfg(feature = "preview")]
mod preview_company;
#[cfg(feature = "preview")]
mod preview_pack;
#[cfg(not(target_arch = "wasm32"))]
mod realms;
mod social;
mod staff;
use directory::Failure;
mod roster;
mod selection;
mod settings;
mod view;
use super::*;
use std::env;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::{Api, menu};
mod directory;
#[cfg(target_arch = "wasm32")]
mod web;
use protocol::account::{Forgot, Login, Register, Resend, Reset, Verify};
#[derive(Clone, Copy, Default, PartialEq)]
enum Screen {
    #[default]
    Menu,
    Login,
    SignedIn,
    Register,
    Verify,
    Resend,
    Forgot,
    Reset,
}
impl Screen {
    fn range(self) -> std::ops::Range<usize> {
        match self {
            Self::Menu | Self::SignedIn => 0..0,
            Self::Register => 0..3,
            Self::Forgot => 1..2,
            Self::Reset | Self::Verify => 1..4,
            Self::Login | Self::Resend => 1..3,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Menu => "Main menu",
            Self::Login => "Log in",
            Self::SignedIn => "Signed in",
            Self::Register => "Create account",
            Self::Verify => "Verify email",
            Self::Resend => "Resend code",
            Self::Forgot => "Forgot password",
            Self::Reset => "Reset password",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Operation {
    #[default]
    Logout,
    Revoke,
}
#[test]
fn registration_policy_controls_payload() {
    let mut form = Form::default();
    form.open(Screen::Register);
    assert!(form.request().body.unwrap().get("invitation").is_none());
    form.registration = Registration::Invite;
    assert_eq!(form.range(), 0..4);
    form.values[3] = "sample".into();
    assert_eq!(form.request().body.unwrap()["invitation"], "sample");
    form.open(Screen::Menu);
    form.registration = Registration::Closed;
    form.open(Screen::Register);
    assert!(form.screen == Screen::Menu && form.values[3].is_empty());
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Registration {
    #[default]
    Open,
    Invite,
    Closed,
}
impl Registration {
    fn from_header(value: Option<&str>) -> Self {
        match value {
            Some("invite") => Self::Invite,
            None | Some("open") => Self::Open,
            _ => Self::Closed,
        }
    }
}
#[derive(Default)]
struct Form {
    dusk_frame: usize,
    #[cfg(target_arch = "wasm32")]
    illustration: std::cell::Cell<Option<(ratatui::layout::Rect, &'static view::art::Art)>>,
    preferences: settings::Preferences,
    registration: Registration,
    server: String,
    info: Option<String>,
    restriction: Option<String>,
    restriction_scroll: std::cell::Cell<usize>,
    profile_tab: usize,
    profile_scroll: [std::cell::Cell<usize>; 4],
    #[cfg(target_arch = "wasm32")]
    regions: std::cell::RefCell<Vec<(ratatui::layout::Rect, usize, String)>>,
    #[cfg(target_arch = "wasm32")]
    tabs: std::cell::RefCell<Vec<(ratatui::layout::Rect, usize, String)>>,
    #[cfg(target_arch = "wasm32")]
    body: std::cell::Cell<ratatui::layout::Rect>,
    abbreviation: String,
    username: Option<String>,
    online: Option<bool>,
    list: Option<Vec<protocol::RealmInfo>>,
    directory_stale: bool,
    inside: Option<usize>,
    roster: Option<roster::Roster>,
    selected: usize,
    refresh_selection: Option<String>,
    account: bool,
    cursor: usize,
    available: bool,
    remember: bool,
    local: bool,
    consent: Option<bool>,
    #[cfg(not(target_arch = "wasm32"))]
    cookie: String,
    operation: Operation,
    screen: Screen,
    field: usize,
    values: [String; 4],
    status: &'static str,
}
impl Form {
    fn refresh(&mut self) {
        if let Some(entry) = self
            .list
            .as_deref()
            .and_then(|list| list.get(self.selected))
        {
            self.refresh_selection = Some(entry.id.clone());
        }
        self.list = None;
        self.status = "";
    }

    fn failure(&mut self, failure: Failure) {
        if matches!(failure, Failure::Expired) {
            self.open(Screen::Menu)
        } else if self.list.is_none() {
            self.list = Some(vec![]);
            self.selected = 0;
            self.field = 0;
        }
        self.directory_stale = self
            .list
            .as_ref()
            .is_some_and(|entries| !entries.is_empty())
            && (self.directory_stale || matches!(failure, Failure::Offline | Failure::Rejected));
        self.status = failure.message();
        if let Failure::Restricted(message) = failure {
            self.restriction = Some(message);
            self.restriction_scroll.set(0);
        }
    }

    fn range(&self) -> std::ops::Range<usize> {
        if self.screen == Screen::Register && self.registration == Registration::Invite {
            0..4
        } else {
            self.screen.range()
        }
    }
    fn open(&mut self, screen: Screen) {
        if screen == Screen::Register && self.registration == Registration::Closed {
            self.status = "Registration closed. Existing accounts can log in.";
            return;
        }
        *self = Self {
            preferences: std::mem::take(&mut self.preferences),
            registration: self.registration,
            server: std::mem::take(&mut self.server),
            online: self.online,
            abbreviation: std::mem::take(&mut self.abbreviation),
            available: self.available,
            local: self.local,
            screen,
            field: screen.range().start,
            ..Self::default()
        };
    }
    fn complete(&mut self, status: u16, invalid: Option<&str>) {
        self.online = Some((100..500).contains(&status));
        self.status = match status {
            0 => "Unavailable - check connection and certificate",
            204 => match self.screen {
                Screen::Menu => "",
                Screen::Login => {
                    self.open(Screen::SignedIn);
                    ""
                }
                Screen::Forgot => {
                    let email = std::mem::take(&mut self.values[1]);
                    self.open(Screen::Reset);
                    self.values[1] = email;
                    self.field = 2;
                    "If eligible, check your inbox. Code valid for 15 minutes."
                }
                Screen::Reset => {
                    self.open(Screen::Menu);
                    "Password changed. Log in again."
                }

                Screen::SignedIn => {
                    self.open(Screen::Menu);
                    "Signed out."
                }
                Screen::Verify => {
                    self.open(Screen::Menu);
                    "Email verified."
                }
                Screen::Register | Screen::Resend => {
                    let email = std::mem::take(&mut self.values[1]);
                    self.open(Screen::Verify);
                    self.values[1] = email;
                    self.field = 2;
                    "Check your inbox. Use the newest code within 30 minutes."
                }
            },
            403 if self.screen == Screen::Register => "Registration closed or request denied.",
            422 => match invalid {
                Some("invitation") => "Invalid or expired invitation. Check the code or reconnect.",
                Some("username") => {
                    "Use 3-24 ASCII letters, digits or underscores. Start with a letter. Avoid reserved names, double or final underscores."
                }
                Some("email") => "Enter a valid email address.",
                _ => "Use 15-128 characters without control characters.",
            },
            401 if self.screen == Screen::SignedIn => {
                self.open(Screen::Menu);
                "Session ended. Log in again."
            }
            401 if self.screen == Screen::Reset => "Check your email and latest reset code.",
            401 if self.screen == Screen::Login => "Check your username or email and password.",
            403 if self.screen == Screen::Login => "Verify your email before logging in.",
            401 => "Check your email, password and latest code.",
            409 => "Username or email unavailable. If registered, try Resend code.",
            429 => "Too many attempts. Wait one minute and retry.",
            202 => "Delivery uncertain. Try Resend code.",
            _ => "Service unavailable. Retry later.",
        }
    }
}

enum Action {
    Staff(protocol::social::StaffRequest),
    Chat(protocol::social::SendChat),
    Stay,
    Submit,
    Refresh,
    Join(usize),
    Send(protocol::roster::CharacterCommand),
}
impl Form {
    fn realm(&self) -> Option<&protocol::RealmInfo> {
        self.list
            .as_ref()?
            .get(self.inside.unwrap_or(self.selected))
    }
    fn software(&self) -> Option<&protocol::Software> {
        self.realm()?.details.as_ref()?.software.as_ref()
    }
    fn dispatch(&mut self, key: KeyCode) -> Action {
        if let Some(p) = self.play_mut()
            && p.social.panel.is_some()
        {
            return p.social.staff_input(key);
        }
        if self.restriction.is_some() {
            if matches!(key, KeyCode::Esc | KeyCode::Enter) {
                self.restriction = None;
            } else {
                selection::scroll(key, &self.restriction_scroll);
            }
            return Action::Stay;
        }
        if self.info.is_some() {
            if matches!(key, KeyCode::Esc | KeyCode::Enter) {
                self.info = None;
            }
            return Action::Stay;
        }
        let social = self.preferences.draft.and_then(|d| d.participation);
        if key == KeyCode::Enter && social.is_some() && self.preferences.row == 12 {
            self.preferences.draft = None;
            if let Some(p) = self.play_mut() {
                return p.social.blocks();
            }
        }
        if self.settings_input(key) {
            if key == KeyCode::Enter
                && let Some(s) = social
                && let Some(p) = self.play_mut()
                && p.social.participation != Some(s)
            {
                return p.social.control(protocol::social::Channel::Preferences(s));
            }
            return Action::Stay;
        }
        if let Some(p) = self.play_mut()
            && p.mode == play::ScreenMode::Menu
            && matches!(key, KeyCode::Char('m' | 'M' | 'a' | 'A'))
        {
            p.social
                .open_staff(matches!(key, KeyCode::Char('a' | 'A')), None);
            return Action::Stay;
        }
        let shortcut = self.screen == Screen::Menu
            || self.directory_open()
            || self.roster.as_ref().is_some_and(|r| {
                matches!(&r.mode, roster::Mode::Play(p)
                    if !p.exploring() && !p.typing() && p.social.focus == social::Focus::Game)
            });
        if shortcut && matches!(key, KeyCode::Char('v' | 'V')) {
            self.info = Some(String::new());
            return Action::Stay;
        }
        let action = self.route(key);
        if let Some(p) = self.play_mut()
            && std::mem::take(&mut p.social.version)
        {
            self.info = Some(String::new());
            return Action::Stay;
        }
        if let Some(remote) = self.software().and_then(|s| s.contracts) {
            use protocol::{CONTRACTS as local, roster::CharacterCommand::*};
            let check = match &action {
                Action::Join(_) if local.base != remote.base => {
                    Some(("Base", local.base, remote.base))
                }
                Action::Join(_) => Some(("Entry", local.entry, remote.entry)),
                Action::Send(Inspect { select: true, .. }) if local.gameplay != remote.gameplay => {
                    Some(("Gameplay", local.gameplay, remote.gameplay))
                }
                Action::Send(command) => {
                    let (name, ours) = command.contract(&local);
                    Some((name, ours, command.contract(&remote).1))
                }
                _ => None,
            };
            if let Some((name, ours, theirs)) = check
                && let Some(message) = directory::mismatch(name, ours, theirs)
            {
                if let Some(p) = self.play_mut() {
                    p.query.clear();
                }
                self.info = Some(message);
                return Action::Stay;
            }
        }
        action
    }
    fn route(&mut self, key: KeyCode) -> Action {
        use navigation::RealmAction;
        if self.screen != Screen::SignedIn {
            return if self.edit(key) {
                Action::Submit
            } else {
                Action::Stay
            };
        }
        if let Some(r) = &mut self.roster
            && let Some(sheet) = &mut r.live
        {
            if let roster::Mode::Play(p) = &mut r.mode
                && sheet.party.is_some()
            {
                use KeyCode::*;
                if p.reveal_input(key) {
                    return Action::Stay;
                }
                if !sheet.summary.is_empty() {
                    if matches!(key, PageUp | PageDown) {
                        selection::scroll(key, &sheet.scroll);
                    }
                    if matches!(key, Enter | Esc) {
                        sheet.summary.clear();
                        r.live = None;
                        p.pack = None;
                        if !p.pending().is_empty() {
                            p.announcement = Some(0)
                        }
                    }
                    return Action::Stay;
                }
                if sheet.can_advance() && !sheet.popup {
                    if matches!(key, PageUp | PageDown) {
                        selection::scroll(key, &sheet.scroll);
                        return Action::Stay;
                    }
                    if matches!(key, Up | Down | Home | End) {
                        p.reveal = 0
                    }
                }
                let dialog = p.pack.as_ref().is_some_and(|u| u.dialog.is_some());
                if !dialog && !sheet.popup {
                    if sheet.tab == 8
                        && let Some(party) = &mut sheet.party
                    {
                        if party.ui.busy()
                            || !matches!(
                                key,
                                Left | Right | Esc | Char('q' | 'Q' | 'e' | 'E' | 'k' | 'K')
                            )
                        {
                            let busy = party.ui.busy();
                            let cmd = party.ui.input(key, p);
                            if !busy
                                && matches!(
                                    cmd,
                                    Some(protocol::roster::CharacterCommand::Character { .. })
                                )
                            {
                                sheet.tab = match key {
                                    Char('i' | 'I' | 'g' | 'G') => 7,
                                    Char('a' | 'A' | 'l' | 'L') => 6,
                                    _ => 0,
                                };
                            }
                            return cmd.map_or(Action::Stay, Action::Send);
                        }
                    } else if matches!(key, Char('g' | 'G')) {
                        sheet.tab = 8;
                        return Action::Stay;
                    }
                }
                if !dialog && let Some(cmd) = sheet.management(key, p) {
                    return Action::Send(cmd);
                }
                if !sheet.popup && !dialog && matches!(key, Char('k' | 'K')) {
                    sheet.tab = 4;
                    if let Some(pack) = &mut p.pack {
                        pack.tab = 5;
                    }
                    return Action::Stay;
                }
                if !sheet.popup && !dialog && matches!(key, Char('i' | 'I')) {
                    sheet.tab = 7;
                }
                if sheet.possessions()
                    && (dialog
                        || !matches!(
                            key,
                            Left | Right
                                | Esc
                                | Char('q' | 'Q' | 'e' | 'E' | 'l' | 'L' | 's' | 'S')
                        ))
                {
                    if key == Tab && sheet.tab == 4 {
                        return Action::Stay;
                    }
                    let key = if key == Tab { Right } else { key };
                    if let Some(cmd) = p.input(key) {
                        return Action::Send(cmd);
                    }
                    if let Some(pack) = &p.pack {
                        sheet.tab = if pack.tab == 5 { 4 } else { 7 };
                    }
                    return Action::Stay;
                }
                if sheet.input(key) {
                    p.retraining = false;
                    p.pack = None;
                    r.live = None;
                } else if let Some(pack) = &mut p.pack {
                    if sheet.tab == 4 {
                        pack.tab = 5;
                    } else if pack.tab == 5 {
                        pack.tab = 0;
                    }
                }
            } else if sheet.input(key) {
                r.live = None
            }
            return Action::Stay;
        }
        if let Some(p) = self.play_mut() {
            if p.scene.story.opening {
                return p.input(key).map_or(Action::Stay, Action::Send);
            }
            if p.announcement.is_some() && p.playback.is_none() {
                return p.notice_input(key).map_or(Action::Stay, Action::Send);
            }
            if p.reading_story() {
                return p.read_input(key).map_or(Action::Stay, Action::Send);
            }
            if p.battle.popup.is_some()
                && p.social.focus == social::Focus::Game
                && key == KeyCode::Char('/')
            {
                return Action::Stay;
            }
            let home = matches!(p.scene.state, protocol::play::PlayState::Tavern(_));
            if (p.exploring()
                || p.typing() && p.prompt.line().trim().eq_ignore_ascii_case("/version"))
                && !p.prompt.expanded
                && p.prompt.confirm.is_none()
                && p.social.focus == social::Focus::Game
                && key == KeyCode::Enter
                && p.prompt.line().trim_start().starts_with('/')
            {
                let line = p.prompt.line().trim().to_owned();
                p.prompt.clear();
                return p.social.slash(&line);
            }
            if !(p.playback.is_none()
                && p.exploring()
                && p.social.focus == social::Focus::Game
                && key == KeyCode::Char('/'))
                && matches!(p.mode, play::ScreenMode::Main | play::ScreenMode::Board)
                && let Some(action) =
                    p.social
                        .input(key, home, home && p.mode == play::ScreenMode::Main)
            {
                return action;
            }
        }
        if self.profile_tabs().is_some() {
            match key {
                KeyCode::Left | KeyCode::Right => {
                    self.profile_tab =
                        (self.profile_tab + if key == KeyCode::Left { 3 } else { 1 }) % 4;
                    return Action::Stay;
                }
                KeyCode::PageUp | KeyCode::PageDown => {
                    selection::scroll(key, &self.profile_scroll[self.profile_tab]);
                    return Action::Stay;
                }
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('x' | 'X' | 'y' | 'Y') => {
                    self.profile_tab = 0;
                    self.profile_scroll = Default::default();
                }
                _ => {}
            }
        }
        if let Some(r) = &mut self.roster {
            if let Some(command) = r.input(key) {
                return Action::Send(command);
            }
            if !matches!(r.mode, roster::Mode::List) {
                self.status = "";
                return Action::Stay;
            }
            if !matches!(key, KeyCode::Esc | KeyCode::Char('l' | 'L')) {
                return Action::Stay;
            }
            self.inside = None;
            self.roster = None;
            if key == KeyCode::Esc {
                self.refresh();
                return Action::Refresh;
            }
        }
        match self.realm_key(key) {
            RealmAction::Stay => Action::Stay,
            RealmAction::Submit => Action::Submit,
            RealmAction::Refresh => {
                self.refresh();
                Action::Refresh
            }
            RealmAction::Join(i) => Action::Join(i),
        }
    }
    fn directory_loaded(&mut self, list: Vec<protocol::RealmInfo>, username: Option<String>) {
        self.username = username;
        self.online = Some(true);
        self.selected = self
            .refresh_selection
            .take()
            .and_then(|id| list.iter().position(|entry| entry.id == id))
            .unwrap_or_default();
        self.field = self.selected;
        self.directory_stale = false;
        self.list = Some(list)
    }
    fn interrupted(&mut self, reason: Failure, submission: roster::Submission) {
        self.lost();
        if matches!(reason, Failure::Expired) {
            self.failure(reason);
            if submission == roster::Submission::Pending {
                self.status = "Session ended. Log in to check whether the action succeeded.";
            } else if submission == roster::Submission::Accepted {
                self.status = "Action saved. Log in again to refresh.";
            }
        } else if submission == roster::Submission::Accepted {
            self.status = "Action saved. Rejoin to refresh.";
        } else if submission == roster::Submission::Pending {
            self.status = "Action may have succeeded. Rejoin and check before retrying.";
        } else if matches!(reason, Failure::Rejected) {
            self.status = "Realm session ended. Refresh the directory or rejoin.";
        }
    }
    fn lost(&mut self) {
        self.directory_stale = true;
        self.inside = None;
        self.roster = None;
        self.status = "Connection lost. Select a realm to retry.";
    }
}

struct Request {
    path: &'static str,
    method: &'static str,
    body: Option<serde_json::Value>,
}
impl Form {
    fn request(&self) -> Request {
        use serde_json::json;
        let [username, email, password, code] = self.values.clone();
        let (path, body) = match self.screen {
            Screen::Login => (
                Login::PATH,
                json!(Login {
                    identifier: email,
                    password
                }),
            ),
            Screen::Register => (
                Register::PATH,
                json!(Register {
                    invitation: (self.registration == Registration::Invite).then_some(code),
                    username,
                    email,
                    password
                }),
            ),
            Screen::Forgot => (Forgot::PATH, json!(Forgot { email })),
            Screen::Resend => (Resend::PATH, json!(Resend { email, password })),
            Screen::Verify => (
                Verify::PATH,
                json!(Verify {
                    email,
                    password,
                    code
                }),
            ),
            Screen::Reset => (
                Reset::PATH,
                json!(Reset {
                    email,
                    password,
                    code
                }),
            ),
            Screen::SignedIn => {
                let (method, path) = match self.operation {
                    Operation::Logout => ("POST", "/api/v1/auth/logout"),
                    Operation::Revoke => ("DELETE", "/api/v1/account/sessions"),
                };
                return Request {
                    method,
                    path,
                    body: None,
                };
            }
            Screen::Menu => {
                return Request {
                    method: "GET",
                    path: "/api/v1/account",
                    body: None,
                };
            }
        };
        Request {
            path,
            method: "POST",
            body: Some(body),
        }
    }
}

#[test]
fn interrupted_action_warns_until_rejoining_without_resubmission() {
    let mut form = Form {
        screen: Screen::SignedIn,
        inside: Some(0),
        ..Default::default()
    };
    let mut offline = Form {
        online: Some(false),
        ..Default::default()
    };
    offline.failure(Failure::Offline);
    assert!(!offline.directory_stale && offline.online == Some(false));
    form.interrupted(Failure::Cancelled, roster::Submission::Pending);
    assert!(form.inside.is_none() && form.directory_stale);
    assert!(form.status.contains("may have succeeded"));
    form.interrupted(Failure::Offline, roster::Submission::Read);
    assert!(form.status.contains("Connection lost"));
    form.interrupted(Failure::Cancelled, roster::Submission::Accepted);
    assert_eq!(form.status, "Action saved. Rejoin to refresh.");
    form.interrupted(Failure::Expired, roster::Submission::Pending);
    assert!(form.screen == Screen::Menu && form.status.contains("Log in to check"));
}
