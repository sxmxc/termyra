//! The caller stays mounted and retains focus, drafts, scroll and selections.
use super::KeyCode;
use protocol::inspection::Report;
use std::cell::Cell;
#[derive(Clone)]
pub(super) struct Live {
    pub data: Report,
    pub party: Option<Party>,
    pub tab: usize,
    pub rows: [usize; 9],
    pub offsets: [Cell<usize>; 9],
    pub all: bool,
    pub popup: bool,
    pub scroll: Cell<usize>,
}
impl Live {
    pub fn new(data: Report) -> Self {
        Self {
            data,
            party: None,
            tab: 0,
            rows: [0; 9],
            offsets: Default::default(),
            all: false,
            popup: false,
            scroll: Default::default(),
        }
    }
    pub fn selected(&self) -> usize {
        self.rows[self.tab]
    }
    #[cfg(target_arch = "wasm32")]
    pub fn select(&mut self, i: usize) {
        if !self.popup && i < self.entries().len() {
            self.rows[self.tab] = i
        }
    }
    pub fn input(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        if key == Esc && !self.popup {
            return true;
        }
        let n = self.entries().len().max(1);
        let tabs = self.tabs();
        let i = &mut self.rows[self.tab];
        match key {
            Esc => self.popup = false,
            Enter => self.popup = true,
            Up => *i = (*i + n - 1) % n,
            Down => *i = (*i + 1) % n,
            PageDown | PageUp if self.popup => {
                super::selection::scroll(key, &self.scroll);
                return false;
            }
            _ if self.popup => return false,
            Left | Right => self.tab = (self.tab + if key == Left { tabs - 1 } else { 1 }) % tabs,
            PageUp => *i = i.saturating_sub(4),
            PageDown => *i = (*i + 4).min(n - 1),
            Home => *i = 0,
            End => *i = n - 1,
            Char('f' | 'F') if self.tab == 2 => {
                let old = self
                    .data
                    .skills
                    .iter()
                    .filter(|s| self.all || s.5.is_some())
                    .nth(*i);
                self.all = !self.all;
                *i = self
                    .data
                    .skills
                    .iter()
                    .filter(|s| self.all || s.5.is_some())
                    .position(|s| old.is_some_and(|o| o.0 == s.0))
                    .unwrap_or(0);
            }
            _ => {}
        }
        self.scroll.set(0);
        false
    }
}

/// A private directory valid only for the inspected scene revision.
#[derive(Clone)]
pub(super) struct Party {
    pub ui: super::play::company::CompanyUi,
    pub member: Option<u64>,
}
impl Party {
    pub fn members(&self) -> impl Iterator<Item = Option<u64>> + '_ {
        std::iter::once(None).chain(
            self.ui
                .data
                .rows
                .iter()
                .filter(|m| !m.candidate)
                .map(|m| Some(m.key)),
        )
    }
    pub fn position(&self) -> Option<usize> {
        self.members().position(|id| id == self.member)
    }
    pub fn growth(&self) -> Option<&protocol::company::Growth> {
        match self.member {
            None => Some(&self.ui.data.founder),
            Some(id) => self
                .ui
                .data
                .rows
                .iter()
                .find(|m| m.key == id && !m.candidate)
                .map(|m| &m.growth),
        }
    }
    pub fn role(&self) -> &'static str {
        match self.member {
            None => "Founder",
            Some(id)
                if self
                    .ui
                    .data
                    .rows
                    .iter()
                    .any(|m| m.key == id && m.position.is_some()) =>
            {
                "Deployed"
            }
            Some(_) => "Reserve",
        }
    }
}
impl Live {
    pub fn possessions(&self) -> bool {
        self.party.is_some() && matches!(self.tab, 4 | 7)
    }
    pub fn can_advance(&self) -> bool {
        self.tab == 6
            && self
                .party
                .as_ref()
                .is_some_and(|p| !p.ui.field && p.growth().is_some_and(|g| !g.choices.is_empty()))
    }
    pub fn fixed_benefit(&self) -> bool {
        self.can_advance()
            && self
                .party
                .as_ref()
                .and_then(Party::growth)
                .is_some_and(|g| g.choices.len() == 1 && g.choices[0].0 != 6)
    }
    pub fn tabs(&self) -> usize {
        if self.party.is_some() { 9 } else { 6 }
    }
    pub fn refresh(&mut self, data: Report, party: Party) {
        self.data = data;
        self.party = Some(party);
        self.popup = false;
        self.scroll.set(0);
        let tab = self.tab;
        for t in 0..self.tabs() {
            self.tab = t;
            self.rows[t] = self.rows[t].min(self.entries().len().saturating_sub(1));
        }
        self.tab = tab;
    }
    pub fn management(
        &mut self,
        key: KeyCode,
        p: &super::play::Play,
    ) -> Option<protocol::roster::CharacterCommand> {
        use KeyCode::*;
        use protocol::roster::CharacterCommand;
        let party = self.party.as_ref()?;
        if !self.popup {
            match key {
                Char('q' | 'Q' | 'e' | 'E') => {
                    let n = party.members().count();
                    if n <= 1 {
                        return None;
                    }
                    let step = if matches!(key, Char('q' | 'Q')) {
                        n - 1
                    } else {
                        1
                    };
                    let member = party.members().nth((party.position()? + step) % n)?;
                    return Some(CharacterCommand::Character {
                        id: p.sheet.id.clone(),
                        revision: Some(p.scene.revision.clone()),
                        member,
                    });
                }
                Char('l' | 'L') => self.tab = 6,
                _ => {}
            }
        }
        if self.tab == 6 && (self.popup || self.fixed_benefit()) && key == Enter && !party.ui.field
        {
            let growth = party.growth()?;
            let choice = growth.choices.get(self.selected())?;
            self.popup = false;
            return Some(CharacterCommand::Play {
                id: p.sheet.id.clone(),
                revision: Some(p.scene.revision.clone()),
                action: Some(protocol::play::Move::Company(
                    protocol::company::CompanyAction::Advance(
                        party.member.unwrap_or_default(),
                        growth.level + 1,
                        choice.0,
                    ),
                )),
            });
        }
        None
    }
}
