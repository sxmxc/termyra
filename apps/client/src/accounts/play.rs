//! Local navigation never issues an adventure command.
use super::*;
pub(super) mod battle;
mod commands;
pub(super) mod company;
pub(super) mod pack;
mod playback;
mod story;
pub(super) use commands::FeedLine;
use protocol::{
    play::{Move, PlayState, Scene, Service},
    roster::{CharacterCommand, Sheet},
};
pub(crate) use story::conversation_line;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum ScreenMode {
    Main,

    Board,
    Prepare,
    Rest,
    Inventory,
    Menu,
}
#[derive(Clone)]
pub(super) struct Play {
    pub playback: Option<Box<playback::Playback>>,
    pub player: String,
    pub settings: settings::Settings,
    pub reduced: bool,
    pub company: Option<company::CompanyUi>,
    pub pack: Option<pack::Pack>,
    pub query: String,
    pub battle: battle::BattleUi,
    pub prompt: commands::Prompt,
    pub social: social::Social,
    pub scene: Box<Scene>,
    pub sheet: Sheet,
    pub mode: ScreenMode,
    pub reading: story::Reading,
    pub service: usize,
    pub sheet_tab: usize,
    pub retraining: bool,
    pub announcement: Option<usize>,
    pub previous_xp: Option<String>,
    pub reveal: usize,
    pub revealing: bool,
    pub accelerated: bool,
    pub journey: usize,

