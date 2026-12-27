use super::*;
use protocol::roster::*;

#[derive(Clone)]
pub(super) enum Mode {
    List,
    Manage,
    Create(Box<creation::Editor>),
    Unavailable,
    Play(Box<play::Play>),
    Confirm(Lifecycle, String),
}
#[derive(Clone)]
pub(super) struct Roster {
    pub live: Option<Box<inspection::Live>>,
    pub scroll: std::cell::Cell<usize>,
    pub page: RosterPage,
    pub selected: usize,
    pub after: String,
    pub mode: Mode,
    pub notice: &'static str,
    pub(super) serial: u32,
}

impl Roster {
    pub(super) fn input(&mut self, key: KeyCode) -> Option<CharacterCommand> {
        use CharacterCommand::*;
        self.notice = "";
        let reload = || List {
            archive: self.page.archive,
            after: self.after.clone(),
        };
        if let Mode::Play(p) = &mut self.mode
            && p.exploring()
            && p.social.focus == super::social::Focus::Game
            && !p.prompt.expanded
            && p.pack.is_none()
        {
            if p.prompt.confirm.is_some() {
                return p.input(key);
            }
            let n = self.scroll.get();
            match key {
                KeyCode::PageUp => self.scroll.set(n.saturating_add(3)),
                KeyCode::PageDown => self.scroll.set(n.saturating_sub(3)),
                KeyCode::End if n > 0 => self.scroll.set(0),
                _ => return p.input(key),
            }
            return None;
        }
        let offset = self.scroll.get();
        if !matches!(self.mode, Mode::Create(_))
            && !matches!(&self.mode,Mode::Play(p) if p.combat().is_some())
            && (!matches!(&self.mode, Mode::Play(p) if p.exploring())
                || matches!(key, KeyCode::PageUp | KeyCode::PageDown | KeyCode::Enter))
            && !matches!(&self.mode,Mode::Play(p) if p.pack.is_some()||p.company.is_some())
            && selection::scroll(key, &self.scroll)
        {
            return None;
        }
        match &mut self.mode {
            Mode::Play(controller) => {
                if controller.mode == play::ScreenMode::Menu
                    && matches!(key, KeyCode::Char('l' | 'L'))
                {
                    return Some(reload());
                }
                let command = controller.input(key);
                if matches!(command, Some(Character { .. })) {
                    self.scroll.set(offset)
                }
                return command;
            }
            Mode::Manage if key != KeyCode::Esc => {
                let KeyCode::Char(c) = key else { return None };
                let row = self.page.rows.get(self.selected)?;
                let change = match (c.to_ascii_lowercase(), row.state) {
                    ('d', CharacterState::Active) => Lifecycle::Delete,
                    ('t', CharacterState::Active) => Lifecycle::Retire,
                    ('u', CharacterState::Recoverable) => Lifecycle::Restore,
                    _ => return None,
                };
                return Some(Prepare {
                    id: row.id.clone(),
                    change,
                });
            }

            Mode::Create(editor) => return editor.input(key),
            Mode::Confirm(_, token) if matches!(key, KeyCode::Char('y' | 'Y')) => {
                return Some(Confirm {
                    token: token.clone(),
                });
            }
            Mode::List => {}
            _ => return (key == KeyCode::Esc).then(reload),
        }
        let row = self.page.rows.get(self.selected);
        if self.page.rows.is_empty()
            && !self.page.archive
            && self.page.used < u32::from(self.page.slots)
        {
            if navigation::navigate(key, &mut self.selected, 3) {
                return None;
            }
            if key == KeyCode::Enter {
                return self.input(KeyCode::Char(['q', 'c', 'a'][self.selected]));
            }
        }
        match key {
            KeyCode::Char(c @ ('q' | 'Q' | 'c' | 'C'))
                if !self.page.archive && self.page.used < u32::from(self.page.slots) =>
            {
                let mut editor = creation::Editor::default();
                editor.custom = c.eq_ignore_ascii_case(&'c');
                self.mode = Mode::Create(Box::new(editor));
                Some(Explore {
                    slot: 0,
                    category: protocol::creation::Category::Race,
                    offset: 0,
                })
            }
            KeyCode::Char('a' | 'A') => Some(List {
                archive: !self.page.archive,
                after: String::new(),
            }),
            KeyCode::Char('r' | 'R') => Some(reload()),
            KeyCode::Char('f' | 'F') if !self.after.is_empty() => Some(List {
                archive: self.page.archive,
                after: String::new(),
            }),
            KeyCode::Char('n' | 'N') if self.page.more => Some(List {
                archive: self.page.archive,
                after: self.page.rows.last()?.id.clone(),
            }),
            KeyCode::Enter if !self.page.archive => Some(Inspect {
                id: row?.id.clone(),
                select: true,
            }),
            KeyCode::Enter | KeyCode::Char('i' | 'I') => {
                self.scroll.set(offset);
                Some(Character {
                    plan: None,
                    id: row?.id.clone(),
                    revision: None,
                    member: None,
                })
            }
            KeyCode::Char('m' | 'M')
                if row.is_some_and(|r| {
                    matches!(
                        r.state,
                        CharacterState::Active | CharacterState::Recoverable
                    )
                }) =>
            {
                self.mode = Mode::Manage;
                None
            }
            _ => {
                if row.is_some() {
                    navigation::navigate(key, &mut self.selected, self.page.rows.len());
                }
                None
            }
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
async fn exchange(
    socket: &mut Socket,
    text: String,
    events: &mut Vec<protocol::social::Event>,
) -> Result<String, Failure> {
    if text.len() > protocol::MAX_CLIENT_MESSAGE_BYTES {
        return Err(Failure::Rejected);
    }
    socket
        .send(Message::Text(text.into()))
        .await
        .map_err(|_| Failure::Offline)?;
    let raw = loop {
        match socket.next().await {
            Some(Ok(Message::Text(raw))) => {
                if let Ok(event) = serde_json::from_str::<protocol::social::Event>(&raw) {
                    if events.len() >= 128 {
                        return Err(Failure::Rejected);
                    }
                    events.push(event);
                    continue;
                }
                break raw;
            }
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
            _ => return Err(Failure::Offline),
        }
    };
    Ok(raw.to_string())
}
#[cfg(target_arch = "wasm32")]
use super::web::{Socket, exchange};
/// Kept by the caller so a timeout during a follow-up read cannot turn
/// an acknowledged mutation back into an uncertain one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Submission {
    Read,
    Pending,
    Accepted,
}

pub(super) async fn load(
    socket: &mut Socket,
    current: Option<&Roster>,
    command: CharacterCommand,
    submission: &mut Submission,
) -> Result<Roster, Failure> {
    *submission = if matches!(
        command,
        CharacterCommand::Play {
            action: Some(_),
            ..
        } | CharacterCommand::Confirm { .. }
    ) {
        Submission::Pending
    } else {
        Submission::Read
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut events = Vec::new();
        let mut next = load_pages(socket, current, command, submission, &mut events).await?;
        if let Mode::Play(p) = &mut next.mode {
            for event in events {
                p.social.receive(event, &p.sheet.id);
            }
        }
        Ok(next)
    }
    #[cfg(target_arch = "wasm32")]
    load_pages(socket, current, command, submission).await
}

async fn load_pages(
    socket: &mut Socket,
    current: Option<&Roster>,
    mut command: CharacterCommand,
    submission: &mut Submission,
    #[cfg(not(target_arch = "wasm32"))] events: &mut Vec<protocol::social::Event>,
) -> Result<Roster, Failure> {
    let mut request = current.map_or(0, |r| r.serial);
    let mut saved = None;

    let mut fitting: Option<String> = None;
    let mut selected_sheet = None;
    let mut refreshed = None;
    let mut members = vec![];
    let mut inspected = None;
    let mut managed = None;
    let mut pages = vec![];
    let mut requests = 0usize;
    loop {
        request = request.checked_add(1).ok_or(Failure::Rejected)?;
        let input = CharacterRequest {
            version: command.contract(&protocol::CONTRACTS).1,
            request,
            command,
        };
        let text = serde_json::to_string(&input).map_err(|_| Failure::Rejected)?;
        #[cfg(not(target_arch = "wasm32"))]
        let raw = exchange(socket, text, events).await?;
        #[cfg(target_arch = "wasm32")]
        let raw = exchange(socket, text).await?;
        if matches!(
            serde_json::from_str::<protocol::Admission>(&raw),
            Ok(protocol::Admission::Rejected)
        ) {
            return Err(Failure::Rejected);
        }
        let reply = serde_json::from_str::<CharacterReply>(&raw).map_err(|_| Failure::Rejected)?;
        let old = current.and_then(|r| r.page.rows.get(r.selected));
        let mode = match (input.command, reply) {
            (
                CharacterCommand::Company {
                    id,
                    revision,
                    offset,
                },
                CharacterReply::Company {
                    request: n,
                    mut data,
                },
            ) if request == n
                && revision == data.revision
                && data.valid()
                && members.len() == usize::from(offset)
                && members.len() + data.rows.len() <= protocol::company::MAX_COMPANY_ROWS =>
            {
                members.append(&mut data.rows);
                if data.more {
                    command = CharacterCommand::Company {
                        id,
                        revision,
                        offset: members.len() as u8,
                    };
                    continue;
                }
                data.rows = std::mem::take(&mut members);
                if !data.valid() {
                    return Err(Failure::Rejected);
                }
                let mut next = current.ok_or(Failure::Rejected)?.clone();
                next.serial = request;
                let Mode::Play(p) = &mut next.mode else {
                    return Err(Failure::Rejected);
                };
                if let Some((report, member)) = inspected.take() {
                    if let Some(updated) = refreshed.take() {
                        *p = updated;
                    }
                    if p.sheet.id != id || p.scene.revision != revision {
                        return Err(Failure::Rejected);
                    }
                    let old = next.live.as_ref().and_then(|l| l.party.as_ref());
                    let mut ui = play::company::CompanyUi::new(data, old.map(|p| &p.ui));
                    ui.recruits = false;
                    ui.field =
                        matches!(p.scene.state, protocol::play::PlayState::Expedition { .. });
                    if let Some(id) = member
                        && old.is_none_or(|p| p.member != member)
                    {
                        let selected = ui
                            .rows()
                            .position(|m| m.key == id)
                            .ok_or(Failure::Rejected)?;
                        ui.selected = selected;
                    }
                    if old.is_some()
                        && current.is_some_and(
                            |r| matches!(&r.mode,Mode::Play(old) if old.scene.revision!=revision),
                        )
                    {
                        ui.message = p.scene.log.first().cloned().unwrap_or_default();
                    }
                    let party = inspection::Party { ui, member };
                    if party.position().is_none() {
                        return Err(Failure::Rejected);
                    }
                    p.reveal = 0;
                    p.accelerated = false;
                    let live = if let Some(mut live) = next.live.take() {
                        live.refresh(report, party);
                        live
                    } else {
                        let mut live = inspection::Live::new(report);
                        live.party = Some(party);
                        live.tab = std::mem::take(&mut p.sheet_tab);
                        Box::new(live)
                    };
                    command = p.recipient_request(false, member);
                    next.live = Some(live);
                    managed = Some(next);
                    continue;
                }
                if let Some(pack) = p.pack.as_ref().filter(|u| u.cycle_wearer) {
                    let current = pack.data.member.as_ref().map(|v| v.0);
                    let mut owners = std::iter::once(None).chain(
                        data.rows
                            .iter()
                            .filter(|m| !m.candidate)
                            .map(|m| Some(m.key)),
                    );
                    let _ = owners.find(|id| *id == current);
                    command = p.recipient_request(true, owners.next().flatten());
                    continue;
                }
                let old = p.company.take();
                if let Some(updated) = refreshed.take() {
                    *p = updated
                }
                if p.sheet.id != id || p.scene.revision != revision {
                    return Err(Failure::Rejected);
                }
                p.mode = play::ScreenMode::Inventory;
                let mut ui = play::company::CompanyUi::new(data, old.as_ref());
                if !matches!(&p.scene.state, protocol::play::PlayState::Tavern(t) if t.services.contains(&protocol::play::Service::Recruit))
                {
                    return Err(Failure::Rejected);
                }
                ui.recruits = true;
                p.company = Some(ui);
                if let Some(Mode::Play(old)) = current.map(|r| &r.mode) {
                    p.present_menu(old);
                }
                return Ok(next);
            }
            (
                CharacterCommand::Bag {
                    history,
                    member,
                    market,
                    id,
                    revision,
                    offset,
                },
                CharacterReply::Bag {
                    request: n,
                    mut data,
                },
            ) if request == n
                && data.revision == revision
                && data.valid()
                && data.shop.is_some() == market
                && data.member.as_ref().map(|v| v.0) == member
                && usize::from(offset) == pages.len()
                && pages.len() + data.rows.len() <= 512 =>
            {
                pages.append(&mut data.rows);
                if data.more {
                    // Leave room for the initiating mutation and other requests
                    // under the realm's 16 requests per second ceiling.
                    requests += 1;
                    if requests.is_multiple_of(12) {
                        #[cfg(not(target_arch = "wasm32"))]
                        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                        #[cfg(target_arch = "wasm32")]
                        super::web::pause(1000).await;
                    }
                    command = CharacterCommand::Bag {
                        history,
                        member,
                        market,
                        id,
                        revision,
                        offset: pages.len() as u16,
                    };
                    continue;
                }
                data.rows = pages;
                let sheet_request = managed.is_some();
                let mut next = match managed.take() {
                    Some(r) => r,
                    None => current.ok_or(Failure::Rejected)?.clone(),
                };
                next.serial = request;
                let Mode::Play(p) = &mut next.mode else {
                    return Err(Failure::Rejected);
                };
                if let Some(n) = history {
                    let ui = p.pack.as_mut().ok_or(Failure::Rejected)?;
                    if n >= ui.data.archived
                        || data.receipt.is_none()
                        || !data.rows.iter().all(|r| r.receipt)
                    {
                        return Err(Failure::Rejected);
                    }
                    ui.archive = Some((n, data));
                    ui.scroll.set(0);
                    return Ok(next);
                }
                let previous = p.pack.take().or_else(|| {
                    if sheet_request && let Mode::Play(old) = &current?.mode {
                        old.pack.clone()
                    } else {
                        None
                    }
                });
                if let Some(updated) = refreshed.take() {
                    *p = updated
                }
                if p.sheet.id != id || p.scene.revision != revision {
                    return Err(Failure::Rejected);
                }
                let mut ui = play::pack::Pack::new(*data);
                if let Some(old) = previous {
                    ui.rows = old.rows;
                    for tab in 0..7 {
                        ui.tab = tab;
                        ui.rows[tab] = ui.rows[tab].min(ui.list().len().saturating_sub(1))
                    }
                    ui.tab = old.tab;
                    if let Some(item) = old.selected().filter(|item| item.key != 0)
                        && let Some(index) = ui
                            .list()
                            .iter()
                            .position(|r| r.is_some_and(|r| r.key == item.key))
                    {
                        ui.rows[ui.tab] = index;
                    }
                    ui.offsets = old.offsets;
                    if old.cycle_wearer {
                        if old.data.member.is_none() && ui.data.member.is_none() {
                            ui.message = "Player only. Recruit companions at the tavern.".into();
                        }
                    } else if old.data.revision != ui.data.revision {
                        ui.message = p.scene.log.first().cloned().unwrap_or_default();
                    }
                    if ui.data.receipt.is_some() && old.data.exit {
                        ui.resolve("receipt")
                    }
                } else {
                    let query = std::mem::take(&mut p.query);
                    ui.resolve_in(&query, Some(&p.scene));
                    if p.exploring() && !ui.message.is_empty() && ui.matches.is_empty() {
                        p.prompt.feedback =
                            Some(format!("{} Try look, Tab or inventory.", ui.message));
                        return Ok(next);
                    }
                }
                if let Some(name) = fitting.take() {
                    ui.tab = 0;
                    ui.resolve(&format!("equip {}", name.to_ascii_lowercase()));
                    ui.message = format!("Bought {name}. Review before equipping.");
                }
                if sheet_request {
                    if let Some(live) = &next.live {
                        if live.tab == 4 {
                            ui.tab = 5;
                        } else if ui.tab == 5 {
                            ui.tab = 0;
                        }
                        if current.is_some_and(
                            |r| matches!(&r.mode,Mode::Play(old) if old.scene.revision==revision),
                        ) {
                            ui.message.clear();
                        }
                    }
                    p.pack = Some(ui);
                    return Ok(next);
                }
                p.mode = play::ScreenMode::Inventory;
                p.company = None;
                p.pack = Some(ui);
                if let Some(Mode::Play(old)) = current.map(|r| &r.mode) {
                    p.present_menu(old);
                }
                return Ok(next);
            }
            (
                CharacterCommand::List { archive, after },
                CharacterReply::Roster { request: n, page },
            ) if n == request && page.valid(archive, &after) => {
                let selected = page
                    .rows
                    .iter()
                    .position(|r| Some(&r.id) == saved.as_ref().or_else(|| old.map(|r| &r.id)))
                    .unwrap_or_default();
                return Ok(Roster {
                    live: None,
                    scroll: Default::default(),
                    page,
                    selected,
                    after,
                    serial: request,
                    mode: Mode::List,
                    notice: if saved.is_some() {
                        "Character saved."
                    } else {
                        ""
                    },
                });
            }
            (
                CharacterCommand::Inspect { id, select },
                CharacterReply::Inspected {
                    request: n,
                    sheet,
                    selected,
                },
            ) if n == request && sheet.id == id && selected == select && sheet.valid() => {
                if selected {
                    selected_sheet = Some(sheet);
                    command = CharacterCommand::Play {
                        id,
                        revision: None,
                        action: None,
                    };
                    continue;
                }
                return Err(Failure::Rejected);
            }
            (
                CharacterCommand::Character {
                    plan: _,
                    id,
                    revision,
                    member,
                },
                CharacterReply::Character { request: n, data },
            ) if n == request
                && old.is_some_and(|o| o.id == id)
                && data.id == id
                && data.valid()
                && revision
                    .as_ref()
                    .is_none_or(|rev| data.revision.as_ref() == Some(rev)) =>
            {
                let mut next = current.ok_or(Failure::Rejected)?.clone();
                next.serial = request;
                if let Mode::Play(original) = &next.mode {
                    let p = refreshed.as_ref().unwrap_or(original);
                    if matches!(
                        p.scene.state,
                        protocol::play::PlayState::Tavern(_)
                            | protocol::play::PlayState::Expedition { .. }
                    ) && !p.company.as_ref().is_some_and(|u| u.recruits)
                        && (p.pack.is_none() || next.live.is_some())
                    {
                        inspected = Some((*data, member));
                        command = p.company_request();
                        continue;
                    }
                }
                next.live = Some(Box::new(inspection::Live::new(*data)));
                return Ok(next);
            }
            (
                CharacterCommand::Play { id, action, .. },
                CharacterReply::Playing { request: n, scene },
            ) if n == request && scene.valid() => {
                let sheet = selected_sheet
                    .take()
                    .or_else(|| match &current?.mode {
                        Mode::Play(controller) => Some(controller.sheet.clone()),
                        _ => None,
                    })
                    .ok_or(Failure::Rejected)?;
                if sheet.id != id {
                    return Err(Failure::Rejected);
                }
                {
                    if action.is_some() {
                        *submission = Submission::Accepted;
                    }
                    let mut play = play::Play::new(scene, sheet);
                    if let Some(row) = old.filter(|row| row.id == id) {
                        play.identify_player(&row.name);
                    }
                    if let Some(Mode::Play(old)) = current.map(|r| &r.mode) {
                        play.settings = old.settings;
                        play.reduced = old.reduced;
                        play.social = old.social.clone();
                        play.prompt = old.prompt.clone();
                        play.prompt.confirm = None;
                        play.continue_reading(old, action.as_ref());
                        if old.reading.people
                            && matches!(play.scene.state, protocol::play::PlayState::Tavern(_))
                            && old.scene.story.dialogue.is_none()
                            && play.scene.story.dialogue.is_none()
                        {
                            play.reading.people = true;
                            play.reading.person = old
                                .reading
                                .person
                                .min(play.scene.story.people.len().saturating_sub(1));
                        }
                        if let Some(service) = play.scene.story.service.take() {
                            if let Some(request) = play.open_service(service) {
                                play.reading.people = true;
                                command = request;
                                refreshed = Some(Box::new(play));
                                continue;
                            }
                            play.reading.people = true;
                        }
                        if let Some(protocol::play::Move::Inventory(op)) = &action
                            && let Some(message) =
                                old.pack.as_ref().and_then(|pack| pack.accepted(*op))
                            && let Some(acknowledgment) = play.scene.log.first_mut()
                        {
                            *acknowledgment = message;
                        }
                        play.archive(&old.scene);
                        play.resume_battle(old);
                        if let Some(live) = current.and_then(|r| r.live.as_ref())
                            && let Some(party) = &live.party
                        {
                            play.company = old.company.clone();
                            play.mode = old.mode;
                            play.service = old.service;
                            command = CharacterCommand::Character {plan:None,
                                id,
                                revision: Some(play.scene.revision.clone()),
                                member: party.member.filter(|id| !matches!(party.ui.confirm,Some((protocol::company::CompanyAction::Dismiss(key),_)) if key==*id)),
                            };
                            refreshed = Some(Box::new(play));
                            continue;
                        }
                        if old.company.is_some() {
                            command = play.company_request();
                            refreshed = Some(Box::new(play));
                            continue;
                        }
                        if old.pack.is_some() && play.combat().is_none() {
                            use protocol::inventory::Trade;
                            if let Some(pack) = &old.pack
                                && matches!(
                                    pack.dialog,
                                    Some(play::pack::Dialog::Exchange(Trade::Buy | Trade::Buyback))
                                )
                                && let Some(row) = pack.selected().filter(|r| r.slot.is_some())
                            {
                                fitting = Some(row.name.clone());
                            }
                            command = play.recipient_request(
                                fitting.is_none()
                                    && old.pack.as_ref().is_some_and(|p| p.data.shop.is_some()),
                                old.pack
                                    .as_ref()
                                    .and_then(|p| p.data.member.as_ref().map(|v| v.0)),
                            );
                            refreshed = Some(Box::new(play));
                            continue;
                        }
                        // Keep a dialogue reward pending until the conversation closes.
                        // Reopening an already earned plan should not repeat the celebration.
                        play.previous_xp = old.previous_xp.clone();
                        if play.scene.xp != old.scene.xp
                            && play.pending().iter().any(|m| {
                                !old.pending()
                                    .iter()
                                    .any(|was| was.member == m.member && was.earned >= m.earned)
                            })
                        {
                            play.previous_xp.get_or_insert_with(|| old.scene.xp.clone());
                        }
                        if play.previous_xp.is_some()
                            && !play.pending().is_empty()
                            && play.scene.story.dialogue.is_none()
                        {
                            play.announcement = Some(0);
                        }
                        play.present(old);
                    } else if action.is_none() {
                        play.resume_exploration();
                    }
                    if !matches!(play.scene.state, protocol::play::PlayState::Tavern(_))
                        && play.social.tab == 0
                    {
                        play.social.tab = 1
                    }
                    Mode::Play(Box::new(play))
                }
            }
            (
                CharacterCommand::Prepare { change, .. },
                CharacterReply::Prepared { request: n, token },
            ) if n == request && protocol::valid_secret(&token) => Mode::Confirm(change, token),
            (CharacterCommand::Confirm { .. }, CharacterReply::Saved { request: n, id })
                if n == request
                    && character_key(&id).is_some()
                    && (old.is_some_and(|r| r.id == id)
                        || current.is_some_and(|r| matches!(r.mode, Mode::Create(_)))) =>
            {
                *submission = Submission::Accepted;
                saved = Some(id);
                command = CharacterCommand::List {
                    archive: false,
                    after: String::new(),
                };
                continue;
            }
            (_, CharacterReply::Failed { request: n, .. })
                if n == request && *submission == Submission::Accepted =>
            {
                // The mutation succeeded. Discard incomplete secondary views,
                // including the sheet staged while paging its inventory.
                let mut next = match managed.take() {
                    Some(next) => next,
                    None => current.ok_or(Failure::Rejected)?.clone(),
                };
                next.live = None;
                next.serial = request;
                if saved.is_some() {
                    next.mode = Mode::Unavailable;
                    next.notice = "Character saved. Press Esc to reload the roster.";
                } else {
                    let Mode::Play(p) = &mut next.mode else {
                        return Err(Failure::Rejected);
                    };
                    if let Some(updated) = refreshed.take() {
                        *p = updated;
                    }
                    p.mode = play::ScreenMode::Main;
                    p.company = None;
                    p.pack = None;
                    p.retraining = false;
                    p.query.clear();
                    next.notice = "Action saved. Reopen the view to refresh.";
                }
                return Ok(next);
            }
            (cmd, reply) if current.is_some_and(|r| matches!(r.mode, Mode::Create(_))) => {
                let mut next = current.ok_or(Failure::Rejected)?.clone();
                let Mode::Create(editor) = &mut next.mode else {
                    return Err(Failure::Rejected);
                };
                next.serial = request;
                next.notice = editor.receive(cmd, reply, request)?;
                if editor.build.is_none() && matches!(editor.step, creation::Step::Identity) {
                    next.mode = Mode::List;
                }
                return Ok(next);
            }
            (
                CharacterCommand::Company { .. }
                | CharacterCommand::Bag { .. }
                | CharacterCommand::Play { .. }
                | CharacterCommand::Character { .. },
                CharacterReply::Failed { request: n, code },
            ) if n == request => {
                let mut next = current.ok_or(Failure::Rejected)?.clone();
                next.serial = request;
                if let Mode::Play(p) = &mut next.mode {
                    p.query.clear();
                }
                if selected_sheet.is_some() {
                    next.mode = Mode::Unavailable
                }
                if let Mode::Play(p) = &mut next.mode
                    && p.combat().is_some()
                    && code != CharacterError::RateLimited
                {
                    p.battle.popup = Some(play::battle::Popup::Lost);
                }
                next.notice = if code == CharacterError::Incompatible {
                    if cfg!(target_arch = "wasm32") {
                        "Protocol mismatch. Refresh or choose another realm."
                    } else {
                        "Protocol mismatch. Update Termyra or choose another realm."
                    }
                } else if code == CharacterError::RateLimited {
                    "Wait a moment and retry."
                } else {
                    "Action unavailable. Esc to roster and reselect."
                };
                if let Mode::Play(p) = &mut next.mode
                    && let Some(ui) = &mut p.pack
                {
                    ui.dialog = None;
                    ui.message = next.notice.into();
                }
                return Ok(next);
            }
            (_, CharacterReply::Failed { request: n, code }) if n == request => {
                let mut next = current.ok_or(Failure::Offline)?.clone();
                next.serial = request;
                next.mode = Mode::List;
                next.notice = match code {
                    CharacterError::NoSlot => "No free slot.",
                    CharacterError::RateLimited => "Wait a moment and retry.",
                    CharacterError::Invalid => {
                        "That action is unavailable. Choose another approach."
                    }
                    CharacterError::Stale => {
                        "Character unavailable or changed. Refresh the roster."
                    }
                    _ => "Request failed. Refresh the roster.",
                };
                return Ok(next);
            }
            _ => return Err(Failure::Rejected),
        };
        let mut next = current.ok_or(Failure::Rejected)?.clone();
        next.serial = request;
        next.mode = mode;
        return Ok(next);
    }
}

#[cfg(test)]
mod gameplay_tests {
    use super::*;
    use protocol::play::{Move, Scene};

    fn tavern() -> Roster {
        let scene: Scene =
            serde_json::from_str(include_str!("../../../../tests/support/tavern.json")).unwrap();
        assert!(scene.valid());
        let sheet = Sheet {
            profile: None,
            id: "1".into(),
            attributes: [10; 6],
            pronouns: None,
            items: 0,
            trained: 0,
        };
        let row = CharacterRow {
            summary: None,
            id: sheet.id.clone(),
            name: "Tal Oathscar".into(),
            race: Some("Human".into()),
            class: Some("Mage".into()),
            level: Some(1),
            state: CharacterState::Active,
        };
        Roster {
            live: None,
            scroll: Default::default(),
            page: RosterPage {
                slots: 3,
                used: 1,
                archive: false,
                more: false,
                rows: vec![row],
            },
            selected: 0,
            after: String::new(),
            mode: Mode::Play(Box::new(play::Play::new(Box::new(scene), sheet))),
            notice: "",
            serial: 0,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn failed_reads_keep_the_accepted_scene_and_interleaved_presence() {
        use tokio_tungstenite::{accept_async, connect_async};
        let original = tavern();
        let Mode::Play(p) = &original.mode else {
            panic!()
        };
        let mut scene = p.scene.clone();
        scene.revision = "13".into();
        scene.story.service = Some(protocol::play::Service::Merchant);
        scene.log = vec!["Trade is open.".into()];
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let endpoint = format!("ws://{}", listener.local_addr().unwrap());
        let serve = async {
            let mut socket = accept_async(listener.accept().await.unwrap().0)
                .await
                .unwrap();
            for request in 1..=3 {
                let input = socket.next().await.unwrap().unwrap();
                let input: CharacterRequest =
                    serde_json::from_str(input.to_text().unwrap()).unwrap();
                assert_eq!(input.request, request);
                if request == 1 {
                    assert!(matches!(input.command, CharacterCommand::Play { .. }));
                } else {
                    assert!(
                        matches!(input.command, CharacterCommand::Bag { ref revision, .. } if revision == "13")
                    );
                }
                let event = protocol::social::Event::Presence {
                    online: request as u16,
                    players: vec![],
                    first: true,
                };
                let reply = if request == 1 {
                    CharacterReply::Playing {
                        request,
                        scene: scene.clone(),
                    }
                } else {
                    CharacterReply::Failed {
                        request,
                        code: CharacterError::RateLimited,
                    }
                };
                for raw in [serde_json::to_string(&event), serde_json::to_string(&reply)] {
                    socket
                        .send(Message::Text(raw.unwrap().into()))
                        .await
                        .unwrap();
                }
            }
        };
        let client = async {
            let (mut socket, _) = connect_async(endpoint).await.unwrap();
            let cmd = CharacterCommand::Play {
                id: p.sheet.id.clone(),
                revision: Some(p.scene.revision.clone()),
                action: Some(Move::Reply("trade".into())),
            };
            let mut submission = Submission::Read;
            let next = load(&mut socket, Some(&original), cmd, &mut submission)
                .await
                .unwrap();
            assert_eq!(submission, Submission::Accepted);
            assert!(next.notice.contains("saved") && !next.notice.contains("retry"));
            let Mode::Play(p) = &next.mode else { panic!() };
            assert_eq!(p.scene.revision, "13");
            assert_eq!(p.scene.log, ["Trade is open."]);
            assert!(p.pack.is_none() && next.live.is_none());
            assert_eq!(p.social.online, Some(2));
            let again = load(&mut socket, Some(&next), p.bag_request(), &mut submission)
                .await
                .unwrap();
            assert_eq!(submission, Submission::Read);
            assert!(again.notice.contains("retry"));
            let Mode::Play(p) = &again.mode else { panic!() };
            assert_eq!(p.social.online, Some(3));
        };
        timeout(Duration::from_secs(5), async {
            tokio::join!(serve, client);
        })
        .await
        .unwrap();
    }

    #[test]
    fn backing_out_never_puts_the_highlighted_words_in_the_players_mouth() {
        let Mode::Play(mut old) = tavern().mode else {
            panic!()
        };
        old.scene.story.dialogue = Some(protocol::play::Dialogue {
            person: 1,
            speaker: "Guide".into(),
            roll: None,
            lines: vec![protocol::play::Utterance::Speech("Ready?".into())],
            responses: vec![
                ("yes".into(), "Yes.".into(), None),
                ("no".into(), "No.".into(), None),
            ],
        });
        let mut next = old.clone();
        next.continue_reading(&old, Some(&Move::Leave));
        assert_eq!(next.reading.history, ["Guide · Ready?"]);
        next.continue_reading(&old, Some(&Move::Reply("no".into())));
        assert_eq!(next.reading.history, ["Guide · Ready?", "> No."]);
    }

    #[test]
    fn journal_keeps_learned_facts_and_compact_position() {
        use KeyCode::*;
        use protocol::play::JournalEntry;
        let mut roster = tavern();
        let Mode::Play(p) = &mut roster.mode else {
            panic!()
        };
        p.scene.story.journal = vec![
            JournalEntry::Quest {
                title: "The ford".into(),
                chapter: Some(("River".into(), "Winter".into())),
                purpose: None,
                resolution: Some("Crossed".into()),
                discoveries: vec!["Thin ice".into()],
            },
            JournalEntry::Discovery("Reeds".into()),
        ];
        p.open_journal();
        assert_eq!(p.reading.section, 1);
        assert_eq!(p.pages(1)[0].body[0].1, "Crossed");
        assert_eq!(p.pages(2)[0].body[0].1, "Thin ice");
        p.reading.compact.set(true);
        for key in [Right, Down, Enter, PageDown, Esc, Left, Right] {
            assert!(p.read_input(key).is_none());
        }
        assert!(p.reading.journal && !p.reading.detail);
        assert_eq!(p.reading.entries[2], 1);
        assert_eq!(p.reading.offsets[2].get(), 3);
        assert!(p.read_input(Esc).is_none());
        assert!(!p.reading.journal);
    }

    #[test]
    fn tavern_browse_review_and_cancel_are_local() {
        use KeyCode::*;
        let mut r = tavern();
        for key in [Enter, Down, Enter, Esc, Esc, Char('b'), Enter, Enter] {
            assert!(r.input(key).is_none())
        }
        assert!(
            matches!(r.input(Char('d')),Some(CharacterCommand::Play{action:Some(Move::Depart(17)),revision:Some(s),..}) if s=="12")
        );
        let mut r = tavern();
        assert!(matches!(
            r.input(Char('c')),
            Some(CharacterCommand::Character {
                revision: Some(_),
                ..
            })
        ));
        assert!(
            matches!(r.input(Char('i')),Some(CharacterCommand::Character{member:None,revision:Some(revision),..}) if revision=="12")
        );
        for key in [Char('r'), Esc, Esc, Esc, Char('r')] {
            assert!(r.input(key).is_none())
        }
        assert!(matches!(
            r.input(Char('r')),
            Some(CharacterCommand::Play {
                action: Some(Move::Rest),
                ..
            })
        ));
    }
}
