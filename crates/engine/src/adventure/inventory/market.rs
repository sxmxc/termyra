//! Tavern exchanges run on Game::apply's rollback copy. Stored and sold
//! stacks are absent from the carried list, including during settlement.
use super::*;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    pub resale_percent: u16,
    pub referral_gold: u16,
    pub name: String,
    pub upgrade: u16,
    pub listings: Vec<Listing>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    pub item: String,
    pub price: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resale: Option<u16>,
    pub stock: Stock,
}
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Stock {
    Basic,
    Special,
    Valuable,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct Store {
    #[serde(default)]
    pub(in crate::adventure) referred: bool,
    pub storage: Vec<Stack>,
    pub sales: Vec<(Stack, u16)>,
    /// Resolved at settlement, with separate Buy keys above the listing range.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consignments: Vec<(Stack, u16)>,
    pub sold_out: Vec<String>,
    pub favorites: Vec<u32>,
    upgrades: u8,
}
impl Store {
    pub fn slots(&self) -> usize {
        30 + 10 * usize::from(self.upgrades)
    }
    pub fn upgrade(&self, market: &Market) -> Option<u16> {
        (self.upgrades < 6).then_some(market.upgrade)
    }
    pub fn price(&self, l: &Listing, m: &Market) -> u16 {
        if self.referred && l.stock == Stock::Special {
            l.price.saturating_sub(m.referral_gold).max(1)
        } else {
            l.price
        }
    }
    pub fn stock(&self, l: &Listing) -> bool {
        match l.stock {
            Stock::Basic => true,
            Stock::Special => !self.sold_out.contains(&l.item),
            Stock::Valuable => false,
        }
    }
}
impl Market {
    pub fn sale(&self, id: &str) -> Option<u16> {
        self.listings.iter().find(|l| l.item == id).map(|l| {
            l.resale
                .unwrap_or((u32::from(l.price) * u32::from(self.resale_percent) / 100) as u16)
        })
    }
}
fn split(stacks: &mut Vec<Stack>, key: u32, count: u8) -> Result<Stack, Error> {
    let n = stacks
        .iter()
        .position(|s| {
            s.key == key && s.worn.is_none() && s.room.is_none() && !s.found && count <= s.count
        })
        .ok_or(Error::Unavailable)?;
    if stacks[n].count == count {
        return Ok(stacks.remove(n));
    }
    stacks[n].count -= count;
    Ok(Stack {
        key: 0,
        count,
        ..stacks[n].clone()
    })
}
impl Inventory {
    /// Ordinary exchanges cannot consume a named possession.
    /// Never surrender rolled, worn, loose, at-risk or protected copies.
    pub(in crate::adventure) fn exchange_key(
        &self,
        eligible: impl Fn(&Stack) -> bool,
    ) -> Option<u32> {
        self.stacks
            .iter()
            .find(|s| {
                eligible(s)
                    && s.room.is_none()
                    && s.worn.is_none()
                    && s.roll.is_none()
                    && !s.found
                    && !self.account.favorites.contains(&s.key)
            })
            .map(|s| s.key)
    }

    pub(in crate::adventure) fn remove_for_exchange(
        &mut self,
        key: u32,
        count: u8,
    ) -> Result<Stack, Error> {
        if self.account.favorites.contains(&key) {
            return Err(Error::Unavailable);
        }
        split(&mut self.stacks, key, count)
    }

    fn store(&mut self, b: &Book, s: Stack) -> Result<(), Error> {
        std::mem::swap(&mut self.stacks, &mut self.account.storage);
        let result = self.insert(b, s);
        std::mem::swap(&mut self.stacks, &mut self.account.storage);
        result?;
        if self.account.storage.len() > self.account.slots() {
            return Err(Error::Limit);
        }
        Ok(())
    }
}
impl Game {
    pub(in crate::adventure) fn restock(&mut self, b: &Book) -> Result<(), Error> {
        let inv = &mut self.inventory;
        inv.account.sold_out.clear();
        inv.account.consignments.clear();
        // Sample two different routes. Keep their rolls independent of both
        // exploration loot and the next board's stream.
        for entry in self.board.entries.iter().rev().take(2) {
            let spec = &entry.spec;
            let mut rng = Stream::new(spec.seed ^ 0x51be_f876);
            if let Some((mut stack, price)) = b.forge.consignment(b, spec, &self.hero, &mut rng) {
                stack.key = TONIC_KEY | inv.allocate()?;
                inv.account.consignments.push((stack, price));
            }
        }
        Ok(())
    }

    pub(super) fn trade(
        &mut self,
        b: &Book,
        kind: Trade,
        key: u32,
        count: u8,
        price: u16,
    ) -> Result<(), Error> {
        use Trade::*;
        if self.context != Context::Home || count == 0 {
            return Err(Error::Unavailable);
        }
        let market = &b.market;
        let inv = &mut self.inventory;
        let total = u64::from(count) * u64::from(price);
        let debit = |gold: u64| gold.checked_sub(total).ok_or(Error::Exhausted);
        let fresh = |item: String| Stack {
            unique: None,
            roll: None,
            key: 0,
            item,
            count,
            room: None,
            found: false,
            worn: None,
        };
        let incoming = match kind {
            Favorite => {
                if price != 0
                    || count != 1
                    || !inv.stacks.iter().any(|s| s.key == key && s.room.is_none())
                {
                    return Err(Error::Unavailable);
                }
                if inv.account.favorites.contains(&key) {
                    inv.account.favorites.retain(|v| *v != key)
                } else {
                    inv.account.favorites.push(key)
                }
                return Ok(());
            }
            Expand => {
                if key != 0 || count != 1 || inv.account.upgrade(market) != Some(price) {
                    return Err(Error::Unavailable);
                }
                self.gold = debit(self.gold)?;
                inv.account.upgrades += 1;
                return Ok(());
            }
            Buy if key >= TONIC_KEY => {
                let rows = &mut inv.account.consignments;
                let n = rows
                    .iter()
                    .position(|(s, unit)| s.key == key && *unit == price && count == 1)
                    .ok_or(Error::Unavailable)?;
                self.gold = debit(self.gold)?;
                let (mut stack, _) = rows.remove(n);
                stack.key &= !TONIC_KEY;
                stack
            }
            Buy => {
                let l = market
                    .listings
                    .get(key as usize)
                    .ok_or(Error::Unavailable)?;
                if !inv.account.stock(l)
                    || inv.account.price(l, &b.market) != price
                    || count > b.good(&l.item)?.stack.max(1)
                {
                    return Err(Error::Unavailable);
                }
                if l.stock == Stock::Special {
                    if count != 1 {
                        return Err(Error::Unavailable);
                    }
                    inv.account.sold_out.push(l.item.clone())
                }
                self.gold = debit(self.gold)?;
                fresh(l.item.clone())
            }
            Sell | Deposit => {
                let mut s = if key >= TONIC_KEY {
                    let t = b
                        .tonics
                        .get((key - TONIC_KEY) as usize)
                        .ok_or(Error::Unavailable)?;
                    for _ in 0..count {
                        let n = self
                            .pack
                            .iter()
                            .position(|id| id == &t.id)
                            .ok_or(Error::Unavailable)?;
                        self.pack.remove(n);
                    }
                    fresh(t.id.clone())
                } else {
                    inv.remove_for_exchange(key, count)?
                };
                if kind == Deposit {
                    if price != 0 {
                        return Err(Error::Unavailable);
                    }
                    return inv.store(b, s);
                }
                if s.sale(market) != Some(price) {
                    return Err(Error::Unavailable);
                }
                self.gold = self.gold.checked_add(total).ok_or(Error::Limit)?;
                if s.key == 0 {
                    s.key = inv.allocate()?;
                }
                inv.account.sales.insert(0, (s, price));
                inv.account.sales.truncate(10);
                return Ok(());
            }
            Buyback => {
                let n = inv
                    .account
                    .sales
                    .iter()
                    .position(|(s, p)| s.key == key && *p == price && s.count >= count)
                    .ok_or(Error::Unavailable)?;
                self.gold = debit(self.gold)?;
                if inv.account.sales[n].0.count == count {
                    inv.account.sales.remove(n).0
                } else {
                    inv.account.sales[n].0.count -= count;
                    fresh(inv.account.sales[n].0.item.clone())
                }
            }
            Withdraw => {
                if price != 0 {
                    return Err(Error::Unavailable);
                }
                split(&mut inv.account.storage, key, count)?
            }
        };
        if b.tonics.iter().any(|t| t.id == incoming.item) {
            self.pack
                .extend(std::iter::repeat_n(incoming.item, usize::from(count)));
        } else {
            inv.insert(b, incoming)?;
        }
        if self.load(b)? > self.capacity() {
            return Err(Error::Limit);
        }
        Ok(())
    }
}
