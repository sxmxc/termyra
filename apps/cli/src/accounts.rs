mod realms;
use super::*;
use crate::vault::{Change, access};
use reqwest::{Certificate, Client, Url};
use std::{env, fs};

pub struct Api {
    client: Client,
    origin: String,
    ca: Option<std::path::PathBuf>,
}
impl Api {
    pub fn load(origin: String, ca: Option<std::path::PathBuf>) -> Result<Self> {
        let url = Url::parse(&origin)?;
        ensure!(
            url.scheme() == "https" && url.origin().ascii_serialization() == origin,
            "Expected HTTPS account origin"
        );
        let mut builder = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(18));
        if let Some(file) = &ca {
            builder = builder.add_root_certificate(Certificate::from_pem(&fs::read(file)?)?);
        }
        Ok(Self {
            client: builder.build()?,
            ca,
            origin,
        })
    }
    async fn send(
        &self,
        path: &str,
        body: impl serde::Serialize,
    ) -> Result<reqwest::Response, reqwest::Error> {
        self.client
            .post(format!("{}{path}", self.origin))
            .json(&body)
            .send()
            .await
    }
    async fn submit(&self, form: &Form) -> Result<reqwest::Response, reqwest::Error> {
        let [username, email, password, code] = form.values.clone();
        match form.screen {
            Screen::Menu => {
                self.client
                    .get(format!("{}/api/v1/ready", self.origin))
                    .send()
                    .await
            }
            Screen::Login => {
                self.client
                    .post(format!("{}{}", self.origin, Login::PATH))
                    .header("x-remember", if form.remember { "1" } else { "0" })
                    .json(&Login {
                        identifier: email,
                        password,
                    })
                    .send()
                    .await
            }
            Screen::SignedIn => {
                let (method, path) = match form.operation {
                    Operation::Check => (reqwest::Method::GET, "/api/v1/account"),
                    Operation::Logout => (reqwest::Method::POST, "/api/v1/auth/logout"),
                    Operation::Revoke => (reqwest::Method::DELETE, "/api/v1/account/sessions"),
                };
                self.client
                    .request(method, format!("{}{path}", self.origin))
                    .header("cookie", &form.cookie)
                    .header("x-account-request", "1")
                    .send()
                    .await
            }
            Screen::Register => {
                self.send(
                    Register::PATH,
                    Register {
                        username,
                        email,
                        password,
                    },
                )
                .await
            }
            Screen::Verify => {
                self.send(
                    Verify::PATH,
                    Verify {
                        email,
                        password,
                        code,
                    },
                )
                .await
            }
            Screen::Forgot => self.send(Forgot::PATH, Forgot { email }).await,
            Screen::Reset => {
                self.send(
                    Reset::PATH,
                    Reset {
                        email,
                        password,
                        code,
                    },
                )
                .await
            }
            Screen::Resend => self.send(Resend::PATH, Resend { email, password }).await,
        }
    }
}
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
    Check,
    Logout,
    Revoke,
}
#[derive(Default)]
struct Form {
    list: Option<Vec<protocol::RealmInfo>>,
    inside: Option<usize>,
    available: bool,
    remember: bool,
    cookie: String,
    operation: Operation,
    screen: Screen,
    field: usize,
    values: [String; 4],
    status: &'static str,
}
impl Form {
    fn failure(&mut self, failure: realms::Failure) {
        if matches!(failure, realms::Failure::Expired) {
            self.open(Screen::Menu)
        } else if self.list.is_none() {
            self.list = Some(vec![]);
        }
        self.status = failure.message();
    }

