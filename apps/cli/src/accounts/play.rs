//! Local navigation never issues an adventure command.
use super::*;
use protocol::{
    play::{Move, PlayState, Scene, Service},
    roster::{CharacterCommand, Sheet},
};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum ScreenMode {
    Main,
    Board,
    Prepare,
    Rest,
    Sheet,
    Inventory,
    Menu,
}
#[derive(Clone)]
pub(super) struct Play {
    pub scene: Box<Scene>,
    pub sheet: Sheet,
    pub mode: ScreenMode,
    pub service: usize,
    pub contract: usize,
    #[cfg(target_arch = "wasm32")]
    pub targets: std::cell::Cell<crate::Targets>,
}
impl Play {
    pub fn new(scene: Box<Scene>, sheet: Sheet) -> Self {
        Self {
            scene,
            sheet,
            mode: ScreenMode::Main,
            service: 0,
            contract: 0,
            #[cfg(target_arch = "wasm32")]
            targets: Default::default(),
        }
    }
    pub fn hints(&self, out: &mut Vec<(&'static str, &'static str, bool)>) {
        use ScreenMode::*;
        match self.mode {
            Main if matches!(self.scene.state, PlayState::Tavern(_)) => out.extend([
                ("Up/Down", "Move", false),
                ("Enter", "Open", false),
                ("C", "Sheet", false),
                ("I", "Inventory", false),
                ("Esc", "Menu", false),
            ]),
            Main => out.extend([("C", "Sheet", false), ("Esc", "Menu", false)]),
            Board => {
                if let PlayState::Tavern(t) = &self.scene.state
                    && !t.board.contracts.is_empty()
                {
                    out.extend([("Up/Down", "Browse", false), ("Enter", "Prepare", false)])
                }
                out.push(("Esc", "Tavern", false))
            }
            Prepare => out.extend([("D", "Depart", false), ("Esc", "Board", false)]),
            Rest => out.extend([("R", "Rest", false), ("Esc", "Cancel", false)]),
            Menu => out.extend([("L", "Return to roster", false), ("Esc", "Resume", false)]),
            _ => out.push(("Esc", "Back", false)),
        }
    }
    pub fn input(&mut self, key: KeyCode) -> Option<CharacterCommand> {
        use ScreenMode::*;
        let key = match key {
            KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
            k => k,
        };
        if key == KeyCode::Esc {
            self.mode = match self.mode {
                Main => Menu,
                Prepare => Board,
                _ => Main,
            };
            return None;
        }
        let action = match (&self.scene.state, self.mode) {
            (PlayState::Tavern(t), Main) => {
                if navigation::navigate(key, &mut self.service, t.services.len()) {
                    return None;
                }
                if key != KeyCode::Enter {
                    self.service = t
                        .services
                        .iter()
                        .position(|s| key == KeyCode::Char(service_info(*s).0))?;
                }
                self.mode = match t.services.get(self.service)? {
                    Service::Board => Board,
                    Service::Rest => Rest,
                    Service::Sheet => Sheet,
                    Service::Inventory => Inventory,
                };
                return None;
            }
            (PlayState::Tavern(t), Board) => {
                if !t.board.contracts.is_empty()
                    && !navigation::navigate(key, &mut self.contract, t.board.contracts.len())
                    && key == KeyCode::Enter
                {
                    self.mode = Prepare
                }
                return None;
            }
            (PlayState::Tavern(t), Prepare) if key == KeyCode::Char('d') => {
                Move::Depart(t.board.contracts.get(self.contract)?.id)
            }
            (PlayState::Tavern(_), Rest) if key == KeyCode::Char('r') => Move::Rest,
            (_, Main) if matches!(key, KeyCode::Char('c' | 'i')) => {
                self.mode = Sheet;
                return None;
            }
            (PlayState::Expedition { choices, .. }, Main) => {
                let KeyCode::Char(c) = key else { return None };
                choices
                    .get(c.to_digit(10)?.checked_sub(1)? as usize)?
                    .action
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
        Service::Board => (
            'b',
            "Dungeon board",
            "Compare private contracts and prepare an expedition.",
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
        Service::Inventory => ('i', "Inventory", "Review carried items and supplies."),
    }
}
