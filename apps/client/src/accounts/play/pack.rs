//! Navigation and pending confirmations. Only the realm applies a change.
use super::*;
use protocol::inventory::{Bag, InventoryAction as Op, Row, Trade};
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
    Exchange(Trade),
    Actions,
    Inspect,
    Compare,
    Use,
    Drop,
    Take,
    Full,
    Choose,
    Extract,
    Receipt,
    Journal,
}
#[derive(Clone)]
pub struct Pack {
    pub archive: Option<(u8, Box<Bag>)>,
    pub typing: bool,
    pub cycle_wearer: bool,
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
    recipient: Option<String>,
    pub scroll: std::cell::Cell<usize>,
}
impl Pack {
    pub fn new(data: Bag) -> Self {
        Self {
            archive: None,
            typing: false,
            cycle_wearer: false,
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
            recipient: None,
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
        if self.data.shop.is_some() {
            return self
                .data
                .rows
                .iter()
                .filter(|r| {
                    r.quote
                        .as_ref()
                        .is_some_and(|q| Self::trade_tab(q.kind) == self.tab)
                })
                .map(Some)
                .collect();
        }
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
    /// A sold or collected stack can disappear from the next page. Name it
    /// from the selection whose key the realm just accepted.
    pub fn accepted(&self, action: Op) -> Option<String> {
        let (verb, key, quantity) = match action {
            Op::Use(..) => return None, // Treatment has its own outcome.
            Op::Trade(kind, key, n, _) => {
                let verb = match kind {
                    Trade::Buy => "Bought",
                    Trade::Buyback => "Bought back",
                    Trade::Deposit => "Stored",
                    Trade::Withdraw => "Withdrew",
                    Trade::Sell => "Sold",
                    Trade::Favorite if self.selected()?.quote.as_ref()?.favorite => "Unprotected",
                    Trade::Favorite => "Protected",
                    Trade::Expand => return Some("Storage expanded.".into()),
                };
                (verb, key, n)
            }
            Op::Equip(key, _) | Op::Outfit(_, key, Some(_)) => ("Equipped", key, 1),
            Op::Remove(key) | Op::Outfit(_, key, None) => ("Unequipped", key, 1),
            Op::Collect(key, n) => ("Took", key, n),
            Op::Drop(key, n) => ("Dropped", key, n),
        };
        let item = self.selected().filter(|r| r.key == key)?;
        let amount = if quantity > 1 {
            format!("{quantity} × ")
        } else {
            String::new()
        };
        let wearer = self
            .data
            .member
            .as_ref()
            .filter(|_| matches!(action, Op::Outfit(..)))
            .map_or_else(String::new, |(_, name)| format!(" · {name}"));
        Some(format!("{verb} {amount}{}{wearer}.", item.name))
    }
    pub fn actions(&self) -> Vec<(&'static str, Dialog)> {
        use Dialog::*;
        let mut actions = vec![("Inspect", Inspect)];
        if self.data.shop.is_some() {
            if let Some(r) = self.selected() {
                for (kind, label) in Self::TRADES {
                    if Self::allows(r, kind) {
                        actions.push((label, Exchange(kind)))
                    }
                }
                if r.slot.is_some() {
                    actions.push(("Compare", Compare))
                }
            }
            return actions;
        }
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
                if !r.treatments.is_empty() {
                    actions.push(("Use", Use))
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
        if let Some(q) = &r.quote {
            self.tab = Self::trade_tab(q.kind);
            self.rows[self.tab] = self.data.rows[..n]
                .iter()
                .filter(|v| v.quote.as_ref().is_some_and(|a| a.kind == q.kind))
                .count();
            if self.quantity > r.quantity {
                self.message = "Not enough in this stack.".into();
                self.dialog = None;
                return;
            }
            self.dialog = Self::TRADES
                .iter()
                .find(|(_, label)| label.eq_ignore_ascii_case(&self.pending))
                .map(|(k, _)| Dialog::Exchange(*k));
            return;
        }
        self.tab = if r.loose { 6 } else { 0 };
        self.rows[self.tab] = self.data.rows[..n]
            .iter()
            .filter(|x| !x.receipt && x.loose == r.loose)
            .count();
        self.dialog = Some(match self.pending.as_str() {
            "equip" | "wear" | "wield" | "remove" | "unequip" | "compare" => Dialog::Compare,
            "use" | "drink" => Dialog::Use,
            "get" | "take" => Dialog::Take,
            "drop" => Dialog::Drop,
            _ => Dialog::Inspect,
        });
        if self.dialog == Some(Dialog::Use)
            && let Some(name) = self.recipient.take()
        {
            let mut matches = r
                .treatments
                .iter()
                .enumerate()
                .filter(|(_, t)| t.name.eq_ignore_ascii_case(&name));
            if let Some((index, _)) = matches.next()
                && matches.next().is_none()
            {
                self.choice = index;
            } else {
                self.dialog = None;
                self.message = "Choose one deployed recipient by name.".into();
                return;
            }
        }
        if self.quantity > r.quantity {
            self.dialog = None;
            self.message = "Not enough in this stack.".into()
        }
    }
    pub fn resolve(&mut self, line: &str) {
        self.resolve_in(line, None)
    }
    pub fn resolve_in(&mut self, line: &str, scene: Option<&Scene>) {
        self.message.clear();
        self.choice = 0;
        self.quantity = 1;
        self.second = false;
        if self.data.shop.is_some() {
            if line.is_empty() {
                return;
            }
            if line == "upgrade" {
                self.dialog = Some(Dialog::Exchange(Trade::Expand));
                return;
            }
        } else {
            match line {
                "equipment" | "eq" => {
                    self.tab = 5;
                    return;
                }
                "use" | "drink" => {
                    self.tab = 2;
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
        }
        let (verb, arg) = line.split_once(' ').unwrap_or((line, ""));
        self.pending = verb.into();
        self.recipient = None;
        let arg = if matches!(verb, "use" | "drink")
            && let Some((item, name)) = arg.rsplit_once(" on ")
        {
            self.recipient = Some(name.into());
            item
        } else {
            arg
        };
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
            if n > 1 && matches!(verb, "use" | "drink") {
                self.message = "Use one item at a time.".into();
                return;
            }
            self.quantity = n;
            name
        } else {
            arg
        };
        let arg = if matches!(scene.map(|s| &s.state), Some(PlayState::Expedition { .. })) {
            commands::noun_phrase(arg)
        } else {
            arg
        };
        self.matches = self
            .data
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                let ok = if self.data.shop.is_some() {
                    Self::TRADES
                        .iter()
                        .any(|(k, l)| l.eq_ignore_ascii_case(verb) && Self::allows(r, *k))
                } else {
                    match verb {
                        "take" | "get" => r.loose,
                        "use" | "drink" => !r.loose && !r.treatments.is_empty(),
                        "drop" => !r.loose && r.worn.is_none() && r.category != 4,
                        "remove" | "unequip" => r.worn.is_some(),
                        "equip" | "wear" | "wield" => {
                            !r.loose && r.worn.is_none() && r.slot.is_some()
                        }
                        "compare" => r.slot.is_some(),
                        _ => true,
                    }
                };
                ok && !r.receipt
                    && !arg.is_empty()
                    && (r.name.to_ascii_lowercase().contains(arg)
                        || r.worn
                            .is_some_and(|s| SLOTS[s as usize].eq_ignore_ascii_case(arg)))
            })
            .map(|(i, _)| i)
            .collect();
        match self.matches.as_slice() {
            // A room can mention a sword while an actual sword lies on the floor.
            // Only use descriptive feedback after checking the authoritative bag.
            [] => {
                self.message = scene
                    .and_then(|scene| {
                        if let PlayState::Expedition { exploration, .. } = &scene.state {
                            commands::mentioned_target(exploration, scene, arg)
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| "No matching item here.".into());
            }
            [i] => self.select_match(*i),
            _ => self.dialog = Some(Dialog::Choose),
        }
    }
    fn default_recipient(&self) -> usize {
        let member = self.data.member.as_ref().map(|m| m.0);
        self.selected()
            .and_then(|r| r.treatments.iter().position(|t| t.id == member))
            .unwrap_or_default()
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
                if matches!(
                    d,
                    Drop | Take
                        | Exchange(
                            Trade::Buy
                                | Trade::Sell
                                | Trade::Buyback
                                | Trade::Withdraw
                                | Trade::Deposit
                        )
                ) {
                    let max = self.selected()?.quantity;
                    self.quantity = if key == Left {
                        self.quantity.saturating_sub(1).max(1)
                    } else {
                        self.quantity.saturating_add(1).min(max)
                    }
                }
                if d == Use {
                    let n = self.selected()?.treatments.len().max(1);
                    self.choice = (self.choice + if key == Left { n - 1 } else { 1 }) % n;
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
                Exchange(kind) => match self.exchange(kind) {
                    Ok((op, _, _)) => return Some(Move::Inventory(op)),
                    Err(reason) => {
                        self.message = reason.into();
                        self.dialog = None;
                        return None;
                    }
                },
                Compare if self.data.shop.is_some() => {
                    self.dialog = None;
                    return None;
                }
                Actions => {
                    if self.actions().get(self.choice)?.1 == Choose {
                        self.replacements();
                        return None;
                    }
                    self.dialog = Some(self.actions().get(self.choice)?.1);
                    self.choice = if self.dialog == Some(Use) {
                        self.default_recipient()
                    } else {
                        0
                    };
                    return None;
                }
                Choose => {
                    let index = *self.matches.get(self.choice)?;
                    self.choice = 0;
                    self.select_match(index);
                    return None;
                }
                Inspect | Receipt | Journal => {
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
                    if let Some((id, _)) = &self.data.member {
                        Op::Outfit(*id, r.key, r.worn.is_none().then_some(self.second))
                    } else if r.worn.is_some() {
                        Op::Remove(r.key)
                    } else {
                        Op::Equip(r.key, self.second)
                    }
                }
                Use if !r.quick_use || !self.data.spent => {
                    let target = r.treatments.get(self.choice)?;
                    if !target.useful() {
                        return None;
                    }
                    Op::Use(r.key, target.id)
                }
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
        if self.data.shop.is_some() {
            match key {
                Left | Right => self.tab = (self.tab + if key == Left { 3 } else { 1 }) % 4,
                Enter if self.selected().is_some() => self.dialog = Some(Actions),
                Char('s' | 'd') => {
                    let kind = if key == Char('s') {
                        Trade::Sell
                    } else {
                        Trade::Deposit
                    };
                    if Self::allows(self.selected()?, kind) {
                        self.dialog = Some(Exchange(kind));
                    }
                }
                Char('c') if self.selected()?.slot.is_some() => self.dialog = Some(Compare),
                Char('u') => self.dialog = Some(Exchange(Trade::Expand)),
                _ => {}
            }
            return None;
        }
        match key {
            Left | Right => self.tab = (self.tab % 5 + if key == Left { 4 } else { 1 }) % 5,
            Char('j') if self.data.member.is_none() => self.dialog = Some(Journal),
            Char('e') => self.tab = 5,
            Char('i') => self.tab = 0,
            Char('l') => self.tab = 6,
            Char('r') if self.data.exit => self.dialog = Some(Extract),
            Char('r') if self.data.receipt.is_some() => self.dialog = Some(Receipt),
            Enter if self.selected().is_some() => self.dialog = Some(Actions),
            Enter if self.tab == 5 => self.replacements(),
            Char('c') if self.selected()?.slot.is_some() => self.dialog = Some(Compare),
            Char('t') if self.selected()?.loose => self.dialog = Some(Take),
            Char('u') if !self.selected()?.treatments.is_empty() && !self.selected()?.loose => {
                self.choice = self.default_recipient();
                self.dialog = Some(Use)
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
        self.inventory_request(false)
    }
    pub fn inventory_request(&self, market: bool) -> CharacterCommand {
        self.recipient_request(market, None)
    }
    pub fn recipient_request(&self, market: bool, member: Option<u64>) -> CharacterCommand {
        CharacterCommand::Bag {
            history: None,
            member,
            market,
            id: self.sheet.id.clone(),
            revision: self.scene.revision.clone(),
            offset: 0,
        }
    }
}
impl Pack {
    const TRADES: [(Trade, &'static str); 6] = [
        (Trade::Buy, "Buy"),
        (Trade::Sell, "Sell"),
        (Trade::Buyback, "Buyback"),
        (Trade::Deposit, "Deposit"),
        (Trade::Withdraw, "Withdraw"),
        (Trade::Favorite, "Favorite"),
    ];
    fn trade_tab(kind: Trade) -> usize {
        match kind {
            Trade::Buy => 0,
            Trade::Sell | Trade::Deposit | Trade::Favorite => 1,
            Trade::Buyback => 2,
            Trade::Withdraw | Trade::Expand => 3,
        }
    }
    pub(crate) fn allows(r: &Row, kind: Trade) -> bool {
        let Some(q) = &r.quote else { return false };
        if q.kind != Trade::Sell {
            return kind == q.kind;
        }
        if kind == Trade::Favorite {
            return true;
        }
        !q.favorite
            && r.worn.is_none()
            && (kind == Trade::Deposit || kind == Trade::Sell && q.unit > 0)
    }
    pub fn trade_words(&self, line: &str) -> Vec<String> {
        let prefix = line.trim_start().to_ascii_lowercase();
        let mut words = vec!["upgrade".into()];
        for (kind, label) in Self::TRADES {
            for r in self.data.rows.iter().filter(|r| Self::allows(r, kind)) {
                words.push(format!("{label} {}", r.name).to_ascii_lowercase())
            }
        }
        words.retain(|s| s.starts_with(&prefix));
        words.sort();
        words.dedup();
        words
    }
    pub fn exchange(&self, kind: Trade) -> Result<(Op, u64, u16), &'static str> {
        use Trade::*;
        let b = &self.data;
        let shop = b.shop.as_ref().ok_or("Outside the tavern.")?;
        let (key, qty, unit, weight) = if kind == Expand {
            (0, 1, shop.upgrade.ok_or("Storage already at maximum.")?, 0)
        } else {
            let r = self
                .selected()
                .filter(|r| Self::allows(r, kind))
                .ok_or("Protected item.")?;
            let quote = r.quote.as_ref().ok_or("No quote.")?;
            if kind == Deposit && self.quantity > quote.deposit_limit {
                return Err("Storage full. Withdraw items or expand first.");
            }
            let qty = if kind == Favorite { 1 } else { self.quantity };
            let unit = if matches!(kind, Deposit | Favorite) {
                0
            } else {
                quote.unit
            };
            (r.key, qty, unit, u16::from(qty) * u16::from(r.weight))
        };
        let total = u64::from(qty) * u64::from(unit);
        let gold = if kind == Sell {
            b.gold.checked_add(total).ok_or("Gold limit.")?
        } else {
            b.gold.checked_sub(total).ok_or("Not enough gold.")?
        };
        let load = match kind {
            Buy | Buyback | Withdraw => b
                .load
                .checked_add(weight)
                .filter(|n| *n <= b.capacity)
                .ok_or("Over capacity. Store something first.")?,
            Sell | Deposit => b.load.saturating_sub(weight),
            Favorite | Expand => b.load,
        };
        Ok((Op::Trade(kind, key, qty, unit), gold, load))
    }
}