    fn open(&mut self, screen: Screen) {
        *self = Self {
            available: self.available,
            screen,
            field: screen.range().start,
            ..Self::default()
        };
    }
    fn draw(&self, term: &mut DefaultTerminal, title: &str, busy: bool) -> Result<()> {
        term.draw(|frame| {
            let mut lines = vec![
                Line::from(title.yellow().bold()),
                self.screen.name().cyan().into(),
                Line::default(),
            ];
            if self.screen == Screen::Menu {
                for item in [
                    "[L] Log in",
                    "[1] Create account",
                    "[2] Verify email",
                    "[3] Resend code",
                    "[4] Forgot password",
                    "[5] Reset password",
                    "[Enter] Check connection",
                    "[q] Quit",
                ] {
                    lines.push(item.into())
                }
            } else if self.screen == Screen::SignedIn {
                if !busy {
                    lines.extend(realms::lines(
                        self.list.as_deref().unwrap_or_default(),
                        self.inside,
                    ));
                }
            } else {
                for index in self.screen.range() {
                    let label = if self.screen == Screen::Reset && index == 2 {
                        "New password"
                    } else if self.screen == Screen::Login && index == 1 {
                        "Username or email"
                    } else {
                        ["Username", "Email", "Password", "Email code"][index]
                    };
                    let value = &self.values[index];
                    let display = if index >= 2 {
                        "*".repeat(value.chars().count())
                    } else {
                        value.clone()
                    };
                    let width = usize::from(frame.area().width).saturating_sub(label.len() + 5);
                    let text = display
                        .chars()
                        .rev()
                        .take(width)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<String>();
                    let line = format!(
                        "{} {label}  {text}",
                        if index == self.field { ">" } else { " " }
                    );
                    lines.push(if index == self.field {
                        line.cyan().into()
                    } else {
                        line.into()
                    });
                }
                if self.screen == Screen::Login {
                    lines.push(
                        if !self.available {
                            "Remember unavailable · unlock OS keyring"
                        } else if self.remember {
                            "[Ctrl+R] Remember me [x]"
                        } else {
                            "[Ctrl+R] Remember me [ ]"
                        }
                        .into(),
                    );
                }
                if matches!(self.screen, Screen::Register | Screen::Reset) {
                    lines.push("Password · 15–128 characters".into());
                }
                lines.push("[Enter] Next / submit   [Esc] Back".into());
            }
            let message = if busy {
                "Connecting…  [Esc] Cancel"
            } else {
                self.status
            };
            lines.push(message.yellow().into());
            frame.render_widget(
                Paragraph::new(lines).wrap(Wrap { trim: false }),
                frame.area(),
            );
        })?;
        Ok(())
    }
    fn edit(&mut self, key: KeyCode) -> bool {
        if self.screen == Screen::SignedIn {
            self.operation = match key {
                KeyCode::Char('l' | 'L') => Operation::Logout,
                KeyCode::Char('a' | 'A') => Operation::Revoke,
                KeyCode::Enter => Operation::Check,
                _ => return false,
            };
            return true;
        }
        if key == KeyCode::Esc {
            self.open(Screen::Menu);
            return false;
        }
        if self.screen == Screen::Menu {
            match key {
                KeyCode::Char('l' | 'L') => self.open(Screen::Login),
                KeyCode::Char('1') => self.open(Screen::Register),
                KeyCode::Char('2') => self.open(Screen::Verify),
                KeyCode::Char('3') => self.open(Screen::Resend),
                KeyCode::Char('4') => self.open(Screen::Forgot),
                KeyCode::Char('5') => self.open(Screen::Reset),
                KeyCode::Enter => return true,
                _ => {}
            }
            return false;
        }
        let range = self.screen.range();
        let value = &mut self.values[self.field];
        match key {
            KeyCode::Enter if self.field + 1 == range.end => return true,
            KeyCode::Tab | KeyCode::Down | KeyCode::Enter => {
                self.field = if self.field + 1 == range.end {
                    range.start
                } else {
                    self.field + 1
                }
            }
            KeyCode::BackTab | KeyCode::Up => {
                self.field = if self.field == range.start {
                    range.end - 1
                } else {
                    self.field - 1
                }
            }
            KeyCode::Backspace => {
                value.pop();
            }
            KeyCode::Char(c) if !c.is_control() && value.len() < 1024 => value.push(c),
            _ => {}
        }
        false
    }
    fn complete(&mut self, result: Result<reqwest::Response, reqwest::Error>) {
        let Ok(response) = result else {
            self.status = "Unavailable · check connection and certificate";
            return;
        };
        self.status = match response.status().as_u16() {
            204 => match self.screen {
                Screen::Menu => "Service available",
                Screen::Login => {
                    let value = response
                        .headers()
                        .get("set-cookie")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.split(';').next())
                        .and_then(|s| s.strip_prefix("__Host-session="))
                        .filter(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()));
                    if let Some(token) = value {
                        self.open(Screen::SignedIn);
                        self.cookie = format!("__Host-session={token}");
                        ""
                    } else {
                        "Invalid session. Retry login."
                    }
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
                Screen::SignedIn if self.operation == Operation::Check => "Session active.",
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
            422 => match response
                .headers()
                .get("x-invalid-field")
                .and_then(|h| h.to_str().ok())
            {
                Some("username") => {
                    "Use 3–24 ASCII letters, digits or underscores. Start with a letter. Avoid reserved names, double or final underscores."
                }
                Some("email") => "Enter a valid email address.",
                _ => "Use 15–128 characters without control characters.",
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

pub async fn menu(term: &mut DefaultTerminal, api: Api) -> Result<()> {
    let title = env::var("GAME_TITLE").unwrap_or_else(|_| "Adventurer's Gate".into());
    ensure!(protocol::valid_label(&title), "Invalid title");
    let mut input = EventStream::new();
    let mut form = Form::default();
    let saved = access(&api.origin, Change::Read).await;
    form.available = saved.is_ok();
    if let Ok(Some(value)) = saved {
        if valid(&value) {
            let result = api
                .client
                .post(format!("{}/api/v1/auth/refresh", api.origin))
                .header("x-account-request", "1")
                .header("cookie", format!("__Host-remember={value}"))
                .send()
                .await;
            form.screen = Screen::Login;
            form.remember = true;
            if result.as_ref().is_ok_and(|r| r.status() == 401) {
                form.available = access(&api.origin, Change::Forget).await.is_ok();
                form.open(Screen::Menu);
                form.status = "Session ended. Log in again.";
            } else if result.as_ref().is_ok_and(|r| r.status() == 204) {
                finish(&api, &mut form, result).await;
            } else {
                form.open(Screen::Menu);
                form.status = "Cannot restore session. Check connection.";
            }
        } else {
            let _ = access(&api.origin, Change::Forget).await;
        }
    }
    let mut socket: Option<Socket> = None;
    loop {
        if form.screen == Screen::SignedIn && form.list.is_none() {
            form.draw(term, &title, true)?;
            let result = wait_realm(
                term,
                &mut input,
                &form,
                &title,
                realms::directory(&api, &form.cookie),
            )
            .await?;
            match result {
                Some(Ok(list)) => form.list = Some(list),
                Some(Err(failure)) => form.failure(failure),
                None => return Ok(()),
            }
        }
        form.draw(term, &title, false)?;
        let event = tokio::select! {
            event=input.next()=>match event.transpose()?{Some(event)=>event,None=>return Ok(())},
            message=async{socket.as_mut()?.next().await},if socket.is_some()=>{
                match message{
                    Some(Ok(Message::Ping(_)|Message::Pong(_)))=>continue,
                    Some(Ok(Message::Text(raw))) if matches!(serde_json::from_str::<protocol::Admission>(&raw),Ok(protocol::Admission::Rejected))=>{
                        form.open(Screen::Menu);form.status="Session ended. Log in again.";
                    }
                    _=>{form.inside=None;form.status="Connection lost. Select a realm to retry.";}
                }
                socket=None;continue
            }
        };
        let Event::Key(key) = event else { continue };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c')
            || form.screen == Screen::Menu && key.code == KeyCode::Char('q')
        {
            return Ok(());
        }
        if key.kind == KeyEventKind::Repeat && key.code != KeyCode::Backspace {
            continue;
        }
        if key.code == KeyCode::Char('r')
            && key.modifiers.contains(KeyModifiers::CONTROL)
            && form.screen == Screen::Login
        {
            form.remember = form.available && !form.remember;
            continue;
        }
        if form.screen == Screen::SignedIn {
            if socket.is_some() {
                if !matches!(
                    key.code,
                    KeyCode::Esc | KeyCode::Char('l' | 'L' | 'a' | 'A')
                ) {
                    continue;
                }
                if let Some(mut ws) = socket.take() {
                    let _ = timeout(Duration::from_secs(1), ws.close(None)).await;
                }
                form.inside = None;
                if key.code == KeyCode::Esc {
                    form.list = None;
                    form.status = "";
                    continue;
                }
            }
            if matches!(key.code, KeyCode::Char('r' | 'R')) {
                form.list = None;
                form.status = "";
                continue;
            }
            if let KeyCode::Char(c @ '1'..='9') = key.code {
                let index = c as usize - '1' as usize;
                if let Some(realm) = form.list.as_ref().and_then(|list| list.get(index)) {
                    let result = wait_realm(
                        term,
                        &mut input,
                        &form,
                        &title,
                        realms::enter(&api, &form.cookie, realm),
                    )
                    .await?;
                    match result {
                        Some(Ok(open)) => {
                            form.inside = Some(index);
                            socket = Some(open);
                            form.status = "";
                        }
                        Some(Err(failure)) => form.failure(failure),
                        None => return Ok(()),
                    }
                }
                continue;
            }
        }
        if !form.edit(key.code) {
            continue;
        }
        let result = {
            let pending = api.submit(&form);
            tokio::pin!(pending);
            loop {
                form.draw(term, &title, true)?;
                tokio::select! {
                response=&mut pending=>break Some(response),
                event=input.next()=>match event.transpose()?{
                None=>return Ok(()),
                Some(Event::Key(key)) if key.kind==KeyEventKind::Press=>match key.code{
                KeyCode::Esc=>break None,
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL)=>return Ok(()),
                _=>{}
                },
                _=>{}
                }
                }
            }
        };
        if let Some(response) = result {
            finish(&api, &mut form, response).await
        } else {
            form.status = "Cancelled. Check your inbox before retrying."
        }
    }
}

fn valid(v: &str) -> bool {
    v.len() == 32 && v.bytes().all(|b| b.is_ascii_hexdigit())
}
async fn finish(api: &Api, form: &mut Form, response: Result<reqwest::Response, reqwest::Error>) {
    let mut failed = false;
    if let Ok(reply) = &response
        && reply.status() == 204
        && form.available
    {
        let change = match form.screen {
            Screen::Login if form.remember => {
                let value = reply
                    .headers()
                    .get_all("set-cookie")
                    .iter()
                    .filter_map(|v| v.to_str().ok())
                    .filter_map(|s| s.split(';').next()?.strip_prefix("__Host-remember="))
                    .find(|v| valid(v));
                if value.is_none() {
                    failed = true
                }
                value.map(|v| Change::Write(v.into()))
            }
            Screen::Login | Screen::Reset => Some(Change::Forget),
            Screen::SignedIn if form.operation != Operation::Check => Some(Change::Forget),
            _ => None,
        };
        if let Some(op) = change
            && access(&api.origin, op).await.is_err()
        {
            failed = true;
        }
    }
    form.complete(response);
    if failed {
        form.available = false;
        form.status = "OS keyring unavailable. Login will not be remembered.";
    }
}

async fn wait_realm<T>(
    term: &mut DefaultTerminal,
    input: &mut EventStream,
    form: &Form,
    title: &str,
    request: impl Future<Output = Result<T, realms::Failure>>,
) -> Result<Option<Result<T, realms::Failure>>> {
    let pending = timeout(Duration::from_secs(10), request);
    tokio::pin!(pending);
    loop {
        form.draw(term, title, true)?;
        tokio::select! {
        result=&mut pending=>return Ok(Some(result.unwrap_or(Err(realms::Failure::Offline)))),
        event=input.next()=>match event.transpose()?{
        None=>return Ok(None),
        Some(Event::Key(key)) if key.kind==KeyEventKind::Press=>match key.code{
        KeyCode::Esc=>return Ok(Some(Err(realms::Failure::Cancelled))),
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL)=>return Ok(None),
        _=>{}
        },
        _=>{}
        }
        }
    }
}
