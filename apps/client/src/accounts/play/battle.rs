//! Local inspection, selection and manual confirmation. Only Enter on a
//! final target or confirmation can construct a realm decision.
use super::*;
use protocol::play::*;
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Panel {
    #[default]
    Enemies,
    Skills,
    Items,
    More,
    Targets,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Popup {
    Inspect,
    Conditions,
    Confirm,
    History,
    Lost,
    Result(BattleResult),
    Defeat,
}
#[derive(Clone, Default)]
pub struct BattleUi {
    pub panel: Panel,
    pub popup: Option<Popup>,
    pub last_skill: Vec<(u16, Skill)>,
    pub category: usize,
    pub row: usize,
    pub foe: usize,
    pub ally: usize,
    pub retreat: usize,
    pub selected: Vec<u16>,
    pub action: Option<Skill>,
    pub condition_scroll: std::cell::Cell<u16>,
    pub offset: usize,
    pub unread: usize,
    pub feedback: usize,
    pub return_to: Option<Popup>,
    pub previous: Option<Box<Combat>>,
}
impl BattleUi {
    pub fn list<'a>(&self, b: &'a Combat) -> Vec<&'a OptionView> {
        b.actions
            .iter()
            .filter(|a| {
                matches!(
                    (self.panel, a.skill),
                    (Panel::Skills, Skill::Ability(_))
                        | (Panel::Items, Skill::Drink(_) | Skill::Aid)
                )
            })
            .collect()
    }
    pub fn choice<'a>(&self, b: &'a Combat) -> Option<&'a OptionView> {
        if matches!(self.panel, Panel::Skills | Panel::Items) {
            return self.list(b).get(self.row).copied();
        }
        let skill = self.action.unwrap_or(Skill::Weapon);
        b.actions.iter().find(|a| a.skill == skill)
    }
    fn category(&mut self, i: usize, b: &Combat) {
        self.category = i;
        self.selected.clear();
        self.row = 0;
        self.action = None;
        self.panel = match i {
            0 => {
                self.action = Some(Skill::Weapon);
                Panel::Targets
            }
            1 => {
                if let Some((_, skill)) = self
                    .last_skill
                    .iter()
                    .find(|(id, _)| Some(id) == b.order.first())
                {
                    self.row = b
                        .actions
                        .iter()
                        .filter(|a| matches!(a.skill, Skill::Ability(_)))
                        .position(|a| a.skill == *skill)
                        .unwrap_or(0);
                }
                Panel::Skills
            }
            2 => Panel::Items,
            3 => {
                self.action = Some(Skill::Defend);
                self.popup = Some(Popup::Confirm);
                Panel::Enemies
            }
            _ => Panel::More,
        };
    }
    pub fn browse(&mut self, b: &Combat, i: usize) {
        match self.panel {
            Panel::Enemies | Panel::Targets if b.foes.get(i).is_some_and(|f| f.hp > 0) => {
                self.foe = i
            }
            Panel::Skills | Panel::Items if i < self.list(b).len() => self.row = i,
            Panel::More if i < 4 => self.row = i,
            _ => {}
        }
    }
    fn decide(&self, b: &Combat) -> Option<Move> {
        let a = self.choice(b)?;
        if a.reason.is_some() {
            return None;
        }
        if a.skill == Skill::Flee && !b.retreats.is_empty() {
            return Some(Move::Retreat(b.retreats.get(self.retreat)?.0));
        }
        let recipients = b.recipients(a.skill);
        let targets = if !recipients.is_empty() {
            [recipients.get(self.ally)?.0, 1]
        } else {
            match a.aim {
                Aim::One => [b.foes.get(self.foe)?.id, 0],
                Aim::Pair => self.selected.as_slice().try_into().ok()?,
                _ => [0, 0],
            }
        };
        Some(Move::Decide(Decision {
            encounter: b.encounter,
            skill: a.skill,
            targets,
        }))
    }
    fn input(&mut self, k: KeyCode, b: &Combat) -> Option<Move> {
        use KeyCode::*;
        use Panel::*;
        use Popup::*;
        if let Some(p) = self.popup {
            match (p, k) {
                (Lost, _) => {}
                (Conditions, Up | Down) => {
                    let row = self.condition_scroll.get();
                    self.condition_scroll.set(if k == Up {
                        row.saturating_sub(1)
                    } else {
                        row.saturating_add(1)
                    });
                }

                (Confirm, Up | Down) => {
                    if self.action == Some(Skill::Flee) && !b.retreats.is_empty() {
                        let len = b.retreats.len();
                        self.retreat = (self.retreat + if k == Up { len - 1 } else { 1 }) % len;
                        return None;
                    }
                    let len = b.recipients(self.choice(b)?.skill).len();
                    if len > 0 {
                        self.ally = (self.ally + if k == Up { len - 1 } else { 1 }) % len
                    }
                }
                (Confirm, Enter) => return self.decide(b),
                (_, Esc | Enter) => {
                    self.condition_scroll.set(0);
                    self.popup = None;
                    self.previous = None;
                    if self.panel == Enemies {
                        self.action = None
                    }
                }
                _ => {}
            }
            return None;
        }
        if b.saves.is_some() {
            return (k == Enter).then_some(Move::DeathSave);
        }
        let targets = matches!(self.panel, Enemies | Targets);
        match k {
            Esc => {
                if self.panel == Targets && self.category == 1 {
                    self.panel = Skills
                } else {
                    self.panel = Enemies;
                    self.category = 0
                }
                self.selected.clear();
                self.action = None;
            }
            Char('h') if b.actions.iter().any(|a| a.skill == Skill::Aid) => {
                self.panel = Enemies;
                self.ally = 0;
                self.action = Some(Skill::Aid);
                self.popup = Some(Confirm)
            }
            Char('i') => self.popup = Some(Inspect),
            Char('c') => self.popup = Some(Conditions),

            Char(n @ '1'..='5') => self.category(n as usize - '1' as usize, b),
            Left | Right => {
                self.category = (self.category + if k == Left { 4 } else { 1 }) % 5;
                self.panel = Enemies;
                self.action = None;
                self.selected.clear()
            }
            Up | Down => {
                let len = if targets {
                    b.foes.len()
                } else if self.panel == More {
                    4
                } else {
                    self.list(b).len()
                };
                let index = if targets { self.foe } else { self.row };
                for step in 1..=len {
                    let i = (index + if k == Down { step } else { len - step }) % len;
                    if !targets || b.foes[i].hp > 0 {
                        self.browse(b, i);
                        break;
                    }
                }
            }
            Enter if self.panel == Enemies => self.category(self.category, b),
            Enter if self.panel == More => {
                self.popup = Some(match self.row {
                    0 => Inspect,
                    1 => Conditions,
                    2 => {
                        self.retreat = 0;
                        self.action = Some(Skill::Flee);
                        Confirm
                    }
                    _ => return None,
                })
            }
            Enter if self.panel == Skills || self.panel == Items => {
                let a = self.choice(b)?;
                if a.reason.is_none() {
                    self.ally = 0;
                    self.action = Some(a.skill);
                    if a.aim == Aim::Pair {
                        let living = b
                            .foes
                            .iter()
                            .filter(|f| f.hp > 0)
                            .map(|f| f.id)
                            .collect::<Vec<_>>();
                        if living.len() == 2 {
                            self.selected = living;
                        }
                    }
                    if a.aim == Aim::SelfOnly {
                        self.popup = Some(Confirm)
                    } else {
                        self.panel = Targets
                    }
                }
            }
            Enter | Char(' ') if self.panel == Targets => {
                let a = self.choice(b)?;
                if a.aim == Aim::Pair && (k != Enter || self.selected.len() < 2) {
                    let id = b.foes.get(self.foe)?.id;
                    if self.selected.contains(&id) {
                        self.selected.retain(|v| *v != id)
                    } else if self.selected.len() < 2 {
                        self.selected.push(id)
                    }
                } else if k == Enter {
                    return self.decide(b);
                }
            }
            _ => {}
        }
        None
    }
}
impl Play {
    pub fn combat(&self) -> Option<&Combat> {
        match &self.scene.state {
            PlayState::Combat(b) => Some(b),
            _ => self.battle.previous.as_deref(),
        }
    }
    pub fn resume_battle(&mut self, old: &Play) {
        if let PlayState::Combat(b) = &mut self.scene.state {
            if let Some(prior) = old.combat() {
                self.battle.last_skill.clone_from(&old.battle.last_skill);
                if let Some(&actor) = prior.order.first()
                    && let Some(skill @ Skill::Ability(_)) = old.battle.action
                {
                    self.battle.last_skill.retain(|v| v.0 != actor);
                    self.battle.last_skill.push((actor, skill));
                }
                let added = b.serial.saturating_sub(prior.serial) as usize;
                if added <= b.records.len() {
                    let mut log = prior.records.clone();
                    log.extend_from_slice(&b.records[b.records.len() - added..]);
                    log.drain(..log.len().saturating_sub(48));
                    b.records = log;
                    for entry in &prior.retired {
                        if !b.retired.contains(entry)
                            && b.records.iter().any(|r| r.1 == entry.0 || r.2 == entry.0)
                        {
                            b.retired.push(entry.clone())
                        }
                    }
                }
                if old.battle.offset > 0 {
                    self.battle.offset =
                        (old.battle.offset + added).min(b.records.len().saturating_sub(1));
                    self.battle.unread = (old.battle.unread + added).min(self.battle.offset);
                }
                if b.saves.is_none() {
                    self.battle.feedback = added.min(b.records.len());
                }
                let selected = prior.foes.get(old.battle.foe).map(|f| f.id);
                if let Some(i) = b
                    .foes
                    .iter()
                    .position(|f| f.hp > 0 && Some(f.id) == selected)
                {
                    self.battle.foe = i
                }
            }
        } else if let Some(b) = old.combat() {
            let mut last = b.clone();
            let before = last.records.len();
            match &self.scene.result {
                Some(Ending::Battle {
                    result,
                    round,
                    foes,
                    effects,
                    records,
                }) => {
                    if foes.len() != last.foes.len() {
                        return;
                    }
                    for f in &mut last.foes {
                        let Some(FinalFoe(_, hp, ac, conditions)) =
                            foes.iter().find(|v| v.0 == f.id)
                        else {
                            return;
                        };
                        f.hp = *hp;
                        f.ac = *ac;
                        f.effects.clone_from(conditions);
                    }
                    last.round = *round;
                    last.effects.clone_from(effects);
                    last.records.extend(records);
                    self.battle.popup = Some(Popup::Result(*result));
                }
                Some(Ending::Save { roll, saves }) => {
                    last.saves = Some(*saves);
                    last.records
                        .push(Record(last.round, 0, 0, Fact::Save(*roll)));
                    self.battle.popup = Some(Popup::Defeat);
                }
                None => return,
            }
            if old.battle.offset > 0 {
                let added = last.records.len() - before;
                self.battle.offset = (old.battle.offset + added).min(47);
                self.battle.unread = (old.battle.unread + added).min(self.battle.offset);
            }
            last.records.drain(..last.records.len().saturating_sub(48));
            if let PlayState::Expedition { exploration, .. } = &self.scene.state {
                last.party.clone_from(&exploration.party);
            }
            last.quick = false;
            last.order.clear();
            last.next.clear();
            self.battle.previous = Some(Box::new(last))
        }
    }
    pub fn battle_input(&mut self, k: KeyCode) -> Option<CharacterCommand> {
        use KeyCode::*;

        if self.battle.popup == Some(Popup::History) {
            let extra = if self.battle.previous.is_none() {
                self.scene.log.len()
            } else {
                0
            };
            let max = (self.combat()?.records.len() + extra).saturating_sub(1);
            let ui = &mut self.battle;
            match k {
                Up | PageUp => ui.offset = (ui.offset + if k == Up { 1 } else { 8 }).min(max),
                Down | PageDown => {
                    ui.offset = ui.offset.saturating_sub(if k == Down { 1 } else { 8 })
                }
                Home => ui.offset = max,
                End => ui.offset = 0,
                Enter | Esc | Char('l') => ui.popup = ui.return_to.take(),
                _ => {}
            }
            ui.unread = ui.unread.min(ui.offset);
            return None;
        }
        if k == Char('l') && self.battle.popup != Some(Popup::Lost) {
            self.battle.return_to = self.battle.popup;
            self.battle.popup = Some(Popup::History);
            return None;
        }
        if self.battle.previous.is_some() {
            if k == Char('i') && self.battle.popup == Some(Popup::Result(BattleResult::Victory)) {
                self.battle = BattleUi::default();
                self.query = "loot".into();
                return Some(self.bag_request());
            }
            if matches!(k, KeyCode::Enter | KeyCode::Esc) {
                self.battle = BattleUi::default()
            }
            return None;
        }
        let PlayState::Combat(b) = &self.scene.state else {
            return None;
        };
        if k == KeyCode::Esc && self.battle.panel == Panel::Enemies && self.battle.popup.is_none()
            || self.battle.popup == Some(Popup::Lost) && k == KeyCode::Esc
        {
            self.mode = ScreenMode::Menu;
            return None;
        }
        if b.saves.is_none()
            && self.battle.popup.is_none()
            && (k == Char('s')
                || self.battle.panel == Panel::More && self.battle.row == 3 && k == Enter)
        {
            return Some(self.inspect());
        }
        let action = self.battle.input(k, b)?;
        Some(CharacterCommand::Play {
            id: self.sheet.id.clone(),
            revision: Some(self.scene.revision.clone()),
            action: Some(action),
        })
    }
}

