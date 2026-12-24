//! The caller stays mounted and retains focus, drafts, scroll and selections.
use super::KeyCode;
use protocol::inspection::Report;
use std::cell::Cell;
#[derive(Clone)]
pub(super) struct Live {
    pub data: Report,
    pub summary: Vec<String>,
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
            summary: vec![],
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
            None => "Player",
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
            && self.data.advancement.is_some()
            && self.party.as_ref().is_some_and(|p| !p.ui.field)
    }
    pub fn automatic(&self) -> bool {
        self.can_advance()
            && self
                .data
                .advancement
                .as_ref()
                .is_some_and(|a| !a.plan.retrain && a.steps.iter().all(|s| s.options.is_empty()))
    }
    pub fn tabs(&self) -> usize {
        if self.party.is_some() { 9 } else { 6 }
    }
    pub fn refresh(&mut self, data: Report, party: Party) {
        if self.can_advance()
            && self.data.revision != data.revision
            && self
                .party
                .as_ref()
                .is_some_and(|p| p.member == party.member)
            && let Some(review) = &self.data.advancement
        {
            self.summary.clear();
            for step in &review.steps {
                let mut gains = vec![
                    format!("Level {}", step.level),
                    format!("HP {} → {}", step.hp[0], step.hp[1]),
                ];
                let pick = review.plan.picks[usize::from(step.level - 2)];
                if let Some(label) = step.options.get(usize::from(pick)) {
                    gains.push(label.clone());
                }
                gains.extend(step.gains.iter().cloned());
                if step.capacity[0] != step.capacity[1] {
                    gains.push(format!("{} capacity", step.capacity[1]));
                }
                if step.proficiency[0] != step.proficiency[1] {
                    gains.push(format!("proficiency +{}", step.proficiency[1]));
                }
                if review.steps.len() == 1 {
                    self.summary.extend(gains);
                } else {
                    self.summary.push(gains.join(" · "));
                }
            }
        }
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
                        plan: p.retraining.then_some(protocol::inspection::Review {
                            base: protocol::company::Development {
                                retrain: true,
                                ..Default::default()
                            },
                            edit: None,
                        }),
                        id: p.sheet.id.clone(),
                        revision: Some(p.scene.revision.clone()),
                        member,
                    });
                }
                Char('l' | 'L') => self.tab = 6,
                _ => {}
            }
        }
        if self.can_advance() {
            let a = self.data.advancement.as_ref()?;
            if (self.popup || self.automatic()) && key == Enter {
                self.popup = false;
                return Some(CharacterCommand::Play {
                    id: p.sheet.id.clone(),
                    revision: Some(p.scene.revision.clone()),
                    action: Some(protocol::play::Move::Company(
                        protocol::company::CompanyAction::Advance(
                            party.member.unwrap_or_default(),
                            a.steps.last()?.level,
                            a.plan,
                        ),
                    )),
                });
            }
            if !self.automatic() && !self.popup && matches!(key, Char('[' | ']' | 'r' | 'R')) {
                let mut plan = protocol::inspection::Review {
                    base: a.plan,
                    edit: None,
                };
                if matches!(key, Char('r' | 'R')) {
                    plan.base.picks.fill(0)
                } else {
                    let step = a.steps.get(self.selected())?;
                    let n = step.options.len();
                    if n < 2 {
                        return None;
                    }
                    let j = usize::from(step.level - 2);
                    let choice = ((usize::from(a.plan.picks[j])
                        + if key == Char('[') { n - 1 } else { 1 })
                        % n) as u8;
                    plan.edit = Some((step.level, choice));
                }
                return Some(CharacterCommand::Character {
                    plan: Some(plan),
                    id: p.sheet.id.clone(),
                    revision: Some(p.scene.revision.clone()),
                    member: party.member,
                });
            }
        }
        None
    }
}