    #[cfg(target_arch = "wasm32")]
    pub targets: std::cell::Cell<crate::Targets>,
}
impl Play {
    pub fn new(mut scene: Box<Scene>, sheet: Sheet) -> Self {
        if let PlayState::Tavern(t) = &mut scene.state {
            t.board.journeys.sort_by_key(|j| !j.explore);
        }
        let mut battle = battle::BattleUi::default();
        if let PlayState::Combat(b) = &scene.state {
            battle.foe = b.foes.iter().position(|f| f.hp > 0).unwrap_or(0);
        }
        Self {
            playback: None,
            player: "Player".into(),
            settings: Default::default(),
            reduced: false,
            company: None,
            pack: None,
            query: String::new(),
            prompt: Default::default(),
            battle,
            social: Default::default(),
            scene,
            sheet,
            mode: ScreenMode::Main,
            reading: Default::default(),
            service: 0,
            sheet_tab: 0,
            retraining: false,
            announcement: None,
            previous_xp: None,
            reveal: 0,
            revealing: false,
            accelerated: false,
            journey: 0,

            #[cfg(target_arch = "wasm32")]
            targets: Default::default(),
        }
    }
    /// The selected roster row owns the display name. Keep stable actor IDs.
    pub(super) fn identify_player(&mut self, name: &str) {
        name.clone_into(&mut self.player);
        let party = match &mut self.scene.state {
            PlayState::Tavern(t) => &mut t.party,
            PlayState::Combat(b) => &mut b.party,
            PlayState::Expedition { exploration, .. } => &mut exploration.party,
            PlayState::Memorial => return,
        };
        if let Some(player) = party.iter_mut().find(|m| m.0 == 0) {
            name.clone_into(&mut player.1);
        }
    }
    pub fn pending(&self) -> &[protocol::play::Pending] {
        match &self.scene.state {
            PlayState::Tavern(t) => &t.pending,
            _ => &[],
        }
    }
    pub fn xp_steps(&self) -> impl Iterator<Item = u64> + '_ {
        let start = self.previous_xp.as_ref().and_then(|s| s.parse().ok());
        let end = self.scene.xp.parse().unwrap_or_default();
        self.scene
            .thresholds
            .iter()
            .copied()
            .map(u64::from)
            .filter(move |&n| start.is_some_and(|s| n > s && n <= end))
    }
    pub fn reveal_end(&self) -> usize {
        3.max(self.xp_steps().count() + 1)
    }
    pub fn reveal_input(&mut self, key: KeyCode) -> bool {
        if !self.revealing {
            return false;
        }
        match key {
            KeyCode::Char('x' | 'X') => self.reveal = self.reveal_end(),
            KeyCode::Char(' ') => {
                self.accelerated = true;
                self.advance_frame()
            }
            KeyCode::Enter => self.advance_frame(),
            _ => return false,
        }
        true
    }
    pub fn notice_input(&mut self, key: KeyCode) -> Option<CharacterCommand> {
        let mut i = self.announcement?;
        if self.reveal_input(key) {
            return None;
        }
        if matches!(key, KeyCode::Esc | KeyCode::Enter) {
            self.previous_xp = None;
        }
        if key == KeyCode::Esc {
            self.announcement = None;
            return None;
        }
        if key == KeyCode::Enter {
            let target = self.pending().get(i)?.member;
            self.announcement = None;
            self.sheet_tab = 6;
            let mut cmd = self.inspect();
            if let CharacterCommand::Character { member, .. } = &mut cmd {
                *member = (target != 0).then_some(target)
            }
            return Some(cmd);
        }
        selection::navigate(key, &mut i, self.pending().len().max(1));
        self.announcement = Some(i);
        None
    }
    pub fn typing(&self) -> bool {
        self.company.as_ref().is_some_and(|u| u.typing)
            || self.pack.as_ref().is_some_and(|u| u.typing)
    }
    pub fn hints(&self, out: &mut Vec<(&'static str, &'static str, bool)>) {
        if self.announcement.is_some() && self.playback.is_none() {
            if self.revealing {
                out.extend([("Space", "Faster", true), ("X", "Reveal", true)]);
            } else {
                out.extend([
                    ("Up/Down", "Member", true),
                    ("Enter", "Advance now", true),
                    ("Esc", "Later", true),
                ]);
            }
            return;
        }
        if self.scene.story.opening {
            out.extend([
                ("Enter", "Continue", true),
                ("Space", "Faster", true),
                ("X", "Skip", true),
            ]);
            return;
        }
        use ScreenMode::*;
        use social::Focus;
        if self.playback.is_some()
            && self.social.focus == Focus::Game
            && self.battle.popup.is_none()
        {
            return out.extend([
                ("Space", "Speed up", false),
                ("X", "Skip", false),
                ("P", "Settings", false),
            ]);
        }
        if self.reading_story() {
            if self.reading.journal {
                out.extend([("Left/Right", "View", false), ("Up/Down", "Entry", false)]);
                if self.reading.compact.get() && !self.reading.detail {
                    out.push(("Enter", "Open", false));
                }
            } else {
                out.extend([("Up/Down", "Select", false), ("Enter", "Choose", false)]);
            }
            out.extend([("PgUp/Dn", "Read", false), ("Esc", "Back", false)]);
            return;
        }
        if let Some(u) = &self.company {
            if u.typing {
                return out.extend([("Enter", "Submit", false), ("Esc", "Cancel", false)]);
            }
            if u.confirm.is_some() {
                return out.extend([("Enter", "Confirm", false), ("Esc", "Cancel", false)]);
            }
            if u.recruits {
                return out.extend([
                    ("Up/Down", "Select", false),
                    ("Enter", "Hire", false),
                    ("S", "Sheet", false),
                    (":", "Command", false),
                    ("Esc", "Back", false),
                ]);
            }
            return out.extend([
                ("Up/Down", "Select", false),
                ("Enter", "Choose", false),
                ("S", "Sheet", false),
                ("G", "Gear", false),
                ("F", "Your rank", false),
                (":", "Command", false),
                ("Esc", "Back", false),
            ]);
        }
        if let Some(p) = &self.pack {
            if p.typing {
                return out.extend([
                    ("Enter", "Submit", false),
                    ("Tab", "Complete", false),
                    ("Up/Down", "History", false),
                    ("Esc", "Cancel", false),
                ]);
            }
            out.push(("Enter", "Actions", false));
            if p.data.shop.is_some() {
                if let Some(r) = p.selected()
                    && p.dialog.is_none()
                {
                    use protocol::inventory::Trade;
                    if pack::Pack::allows(r, Trade::Sell) {
                        out.push(("S", "Sell", false));
                    }
                    if pack::Pack::allows(r, Trade::Deposit) {
                        out.push(("D", "Store", false));
                    }
                    if r.slot.is_some() {
                        out.push(("C", "Compare", false));
                    }
                }
                out.extend([
                    ("W", "Compare for", false),
                    ("Left/Right", "Tabs / Qty", false),
                    ("U", "Upgrade", false),
                    (":", "Command", false),
                ]);
            } else if p.tab == 6 {
                out.extend([
                    ("T", "Take", false),
                    ("I", "Pack", false),
                    (":", "Command", false),
                ]);
            } else {
                out.extend([
                    ("C", "Compare", false),
                    if p.tab == 5 {
                        ("I", "Pack", false)
                    } else {
                        ("E", "Gear", false)
                    },
                    ("S", "Sheet", false),
                ]);
                if p.data.member.is_none() {
                    out.push(("J", "Journal", false))
                }
                if p.data.receipt.is_some() && p.data.carried.is_none() {
                    out.push(("R", "Receipt", false))
                }
            }
            out.push(("Esc", "Back", false));
            return;
        }
        match self.social.focus {
            Focus::Game => {}
            Focus::Players => {
                return out.extend([
                    ("Up/Down", "Player", false),
                    ("Enter", "Actions", false),
                    ("Tab", "Services", false),
                    ("Esc", "Back", false),
                ]);
            }
            Focus::Actions | Focus::Inspect => {
                return out.extend([
                    ("Up/Down", "Move", false),
                    ("Enter", "Select", false),
                    ("Esc", "Back", false),
                ]);
            }
            Focus::Tabs | Focus::Edit => {
                if self.social.focus == Focus::Tabs {
                    out.push(("H", "History", false));
                }
                out.extend([
                    (
                        if self.social.focus == Focus::Edit {
                            "Tab"
                        } else {
                            "Left/Right"
                        },
                        "Channel",
                        false,
                    ),
                    ("PgUp/Dn", "History", false),
                    (
                        "Enter",
                        if self.social.focus == Focus::Edit {
                            "Send"
                        } else {
                            "Edit"
                        },
                        false,
                    ),
                    ("Esc", "Back", false),
                ]);
                return;
            }
        }
        match self.mode {
            Main if self.reading.people && matches!(self.scene.state, PlayState::Tavern(_)) => out
                .extend([
                    ("Up/Down", "Select", false),
                    ("Enter", "Talk", false),
                    ("/", "Chat", false),
                    ("Esc", "Services", false),
                ]),
            Main if matches!(self.scene.state, PlayState::Tavern(_)) => out.extend([
                ("Tab", "Focus", false),
                ("M", "Merchant", false),
                ("Enter", "Open", false),
                ("/", "Chat", false),
                ("P", "Players", false),
                ("Esc", "Menu", false),
            ]),
            Main if self.exploring() && self.prompt.expanded => out.push(("Esc", "Back", false)),
            Main if self.exploring() && self.prompt.confirm.is_some() => {
                out.extend([("Y", "Confirm", false), ("Esc", "Cancel", false)])
            }
            Main if self.exploring() => out.extend([
                ("Enter", "Send", false),
                ("Tab", "Complete", false),
                ("Up/Dn", "Recall", false),
                ("/", "Chat", false),
                ("Esc", "Menu", false),
            ]),
            Main => out.extend([
                ("/", "Chat", false),
                ("C", "Sheet", false),
                ("Esc", "Menu", false),
            ]),
            Board => {
                if let PlayState::Tavern(t) = &self.scene.state
                    && !t.board.journeys.is_empty()
                {
                    out.extend([("Up/Down", "Browse", false), ("Enter", "Prepare", false)]);
                    if t.board.journeys.iter().any(|c| c.explore) {
                        out.push(("E", "Explore", false));
                        if t.board.journeys.iter().any(|c| !c.story && !c.explore) {
                            out.push(("Q", "Quests", false))
                        }
                    }
                    if t.board.journeys.iter().any(|c| c.story) {
                        out.push(("S", "Story", false));
                    }
                }
                out.extend([
                    ("C", "Sheet", false),
                    ("Esc", "Tavern", false),
                    ("/", "Chat", false),
                ])
            }
            Prepare => out.extend([
                ("C", "Sheet", false),
                ("D", "Depart", false),
                ("Esc", "Board", false),
            ]),
            Rest => out.extend([("R", "Rest", false), ("Esc", "Cancel", false)]),
            Menu => out.extend([
                ("P", "Settings", false),
                ("L", "Return to roster", false),
                ("Esc", "Resume", false),
            ]),
            _ => out.push(("Esc", "Back", false)),
        }
    }
    pub fn inspect(&self) -> CharacterCommand {
        CharacterCommand::Character {
            plan: None,
            member: self
                .company
                .as_ref()
                .and_then(|u| u.selected_member().map(|m| m.key))
                .or_else(|| self.pack.as_ref()?.data.member.as_ref().map(|v| v.0)),
            id: self.sheet.id.clone(),
            revision: Some(self.scene.revision.clone()),
        }
    }
    pub(super) fn open_service(&mut self, service: Service) -> Option<CharacterCommand> {
        use ScreenMode::*;
        self.sheet_tab = 0;
        self.mode = match service {
            Service::Recruit => return Some(self.company_request()),
            Service::Journal => {
                self.open_journal();
                return None;
            }
            Service::Merchant => return Some(self.inventory_request(true)),
            Service::Board => Board,
            Service::Rest => Rest,
            Service::Retrain => {
                self.retraining = true;
                self.sheet_tab = 6;
                let mut cmd = self.inspect();
                if let CharacterCommand::Character { plan, .. } = &mut cmd {
                    *plan = Some(protocol::inspection::Review {
                        base: protocol::company::Development {
                            retrain: true,
                            ..Default::default()
                        },
                        edit: None,
                    });
                }
                return Some(cmd);
            }
            Service::Sheet => return Some(self.inspect()),
        };
        None
    }
    pub fn input(&mut self, key: KeyCode) -> Option<CharacterCommand> {
        if self.scene.story.opening {
            use KeyCode::*;
            match key {
                PageDown | PageUp => {
                    selection::scroll(key, &self.reading.scroll);
                }
                Enter if self.reading.revealed < 2 => self.advance_frame(),
                Char(' ') => {
                    self.reading.fast = true;
                    self.advance_frame()
                }
                Enter | Char('x' | 'X') => {
                    return Some(CharacterCommand::Play {
                        id: self.sheet.id.clone(),
                        revision: Some(self.scene.revision.clone()),
                        action: Some(Move::Arrive),
                    });
                }
                _ => {}
            }
            return None;
        }
        if self.playback.is_some() {
            self.playback_input(key);
            return None;
        }
        if self.company.is_some() && self.pack.is_none() {
            return self.company_input(key);
        }
        if self.typing() {
            if key == KeyCode::Esc {
                self.prompt.clear();
                self.pack.as_mut()?.typing = false;
                return None;
            }
            let sheet = self.sheet_command(key);
            let action = self.command(key);
            let pack = self.pack.as_mut()?;
            if key == KeyCode::Enter {
                pack.typing = false;
                if !self.query.is_empty() {
                    pack.resolve_in(&std::mem::take(&mut self.query), Some(&self.scene));
                }
                if let Some(message) = self.prompt.feedback.take() {
                    pack.message = message;
                }
                if sheet.is_some() {
                    return sheet;
                }
                if self.prompt.expanded
                    || self.prompt.confirm.is_some()
                    || action
                        .as_ref()
                        .is_some_and(|m| !matches!(m, Move::Take | Move::TakeGold))
                {
                    self.pack = None;
                    self.mode = ScreenMode::Main;
                }
            }
            return Some(CharacterCommand::Play {
                id: self.sheet.id.clone(),
                revision: Some(self.scene.revision.clone()),
                action: Some(action?),
            });
        }
        if let Some(pack) = &mut self.pack {
            let key = match key {
                KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
                k => k,
            };
            if pack.dialog == Some(pack::Dialog::Journal) && pack.data.archived > 0 {
                let n = pack.archive.as_ref().map_or(0, |(n, _)| n + 1);
                match key {
                    KeyCode::Esc | KeyCode::Enter if n > 0 => {
                        pack.archive = None;
                        pack.scroll.set(0);
                        return None;
                    }
                    KeyCode::Left | KeyCode::Right => {
                        let step = if key == KeyCode::Left {
                            pack.data.archived
                        } else {
                            1
                        };
                        let selected = (n + step) % (pack.data.archived + 1);
                        if selected == 0 {
                            pack.archive = None;
                            pack.scroll.set(0);
                            return None;
                        }
                        return Some(CharacterCommand::Bag {
                            history: Some(selected - 1),
                            member: None,
                            market: false,
                            id: self.sheet.id.clone(),
                            revision: self.scene.revision.clone(),
                            offset: 0,
                        });
                    }
                    _ => {}
                }
            }
            if pack.dialog.is_none() {
                match key {
                    KeyCode::Char(':')
                        if pack.data.shop.is_some()
                            || pack.tab == 6
                                && pack.data.carried.is_some()
                                && !pack.data.combat =>
                    {
                        pack.typing = true;
                        pack.message.clear();
                        return None;
                    }
                    KeyCode::Char('w') if pack.data.shop.is_some() => {
                        pack.cycle_wearer = true;
                        return Some(self.company_request());
                    }
                    KeyCode::Esc | KeyCode::Char(':') => {
                        pack.cycle_wearer = false;
                        self.pack = None;
                        self.mode = Main;
                        return None;
                    }
                    KeyCode::Char('s') if pack.data.shop.is_none() => return Some(self.inspect()),
                    _ => {}
                }
            }
            let action = pack.input(key)?;
            return Some(CharacterCommand::Play {
                id: self.sheet.id.clone(),
                revision: Some(self.scene.revision.clone()),
                action: Some(action),
            });
        }
        if self.mode == Main
            && self.battle.popup.is_none()
            && matches!(key, KeyCode::Char('b' | 'B'))
            && self.combat().is_some()
        {
            return Some(self.bag_request());
        }
        if self.mode == Main && self.combat().is_some() {
            return self.battle_input(match key {
                KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
                k => k,
            });
        }
        use ScreenMode::*;
        if self.exploring() {
            let inspect = self.sheet_command(key);
            let action = self.command(key);
            if !self.query.is_empty() {
                match self.query.as_str() {
                    "equipment" | "eq" => self.sheet_tab = 4,
                    "inventory" | "i" => self.sheet_tab = 7,
                    _ => return Some(self.bag_request()),
                }
                self.query.clear();
                return Some(self.inspect());
            }
            if inspect.is_some() {
                return inspect;
            }
            let action = action?;
            return Some(CharacterCommand::Play {
                id: self.sheet.id.clone(),
                revision: Some(self.scene.revision.clone()),
                action: Some(action),
            });
        }
        let key = match key {
            KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
            k => k,
        };
        if self.mode == Main && matches!(self.scene.state, PlayState::Tavern(_)) {
            if matches!(key, KeyCode::Left | KeyCode::Right) {
                self.reading.people = !self.reading.people;
                return None;
            }
            if key == KeyCode::Char('j')
                && (self.scene.story.prologue.is_some() || !self.scene.story.journal.is_empty())
            {
                self.open_journal();
                return None;
            }
            if self.reading.people {
                if !matches!(key, KeyCode::Char(_)) {
                    return self.read_input(key);
                }
                self.reading.people = false;
            }
        }
        if key == KeyCode::Esc {
            self.mode = match self.mode {
                Main => Menu,
                Prepare => Board,
                _ => Main,
            };
            return None;
        }
        if matches!(self.mode, Board | Prepare) && key == KeyCode::Char('c') {
            return Some(self.inspect());
        }
        let action = match (&self.scene.state, self.mode) {
            (PlayState::Tavern(t), Main) => {
                self.sheet_tab = match key {
                    KeyCode::Char('l')
                        if self.pending().len() > 1
                            || self.pending().first().is_some_and(|m| m.member != 0) =>
                    {
                        self.announcement = Some(0);
                        self.reveal = 3;
                        return None;
                    }
                    KeyCode::Char('l') => 6,
                    KeyCode::Char('i') => 7,
                    KeyCode::Char('g') => 8,
                    _ => 0,
                };
                if self.sheet_tab != 0 {
                    return Some(self.inspect());
                }
                if navigation::navigate(key, &mut self.service, t.services.len()) {
                    return None;
                }
                if key != KeyCode::Enter {
                    self.service = t
                        .services
                        .iter()
                        .position(|s| key == KeyCode::Char(service_info(*s).0))?;
                }
                return self.open_service(*t.services.get(self.service)?);
            }
            (PlayState::Tavern(t), Board) => {
                if let KeyCode::Char(category @ ('e' | 'q' | 's')) = key {
                    self.journey = t.board.journeys.iter().position(|c| match category {
                        'e' => c.explore,
                        's' => c.story,
                        _ => !c.story && !c.explore,
                    })?;
                    return None;
                }
                if !t.board.journeys.is_empty()
                    && !navigation::navigate(key, &mut self.journey, t.board.journeys.len())
                    && key == KeyCode::Enter
                {
                    self.mode = Prepare
                }
                return None;
            }
            (PlayState::Tavern(t), Prepare) if key == KeyCode::Char('d') => {
                let c = t.board.journeys.get(self.journey)?;
                if c.story {
                    Move::Story(c.id)
                } else {
                    Move::Depart(c.id)
                }
            }
            (PlayState::Tavern(_), Rest) if key == KeyCode::Char('r') => Move::Rest,
            (_, Main) if matches!(key, KeyCode::Char('c' | 'i')) => {
                return Some(self.inspect());
            }
            (PlayState::Expedition { choices, .. }, Main)
                if key == KeyCode::Enter && self.scene.hp == 0 =>
            {
                choices.first()?.action.clone()
            }
            (PlayState::Expedition { choices, .. }, Main) => {
                let KeyCode::Char(c) = key else { return None };
                choices
                    .get(c.to_digit(10)?.checked_sub(1)? as usize)?
                    .action
                    .clone()
            }
            _ => return None,
        };
        Some(CharacterCommand::Play {
            id: self.sheet.id.clone(),
            revision: Some(self.scene.revision.clone()),
            action: Some(action),
        })
    }
}
pub(super) fn service_info(s: Service) -> (char, &'static str, &'static str) {
    match s {
        Service::Merchant => ('m', "Merchant / Storage", "Trade or store equipment."),
        Service::Board => (
            'b',
            "Adventure board",
            "Explore a destination or take on a quest.",
        ),
        Service::Rest => (
            'r',
            "Rest upstairs",
            "Review recovery and the price of a bunk.",
        ),
        Service::Sheet => (
            'c',
            "Character sheet",
            "Inspect attributes, training and equipment.",
        ),
        Service::Retrain => ('y', "Retrain", "Review earned development."),
        Service::Journal => ('j', "Journal", "Review undertakings and discoveries."),
        Service::Recruit => ('h', "Recruit", "Meet available candidates."),
    }
}
