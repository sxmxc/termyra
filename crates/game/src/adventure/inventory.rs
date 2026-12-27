//! Owned stacks retain their provenance even when left in a visited room.
mod market;
use super::*;
use crate::modifier;
pub use market::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) enum Find {
    Victory(usize),
    Feature(u8),
    Assignment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slot {
    Main,
    Off,
    Head,
    Body,
    Hands,
    Feet,
    Neck,
    Ring,
    Second,
    Back,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Timing {
    Quick,
    Main,
}

/// Using a carried unit consumes it if at least one effect applies.
/// Outside combat a conscious deployed member can receive the benefit.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemUse {
    pub combat: Option<Timing>,
    pub treats: Option<u8>,
    #[serde(default)]
    pub restore: u8,
    #[serde(default)]
    pub healing: u8,
}
impl ItemUse {
    pub fn cures(&self, h: &Hero) -> bool {
        h.hp > 0
            && self
                .treats
                .is_some_and(|id| h.health.condition.is_some_and(|c| c.0 == id))
    }
    pub fn description(&self, b: &Guide) -> String {
        let mut text = if self.healing > 0 {
            format!("Restores up to {} HP.", self.healing)
        } else {
            String::new()
        };
        if let Some(c) = self.treats.and_then(|id| b.condition(id)) {
            text.push_str(&format!(" Cures {} even at full HP.", c.name));
        }
        if self.restore > 0 {
            text.push_str(&format!(
                " Restores up to {} resource points.",
                self.restore
            ));
        }
        text.push_str(match self.combat {
            Some(Timing::Quick) => " Quick action in combat.",
            Some(Timing::Main) => " Main action in combat.",
            None => " Outside combat only.",
        });
        text.trim_start().to_owned()
    }
    pub fn outcome(&self, h: &Hero, c: &Discipline) -> TreatmentOutcome {
        if h.hp <= 0 {
            return TreatmentOutcome::default();
        }
        TreatmentOutcome {
            hp: self
                .healing
                .min(u8::try_from(h.max_hp.saturating_sub(h.hp)).unwrap_or(u8::MAX)),
            points: self.restore.min(h.capacity(c).saturating_sub(h.points)),
            cure: self.cures(h),
        }
    }
    pub fn usable(&self, h: &Hero, c: &Discipline) -> bool {
        self.outcome(h, c) != TreatmentOutcome::default()
    }
}
#[derive(Default, PartialEq, Eq)]
pub struct TreatmentOutcome {
    pub hp: u8,
    pub points: u8,
    pub cure: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Good {
    #[serde(default)]
    pub bane: Vec<String>,
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub usage: Option<ItemUse>,
    pub weight: u8,
    pub slot: Option<Slot>,
    #[serde(default)]
    pub two: bool,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub quality: String,
    #[serde(default)]
    pub stack: u8,
    #[serde(default)]
    pub power: i16,
    #[serde(default)]
    pub magic: i16,
    #[serde(default)]
    pub defense: i16,
    pub skill: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Treasure {
    pub id: String,
    /// Goods found in populated rooms, separate from victory spoils.
    #[serde(default)]
    pub stock: Vec<String>,
    pub common: Vec<String>,
    pub uncommon: Vec<String>,
    pub rare: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub advanced: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stack {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<Box<Workmanship>>,
    pub key: u32,
    pub item: String,
    pub count: u8,
    pub found: bool,
    pub worn: Option<Slot>,
    pub room: Option<usize>,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    #[serde(default)]
    pub account: Store,
    pub stacks: Vec<Stack>,
    next: u32,
}
impl Book {
    pub fn good(&self, id: &str) -> Result<&Good, Error> {
        self.goods
            .iter()
            .find(|g| g.id == id)
            .ok_or(Error::InvalidDefinition)
    }
}
// A recruit's personal equipment cannot alias loans in the same kit.
const PERSONAL: u32 = 1 << 31;
impl Stack {
    pub fn personal(&self) -> bool {
        self.key & PERSONAL != 0
    }
}
impl rpg::inventory::Stack for Stack {
    fn count(&self) -> u8 {
        self.count
    }
    fn set_count(&mut self, count: u8) {
        self.count = count
    }
    fn compatible(&self, other: &Self) -> bool {
        self.item == other.item
            && self.room == other.room
            && self.found == other.found
            && self.unique.is_none()
            && other.unique.is_none()
            && self.roll.is_none()
            && other.roll.is_none()
            && self.worn.is_none()
            && other.worn.is_none()
    }
}
impl Inventory {
    pub(super) fn bind(&mut self) {
        for s in &mut self.stacks {
            s.key |= PERSONAL;
        }
    }
    /// Issue one stack. Expedition finds and secured stock never share custody.
    pub fn grant(&mut self, b: &Book, id: &str, count: u8, found: bool) -> Result<(), Error> {
        self.insert(
            b,
            Stack {
                key: 0,
                item: id.to_owned(),
                count,
                found,
                room: None,
                unique: None,
                roll: None,
                worn: None,
            },
        )
    }
    /// Only carried, expendable units can be used. Reserve named deliveries.
    pub fn usable<'a>(
        &'a self,
        b: &'a Book,
    ) -> impl Iterator<Item = (&'a Stack, &'a Good, &'a ItemUse)> {
        self.stacks
            .iter()
            .filter(|s| s.room.is_none() && s.unique.is_none() && s.worn.is_none() && s.count > 0)
            .filter_map(|s| {
                let good = b.good(&s.item).ok()?;
                Some((s, good, good.usage.as_ref()?))
            })
    }
    pub(crate) fn expend(&mut self, b: &Book, key: u32) -> Result<String, Error> {
        if !self.usable(b).any(|(s, _, _)| s.key == key) {
            return Err(Error::Unavailable);
        }
        let unit = rpg::inventory::take(&mut self.stacks, |s| s.key == key, 1, |s| s.key = 0)
            .ok_or(Error::Unavailable)?;
        if unit.key != 0 {
            self.account.favorites.retain(|k| *k != key);
        }
        Ok(unit.item)
    }

    /// Populate guarded locations once, using the ordinary loose-item store.
    pub(super) fn stock_rooms(
        &mut self,
        b: &Book,
        offer: &Offer,
        rooms: &[RoomPlan],
    ) -> Result<(), Error> {
        let Some(table) = b
            .treasures
            .iter()
            .find(|t| t.id == offer.family && !t.stock.is_empty())
        else {
            return Ok(());
        };
        let mut rng = Stream::new(offer.seed ^ 0xa24f8f76);
        for (index, room) in rooms.iter().enumerate() {
            if room.gold > 0 && room.enemy.is_some() && rng.index(2) == 0 {
                self.insert(
                    b,
                    Stack {
                        item: table.stock[rng.index(table.stock.len())].clone(),
                        room: Some(index),
                        key: 0,
                        found: true,
                        count: 1,
                        worn: None,
                        unique: None,
                        roll: None,
                    },
                )?;
            }
        }
        Ok(())
    }

    /// Bonuses from base items. Duplicate carried tools never stack.
    pub fn base_skills(&self, b: &Book) -> Result<BTreeMap<String, u8>, Error> {
        let mut bonuses = BTreeMap::new();
        let mut tools = std::collections::BTreeSet::new();
        for s in self.stacks.iter().filter(|s| s.room.is_none()) {
            let d = b.good(&s.item)?;
            if let Some(k) = &d.skill
                && (s.worn.is_some() || d.slot.is_none() && tools.insert(k))
            {
                *bonuses.entry(k.clone()).or_default() += 1;
            }
        }
        Ok(bonuses)
    }
    /// Build the same starting loadout for roster inspection and first entry.
    pub fn starting(b: &Book, owned: &[String], hero: &Hero) -> Result<Self, Error> {
        let mut inv = Self::default();
        for id in owned {
            inv.grant(b, id, 1, false)?;
            if let Some(slot) = b.good(id)?.slot
                && inv.worn(slot).is_none()
            {
                match inv.equip(b, hero, inv.next, false) {
                    // An incompatible grant remains carried.
                    Ok(()) | Err(Error::Unavailable) => (),
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(inv)
    }

    pub fn worn(&self, slot: Slot) -> Option<&Stack> {
        self.stacks.iter().find(|s| s.worn == Some(slot))
    }
    pub(super) fn insert(&mut self, b: &Book, stack: Stack) -> Result<(), Error> {
        let limit = b.good(&stack.item)?.stack.max(1);
        let Some(mut s) = rpg::inventory::merge(&mut self.stacks, stack, limit)
            .map_err(|_| Error::InvalidDefinition)?
        else {
            return Ok(());
        };
        if s.key == 0 {
            s.key = self.allocate()?;
        }
        self.stacks.push(s);
        Ok(())
    }
    fn allocate(&mut self) -> Result<u32, Error> {
        self.next = self
            .next
            .checked_add(1)
            .filter(|v| *v < PERSONAL)
            .ok_or(Error::Limit)?;
        Ok(self.next)
    }
    fn equip(&mut self, b: &Book, h: &Hero, key: u32, second: bool) -> Result<(), Error> {
        let index = self
            .stacks
            .iter()
            .position(|s| s.key == key && s.room.is_none())
            .ok_or(Error::Unavailable)?;
        let d = b.good(&self.stacks[index].item)?;
        let slot = match (d.slot, second) {
            (Some(Slot::Ring), true) => Slot::Second,
            (Some(slot), false) => slot,
            _ => return Err(Error::Unavailable),
        };
        let allowed = slot != Slot::Off
            || !self
                .worn(Slot::Main)
                .map(|s| b.good(&s.item))
                .transpose()?
                .is_some_and(|d| d.two);
        rpg::inventory::equip(
            &mut self.stacks,
            index,
            slot,
            |s, _| allowed && s.worn != Some(slot) && h.permits(&d.requires),
            |s| s.worn == Some(slot) || (d.two && s.worn == Some(Slot::Off)),
            |s| &mut s.worn,
        )
        .then_some(())
        .ok_or(Error::Unavailable)
    }
    pub fn apply(&self, b: &Book, h: &mut Hero) -> Result<(), Error> {
        let c = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::InvalidDefinition)?;
        h.reset_skills();
        let worn = self.stacks.iter().filter(|x| x.worn.is_some());
        h.equip_base(
            worn.clone()
                .filter_map(|s| b.gear.iter().find(|g| g.id == s.item)),
        )?;
        h.bane.clear();
        h.magic = 0;
        h.ability_modifier = modifier(h.attributes[c.attribute as usize]);
        let mut bonuses = Bonuses::default();
        for s in worn {
            let d = b.good(&s.item)?;
            bonuses.add(s, h, b);
            if s.worn == Some(Slot::Main) {
                h.bane.clone_from(&d.bane);
                h.weapon_modifier += d.power;
            }
            h.ac += d.defense;
            h.magic += d.magic;
        }
        for (skill, n) in self.base_skills(b)? {
            *h.skills.entry(skill).or_default() += i16::from(n);
        }
        bonuses.apply(h);
        b.progression.apply_features(h)
    }
}
impl Game {
    /// Durable characters have a materialized kit, including when every slot
    /// is empty. Rebuild its effective values before trusting a saved actor.
    pub fn valid_loadouts(&self, book: &Book) -> bool {
        let matches = |kit: &Inventory, h: &Hero| {
            if crate::resolution::proficiency(h.level) != Some(h.proficiency)
                || h.dexterity != h.attributes[crate::Attribute::Dexterity as usize]
            {
                return false;
            }
            let mut rebuilt = h.clone();
            kit.apply(book, &mut rebuilt).is_ok() && rebuilt == *h
        };
        matches(&self.inventory, &self.hero)
            && self
                .company
                .iter()
                .flat_map(|t| t.members.iter().chain(&t.candidates))
                .all(|m| matches(&m.kit, &m.hero))
    }
    pub(super) fn valid_inventory(&self, b: &Book) -> bool {
        let run = match &self.context {
            Context::Dungeon(r) => Some(r),
            _ => None,
        };
        let mut keys = std::collections::BTreeSet::new();
        let valid = |s: &Stack| {
            b.good(&s.item).is_ok_and(|d| {
                (1..=d.stack.max(1)).contains(&s.count)
                    && s.unique.is_none_or(|_| s.count == 1 && d.usage.is_none())
                    && s.roll.as_ref().is_none_or(|roll| roll.valid(d))
            })
        };
        let mut owned =
            |s: &Stack| valid(s) && s.key > 0 && s.key <= self.inventory.next && keys.insert(s.key);
        let check_worn = |inv: &Inventory, h: &Hero| {
            inv.stacks.iter().all(|s| {
                s.worn.is_none_or(|slot| {
                    s.room.is_none()
                        && inv.worn(slot).is_some_and(|v| v.key == s.key)
                        && b.good(&s.item).is_ok_and(|d| {
                            (d.slot == Some(slot)
                                || slot == Slot::Second && d.slot == Some(Slot::Ring))
                                && h.permits(&d.requires)
                                && (!d.two || inv.worn(Slot::Off).is_none())
                        })
                })
            })
        };
        let account = &self.inventory.account;
        account.consignments.iter().all(|(s, _)| valid(s))
            && check_worn(&self.inventory, &self.hero)
            && self.inventory.stacks.iter().all(|s| {
                owned(s)
                    && (run.is_some() || !s.found)
                    && s.room
                        .is_none_or(|room| run.is_some_and(|r| room < r.rooms.len()))
            })
            && account
                .storage
                .iter()
                .chain(account.sales.iter().map(|(s, _)| s))
                .all(|s| owned(s) && s.room.is_none() && !s.found && s.worn.is_none())
            && self
                .company
                .iter()
                .flat_map(|t| t.members.iter().chain(&t.candidates))
                .all(|m| {
                    let mut personal = std::collections::BTreeSet::new();
                    check_worn(&m.kit, &m.hero)
                        && m.kit.stacks.iter().all(|s| {
                            s.room.is_none()
                                && if s.personal() {
                                    valid(s) && !s.found && personal.insert(s.key)
                                } else {
                                    s.worn.is_some() && (run.is_some() || !s.found) && owned(s)
                                }
                        })
                })
    }
    pub fn initialize_inventory(&mut self, b: &Book, owned: &[String]) -> Result<(), Error> {
        let inv = Inventory::starting(b, owned, &self.hero)?;
        inv.apply(b, &mut self.hero)?;
        self.inventory = inv;
        Ok(())
    }
    pub fn load(&self, b: &Book) -> Result<u16, Error> {
        self.inventory
            .stacks
            .iter()
            .filter(|s| s.room.is_none())
            .try_fold(0u16, |n, s| {
                n.checked_add(u16::from(s.weight(b)?) * u16::from(s.count))
                    .ok_or(Error::Limit)
            })
    }
    pub fn capacity(&self) -> u16 {
        self.hero.origin.capacity() + 20 + 2 * u16::from(self.hero.attributes[0])
    }
    /// Preview an external item without aliasing any carried instance key.
    pub fn fitting(&self, b: &Book, item: &Stack, second: bool) -> Result<Hero, Error> {
        let mut inv = self.inventory.clone();
        let mut h = self.hero.clone();
        inv.stacks.push(Stack {
            unique: None,
            roll: item.roll.clone(),
            key: 0,
            item: item.item.clone(),
            count: 1,
            worn: None,
            found: false,
            room: None,
        });
        Self::change(&mut inv, b, &mut h, InventoryAction::Equip(0, second))?;
        Ok(h)
    }
    pub fn comparison(&self, b: &Book, op: InventoryAction) -> Result<Hero, Error> {
        let mut inv = self.inventory.clone();
        if let InventoryAction::Equip(key, _) = op
            && let Some(s) = inv.stacks.iter_mut().find(|s| s.key == key)
        {
            s.room = None
        }
        let mut h = self.hero.clone();
        Self::change(&mut inv, b, &mut h, op)?;
        Ok(h)
    }
    fn change(i: &mut Inventory, b: &Book, h: &mut Hero, op: InventoryAction) -> Result<(), Error> {
        match op {
            InventoryAction::Equip(k, r) => i.equip(b, h, k, r)?,
            InventoryAction::Remove(k) => {
                i.stacks
                    .iter_mut()
                    .find(|s| s.key == k)
                    .and_then(|s| s.worn.take())
                    .ok_or(Error::Unavailable)?;
            }
            _ => return Err(Error::Unavailable),
        }
        i.apply(b, h)
    }
    pub(super) fn collect_all(&mut self, b: &Book) -> Result<(Vec<(String, u16)>, bool), Error> {
        let (i, Context::Dungeon(r)) = (&self.inventory, &self.context) else {
            return Ok((vec![], false));
        };
        if r.encounter.is_some() {
            return Err(Error::Unavailable);
        }
        let loose: Vec<_> = i
            .stacks
            .iter()
            .filter(|s| s.room == Some(r.position))
            .cloned()
            .collect();
        let mut items = std::collections::BTreeMap::new();
        let mut remaining = false;
        for s in loose {
            let n = self
                .capacity()
                .saturating_sub(self.load(b)?)
                .checked_div(u16::from(s.weight(b)?))
                .ok_or(Error::InvalidDefinition)?
                .min(u16::from(s.count)) as u8;
            remaining |= n < s.count;
            if n > 0 {
                self.manage(b, InventoryAction::Collect(s.key, n))?;
                *items.entry(s.title(b.good(&s.item)?)).or_insert(0u16) += u16::from(n);
            }
        }
        Ok((items.into_iter().collect(), remaining))
    }
    pub(super) fn combat_use(&self, c: Command) -> Command {
        if let Command::Inventory(InventoryAction::Use(n, None)) = c
            && let Context::Dungeon(r) = &self.context
            && let Some(e) = &r.encounter
        {
            return Command::Decide(Decision {
                encounter: e.room,
                skill: Skill::Use(n),
                targets: [0, 0],
            });
        }
        c
    }
    pub(super) fn manage(&mut self, b: &Book, op: InventoryAction) -> Result<(Event, u64), Error> {
        use InventoryAction::*;
        let i = &mut self.inventory;
        if matches!(&self.context, Context::Fallen)
            || matches!(&self.context,Context::Dungeon(r) if r.encounter.is_some())
        {
            return Err(Error::Unavailable);
        }
        match op {
            Outfit(id, key, slot) => self.outfit(b, id, key, slot)?,
            Trade(kind, key, count, price) => self.trade(b, kind, key, count, price)?,
            Equip(..) | Remove(_) => Self::change(i, b, &mut self.hero, op)?,
            Use(n, recipient) => {
                let hero = if let Some(id) = recipient {
                    let team = self.company.as_mut().ok_or(Error::Unavailable)?;
                    &mut team
                        .members
                        .iter_mut()
                        .find(|m| m.key() == id && team.company.active().contains(&m.id))
                        .ok_or(Error::Unavailable)?
                        .hero
                } else {
                    &mut self.hero
                };
                let item = i.expend(b, n)?;
                let t = b
                    .good(&item)?
                    .usage
                    .as_ref()
                    .ok_or(Error::InvalidDefinition)?;
                return Ok((Self::consume(hero, b, t)?, 60));
            }
            Drop(k, n) | Collect(k, n) => {
                let Context::Dungeon(r) = &mut self.context else {
                    return Err(Error::Unavailable);
                };
                if n == 0 {
                    return Err(Error::Unavailable);
                }
                let take = matches!(op, Collect(..));
                if !take && i.account.favorites.contains(&k) {
                    return Err(Error::Unavailable);
                }
                let mut s = rpg::inventory::take(
                    &mut i.stacks,
                    |s| {
                        s.key == k
                            && s.room == take.then_some(r.position)
                            && s.worn.is_none()
                            && (take
                                || !s
                                    .unique
                                    .is_some_and(|id| self.story.pending_delivery(b, id)))
                    },
                    n,
                    |s| s.key = 0,
                )
                .ok_or(Error::Unavailable)?;
                if take
                    && let Some(id) = s.unique
                    && let Some(discovery) = r
                        .spec
                        .adventure(b)
                        .and_then(|a| a.rooms.iter().find(|c| c.unique == Some(id)))
                        .and_then(|c| c.recovered)
                    && self.story.discoveries.insert(discovery)
                {
                    r.findings.push(b.discovery_text(discovery)?);
                }
                s.room = (!take).then_some(r.position);
                i.insert(b, s)?;
                if take && self.load(b)? > self.capacity() {
                    return Err(Error::Limit);
                }
            }
        }
        if matches!(op, Drop(..) | Collect(..) | Trade(..)) {
            self.inventory.apply(b, &mut self.hero)?;
        }
        Ok((Event::Inventory(op), 0))
    }
    pub(super) fn settle_possessions(&mut self, b: &Book, lost: bool) -> Result<Vec<Stack>, Error> {
        let inv = &mut self.inventory;
        let mut finds: Vec<_> = inv
            .stacks
            .iter()
            .filter(|s| s.found && s.room.is_none())
            .cloned()
            .collect();
        if let Some(team) = &mut self.company {
            for m in &mut team.members {
                if m.kit.stacks.iter().any(|s| s.found) {
                    finds.extend(m.kit.stacks.iter().filter(|s| s.found).cloned());
                    m.kit.stacks.retain(|s| !(lost && s.found));
                    for s in &mut m.kit.stacks {
                        s.found = false;
                    }
                    if lost {
                        m.kit.apply(b, &mut m.hero)?;
                    }
                }
            }
        }
        inv.stacks
            .retain(|s| s.room.is_none() && !(lost && s.found));
        for s in &mut inv.stacks {
            s.found = false
        }
        if lost {
            inv.apply(b, &mut self.hero)?;
        }
        Ok(finds)
    }

    pub(super) fn after_inventory(
        &mut self,
        prior: &Game,
        b: &Book,
        command: &Command,
        event: &mut Event,
    ) -> Result<(), Error> {
        let (Context::Dungeon(old), Context::Dungeon(r)) = (&prior.context, &mut self.context)
        else {
            return Ok(());
        };
        // One award decision for every route, including a later independent
        // alternative after a forced completion. Reopening cannot pay twice.
        let award = !r.prize_claimed && r.eligible_for_bonus();
        if award {
            r.prize_claimed = true;
            let bonus = if matches!(command,Command::Interact(n,v) if old.assisted(*n,*v)) {
                6u8
            } else {
                2
            };
            r.gold = r.gold.checked_add(u32::from(bonus)).ok_or(Error::Limit)?;
            if let Event::Interaction(out) = event {
                out.gold = out.gold.checked_add(bonus).ok_or(Error::Limit)?;
                out.followup.push("Bounty due on return.".into());
            }
        }
        let find = if let Command::Interact(n, _) = *command {
            let fresh = r.rooms[r.position]
                .objects
                .get(n as usize)
                .is_some_and(|o| {
                    o.open
                        && !o.collected()
                        && !r.opened.contains(&(r.position, n))
                        && r.spec
                            .definition(b)
                            .is_some_and(|f| f.objects.iter().any(|d| d.id == o.id && d.salvage))
                });
            if fresh {
                r.opened.push((r.position, n));
            }
            fresh.then_some(Find::Feature(n))
        } else {
            None
        };
        if award {
            self.place_treasure(b, Some(Find::Assignment))?;
        }
        self.place_treasure(b, find)
    }

    pub(super) fn place_treasure(&mut self, b: &Book, find: Option<Find>) -> Result<(), Error> {
        let Context::Dungeon(r) = &mut self.context else {
            return Err(Error::Unavailable);
        };
        let inv = &mut self.inventory;
        let Some(find) = find else {
            return Ok(());
        };
        let Some(spec) = r.spec.generated() else {
            return Ok(());
        };
        let Some(table) = b.treasures.iter().find(|t| t.id == spec.family) else {
            return Ok(());
        };
        // Identify a defeated group by its original home and lead, even
        // after it moved, lost its leader or resumed a suspended fight.
        let room = &r.rooms[r.position];
        let (source, origin, contested, elite) = match find {
            Find::Victory(i) => {
                let group = &r.groups[i];
                let elite = b
                    .enemies
                    .iter()
                    .any(|e| e.id == group.lead && e.rank == Rank::Elite);
                (1, group.home, elite, elite)
            }
            Find::Assignment => (32, r.position, false, false),
            Find::Feature(n) => (
                2 + usize::from(n),
                r.position,
                room.objects[usize::from(n)].requires.is_some() || room.lower,
                false,
            ),
        };
        let mut rng = Stream::new(spec.seed ^ 0xeebda172 ^ (origin as u64 * 256 + source as u64));
        let p = &b.forge.pools;
        let roll = rng.index(100)
            + usize::from(contested) * usize::from(p.source) * 2
            + usize::from(spec.threat) * usize::from(p.threat)
            + source.min(2) * usize::from(p.source);
        let pool = if roll >= usize::from(p.rare) {
            if spec.threat >= p.advanced_tier
                && !table.advanced.is_empty()
                && rng.index(usize::from(p.advanced_one_in)) == 0
            {
                &table.advanced
            } else {
                &table.rare
            }
        } else if roll >= usize::from(p.uncommon) {
            &table.uncommon
        } else {
            &table.common
        };
        let item = if matches!(find, Find::Assignment) {
            let pool: Vec<_> = table
                .common
                .iter()
                .chain(&table.uncommon)
                .chain(&table.rare)
                .filter(|id| b.good(id).is_ok_and(|d| d.slot.is_some()))
                .collect();
            let Some(&item) = rng.weighted(&pool, |_| 1) else {
                return Ok(());
            };
            item.clone()
        } else {
            pool[rng.index(pool.len())].clone()
        };
        let count = b.good(&item)?.stack.clamp(1, 3);
        let roll = b.forge.roll(
            b.good(&item)?,
            spec,
            b,
            Some((find, elite)),
            &self.hero,
            &mut rng,
        );
        inv.insert(
            b,
            Stack {
                unique: None,
                roll,
                key: 0,
                item,
                count,
                room: Some(r.position),
                worn: None,
                found: true,
            },
        )
    }
}

impl Game {
    /// Equipped loans keep their founder key. Displacing a loan puts it
    /// straight back in the founder's pack in the same transaction.
    fn outfit(&mut self, b: &Book, member: u64, key: u32, slot: Option<bool>) -> Result<(), Error> {
        if !self.can_outfit(member) {
            return Err(Error::Unavailable);
        }
        let m = self
            .company
            .as_mut()
            .and_then(|t| t.members.iter_mut().find(|v| v.key() == member))
            .ok_or(Error::Unavailable)?;
        let pack = &mut self.inventory;
        if slot.is_some() && key < PERSONAL {
            let idx = pack
                .stacks
                .iter()
                .position(|s| s.key == key && s.worn.is_none() && s.room.is_none() && s.count == 1)
                .ok_or(Error::Unavailable)?;
            m.kit.stacks.push(pack.stacks.remove(idx));
        }
        let change = slot.map_or(InventoryAction::Remove(key), |second| {
            InventoryAction::Equip(key, second)
        });
        Self::change(&mut m.kit, b, &mut m.hero, change)?;
        pack.stacks.extend(
            m.kit
                .stacks
                .extract_if(.., |s| !s.personal() && s.worn.is_none()),
        );
        if m.load(b)? > m.capacity() || self.load(b)? > self.capacity() {
            return Err(Error::Limit);
        }
        Ok(())
    }
    /// Preview buying one item into the founder pack and lending it. Key
    /// zero is reserved for comparisons and never enters a saved inventory.
    pub fn loan_fitting(
        &self,
        b: &Book,
        id: u64,
        item: &Stack,
        second: bool,
    ) -> Result<(Hero, u16), Error> {
        let mut preview = self.clone();
        preview.inventory.stacks.push(Stack {
            unique: None,
            roll: item.roll.clone(),
            key: 0,
            item: item.item.clone(),
            count: 1,
            worn: None,
            found: false,
            room: None,
        });
        preview.outfit(b, id, 0, Some(second))?;
        let m = preview
            .company
            .and_then(|t| t.members.into_iter().find(|m| m.key() == id))
            .ok_or(Error::Unavailable)?;
        let weight = m.load(b)?;
        Ok((m.hero, weight))
    }
    pub fn outfit_preview(
        &self,
        b: &Book,
        id: u64,
        key: u32,
        slot: Option<bool>,
    ) -> Result<(Hero, u16), Error> {
        let mut proposal = self.clone();
        proposal.outfit(b, id, key, slot)?;
        let m = proposal
            .company
            .as_ref()
            .and_then(|t| t.members.iter().find(|v| v.key() == id))
            .ok_or(Error::Unavailable)?;
        Ok((m.hero.clone(), m.load(b)?))
    }
}
impl Member {
    pub fn capacity(&self) -> u16 {
        20 + 2 * u16::from(self.hero.attributes[0])
    }
    pub fn load(&self, b: &Book) -> Result<u16, Error> {
        self.kit.stacks.iter().try_fold(0u16, |n, s| {
            n.checked_add(u16::from(s.weight(b)?) * u16::from(s.count))
                .ok_or(Error::Limit)
        })
    }
}

impl Inventory {
    pub(super) fn reclaim(&mut self, kit: Inventory) {
        for mut item in kit.stacks.into_iter().filter(|s| !s.personal()) {
            item.worn = None;
            self.stacks.push(item);
        }
    }
}

impl dialogue::Knowledge {
    // A retired source cannot be revisited to replace a delivery.
    pub(super) fn pending_delivery(&self, b: &Book, id: u32) -> bool {
        b.adventures
            .iter()
            .any(|a| self.finished.contains(&a.id) && a.rooms.iter().any(|r| r.unique == Some(id)))
            && b.options().any(|(script, option)| {
                dialogue::effects(option).any(|e| matches!(e, StoryEffect::Deliver(k) if *k == id))
                    && script
                        .symbols
                        .option_key(option.id)
                        .is_some_and(|key| !self.claims.contains(&script.receipt(key)))
            })
    }
}

impl Game {
    pub(super) fn owned_stacks(&self) -> impl Iterator<Item = &Stack> {
        self.inventory
            .stacks
            .iter()
            .chain(&self.inventory.account.storage)
            .chain(
                self.company
                    .iter()
                    .flat_map(|t| &t.members)
                    .flat_map(|m| &m.kit.stacks),
            )
    }
}
