use super::*;
use crate::vault::{Backend, Lease, valid};
use reqwest::{Certificate, Client, Url};
use std::{env, fs};

impl Form {
    fn quit_requested(&self, key: KeyCode) -> bool {
        let shortcut = matches!(key, KeyCode::Char('q' | 'Q'));
        if self.screen == Screen::Menu || self.account {
            return shortcut || key == KeyCode::Enter && self.field == 3;
        }
        shortcut
            && matches!(&self.roster, Some(roster::Roster { live: None, mode: roster::Mode::Play(p), .. })
            if p.social.panel.is_none()&&p.mode == play::ScreenMode::Menu && p.social.focus == social::Focus::Game
            && p.playback.is_none() && p.pack.is_none() && p.company.is_none())
    }
}

pub struct Api {
    pub(super) client: Client,
    pub(super) origin: String,
    pub(super) ca: Option<Vec<u8>>,
    vault_key: String,
    label: String,
}
impl Api {
    pub fn load(name: &str, origin: String, ca: Option<std::path::PathBuf>) -> Result<Self> {
        let url = Url::parse(&origin)?;
        ensure!(
            url.scheme() == "https" && url.origin().ascii_serialization() == origin,
            "Expected HTTPS account origin"
        );
        let mut builder = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(18));
        use sha2::{Digest, Sha256};
        let ca = ca.map(fs::read).transpose()?;
        let mut vault_key = origin.clone();
        if let Some(bytes) = &ca {
            builder = builder.tls_certs_merge([Certificate::from_pem(bytes)?]);
            use std::fmt::Write;
            vault_key.push_str("#ca=");
            for b in Sha256::digest(bytes) {
                write!(vault_key, "{b:02x}")?;
            }
        }
        Ok(Self {
            client: builder.build()?,
            vault_key,
            label: if name.is_empty() {
                crate::preferences::label(&origin, ca.is_some())
            } else {
                format!(
                    "{name}  {}",
                    crate::preferences::label(&origin, ca.is_some())
                )
            },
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
pub async fn menu(
    term: &mut DefaultTerminal,
    profile: crate::preferences::Connection,
) -> Result<()> {
    let title = env::var("GAME_TITLE").unwrap_or_else(|_| "Termyra".into());
    ensure!(protocol::valid_label(&title), "Invalid title");
    crossterm::execute!(std::io::stdout(), crossterm::terminal::SetTitle(&title))?;
    let mut input = EventStream::new();
    let mut next = match profile.connect() {
        Ok(api) => Some(api),
        Err(_) => {
            view::servers::choose(
                term,
                &mut input,
                &profile.server,
                "Check server and CA file.",
            )
            .await?
        }
    };
    while let Some(api) = next {
        next = visit(term, &mut input, &title, api).await?;
    }
    Ok(())
}

// Dropping the entire visit discards the previous cookie, socket, drafts and trust.
async fn visit(
    term: &mut DefaultTerminal,
    input: &mut EventStream,
    title: &str,
    api: Api,
) -> Result<Option<Api>> {
    let abbreviation = protocol::abbreviation(title, env::var("GAME_ABBR").ok().as_deref())
        .ok_or_else(|| anyhow::anyhow!("Invalid GAME_ABBR"))?;
    let mut form = Form {
        preferences: settings::Preferences::load(),
        abbreviation,
        server: api.label.clone(),
        ..Default::default()
    };
    let lease = Lease::select(&api.vault_key).await;
    let backend = lease.as_ref().map(|l| l.backend);
    form.available = backend.is_some();
    form.local = backend == Some(Backend::File);
    if let Some(lease) = lease
        && let Some(value) = &lease.saved
    {
        form.status = "Restoring session... [Esc] Cancel";
        form.draw(term, title, false)?;
        let refresh = api
            .client
            .post(format!("{}/api/v1/auth/refresh", api.origin))
            .header("x-account-request", "1")
            .header("cookie", format!("__Host-remember={value}"))
            .send();
        tokio::pin!(refresh);
        let result = loop {
            tokio::select! {
                response=&mut refresh=>break Some(response),
                event=input.next()=>match event.transpose()?{
                    None=>return Ok(None),
                    Some(Event::Key(k)) if k.kind==KeyEventKind::Press=>match k.code {
                        KeyCode::Esc=>break None,
                        KeyCode::Char('q'|'Q')=>return Ok(None),
                        KeyCode::Char('s'|'S')=>{
                            if let Some(next)=view::servers::choose(term,input,&api.origin,"").await? {return Ok(Some(next))}
                            break None
                        }
                        _=>()
                    },
                    _=>()
                }
            }
        };
        form.status = "";
        if let Some(result) = result {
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
    }
    let probe = api
        .client
        .get(format!("{}/api/v1/ready", api.origin))
        .send();
    tokio::pin!(probe);
    let mut checking = true;
    if form.screen == Screen::Menu && form.status.is_empty() {
        form.status = "Connecting...";
    }
    let mut socket: Option<Socket> = None;
    let mut emphasis = None;
    let mut dusk_start = None;
    let mut focused = true;

    loop {
        if form.screen == Screen::SignedIn && form.list.is_none() {
            let result = wait_realm(
                term,
                input,
                &form,
                title,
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
                None => return Ok(None),
            }
        }
        let delay = form.sync_settings(false);
        if delay > 0 {
            let deadline = tokio::time::Instant::now() + Duration::from_millis(delay.into());
            emphasis =
                Some(emphasis.map_or(deadline, |old: tokio::time::Instant| old.min(deadline)));
        } else {
            emphasis = None
        }
        let animate = if focused && !checking && form.screen == Screen::Menu {
            let size = term.size()?;
            form.animate_dusk(false, size.width, size.height)
        } else {
            false
        };
        let next_frame = if animate {
            let start = *dusk_start.get_or_insert_with(tokio::time::Instant::now);
            let tick = start.elapsed().as_millis() as u64 / view::dusk::FRAME_MS;
            form.dusk_frame = tick as usize % view::dusk::FRAMES;
            Some(start + Duration::from_millis((tick + 1) * view::dusk::FRAME_MS))
        } else {
            dusk_start = None;
            form.dusk_frame = 0;
            None
        };
        form.draw(term, title, false)?;
        let event = tokio::select! {
            _=tokio::time::sleep_until(next_frame.unwrap_or_else(tokio::time::Instant::now)),if next_frame.is_some()=>continue,
            _=tokio::time::sleep_until(emphasis.unwrap_or_else(tokio::time::Instant::now)),if emphasis.is_some()=>{
                emphasis=None;if let Some(p)=form.play_mut(){p.advance_frame();}
                continue
            }
            response=&mut probe,if checking=>{
              checking=false;
              if let Ok(r)=&response {
                  form.registration=Registration::from_header(r.headers().get("x-registration-mode").and_then(|v|v.to_str().ok()));
              }
              let online=response.is_ok_and(|r|r.status()==204);
              form.online=Some(online);
              if form.status=="Connecting..." {form.status=if online{""}else{"Unavailable - check connection and certificate"};}
              continue
            }
            event=input.next()=>match event.transpose()?{Some(event)=>event,None=>return Ok(None)},
            message=async{socket.as_mut()?.next().await},if socket.is_some()=>{
                match message{
                    Some(Ok(Message::Ping(_)|Message::Pong(_)))=>continue,
                    Some(Ok(Message::Text(raw))) if form.social_event(&raw)=>continue,
                    Some(Ok(Message::Text(raw))) if matches!(serde_json::from_str::<protocol::Admission>(&raw),Ok(protocol::Admission::Rejected))=>{
                        form.interrupted(Failure::Rejected, roster::Submission::Read);
                    }
                    _=>{form.lost();}
                }
                socket=None;continue
            }
        };
        match event {
            Event::FocusLost => focused = false,
            Event::FocusGained => focused = true,
            _ => {}
        }
        if let Event::Paste(text) = &event {
            if form.consent.is_some() {
                continue;
            }
            if text.len() <= 1024
                && !text.chars().any(char::is_control)
                && form.range().contains(&form.field)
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
        if form.info.is_some() || form.preferences.draft.is_some() {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            form.dispatch(key.code);
            continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c')
            || key.kind == KeyEventKind::Press && form.quit_requested(key.code)
        {
            if let Some(mut ws) = socket.take() {
                let _ = timeout(Duration::from_secs(1), ws.close(None)).await;
            }
            return Ok(None);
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
        if form.screen == Screen::Menu {
            if matches!(key.code, KeyCode::Char('s' | 'S')) {
                if let Some(next) = view::servers::choose(term, input, &api.origin, "").await? {
                    return Ok(Some(next));
                }
                continue;
            }
            if checking
                && (matches!(key.code, KeyCode::Char('c' | 'C'))
                    || key.code == KeyCode::Enter && form.field == 1)
            {
                continue;
            }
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
            action @ (Action::Chat(_) | Action::Staff(_)) => {
                let Some(ws) = socket.as_mut() else {
                    form.lost();
                    continue;
                };
                let text = match action {
                    Action::Chat(chat) => serde_json::to_string(&chat)?,
                    Action::Staff(control) => serde_json::to_string(&control)?,
                    _ => continue,
                };
                if text.len() > protocol::MAX_CLIENT_MESSAGE_BYTES
                    || !matches!(
                        timeout(Duration::from_secs(3), ws.send(Message::Text(text.into()))).await,
                        Ok(Ok(()))
                    )
                {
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
                let mut submission = roster::Submission::Read;
                let result = wait_realm(
                    term,
                    input,
                    &form,
                    title,
                    roster::load(ws, form.roster.as_ref(), command, &mut submission),
                )
                .await?;
                match result {
                    Some(Ok(page)) => {
                        form.status = page.notice;
                        form.roster = Some(page)
                    }
                    Some(Err(failure)) => {
                        socket = None;
                        form.interrupted(failure, submission)
                    }
                    None => return Ok(None),
                }
                continue;
            }
            Action::Join(index) => {
                let Some(realm) = form.list.as_ref().and_then(|list| list.get(index)) else {
                    continue;
                };
                let result = wait_realm(term, input, &form, title, async {
                    let mut ws = realms::enter(&api, &form.cookie, realm).await?;
                    let roster = roster::load(
                        &mut ws,
                        None,
                        protocol::roster::CharacterCommand::List {
                            archive: false,
                            after: String::new(),
                        },
                        &mut roster::Submission::Read,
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
                    None => return Ok(None),
                }

                continue;
            }
        }
        let result = {
            let pending = api.submit(&form);
            tokio::pin!(pending);
            loop {
                form.draw(term, title, true)?;
                tokio::select! {
                response=&mut pending=>break Some(response),
                event=input.next()=>match event.transpose()?{
                None=>return Ok(None),
                Some(Event::Key(key)) if key.kind==KeyEventKind::Press=>match key.code{
                KeyCode::Esc=>break None,
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL)=>return Ok(None),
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
                None => backend.acquire(&api.vault_key).await,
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
