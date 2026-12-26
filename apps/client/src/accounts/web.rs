//! Browser lifecycle. All commands pass through Form and the native roster decoder.
use super::*;
use protocol::{Admission, Entry, roster::CharacterCommand};
use ratzilla::backend::canvas::{CanvasBackend, CanvasBackendOptions};
use wasm_bindgen::prelude::*;
mod controls;
use controls::{Control, Target};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch,js_namespace=platform)]
    async fn http(
        path: &str,
        method: &str,
        body: &str,
        remember: bool,
        after: &str,
    ) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch,js_namespace=platform)]
    async fn connect(endpoint: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch,js_namespace=platform)]
    async fn message(text: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace=platform)]
    fn disconnect();
    #[wasm_bindgen(catch,js_namespace=platform,js_name=loadSettings)]
    pub(super) fn load_settings() -> Result<Option<String>, JsValue>;
    #[wasm_bindgen(js_namespace=platform,js_name=saveSettings)]
    pub(super) fn save_settings(value: &str) -> bool;
    #[wasm_bindgen(js_namespace=platform)]
    pub(super) async fn pause(ms: u32);
    #[wasm_bindgen(js_namespace=platform)]
    fn chat(text: &str) -> bool;
}
#[derive(serde::Deserialize)]
struct Response {
    status: u16,
    body: String,
    invalid: Option<String>,
    username: Option<String>,
    registration: Option<String>,
    abbr: Option<String>,
    more: bool,
}
async fn fetch(
    path: &str,
    method: &str,
    body: &str,
    remember: bool,
    after: &str,
) -> Result<Response, Failure> {
    let raw = http(path, method, body, remember, after)
        .await
        .map_err(failure)?
        .as_string()
        .ok_or(Failure::Offline)?;
    serde_json::from_str(&raw).map_err(|_| Failure::Rejected)
}
fn failure(value: JsValue) -> Failure {
    match value.as_string().as_deref() {
        Some("cancel") => Failure::Cancelled,
        Some("expired") => Failure::Expired,
        _ => Failure::Offline,
    }
}
impl Response {
    fn check(self) -> Result<Self, Failure> {
        match self.status {
            200 => Ok(self),
            401 => Err(Failure::Expired),
            _ => Err(Failure::Offline),
        }
    }
}
pub(super) struct Socket;
pub(super) async fn exchange(_: &mut Socket, text: String) -> Result<String, Failure> {
    message(&text)
        .await
        .map_err(failure)?
        .as_string()
        .ok_or(Failure::Rejected)
}
async fn directory(form: &mut Form) -> Result<(), Failure> {
    let mut list = Vec::<protocol::RealmInfo>::new();
    let mut seen = std::collections::HashSet::new();
    loop {
        let response = fetch(
            "/api/v1/realms",
            "GET",
            "",
            false,
            list.last().map_or("", |r| r.id.as_str()),
        )
        .await?
        .check()?;
        directory::append(
            &mut list,
            &mut seen,
            response.body.as_bytes(),
            response.more,
        )?;
        if !response.more {
            let username = response.username.filter(|v| {
                (3..=24).contains(&v.len())
                    && v.as_bytes()[0].is_ascii_alphabetic()
                    && v.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            });
            list.sort_by(|a, b| a.name.cmp(&b.name));
            form.directory_loaded(list, username);
            return Ok(());
        }
    }
}
async fn join(form: &mut Form, index: usize) -> Result<(), Failure> {
    let realm = form
        .list
        .as_ref()
        .and_then(|l| l.get(index))
        .filter(|r| r.available)
        .ok_or(Failure::Offline)?;
    let path = format!("/api/v1/realms/{}/ticket", realm.id);
    let ticket = fetch(&path, "POST", "", false, "").await?.check()?.body;
    if !protocol::valid_secret(&ticket) {
        return Err(Failure::Rejected);
    }
    connect(&realm.endpoint).await.map_err(failure)?;
    let text = serde_json::to_string(&Entry {
        version: protocol::ENTRY_VERSION,
        ticket,
    })
    .map_err(|_| Failure::Rejected)?;
    let raw = exchange(&mut Socket, text).await?;
    match serde_json::from_str::<Admission>(&raw) {
        Ok(Admission::Entered { realm: id, ruleset })
            if realm.id == id && realm.ruleset == ruleset => {}
        Ok(Admission::Incompatible { version }) => return Err(Failure::entry(version)),
        Ok(Admission::Restricted { notice })
            if notice.len() <= 1024 && !notice.chars().any(char::is_control) =>
        {
            return Err(Failure::Restricted(notice));
        }
        Ok(Admission::Unavailable) => return Err(Failure::Offline),
        _ => return Err(Failure::Rejected),
    }
    let page = roster::load(
        &mut Socket,
        None,
        CharacterCommand::List {
            archive: false,
            after: String::new(),
        },
        &mut roster::Submission::Read,
    )
    .await?;
    form.inside = Some(index);
    form.roster = Some(page);
    form.status = "";
    Ok(())
}
#[wasm_bindgen]
#[derive(Default)]
pub struct Client {
    probe: Option<(String, String, bool)>,
    form: Form,
    title: String,
    terminal: Option<DefaultTerminal>,
    pending: Option<Action>,
    controls: Vec<Control>,
}
fn error(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}
#[wasm_bindgen]
impl Client {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            title: "Termyra".into(),
            form: Form {
                preferences: settings::Preferences::load(),
                available: true,
                ..Form::default()
            },
            ..Self::default()
        }
    }
    #[cfg(feature = "preview")]
    pub fn preview(&mut self, name: &str) {
        self.form = preview::fixture(name);
    }
    pub fn diagnostic(&mut self, address: &str) -> Result<String, JsValue> {
        let url = crate::diagnostic::endpoint(address).map_err(error)?;
        self.probe = Some((url.clone(), "Disconnected".into(), false));
        Ok(url)
    }
    pub fn report(&mut self, status: &str, reply: Option<String>) -> bool {
        let Some((_, text, active)) = &mut self.probe else {
            return false;
        };
        (*text, *active) = if let Some(raw) = reply {
            serde_json::from_str(&raw)
                .ok()
                .and_then(|r| crate::diagnostic::describe(r).ok())
                .unwrap_or_else(|| ("Server unavailable or invalid handshake".into(), false))
        } else {
            (status.into(), status == "Connecting…")
        };
        *active
    }
    pub fn hello(&self) -> Result<String, JsValue> {
        serde_json::to_string(&protocol::Client::Hello {
            version: protocol::VERSION,
        })
        .map_err(error)
    }
    pub fn account_limit(&self) -> usize {
        protocol::MAX_ACCOUNT_RESPONSE_BYTES
    }
    pub fn client_limit(&self) -> usize {
        protocol::MAX_CLIENT_MESSAGE_BYTES
    }
    pub fn server_limit(&self) -> usize {
        protocol::MAX_SERVER_MESSAGE_BYTES
    }
    pub async fn start(&mut self, origin: String) {
        if origin.len() <= 264 && origin.is_ascii() && !origin.chars().any(char::is_control) {
            self.form.server = origin;
        }
        if let Ok(r) = fetch("/api/v1/title", "GET", "", false, "").await
            && r.status == 200
            && protocol::valid_label(&r.body)
        {
            self.form.registration = Registration::from_header(r.registration.as_deref());
            self.form.abbreviation =
                protocol::abbreviation(&r.body, r.abbr.as_deref()).unwrap_or_default();
            self.title = r.body;
        }
        let mut status = fetch("/api/v1/account", "GET", "", false, "").await;
        if matches!(&status,Ok(r) if r.status==401) {
            status = fetch("/api/v1/auth/refresh", "POST", "", false, "").await
        }
        match status {
            Ok(r) if r.status == 204 => {
                self.form.open(Screen::SignedIn);
                self.pending = Some(Action::Refresh);
                self.advance().await;
            }
            Ok(r) if r.status == 401 => self.form.online = Some(true),
            _ => self.form.complete(0, None),
        }
    }
    pub fn social(&mut self, raw: &str) -> bool {
        self.form.social_event(raw)
    }
    pub fn feedback(&mut self, reduced: bool) -> u32 {
        self.form.sync_settings(reduced)
    }
    pub fn advance_frame(&mut self) {
        if let Some(p) = self.form.play_mut() {
            p.advance_frame()
        }
    }
    pub fn intercept_activation(&self) -> bool {
        self.form.browsing_options()
            || self.form.preferences.draft.is_some()
                && self
                    .controls
                    .iter()
                    .any(|c| c.selected && matches!(c.target, Target::Setting(_)))
            || matches!(self.form.roster.as_ref().map(|r|&r.mode),Some(roster::Mode::Play(p)) if (p.playback.is_some()||p.scene.story.opening||p.announcement.is_some()) && p.social.focus == social::Focus::Game && self.form.preferences.draft.is_none())
    }
    pub fn battle_navigation(&self) -> bool {
        if self.form.roster.as_ref().is_some_and(|r| r.live.is_some()) {
            return true;
        }
        matches!(self.form.roster.as_ref().map(|r|&r.mode),Some(roster::Mode::Play(p)) if ((p.pack.is_some()||p.company.is_some()) && !p.typing()||p.combat().is_some()) && p.social.focus==social::Focus::Game)
    }
    pub fn inventory_open(&self) -> bool {
        matches!(self.form.roster.as_ref(),Some(roster::Roster{live:None,mode:roster::Mode::Play(p),..}) if p.pack.is_some()||p.company.is_some())
    }
    pub fn playing(&self) -> bool {
        matches!(
            self.form.roster.as_ref().map(|r| &r.mode),
            Some(roster::Mode::Play(_))
        )
    }
    pub fn lost(&mut self, raw: &str) {
        if self.form.inside.is_none() {
            return;
        }
        if matches!(
            serde_json::from_str::<Admission>(raw),
            Ok(Admission::Rejected)
        ) {
            self.form
                .interrupted(Failure::Rejected, roster::Submission::Read)
        } else {
            self.form.lost()
        }
    }
    pub async fn advance(&mut self) {
        let Some(action) = self.pending.take() else {
            return;
        };
        let form = &mut self.form;
        let mut submission = roster::Submission::Read;
        let result = match action {
            Action::Staff(control) => {
                if serde_json::to_string(&control).is_ok_and(|s| chat(&s)) {
                    Ok(())
                } else {
                    Err(Failure::Offline)
                }
            }
            Action::Chat(input) => {
                if serde_json::to_string(&input).is_ok_and(|s| chat(&s)) {
                    Ok(())
                } else {
                    Err(Failure::Offline)
                }
            }
            Action::Stay => Ok(()),
            Action::Join(index) => join(form, index).await,
            Action::Send(cmd) => {
                roster::load(&mut Socket, form.roster.as_ref(), cmd, &mut submission)
                    .await
                    .map(|r| {
                        form.status = r.notice;
                        form.roster = Some(r)
                    })
            }
            Action::Refresh => directory(form).await,
            Action::Submit => {
                let req = form.request();
                let body = req.body.map(|v| v.to_string()).unwrap_or_default();
                match fetch(req.path, req.method, &body, form.remember, "").await {
                    Ok(r) => form.complete(r.status, r.invalid.as_deref()),
                    Err(Failure::Cancelled) => {
                        form.status = "Cancelled. Check your inbox before retrying."
                    }
                    Err(_) => form.complete(0, None),
                }
                if form.screen == Screen::SignedIn && form.list.is_none() {
                    directory(form).await
                } else {
                    Ok(())
                }
            }
        };
        if let Err(e) = result {
            disconnect();
            if form.inside.is_some() {
                form.interrupted(e, submission);
                return;
            }
            if matches!(e, Failure::Offline) && form.list.is_none() {
                form.online = Some(false)
            }
            form.failure(e);
        }
    }
    pub fn resize(&mut self, w: u32, h: u32) -> Result<(), JsValue> {
        if !(330..=4096).contains(&w) || !(285..=2500).contains(&h) {
            return Err(error("Invalid viewport"));
        }
        let mut backend = CanvasBackend::new_with_options(
            CanvasBackendOptions::new().grid_id("screen").size((w, h)),
        )
        .map_err(error)?;
        backend.set_background_color(ratatui::style::Color::Rgb(12, 21, 33));
        self.terminal = Some(DefaultTerminal::new(backend).map_err(error)?);
        Ok(())
    }
    pub fn title_visible(&self) -> bool {
        self.probe.is_none()
            && self.form.screen == Screen::Menu
            && self.form.preferences.draft.is_none()
            && self.form.info.is_none()
    }
    pub fn ambient_delay(&mut self, reduced: bool) -> u32 {
        if self.probe.is_none()
            && let Some(size) = self.terminal.as_ref().and_then(|t| t.size().ok())
            && self.form.animate_dusk(reduced, size.width, size.height)
        {
            return view::dusk::FRAME_MS as u32;
        }
        self.form.dusk_frame = 0;
        0
    }
    // Decorative ticks only update the backend. Leave the DOM and active input alone.
    pub fn ambient_frame(&mut self, tick: u32) -> Result<(), JsValue> {
        self.form.dusk_frame = tick as usize % view::dusk::FRAMES;
        if let Some(term) = &mut self.terminal {
            term.draw(|f| self.form.render(f, &self.title, false))
                .map_err(error)?;
        }
        Ok(())
    }
    pub fn draw(&mut self, busy: bool) -> Result<String, JsValue> {
        let menu = self.title_visible();
        let term = self
            .terminal
            .as_mut()
            .ok_or_else(|| error("Missing display"))?;
        if let Some(roster::Roster {
            mode: roster::Mode::Play(p),
            ..
        }) = &self.form.roster
        {
            p.targets.set(Targets::default());
            p.social.targets.borrow_mut().clear();
        }
        let frame = term
            .draw(|f| {
                if let Some((url, status, active)) = &self.probe {
                    crate::diagnostic::render(f, url, status, *active)
                } else {
                    self.form.render(f, &self.title, busy)
                }
            })
            .map_err(error)?;
        self.controls.clear();
        let mut lines = Vec::new();
        let layout = view::dusk::Layout::new(frame.area.width, frame.area.height);
        for (y, row) in frame
            .buffer
            .content
            .chunks(usize::from(frame.area.width))
            .enumerate()
        {
            if menu && y <= usize::from(layout.footer()) {
                lines.push(String::new());
                continue;
            }
            let mut line = String::new();
            for (x, cell) in row.iter().enumerate() {
                if self
                    .form
                    .illustration
                    .get()
                    .is_some_and(|(area, art)| art.decorative(area, x, y, cell.symbol()))
                {
                    line.push(' ');
                } else {
                    line.push_str(cell.symbol())
                }
            }
            lines.push(line.trim_end().to_string());
        }
        if menu {
            lines[0] = self.title.clone();
            if !self.form.status.is_empty()
                && !lines.iter().any(|line| line.contains(self.form.status))
            {
                lines[1] = self.form.status.into();
            }
            for (i, (key, label)) in self.form.menu_items().into_iter().enumerate() {
                lines[usize::from(layout.row(i).y)] = format!("[{key}] {label}");
            }
        }
        if let Some((_, _, active)) = &self.probe {
            self.controls.push(Control::button(
                if *active { "Disconnect" } else { "Connect" },
                0,
                5,
                18,
                Target::Key("Enter".into()),
                true,
            ));
        } else if !busy {
            self.form
                .controls(&lines, &mut self.controls, frame.area.width as usize);
        }
        #[cfg(feature = "preview")]
        let grid = frame
            .buffer
            .content
            .chunks(usize::from(frame.area.width))
            .map(|row| {
                row.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect::<Vec<_>>();
        let text = lines
            .iter()
            .map(|s| s.trim_end())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        let frame = serde_json::json!({"text":text,"title":self.title,"controls":self.controls,"status":self.form.status});
        #[cfg(feature = "preview")]
        let frame = {
            let mut data = frame;
            data["grid"] = serde_json::json!(grid);
            data
        };
        Ok(frame.to_string())
    }
    pub fn key(&mut self, key: &str) -> bool {
        if self.form.preferences.draft.is_some() {
            if let Some(k) = controls::key(key) {
                self.form.dispatch(k);
            }
            return false;
        }
        if let Some(r) = self.form.roster.as_mut()
            && let Some(l) = &mut r.live
        {
            if !l.popup
                && !l.party.as_ref().is_some_and(|p| p.ui.busy())
                && let Some(i) = key
                    .strip_prefix("profile:")
                    .and_then(|n| n.parse::<usize>().ok())
            {
                if let roster::Mode::Play(p) = &mut r.mode
                    && let Some(pack) = &mut p.pack
                    && l.party.is_some()
                {
                    if pack.dialog.is_some() {
                        return false;
                    }
                    if (9..14).contains(&i) && l.tab == 7 {
                        pack.tab = i - 9;
                        return false;
                    }
                    if i == 4 {
                        pack.tab = 5;
                    } else if pack.tab == 5 {
                        pack.tab = 0;
                    }
                }
                if i < l.tabs() {
                    l.tab = i;
                }
                return false;
            }
            if controls::key(key).is_none() {
                return false;
            }
        }
        if let Some(i) = key
            .strip_prefix("profile:")
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|i| *i < 4)
            && self.form.profile_tabs().is_some()
        {
            self.form.profile_tab = i;
            return false;
        }
        if let Some(p) = self.form.play_mut() {
            if let Some(i) = key
                .strip_prefix("story:")
                .and_then(|s| s.parse::<usize>().ok())
            {
                if let Some(d) = &p.scene.story.dialogue {
                    if i >= d.responses.len() {
                        return false;
                    }
                    p.reading.reply = i;
                } else if p.reading.people && i < p.scene.story.people.len() {
                    p.reading.person = i;
                } else {
                    return false;
                }
                return self.key("Enter");
            }
            if let Some(ui) = &mut p.pack
                && let Some(i) = key
                    .strip_prefix("profile:")
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|i| *i < 5)
            {
                if ui.dialog.is_none() {
                    ui.tab = i
                }
                return false;
            }
            if let Some(i) = key
                .strip_prefix("foe:")
                .and_then(|v| v.parse::<usize>().ok())
                && let protocol::play::PlayState::Combat(b) = &p.scene.state
                && p.playback.is_none()
                && p.battle.popup.is_none()
                && p.social.focus == social::Focus::Game
            {
                p.battle.feedback = 0;
                p.battle.browse(b, i);
                return false;
            }
            use social::Focus;
            if key == "chat-overlay" && p.social.focus == Focus::Game {
                if p.exploring() {
                    p.social.slash("/");
                    return false;
                }
                return self.key("/");
            }
            if let Some(i) = key
                .strip_prefix("channel:")
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|i| *i < 4)
            {
                p.social.focus = Focus::Tabs;
                p.social.tab = i;
                return false;
            }
            if let Some(id) = key.strip_prefix("player:") {
                if id != p.sheet.id {
                    p.social.selected = id.into();
                    p.social.focus = Focus::Actions;
                    p.social.action = 0
                }
                return false;
            }
            if let Some(i) = key
                .strip_prefix("action:")
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|i| *i < 5)
                && p.social.focus == Focus::Actions
            {
                p.social.action = i;
                return self.key("Enter");
            }
        }
        let Some(code) = controls::key(key) else {
            return false;
        };
        let joined = self.form.inside.is_some();
        let action = self.form.dispatch(code);
        if joined && self.form.inside.is_none() {
            disconnect()
        }
        if matches!(action, Action::Stay) {
            return false;
        }
        self.pending = Some(action);
        true
    }
    /// Update selection and details without invoking an operation.
    pub fn focus(&mut self, index: usize) -> bool {
        let Some(control) = self.controls.get(index) else {
            return false;
        };
        match control.target {
            Target::Setting(i) => self.form.preferences.row = i,
            Target::Row(i) => self.form.select_row(i),
            Target::Service(i) | Target::Journey(i) => {
                let Some(roster::Roster {
                    mode: roster::Mode::Play(play),
                    scroll,
                    ..
                }) = &mut self.form.roster
                else {
                    return false;
                };
                if matches!(control.target, Target::Journey(_)) {
                    play.journey = i
                } else {
                    play.service = i
                }
                scroll.set(0);
            }
            _ => return false,
        }
        true
    }
    pub fn activate(&mut self, index: usize) -> bool {
        let Some(control) = self.controls.get(index) else {
            return false;
        };
        if let Target::Key(key) = &control.target {
            return self.key(&key.clone());
        }
        if matches!(control.target, Target::Setting(_)) {
            return self.focus(index) && self.key("ArrowRight");
        }
        if matches!(control.target, Target::Row(_)) && self.form.browsing_options() {
            // Clicking a choice shows its profile. Enter or the Select button accepts it.
            self.focus(index);
            return false;
        }
        let preview = !control.selected
            && (matches!(control.target, Target::Journey(_))
                || matches!(control.target, Target::Row(_))
                    && self
                        .form
                        .play_mut()
                        .is_some_and(|p| p.pack.is_some() || p.company.is_some()));
        self.focus(index) && !preview && self.key("Enter")
    }
    pub fn edit(&mut self, index: usize, value: String, focus: bool) -> bool {
        let Some(Control {
            target: Target::Input(i),
            ..
        }) = self.controls.get(index)
        else {
            return false;
        };
        self.form.replace(*i, value, focus)
    }
}
