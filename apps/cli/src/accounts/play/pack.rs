//! Navigation and pending confirmations. Only the realm applies a change.
use super::*;
use protocol::inventory::{Bag, InventoryAction as Op, Row};
pub const SLOTS: [&str; 10] = [
    "Main hand",
    "Off hand",
    "Head",
    "Body",
    "Hands",
    "Feet",
    "Neck",
    "Ring I",
    "Ring II",
    "Back",
];
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    Actions,
    Inspect,
    Compare,
    Drink,
    Drop,
    Take,
    Full,
    Choose,
    Extract,
    Receipt,
}
#[derive(Clone)]
pub struct Pack {
    pub typing: bool,
    pub data: Bag,
    pub tab: usize,
    pub rows: [usize; 7],
    pub offsets: [std::cell::Cell<usize>; 7],
    pub dialog: Option<Dialog>,
    pub choice: usize,
    pub quantity: u8,
    pub second: bool,
    pub message: String,
    pub matches: Vec<usize>,
    pub pending: String,
    pub scroll: std::cell::Cell<usize>,
}
impl Pack {
    pub fn new(data: Bag) -> Self {
        Self {
            typing: false,
            data,
            tab: 0,
            rows: [0; 7],
            offsets: Default::default(),
            dialog: None,
            choice: 0,
            quantity: 1,
            second: false,
            message: String::new(),
            matches: vec![],
            pending: String::new(),
            scroll: Default::default(),
        }
    }
    pub fn worn(&self, n: usize) -> Option<&Row> {
        self.data
            .rows
            .iter()
            .find(|r| !r.receipt && r.worn == Some(n as u8))
    }
    pub fn list(&self) -> Vec<Option<&Row>> {
        if self.tab == 5 {
            return (0..10).map(|n| self.worn(n)).collect();
        }
        self.data
            .rows
            .iter()
            .filter(|r| {
                !r.receipt
                    && r.loose == (self.tab == 6)
                    && (self.tab == 0 || self.tab == 6 || self.tab == r.category as usize)
            })
            .map(Some)
            .collect()
    }
    pub fn selected(&self) -> Option<&Row> {
        self.list().get(self.rows[self.tab]).copied().flatten()
    }
    pub fn actions(&self) -> Vec<(&'static str, Dialog)> {
        use Dialog::*;
        let mut actions = vec![("Inspect", Inspect)];
        if self.tab == 5 {
            actions.push(("Replace", Choose))
        }
        if let Some(r) = self.selected() {
            if r.slot.is_some() {
                actions.push(("Compare", Compare))
            }
            if r.loose {
                actions.push(("Take", Take))
            } else {
                if r.slot.is_some() {
                    actions.push((if r.worn.is_some() { "Unequip" } else { "Equip" }, Compare))
                }
                if r.tonic.is_some() {
                    actions.push(("Drink", Drink))
                }
                if r.worn.is_none() && r.category != 4 && self.data.carried.is_some() {
                    actions.push(("Drop", Drop))
                }
            }
        }
        actions
    }
    fn select_match(&mut self, n: usize) {
        let r = &self.data.rows[n];
        self.tab = if r.loose { 6 } else { 0 };
        self.rows[self.tab] = self.data.rows[..n]
            .iter()
            .filter(|x| !x.receipt && x.loose == r.loose)
            .count();
        self.dialog = Some(match self.pending.as_str() {
            "equip" | "wear" | "wield" | "remove" | "unequip" | "compare" => Dialog::Compare,
            "use" | "drink" => Dialog::Drink,
            "get" | "take" => Dialog::Take,
            "drop" => Dialog::Drop,
            _ => Dialog::Inspect,
        });
        if self.quantity > r.quantity {
            self.dialog = None;
            self.message = "Not enough in this stack.".into()
        }
    }
    pub fn resolve(&mut self, line: &str) {
        self.message.clear();
        self.choice = 0;
        self.quantity = 1;
        self.second = false;
        match line {
            "equipment" | "eq" => {
                self.tab = 5;
                return;
            }
            "loot" | "cache" => {
                self.tab = 6;
                return;
            }
            "extract" | "return" => {
                self.dialog = Some(Dialog::Extract);
                return;
            }
            "receipt" => {
                if self.data.receipt.is_some() {
                    self.dialog = Some(Dialog::Receipt)
                }
                return;
            }
            "" | "inventory" | "i" => {
                self.tab = 0;
                return;
            }
            _ => {}
        }
        let (verb, arg) = line.split_once(' ').unwrap_or((line, ""));
        self.pending = verb.into();
        let arg = if let Some((q, name)) = arg.split_once(' ')
            && q.bytes().all(|c| c.is_ascii_digit())
        {
            let Ok(n) = q.parse::<u8>() else {
                self.message = "Invalid quantity.".into();
                return;
            };
            if n == 0 {
                self.message = "Choose at least one.".into();
                return;
            }
            self.quantity = n;
            name
        } else {
            arg
        };
        self.matches = self
            .data
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                let ok = match verb {
                    "take" | "get" => r.loose,
                    "use" | "drink" => !r.loose && r.tonic.is_some(),
                    "drop" => !r.loose && r.worn.is_none() && r.category != 4,
                    "remove" | "unequip" => r.worn.is_some(),
                    "equip" | "wear" | "wield" => !r.loose && r.worn.is_none() && r.slot.is_some(),
                    "compare" => r.slot.is_some(),
                    _ => true,
                };
                ok && !r.receipt
                    && !arg.is_empty()
                    && (r.name.to_ascii_lowercase().contains(arg)
                        || r.tonic.is_some() && matches!(arg, "healing tonic" | "tonic" | "tonics")
                        || r.worn
                            .is_some_and(|s| SLOTS[s as usize].eq_ignore_ascii_case(arg)))
            })
            .map(|(i, _)| i)
            .collect();
        match self.matches.as_slice() {
            [] => self.message = "No matching item here.".into(),
            [i] => self.select_match(*i),
            _ => self.dialog = Some(Dialog::Choose),
        }
    }
    pub fn input(&mut self, key: KeyCode) -> Option<Move> {
        use Dialog::*;
        use KeyCode::*;
        self.message.clear();
        if self.dialog.is_some() && matches!(key, PageDown | PageUp) {
            selection::scroll(key, &self.scroll);
            return None;
        }
        self.scroll.set(0);
        if key == Esc {
            self.dialog = None;
            self.quantity = 1;
            return None;
        }
        if let Some(d) = self.dialog {
            let len = if d == Actions {
                self.actions().len()
            } else {
                self.matches.len()
            }
            .max(1);
            if matches!(d, Actions | Choose)
                && let Char(c) = key
                && let Some(n) = c.to_digit(10)
                && n > 0
                && n as usize <= len
            {
                self.choice = n as usize - 1;
                return self.input(Enter);
            }
            if matches!(d, Actions | Choose) && navigation::navigate(key, &mut self.choice, len) {
                return None;
            }
            if matches!(key, Left | Right) {
                if matches!(d, Drop | Take) {
                    let max = self.selected()?.quantity;
                    self.quantity = if key == Left {
                        self.quantity.saturating_sub(1).max(1)
                    } else {
                        self.quantity.saturating_add(1).min(max)
                    }
                }
                if d == Compare && self.selected()?.second.is_some() {
                    self.second = !self.second
                }
                return None;
            }
            if key != Enter {
                return None;
            }
            match d {
                Actions => {
                    if self.actions().get(self.choice)?.1 == Choose {
                        self.replacements();
                        return None;
                    }
                    self.dialog = Some(self.actions().get(self.choice)?.1);
                    self.choice = 0;
                    return None;
                }
                Choose => {
                    self.select_match(*self.matches.get(self.choice)?);
                    self.choice = 0;
                    return None;
                }
                Inspect | Receipt => {
                    self.dialog = None;
                    return None;
                }
                Extract => {
                    if self.data.exit {
                        return Some(Move::Extract);
                    }
                    self.dialog = None;
                    return None;
                }
                Full => {
                    self.tab = 0;
                    self.dialog = None;
                    return None;
                }
                _ => {}
            }
            let r = self.selected()?;
            let op = match d {
                Compare if !self.data.combat && r.proposed.is_some() && !r.loose => {
                    if r.worn.is_some() {
                        Op::Remove(r.key)
                    } else {
                        Op::Equip(r.key, self.second)
                    }
                }
                Drink if !self.data.spent => Op::Drink(r.tonic?),
                Drop if !self.data.combat && self.data.carried.is_some() => {
                    Op::Drop(r.key, self.quantity)
                }
                Take => {
                    if self.over() > 0 {
                        self.dialog = Some(Full);
                        return None;
                    }
                    Op::Collect(r.key, self.quantity)
                }
                _ => {
                    self.dialog = None;
                    self.message = "Action unavailable here.".into();
                    return None;
                }
            };
            return Some(Move::Inventory(op));
        }
        let n = self.list().len().max(1);
        if !matches!(key, Left | Right) && navigation::navigate(key, &mut self.rows[self.tab], n) {
            return None;
        }
        self.quantity = 1;
        self.choice = 0;
        self.second = false;
        match key {
            Left | Right => self.tab = (self.tab % 5 + if key == Left { 4 } else { 1 }) % 5,
            Char('e') => self.tab = 5,
            Char('i') => self.tab = 0,
            Char('l') => self.tab = 6,
            Char('r') if self.data.exit => self.dialog = Some(Extract),
            Char('r') if self.data.receipt.is_some() => self.dialog = Some(Receipt),
            Enter if self.selected().is_some() => self.dialog = Some(Actions),
            Enter if self.tab == 5 => self.replacements(),
            Char('c') if self.selected()?.slot.is_some() => self.dialog = Some(Compare),
            Char('t') if self.selected()?.loose => self.dialog = Some(Take),
            Char('u') if self.selected()?.tonic.is_some() && !self.selected()?.loose => {
                self.dialog = Some(Drink)
            }
            _ => {}
        }
        None
    }
    fn replacements(&mut self) {
        let slot = self.rows[5];
        self.second = slot == 8;
        self.choice = 0;
        self.quantity = 1;
        self.pending = "equip".into();
        self.matches = self
            .data
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                !r.receipt
                    && !r.loose
                    && r.worn.is_none()
                    && r.slot == Some(if self.second { 7 } else { slot as u8 })
            })
            .map(|(i, _)| i)
            .collect();
        if self.matches.is_empty() {
            self.dialog = None;
            self.message = "No replacements in your pack.".into()
        } else {
            self.dialog = Some(Dialog::Choose)
        }
    }
    pub fn over(&self) -> u16 {
        (self.data.load
            + u16::from(self.quantity) * u16::from(self.selected().map_or(0, |r| r.weight)))
        .saturating_sub(self.data.capacity)
    }
}
impl Play {
    pub fn bag_request(&self) -> CharacterCommand {
        CharacterCommand::Bag {
            id: self.sheet.id.clone(),
            revision: self.scene.revision.clone(),
            offset: 0,
        }
    }
}