pub(in crate::accounts) fn effect(e: Effect, strength: u8, hp: u8) -> String {
    use Effect::*;
    match e {
        None => "",
        Interrupt => "Interrupt channel",
        Expose => "Expose: -2 AC next attack",
        Iron => return format!("Ward {strength}, counter 2 until next turn after a foe acts"),
        Sanctuary => return format!("Ward {strength} until next turn after a foe acts"),
        Weaken => "Disadvantage next attack",
        Root => "Stop next Crush or Surface",
        Mark => "+2 next hit",
        Cleanse => "Remove Burn",
        Entangle => "Root + Weaken",
        Regrowth => return format!("+{hp} HP next {strength} turns"),
        Veil => "Hinder next attack",
        Curse => "+1 hit damage, 2 foe turns",
        Leech => "On hit regain 3 HP, or 5 against a cursed target",
        Slow => "Act last next round",
        Ward => return format!("Absorb {strength} until next turn after a foe acts"),
    }
    .into()
}
pub(in crate::accounts) fn rider(r: protocol::play::Rider) -> String {
    use protocol::play::Rider::*;
    match r {
        Aegis(n) => return format!("Ward {n} until next turn after a foe acts."),
        Ambush(n) => return format!("+{n} damage in round one or against half-health targets."),
        Attune(n) => return format!("+{n} damage before elemental weakness."),
        Bind => "Curse surviving targets on hit.",
        Bulwark => {
            "Guard yourself. Ward 3 (6 on a damaging technique) until next turn after a foe acts."
        }
        Cadence => "Add positive weapon power to damage or guard on parry.",
        Chorus => "Grant two turns of regrowth to the party.",
        Decoy => "Hinder the next attack against each ally.",
        Dread => "Slow surviving targets on hit.",
        Feint => "Hinder the next attack against you.",
        Fury(n) => return format!("+{n} damage at half HP or lower."),
        Parry => "Counter the next hit for 2.",
        Pilfer => "Recover a point on hitting an interrupted foe that survives.",
        Quarry(n) => return format!("+{n} against marks. Mark surviving targets on hit."),
        Reap(n) => return format!("+{n} damage against foes at half HP or lower."),
        Remnants(n) => return format!("+{n} damage after a foe falls in this encounter."),
        Sacrifice => "Spend up to 3 HP, leaving at least 1.",
        MarkOnHit => "Mark surviving targets on hit.",
        Shift => "Bear guards until your turn. Wolf counters the next hit.",
        Snipe(n) => return format!("+{n} damage from behind a living front rank."),
        Storm(n) => return format!("+{n} damage against slowed foes."),
        Study => "Reveal the target’s elemental weakness before rolling.",
    }
    .into()
}
