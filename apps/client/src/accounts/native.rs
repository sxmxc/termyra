use super::*;
use crate::vault::{Backend, Lease, valid};
use reqwest::{Certificate, Client, Url};
use std::{env, fs};

pub struct Api {
    pub(super) client: Client,
    pub(super) origin: String,
    pub(super) ca: Option<std::path::PathBuf>,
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
    async fn ready(&self) -> Result<reqwest::Response, reqwest::Error> {
        self.client
            .get(format!("{}/api/v1/ready", self.origin))
            .send()
            .await
    }

    async fn submit(&self, form: &Form) -> Result<reqwest::Response, reqwest::Error> {
        let req = form.request();
        let url = format!("{}{}", self.origin, req.path);
        let builder = match req.method {
            "DELETE" => self.client.delete(url),
            "GET" => return self.ready().await,
            _ => self.client.post(url),
        };
        if let Some(body) = req.body {
            builder
                .header("x-remember", if form.remember { "1" } else { "0" })
                .json(&body)
                .send()
                .await
        } else {
            builder
                .header("cookie", &form.cookie)
                .header("x-account-request", "1")
                .send()
                .await
        }
    }
}
pub async fn menu(term: &mut DefaultTerminal, api: Api) -> Result<()> {
    let title = env::var("GAME_TITLE").unwrap_or_else(|_| "Termyra".into());
    ensure!(protocol::valid_label(&title), "Invalid title");
    crossterm::execute!(std::io::stdout(), crossterm::terminal::SetTitle(&title))?;
    let mut input = EventStream::new();
    let abbreviation = protocol::abbreviation(&title, env::var("GAME_ABBR").ok().as_deref())
        .ok_or_else(|| anyhow::anyhow!("Invalid GAME_ABBR"))?;
    let mut form = Form {
        abbreviation,
        ..Default::default()
    };
    let lease = Lease::select(&api.origin).await;
    let backend = lease.as_ref().map(|l| l.backend);
    form.available = backend.is_some();
    form.local = backend == Some(Backend::File);
    if let Some(lease) = lease
        && let Some(value) = &lease.saved
    {
        let result = api
            .client
            .post(format!("{}/api/v1/auth/refresh", api.origin))
            .header("x-account-request", "1")
            .header("cookie", format!("__Host-remember={value}"))
            .send()
            .await;
        match result.as_ref().ok().map(|r| r.status().as_u16()) {
            Some(401) => {
                form.status = if lease.replace(None).await.is_ok() {
                    "Session ended. Log in again."
                } else {
                    "Session ended. Could not remove saved login."
                }
            }
            Some(204) => {
                form.screen = Screen::Login;
                form.remember = true;
                finish(&api, &mut form, result, backend, Some(lease)).await;
            }
            _ => form.status = "Cannot restore session. Check connection.",
        }
    }
    let probe = api.ready();
    tokio::pin!(probe);
    let mut checking = form.screen == Screen::Menu && form.status.is_empty();
    if checking {
        form.status = "Connecting...";
    }
    let mut socket: Option<Socket> = None;
    let mut emphasis = None;
    let reduced = env::var_os("TERMYRA_REDUCED_MOTION").is_some();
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
                Some(Ok((list, username))) => form.directory_loaded(list, username),
                Some(Err(failure)) => {
                    if matches!(failure, Failure::Offline) {
                        form.online = Some(false)
                    }
                    form.failure(failure)
                }
                None => return Ok(()),
            }
        }
        if let Some(p) = form.play_mut()
            && p.battle.feedback > 0
            && !reduced
        {
            emphasis
                .get_or_insert_with(|| tokio::time::Instant::now() + Duration::from_millis(850));
        } else {
            emphasis = None;
            if let Some(p) = form.play_mut() {
                p.battle.feedback = 0;
            }
        }
        form.draw(term, &title, false)?;
        let event = tokio::select! {
            _=tokio::time::sleep_until(emphasis.unwrap_or_else(tokio::time::Instant::now)),if emphasis.is_some()=>{
                if let Some(p)=form.play_mut(){p.battle.feedback=0;}
                continue
            }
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
                    Some(Ok(Message::Text(raw))) if form.social_event(&raw)=>continue,
                    Some(Ok(Message::Text(raw))) if matches!(serde_json::from_str::<protocol::Admission>(&raw),Ok(protocol::Admission::Rejected))=>{
                        form.open(Screen::Menu);form.status="Session ended. Log in again.";
                    }
                    _=>{form.lost();}
                }
                socket=None;continue
            }
        };
        if let Event::Paste(text) = &event {
            if form.consent.is_some() {
                continue;
            }
            if text.len() <= 1024
                && !text.chars().any(char::is_control)
                && form.screen.range().contains(&form.field)
            {
                for c in text.chars() {
                    form.edit(KeyCode::Char(c));
                }
            } else if let Some(roster::Roster {
                mode: roster::Mode::Create(e),
                ..
            }) = &mut form.roster
                && matches!(e.step, creation::Step::Identity)
                && e.focus < 2
                && text.len() <= 48
                && !text.chars().any(char::is_control)
            {
                for c in text.chars() {
                    e.input(KeyCode::Char(c));
                }
            } else if let Some(p) = form.play_mut()
                && p.social.focus == social::Focus::Edit
                && p.social.tab != 3
                && text.len() <= 320
                && !text.chars().any(char::is_control)
            {
                let draft = p.social.draft();
                if draft.lines()[0].len() + text.len() <= 320 {
                    draft.insert_str(text);
                }
            }
            continue;
        }
        let Event::Key(key) = event else { continue };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if form.info.is_some() {
            form.dispatch(key.code);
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
        if form.consent.is_some() && key.code != KeyCode::Esc {
            let size = term.size()?;
            if size.width < 32 || size.height < 14 {
                continue;
            }
        }
        if key.code == KeyCode::Char('r')
            && key.modifiers.contains(KeyModifiers::CONTROL)
            && form.screen == Screen::Login
        {
            if form.consent.is_none() {
                form.toggle_remember();
            }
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
        let action = form.dispatch(key.code);
        if form.inside.is_none()
            && let Some(mut ws) = socket.take()
        {
            let _ = timeout(Duration::from_secs(1), ws.close(None)).await;
        }
        match action {
            Action::Stay | Action::Refresh => continue,
            Action::Submit => {}
            Action::Chat(chat) => {
                let Some(ws) = socket.as_mut() else {
                    form.lost();
                    continue;
                };
                let text = serde_json::to_string(&chat)?;
                if !matches!(
                    timeout(Duration::from_secs(3), ws.send(Message::Text(text.into()))).await,
                    Ok(Ok(()))
                ) {
                    form.lost();
                    socket = None
                }
                continue;
            }
            Action::Send(command) => {
                let Some(ws) = socket.as_mut() else {
                    form.lost();
                    continue;
                };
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
            Action::Join(index) => {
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
            finish(&api, &mut form, response, backend, None).await
        } else {
            form.status = "Cancelled. Check your inbox before retrying."
        }
    }
}

async fn finish(
    api: &Api,
    form: &mut Form,
    response: Result<reqwest::Response, reqwest::Error>,
    backend: Option<Backend>,
    lease: Option<Lease>,
) {
    let mut failed = false;
    if let Ok(reply) = &response
        && (reply.status() == 204 || form.screen == Screen::SignedIn && reply.status() == 401)
        && let Some(backend) = backend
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
                Some(value.map(str::to_owned))
            }
            Screen::Login | Screen::Reset => Some(None),
            Screen::SignedIn => Some(None),
            _ => None,
        };
        if let Some(value) = change {
            let store = match lease {
                Some(l) => Ok(l),
                None => backend.acquire(&api.origin).await,
            };
            failed |= match store {
                Ok(l) => l.replace(value).await.is_err(),
                Err(()) => true,
            };
        }
    }
    if let Ok(response) = response {
        let header = |k: &str| response.headers().get(k).and_then(|v| v.to_str().ok());
        let session = response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|v| v.to_str().ok())
            .find_map(|v| v.split(';').next()?.strip_prefix("__Host-session="))
            .filter(|v| valid(v));
        if form.screen == Screen::Login && response.status() == 204 {
            let Some(token) = session else {
                form.status = "Invalid session. Retry login.";
                return;
            };
            form.complete(204, None);
            form.cookie = format!("__Host-session={token}");
        } else {
            form.complete(response.status().as_u16(), header("x-invalid-field"));
        }
    } else {
        form.complete(0, None);
    }
    if failed {
        form.available = false;
        form.status = "Could not update saved login. Check storage.";
    }
}

async fn wait_realm<T>(
    term: &mut DefaultTerminal,
    input: &mut EventStream,
    form: &Form,
    title: &str,
    request: impl Future<Output = Result<T, Failure>>,
) -> Result<Option<Result<T, Failure>>> {
    let pending = timeout(Duration::from_secs(10), request);
    tokio::pin!(pending);
    loop {
        form.draw(term, title, true)?;
        tokio::select! {
        result=&mut pending=>return Ok(Some(result.unwrap_or(Err(Failure::Offline)))),
        event=input.next()=>match event.transpose()?{
        None=>return Ok(None),
        Some(Event::Key(key)) if key.kind==KeyEventKind::Press=>match key.code{
        KeyCode::Esc=>return Ok(Some(Err(Failure::Cancelled))),
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL)=>return Ok(None),
        _=>{}
        },
        _=>{}
        }
        }
    }
}
