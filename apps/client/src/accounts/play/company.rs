use super::*;
use protocol::company::{CompanyAction as Op, Directory, Member};

#[derive(Clone)]
pub struct CompanyUi {
    pub field: bool,
    pub data: Directory,
    pub recruits: bool,
    pub selected: usize,
    pub confirm: Option<(Op, String)>,
    pub swap: Option<u64>,
    pub message: String,
    pub scroll: std::cell::Cell<usize>,
    pub typing: bool,
}
#[cfg(test)]
#[test]
fn reserve_preserves_gear_recipient() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../tests/support/company.json")).unwrap();
    let mut directory: Directory = serde_json::from_value(data["roster4"].clone()).unwrap();
    let row = directory
        .rows
        .iter_mut()
        .find(|r| r.position == Some(0))
        .unwrap();
    row.name = "Nell".into();
    let id = row.key;
    let mut ui = CompanyUi::new(directory.clone(), None);
    ui.recruits = false;
    ui.confirm = Some((Op::Rank(id), "old".into()));
    directory
        .rows
        .iter_mut()
        .find(|m| m.key == id)
        .unwrap()
        .position = None;
    let refreshed = CompanyUi::new(directory.clone(), Some(&ui));
    assert_eq!(refreshed.selected_member().unwrap().name, "Nell");
    assert!(refreshed.confirm.is_none());
    directory.rows.retain(|m| m.key != id);
    let replaced = CompanyUi::new(directory, Some(&refreshed));
    assert!(!replaced.message.is_empty());
}
impl CompanyUi {
    pub fn new(mut data: Directory, old: Option<&Self>) -> Self {
        data.rows.sort_by_key(|m| m.position.unwrap_or(3));
        let mut ui = Self {
            field: false,
            data,
            recruits: old.is_none_or(|u| u.recruits),
            selected: old.map_or(0, |u| u.selected),
            confirm: None,
            swap: None,
            message: String::new(),
            scroll: Default::default(),
            typing: false,
        };
        if let Some(member) = old.and_then(Self::selected_member) {
            let found = ui.rows().position(|m| m.key == member.key);
            ui.selected = found.unwrap_or(0);
            if member.candidate
                && let Some(hire) = ui
                    .data
                    .rows
                    .iter()
                    .find(|m| m.key == member.key && !m.candidate)
            {
                ui.message = format!(
                    "Hired {} · {}",
                    hire.name,
                    if hire.position.is_some() {
                        "Deployed"
                    } else {
                        "Reserve"
                    }
                );
            } else if found.is_none() {
                ui.message = ui.selected_member().map_or_else(
                    || "Selection unavailable.".into(),
                    |m| format!("Selection changed to {}.", m.name),
                );
            }
        } else {
            ui.selected = 0;
        }
        ui
    }
    pub fn rows(&self) -> impl Iterator<Item = &Member> {
        self.data
            .rows
            .iter()
            .filter(|m| m.candidate == self.recruits)
    }
    pub fn selected_member(&self) -> Option<&Member> {
        self.rows().nth(self.selected)
    }
    pub fn title(&self) -> &'static str {
        if self.recruits {
            "RECRUITMENT"
        } else {
            "COMPANY"
        }
    }
    fn choose(&mut self, key: KeyCode, gold: u64) {
        use KeyCode::*;
        self.message.clear();
        if selection::scroll(key, &self.scroll) {
            return;
        }
        let len = self.rows().count();
        if navigation::navigate(key, &mut self.selected, len.max(1)) {
            self.scroll.set(0);
            return;
        }
        if !self.recruits && key == Char('f') {
            self.confirm = Some((
                Op::Rank(0),
                format!(
                    "Move to the {} rank?",
                    if self.data.back { "front" } else { "back" }
                ),
            ));
            return;
        }
        let Some(m) = self.selected_member() else {
            return;
        };
        let name = &m.name;
        let id = m.key;
        let active = self
            .data
            .rows
            .iter()
            .filter(|v| v.position.is_some())
            .count();
        let action = if m.candidate {
            if key != Enter {
                return;
            }
            if self.data.rows.iter().filter(|r| !r.candidate).count() >= 12 {
                self.message = "Roster full.".into();
                return;
            }
            let fee = self.data.fee;
            if gold < u64::from(fee) {
                self.message = format!("Need {fee} gold. You have {gold}.");
                return;
            }
            (
                Op::Hire(id, fee),
                format!(
                    "Hire {name} into {}?\nFee {fee} g   Gold {gold} > {}\nPersonal gear stays with the recruit.",
                    if active < 3 {
                        "your deployed company"
                    } else {
                        "reserve"
                    },
                    gold - u64::from(fee)
                ),
            )
        } else if let Some(first) = self.swap {
            if !matches!(key, Enter | Char('x')) {
                return;
            }
            let Some(a) = self.data.rows.iter().find(|v| v.key == first) else {
                return;
            };
            if a.key == id || a.position.is_none() && m.position.is_none() {
                self.message = "Select a different active member.".into();
                return;
            }
            let (a, b) = if a.position.is_some() { (a, m) } else { (m, a) };
            (
                Op::Swap(a.key, b.key),
                format!(
                    "Exchange {} (active) with {} ({})?",
                    a.name,
                    b.name,
                    if b.position.is_some() {
                        "active"
                    } else {
                        "reserve"
                    }
                ),
            )
        } else {
            match key {
                Char('x') => {
                    self.swap = Some(id);
                    return;
                }
                Char('d') => (
                    Op::Dismiss(id),
                    format!(
                        "Dismiss {name} permanently?\nPersonal gear leaves with them. No refund."
                    ),
                ),
                Char('r') => (
                    Op::Rank(id),
                    format!(
                        "Move {name} to the {} rank?",
                        if m.back { "front" } else { "back" }
                    ),
                ),
                Enter if m.position.is_some() => {
                    (Op::Reserve(id), format!("Move {name} to reserve?"))
                }
                Enter if active < 3 => (Op::Deploy(id), format!("Deploy {name} from reserve?")),
                Enter => {
                    self.message = "Deployment full. Use X to exchange.".into();
                    return;
                }
                _ => return,
            }
        };
        self.confirm = Some(action)
    }
    fn typed(&mut self, line: &str, gold: u64) {
        let (verb, name) = line.split_once(' ').unwrap_or((line, ""));
        if self.recruits != matches!(verb, "hire" | "recruit") {
            self.message = if self.recruits {
                "Manage members in Company."
            } else {
                "Hire candidates in Recruit."
            }
            .into();
            return;
        }
        let found: Vec<_> = self
            .rows()
            .enumerate()
            .filter(|(_, m)| !name.is_empty() && m.name.to_lowercase().contains(name))
            .map(|(i, m)| (i, m.position))
            .collect();
        let [(index, position)] = found.as_slice() else {
            self.message = "Use one unambiguous member name.".into();
            return;
        };
        self.selected = *index;
        let key = match verb {
            "hire" | "recruit" => KeyCode::Enter,
            "deploy" if position.is_none() => KeyCode::Enter,
            "reserve" if position.is_some() => KeyCode::Enter,
            "dismiss" => KeyCode::Char('d'),
            "rank" => KeyCode::Char('r'),
            _ => {
                self.message = "Choose hire, deploy, reserve, dismiss or rank.".into();
                return;
            }
        };
        self.choose(key, gold)
    }
}
impl Play {
    pub fn company_request(&self) -> CharacterCommand {
        CharacterCommand::Company {
            id: self.sheet.id.clone(),
            revision: self.scene.revision.clone(),
            offset: 0,
        }
    }
    pub(super) fn company_input(&mut self, key: KeyCode) -> Option<CharacterCommand> {
        let mut ui = self.company.take()?;
        if key == KeyCode::Esc && !ui.busy() {
            self.mode = ScreenMode::Main;
            return None;
        }
        let result = ui.input(key, self);
        self.company = Some(ui);
        result
    }
}
impl CompanyUi {
    pub fn busy(&self) -> bool {
        self.confirm.is_some() || self.swap.is_some() || self.typing
    }
    pub fn input(&mut self, key: KeyCode, p: &mut Play) -> Option<CharacterCommand> {
        use KeyCode::*;
        let gold = p.scene.gold.parse().ok()?;
        let ui = self;
        if ui.field
            && ui.confirm.is_none()
            && ui.swap.is_none()
            && matches!(key, Tab | Enter | Char('d' | 'D' | 'm' | 'M' | ':'))
        {
            ui.message = "Recruit and deploy at the tavern.".into();
            return None;
        }
        if ui.field && matches!(key, Char('x' | 'X')) {
            return None;
        }
        if ui.typing {
            if key == Esc {
                p.prompt.clear();
                ui.typing = false;
                return None;
            }
            if key == Enter {
                ui.typing = false;
                ui.typed(&p.prompt.line().trim().to_lowercase(), gold);
                p.prompt.clear();
            } else {
                p.command(key);
            }
            return None;
        }
        if key == Esc {
            if ui.confirm.take().is_none() {
                ui.swap = None;
            }
            return None;
        }
        if let Some((op, _)) = ui.confirm {
            return (key == Enter).then(|| CharacterCommand::Play {
                id: p.sheet.id.clone(),
                revision: Some(p.scene.revision.clone()),
                action: Some(Move::Company(op)),
            });
        }
        if ui.swap.is_none()
            && (!ui.recruits || matches!(key, Char('s' | 'S' | 'i' | 'I')))
            && matches!(
                key,
                Char('s' | 'S' | 'i' | 'I' | 'g' | 'G' | 'l' | 'L' | 'a' | 'A')
            )
        {
            return Some(CharacterCommand::Character {
                plan: None,
                id: p.sheet.id.clone(),
                revision: Some(p.scene.revision.clone()),
                member: Some(ui.selected_member()?.key),
            });
        }
        if key == Char(':') && ui.swap.is_none() {
            ui.typing = true;
            return None;
        }
        ui.choose(
            match key {
                Char(c) => Char(c.to_ascii_lowercase()),
                _ => key,
            },
            gold,
        );
        None
    }
}
