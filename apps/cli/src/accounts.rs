mod creation;
mod navigation;
mod play;
mod realms;
mod roster;
mod selection;
mod view;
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
            builder = builder.tls_certs_merge([Certificate::from_pem(&fs::read(file)?)?]);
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
    async fn ready(&self) -> Result<reqwest::Response, reqwest::Error> {
        self.client
            .get(format!("{}/api/v1/ready", self.origin))
            .send()
            .await
    }

    async fn submit(&self, form: &Form) -> Result<reqwest::Response, reqwest::Error> {
        let [username, email, password, code] = form.values.clone();
        match form.screen {
            Screen::Menu => self.ready().await,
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
    Logout,
    Revoke,
}
#[derive(Default)]
struct Form {
    abbreviation: String,
    username: Option<String>,
    online: Option<bool>,
    list: Option<Vec<protocol::RealmInfo>>,
    inside: Option<usize>,
    roster: Option<roster::Roster>,
    selected: usize,
    refresh_selection: Option<String>,
    account: bool,
    cursor: usize,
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

    fn failure(&mut self, failure: realms::Failure) {
        if matches!(failure, realms::Failure::Expired) {
            self.open(Screen::Menu)
        } else if self.list.is_none() {
            self.list = Some(vec![]);
            self.selected = 0;
            self.field = 0;
        }
        self.status = failure.message();
    }

    fn open(&mut self, screen: Screen) {
        *self = Self {
            online: self.online,
            abbreviation: std::mem::take(&mut self.abbreviation),
            available: self.available,
            screen,
            field: screen.range().start,
            ..Self::default()
        };
    }
    fn complete(&mut self, result: Result<reqwest::Response, reqwest::Error>) {
        self.online = Some(result.as_ref().is_ok_and(|r| !r.status().is_server_error()));
        let Ok(response) = result else {
            self.status = "Unavailable - check connection and certificate";
            return;
        };
        self.status = match response.status().as_u16() {
            204 => match self.screen {
                Screen::Menu => "",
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

pub async fn menu(term: &mut DefaultTerminal, api: Api) -> Result<()> {
    let title = env::var("GAME_TITLE").unwrap_or_else(|_| "Adventurer's Gate".into());
    ensure!(protocol::valid_label(&title), "Invalid title");
    let mut input = EventStream::new();
    let abbreviation = protocol::abbreviation(&title, env::var("GAME_ABBR").ok().as_deref())
        .ok_or_else(|| anyhow::anyhow!("Invalid GAME_ABBR"))?;
    let mut form = Form {
        abbreviation,
        ..Default::default()
    };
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
    let probe = api.ready();
    tokio::pin!(probe);
    let mut checking = form.screen == Screen::Menu && form.status.is_empty();
    if checking {
        form.status = "Connecting...";
    }
    let mut socket: Option<Socket> = None;
    loop {
        if form.screen == Screen::SignedIn && form.list.is_none() {
            let result = wait_realm(
                term,
                &mut input,
                &form,
                &title,
                realms::directory(&api, &form.cookie),
            )
            .await?;
            match result {
                Some(Ok((list, username))) => {
                    form.username = username;
                    form.online = Some(true);
                    form.selected = form
                        .refresh_selection
                        .take()
                        .and_then(|id| list.iter().position(|entry| entry.id == id))
                        .unwrap_or_default();
                    form.field = form.selected;
                    form.list = Some(list)
                }
                Some(Err(failure)) => {
                    if matches!(failure, realms::Failure::Offline) {
                        form.online = Some(false)
                    }
                    form.failure(failure)
                }
                None => return Ok(()),
            }
        }
        form.draw(term, &title, false)?;
        let event = tokio::select! {
            response=&mut probe,if checking=>{
              checking=false;
              let online=response.is_ok_and(|r|r.status()==204);
              form.online=Some(online);
              form.status=if online{""}else{"Unavailable - check connection and certificate"};
              continue
            }
            event=input.next()=>match event.transpose()?{Some(event)=>event,None=>return Ok(())},
            message=async{socket.as_mut()?.next().await},if socket.is_some()=>{
                match message{
                    Some(Ok(Message::Ping(_)|Message::Pong(_)))=>continue,
                    Some(Ok(Message::Text(raw))) if matches!(serde_json::from_str::<protocol::Admission>(&raw),Ok(protocol::Admission::Rejected))=>{
                        form.open(Screen::Menu);form.status="Session ended. Log in again.";
                    }
                    _=>{form.inside=None;form.roster=None;form.status="Connection lost. Select a realm to retry.";}
                }
                socket=None;continue
            }
        };
        let Event::Key(key) = event else { continue };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c')
            || form.screen == Screen::Menu && matches!(key.code, KeyCode::Char('q' | 'Q'))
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
        if checking
            && matches!(
                key.code,
                KeyCode::Enter | KeyCode::Char('c' | 'C' | 'l' | 'L')
            )
        {
            checking = false;
        }
        if form.screen == Screen::Menu && form.field == 2 && key.code == KeyCode::Enter {
            return Ok(());
        }
        if form.screen == Screen::SignedIn {
            if let Some(ws) = socket.as_mut() {
                if let Some(command) = form.roster.as_mut().and_then(|r| r.input(key.code)) {
                    let result = wait_realm(
                        term,
                        &mut input,
                        &form,
                        &title,
                        roster::load(ws, form.roster.as_ref(), command),
                    )
                    .await?;
                    match result {
                        Some(Ok(page)) => {
                            form.status = page.notice;
                            form.roster = Some(page)
                        }
                        Some(Err(failure)) => {
                            socket = None;
                            form.inside = None;
                            form.roster = None;
                            form.failure(failure)
                        }
                        None => return Ok(()),
                    }
                    continue;
                }
                if form
                    .roster
                    .as_ref()
                    .is_some_and(|r| !matches!(r.mode, roster::Mode::List))
                {
                    form.status = "";
                    continue;
                }
                if !matches!(key.code, KeyCode::Esc | KeyCode::Char('l' | 'L')) {
                    continue;
                }
                if let Some(mut ws) = socket.take() {
                    let _ = timeout(Duration::from_secs(1), ws.close(None)).await;
                }
                form.inside = None;
                form.roster = None;
                if key.code == KeyCode::Esc {
                    form.refresh();
                    continue;
                }
            }
            use navigation::RealmAction;
            match form.realm_key(key.code) {
                RealmAction::Stay => continue,
                RealmAction::Submit => {}
                RealmAction::Refresh => {
                    form.refresh();
                    continue;
                }
                RealmAction::Join(index) => {
                    let Some(realm) = form.list.as_ref().and_then(|list| list.get(index)) else {
                        continue;
                    };
                    let result = wait_realm(term, &mut input, &form, &title, async {
                        let mut ws = realms::enter(&api, &form.cookie, realm).await?;
                        let roster = roster::load(
                            &mut ws,
                            None,
                            protocol::roster::CharacterCommand::List {
                                archive: false,
                                after: String::new(),
                            },
                        )
                        .await?;
                        Ok((ws, roster))
                    })
                    .await?;
                    match result {
                        Some(Ok((open, page))) => {
                            form.roster = Some(page);
                            form.inside = Some(index);
                            socket = Some(open);
                            form.status = "";
                        }
                        Some(Err(failure)) => form.failure(failure),
                        None => return Ok(()),
                    }

                    continue;
                }
            }
        } else if !form.edit(key.code) {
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
            Screen::SignedIn => Some(Change::Forget),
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
        form.status = "Secure storage unavailable. Login will not be remembered.";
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
