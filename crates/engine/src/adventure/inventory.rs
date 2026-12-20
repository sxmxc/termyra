//! Owned stacks retain their provenance even when left in a visited room.
mod market;
use super::*;
use crate::{modifier, resolution::Die};
pub use market::*;
use std::collections::BTreeMap;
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
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Good {
    #[serde(default)]
    pub bane: Vec<String>,
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub description: String,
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
    pub common: Vec<String>,
    pub uncommon: Vec<String>,
    pub rare: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub advanced: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stack {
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
    pub origin: Background,
    #[serde(default)]
    pub(super) recent: Vec<String>,
    #[serde(default)]
    pub account: Store,
    pub stacks: Vec<Stack>,
    next: u32,
    training: Vec<String>,
    legacy_scores: Option<[u8; 6]>,
    pub(super) skills: BTreeMap<String, i16>,
    pub opened: Vec<(usize, u8)>,
    pub receipt: Option<Receipt>,
    #[serde(default)]
    pub journal: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub previous: Vec<Receipt>,
    /// Favors recognized by each local community, independent of the keeper.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub favors: BTreeMap<String, u32>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub trail: Vec<usize>,
    #[serde(default)]
    pub spent: u32,
    #[serde(default)]
    pub abandoned: bool,
    #[serde(default)]
    pub xp: u32,
    pub lost: bool,
    pub gold: u32,
    pub bounty: u16,
    pub keys: Vec<Key>,
    pub finds: Vec<Stack>,
}
impl Book {
    pub fn good(&self, id: &str) -> Result<&Good, Error> {
        self.goods
            .iter()
            .find(|g| g.id == id)
            .ok_or(Error::InvalidDefinition)
    }
}
impl Inventory {
    /// Training alone qualifies an assistant, regardless of equipment or path.
    pub fn trained(&self, skill: &str) -> bool {
        self.skills.get(skill).is_some_and(|n| *n > 0)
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
    pub fn starting(
        b: &Book,
        owned: &[String],
        actor: &crate::creation::Actor,
        legacy: bool,
        proficiency: i16,
    ) -> Result<Self, Error> {
        let mut inv = Inventory {
            training: actor.equipment_proficiencies.clone(),
            legacy_scores: legacy.then_some(actor.attributes),
            skills: actor
                .training
                .iter()
                .map(|t| (t.skill.clone(), i16::from(t.rank.bonus() / 2) * proficiency))
                .collect(),
            ..Default::default()
        };
        for id in owned {
            let d = b.good(id)?;
            let worn = d.slot.filter(|slot| inv.worn(*slot).is_none());
            inv.insert(
                b,
                Stack {
                    roll: None,
                    item: id.clone(),
                    key: 0,
                    count: 1,
                    worn,
                    room: None,
                    found: false,
                },
            )?;
        }
        Ok(inv)
    }

    pub fn worn(&self, slot: Slot) -> Option<&Stack> {
        self.stacks.iter().find(|s| s.worn == Some(slot))
    }
    fn insert(&mut self, b: &Book, mut s: Stack) -> Result<(), Error> {
        let limit = b.good(&s.item)?.stack.max(1);
        if limit > 1 {
            for other in self
                .stacks
                .iter_mut()
                .filter(|x| x.item == s.item && x.room == s.room && x.found == s.found)
            {
                let n = s.count.min(
                    limit
                        .checked_sub(other.count)
                        .ok_or(Error::InvalidDefinition)?,
                );
                other.count += n;
                s.count -= n;
                if s.count == 0 {
                    return Ok(());
                }
            }
        }
        if s.key == 0 {
            s.key = self.allocate()?;
        }
        self.stacks.push(s);
        Ok(())
    }
    fn allocate(&mut self) -> Result<u32, Error> {
        self.next = self.next.checked_add(1).ok_or(Error::Limit)?;
        if self.next >= TONIC_KEY {
            return Err(Error::Limit);
        }
        Ok(self.next)
    }
    fn equip(&mut self, b: &Book, key: u32, second: bool) -> Result<(), Error> {
        let s = self
            .stacks
            .iter()
            .find(|s| s.key == key && s.room.is_none())
            .ok_or(Error::Unavailable)?;
        let d = b.good(&s.item)?;
        let mut slot = d.slot.ok_or(Error::Unavailable)?;
        if second {
            if slot != Slot::Ring {
                return Err(Error::Unavailable);
            }
            slot = Slot::Second
        }
        if s.worn == Some(slot) || !d.requires.iter().all(|p| self.training.contains(p)) {
            return Err(Error::Unavailable);
        }
        if slot == Slot::Off
            && let Some(main) = self.worn(Slot::Main)
            && b.good(&main.item)?.two
        {
            return Err(Error::Unavailable);
        }
        for x in &mut self.stacks {
            if x.key == key {
                x.worn = Some(slot)
            } else if x.worn == Some(slot) || (d.two && x.worn == Some(Slot::Off)) {
                x.worn = None
            }
        }
        Ok(())
    }
    pub fn apply(&self, b: &Book, h: &mut Hero) -> Result<(), Error> {
        let c = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::InvalidDefinition)?;
        if h.attributes == [0; 6] {
            h.attributes = self.legacy_scores.ok_or(Error::InvalidDefinition)?;
        }
        h.skills.clone_from(&self.skills);
        let dex = modifier(h.dexterity);
        h.ac = 10 + dex;
        h.ranged = false;
        h.weapon = Die::D4;
        h.weapon_modifier = modifier(h.attributes[0]);
        h.element = None;
        h.bane.clear();
        h.ability_modifier = modifier(h.attributes[c.attribute as usize]);
        let mut defense = 0;
        let mut bonuses = Bonuses::default();
        for s in self.stacks.iter().filter(|x| x.worn.is_some()) {
            let d = b.good(&s.item)?;
            bonuses.add(s);
            if let Some(g) = b.gear.iter().find(|x| x.id == s.item) {
                match g.effect {
                    Equipment::Weapon { style, die } => {
                        h.ranged = matches!(style, Weapon::Ranged);
                        h.weapon = die;
                        h.bane.clone_from(&d.bane);
                        h.element = g.element;
                        h.weapon_modifier =
                            modifier(h.attributes[style.attribute(h.attributes) as usize]) + d.power
                    }
                    Equipment::Shield(n) => defense += n,
                    Equipment::Light(n) | Equipment::Medium(n) | Equipment::Heavy(n) => {
                        h.ac = n + g.effect.armor_dex(dex)
                    }
                }
            }
            defense += d.defense;
            h.ability_modifier += d.magic;
        }
        for (skill, n) in self.base_skills(b)? {
            *h.skills.entry(skill).or_default() += i16::from(n);
        }
        h.ac += defense;
        bonuses.apply(h);
        if let Some(p) = &b.progression {
            p.apply_features(h)?;
        }
        Ok(())
    }
}
/// Tonic stacks use a disjoint key space. Their canonical storage is the
/// combat pack with secured units before the expedition boundary.
pub const TONIC_KEY: u32 = 1 << 31;
impl Game {
    pub fn initialize_inventory(
        &mut self,
        b: &Book,
        owned: &[String],
        actor: &crate::creation::Actor,
    ) -> Result<(), Error> {
        if let Some(inv) = &mut self.inventory {
            if self.hero.attributes == [0; 6] {
                inv.legacy_scores.get_or_insert(actor.attributes);
            }
            return Ok(());
        }
        let inv = Inventory::starting(
            b,
            owned,
            actor,
            self.hero.attributes == [0; 6],
            self.hero.proficiency,
        )?;
        if self.release >= 4 {
            inv.apply(b, &mut self.hero)?;
        }
        self.inventory = Some(inv);
        Ok(())
    }
    pub fn secured(&self) -> usize {
        match &self.context {
            Context::Dungeon(r) => r.packed_at_home,
            _ => self.pack.len(),
        }
    }
    pub fn load(&self, b: &Book) -> Result<u16, Error> {
        self.inventory
            .iter()
            .flat_map(|i| &i.stacks)
            .filter(|s| s.room.is_none())
            .try_fold(self.pack.len() as u16, |n, s| {
                n.checked_add(u16::from(s.weight(b)?) * u16::from(s.count))
                    .ok_or(Error::Limit)
            })
    }
    pub fn capacity(&self) -> u16 {
        self.inventory.as_ref().map_or(0, |i| i.origin.capacity())
            + 20
            + 2 * u16::from(if self.hero.attributes == [0; 6] {
                self.inventory
                    .as_ref()
                    .and_then(|i| i.legacy_scores)
                    .unwrap_or_default()[0]
            } else {
                self.hero.attributes[0]
            })
    }
    /// Preview an external item without aliasing any carried instance key.
    pub fn fitting(&self, b: &Book, item: &Stack, second: bool) -> Result<Hero, Error> {
        let mut inv = self.inventory.clone().ok_or(Error::Unavailable)?;
        let mut h = self.hero.clone();
        inv.stacks.push(Stack {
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
        let mut inv = self.inventory.clone().ok_or(Error::Unavailable)?;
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
            InventoryAction::Equip(k, r) => i.equip(b, k, r)?,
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
    pub(super) fn collect_all(&mut self, b: &Book) -> Result<(u16, bool), Error> {
        let (Some(i), Context::Dungeon(r)) = (&self.inventory, &self.context) else {
            return Ok((0, false));
        };
        if r.encounter.is_some() || r.battle.is_some() {
            return Err(Error::Unavailable);
        }
        let loose: Vec<_> = i
            .stacks
            .iter()
            .filter(|s| s.room == Some(r.position))
            .cloned()
            .collect();
        let mut units = 0;
        let mut remaining = false;
        for s in loose {
            let n = (self.capacity().saturating_sub(self.load(b)?) / u16::from(s.weight(b)?))
                .min(u16::from(s.count)) as u8;
            remaining |= n < s.count;
            if n > 0 {
                self.manage(b, InventoryAction::Collect(s.key, n))?;
                units += u16::from(n)
            }
        }
        Ok((units, remaining))
    }
    pub(super) fn combat_drink(&self, c: Command) -> Result<Command, Error> {
        if let Command::Inventory(InventoryAction::Drink(n)) = c
            && let Context::Dungeon(r) = &self.context
            && let Some(e) = &r.encounter
        {
            return Ok(Command::Decide(Decision {
                encounter: e.room,
                skill: Skill::Drink(n),
                targets: [0, 0],
            }));
        }
        Ok(c)
    }
    pub(super) fn manage(&mut self, b: &Book, op: InventoryAction) -> Result<(Event, u64), Error> {
        use InventoryAction::*;
        let i = self.inventory.as_mut().ok_or(Error::Unavailable)?;
        if matches!(&self.context, Context::Fallen)
            || matches!(&self.context,Context::Dungeon(r) if r.encounter.is_some()||r.battle.is_some())
        {
            return Err(Error::Unavailable);
        }
        match op {
            Outfit(id, key, slot) => self.outfit(b, id, key, slot)?,
            Trade(kind, key, count, price) => self.trade(b, kind, key, count, price)?,
            Equip(..) | Remove(_) => Self::change(i, b, &mut self.hero, op)?,
            Drink(n) => {
                let t = b.tonics.get(n as usize).ok_or(Error::Unavailable)?;
                let p = self
                    .pack
                    .iter()
                    .rposition(|id| *id == t.id)
                    .ok_or(Error::Unavailable)?;

                self.pack.remove(p);
                if let Context::Dungeon(r) = &mut self.context
                    && p < r.packed_at_home
                {
                    r.packed_at_home -= 1
                }
                return Ok((self.consume(b, t)?, 60));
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
                if !take && k >= TONIC_KEY {
                    let t = b
                        .tonics
                        .get((k - TONIC_KEY) as usize)
                        .ok_or(Error::Unavailable)?;
                    for _ in 0..n {
                        let p = self
                            .pack
                            .iter()
                            .rposition(|id| *id == t.id)
                            .ok_or(Error::Unavailable)?;
                        let found = p >= r.packed_at_home;
                        if !found {
                            r.packed_at_home -= 1
                        }
                        self.pack.remove(p);
                        i.insert(
                            b,
                            Stack {
                                roll: None,
                                key: 0,
                                item: t.id.clone(),
                                count: 1,
                                worn: None,
                                room: Some(r.position),
                                found,
                            },
                        )?;
                    }
                } else {
                    let idx = i
                        .stacks
                        .iter()
                        .position(|s| {
                            s.key == k
                                && s.room == take.then_some(r.position)
                                && s.worn.is_none()
                                && s.count >= n
                        })
                        .ok_or(Error::Unavailable)?;
                    let mut s = i.stacks.remove(idx);
                    if n < s.count {
                        let mut rest = s.clone();
                        rest.count -= n;
                        i.stacks.insert(idx, rest);
                        s.key = 0;
                        s.count = n
                    }
                    s.room = (!take).then_some(r.position);
                    if take && b.tonics.iter().any(|t| t.id == s.item) {
                        for _ in 0..n {
                            if s.found {
                                self.pack.push(s.item.clone())
                            } else {
                                self.pack.insert(r.packed_at_home, s.item.clone());
                                r.packed_at_home += 1
                            }
                        }
                    } else {
                        i.insert(b, s)?
                    }
                }
                if take && self.load(b)? > self.capacity() {
                    return Err(Error::Limit);
                }
            }
        }
        if matches!(op, Drop(..) | Collect(..) | Trade(..)) {
            self.inventory
                .as_ref()
                .ok_or(Error::Unavailable)?
                .apply(b, &mut self.hero)?;
        }
        Ok((Event::Inventory(op), 0))
    }
    pub(super) fn after_inventory(
        &mut self,
        prior: &Game,
        b: &Book,
        c: Command,
    ) -> Result<(), Error> {
        let Some(inv) = &mut self.inventory else {
            return Ok(());
        };
        if matches!(c, Command::Depart(_)) {
            if let Some(last) = inv.receipt.take()
                && !last.summary.is_empty()
            {
                inv.journal.insert(0, last.summary.clone());
                inv.previous.insert(0, last);
                inv.previous.truncate(8);
                inv.journal.truncate(8);
            }
            inv.opened.clear()
        }
        let Context::Dungeon(old) = &prior.context else {
            return Ok(());
        };
        let Context::Dungeon(r) = &mut self.context else {
            let lost = !matches!(c, Command::Extract);
            let mut finds: Vec<_> = inv
                .stacks
                .iter()
                .filter(|s| s.found && s.room.is_none())
                .cloned()
                .collect();
            for id in prior.pack.iter().skip(old.packed_at_home) {
                finds.push(Stack {
                    roll: None,
                    key: 0,
                    item: id.clone(),
                    found: true,
                    count: 1,
                    worn: None,
                    room: None,
                })
            }
            if !lost && old.complete() {
                inv.account.sold_out.clear();
            }
            let abandoned = matches!(c, Command::Abandon);
            let result = if abandoned {
                "Abandoned"
            } else if lost {
                "Defeat"
            } else if old.complete() {
                "Complete"
            } else {
                "Withdrew"
            };
            let xp = if lost { old.earned } else { old.return_xp(b)? };
            let mut summary = format!(
                "{} / {result} / +{xp} XP / {}{} g / rooms {}, fights {}, discoveries {}, doses {} / stacks {} {}",
                old.spec.name,
                if lost { "lost " } else { "+" },
                old.gold
                    + if old.complete() && !lost {
                        u32::from(old.spec.bounty)
                    } else {
                        0
                    },
                old.trail.len(),
                old.battles,
                old.credited.len(),
                old.used,
                finds.len(),
                if lost { "lost" } else { "secured" }
            );
            if !lost && let Some(route @ (Route::Patrol | Route::Survey)) = old.route() {
                summary.push_str(&format!(" / {}", route.label()));
            }
            if old.accord {
                summary.push_str(" / keeper spared");
            } else if old.boss_defeated {
                summary.push_str(" / keeper killed");
            }
            if let Some(f) = old.spec.definition(b)
                && let Some(relief) = &f.relief
            {
                if old.relief_failed(f) {
                    summary.push_str(" / aid failed");
                } else if old.helped(f) && old.complete() && !lost {
                    let standing = inv.favors.entry(f.id.clone()).or_default();
                    *standing = standing.checked_add(1).ok_or(Error::Limit)?;
                    summary.push_str(&format!(" / {} favor {}", relief.group, standing));
                }
            }
            let mut story = None;
            if let Some(field) = &old.field
                && let Some(case) = old.spec.case(b)
            {
                let note = field.note();
                story = Some(format!(
                    "{} / {}{}",
                    case.title,
                    match old.route() {
                        Some(Route::Job) =>
                            field.ending(b, &old.spec).ok_or(Error::InvalidDefinition)?,
                        Some(route) if !lost => format!(
                            "Bounty paid for {}. {} left undone.",
                            route.label(),
                            old.spec.task(b).ok_or(Error::InvalidDefinition)?
                        ),
                        _ => "Job unresolved.".into(),
                    },
                    if note.is_empty() {
                        String::new()
                    } else {
                        format!(" / {note}")
                    }
                ));
                if !lost
                    && old.route().is_some()
                    && field.ally()
                    && Director::new(b).referral(&old.spec)
                {
                    inv.account.referred = true;
                    self.board.refer(b, &old.spec.family, &case.id)?;
                    summary.push_str(" / referral");
                    if let Some(story) = &mut story {
                        story.push_str(if b.release.version >= 8 {
                            " / Ally refers you. Talk for proof, no keeper."
                        } else {
                            " / local lead, specials −1 g"
                        });
                    }
                }
            }
            inv.receipt = Some(Receipt {
                story,
                summary,
                abandoned,
                trail: old.trail.clone(),
                spent: old.used,
                xp,
                lost,
                gold: old.gold,
                bounty: if !lost && old.complete() {
                    old.spec.bounty
                } else {
                    0
                },
                keys: old.keys.clone(),
                finds,
            });
            inv.stacks
                .retain(|s| s.room.is_none() && !(lost && s.found));
            for s in &mut inv.stacks {
                s.found = false
            }
            if lost {
                inv.apply(b, &mut self.hero)?
            }
            return Ok(());
        };
        if r.battle.is_none()
            && r.encounter.is_none()
            && let Some(item) = r.rooms[r.position].tonic.take()
        {
            inv.insert(
                b,
                Stack {
                    roll: None,
                    key: 0,
                    item,
                    count: 1,
                    room: Some(r.position),
                    worn: None,
                    found: true,
                },
            )?;
        }
        let room = &r.rooms[r.position];
        let prize = matches!(c, Command::Interact(_, Verb::Resolve))
            && r.field.as_ref().is_some_and(|f| f.solved)
            && !old.field.as_ref().is_some_and(|f| f.solved);
        let source = match c {
            _ if prize => 32,
            Command::Walk(_) if !old.rooms[r.position].visited && room.enemy.is_none() => 0,
            Command::Decide(_) | Command::Fight(_)
                if old.rooms[r.position].enemy.is_some()
                    && room.enemy.is_none()
                    && old.position == r.position =>
            {
                1
            }
            Command::Interact(n, _)
                if room.objects.get(n as usize).is_some_and(|o| {
                    o.open
                        && !o.collected
                        && !inv.opened.contains(&(r.position, n))
                        && r.spec.definition(b).is_some_and(|f| {
                            f.objects.iter().any(|d| {
                                d.id == o.id
                                    && matches!(d.kind, Kind::Chest | Kind::Rubble | Kind::Clue)
                            })
                        })
                }) =>
            {
                inv.opened.push((r.position, n));
                2 + usize::from(n)
            }
            _ => return Ok(()),
        };
        let Some(table) = b.treasures.iter().find(|t| t.id == r.spec.family) else {
            return Ok(());
        };
        let mut rng =
            Stream::new(r.spec.seed ^ 0xeebda172 ^ (r.position as u64 * 256 + source as u64));
        let roll = rng.index(100) + usize::from(r.spec.threat) * 4 + source.min(2) * 8;
        let pool = if roll >= 95
            || source == 1 && old.rooms[r.position].enemy.as_deref() == Some(old.spec.boss(b))
        {
            if r.spec.threat >= 3 && !table.advanced.is_empty() && rng.index(2) == 0 {
                &table.advanced
            } else {
                &table.rare
            }
        } else if roll >= 60 {
            &table.uncommon
        } else {
            &table.common
        };
        let item = if prize {
            let pool: Vec<_> = table
                .common
                .iter()
                .chain(&table.uncommon)
                .chain(&table.rare)
                .filter(|id| b.good(id).is_ok_and(|d| d.slot.is_some()))
                .collect();
            pool.get(rng.index(pool.len().max(1)))
                .ok_or(Error::InvalidDefinition)?
                .to_string()
        } else {
            pool[rng.index(pool.len())].clone()
        };
        let count = b.good(&item)?.stack.clamp(1, 3);
        let roll = if b.release.version >= 7
            && let Some(forge) = &b.forge
        {
            forge.roll(
                b.good(&item)?,
                &r.spec,
                b,
                source,
                source == 1 && old.rooms[r.position].enemy.as_deref() == Some(old.spec.boss(b)),
                &mut rng,
            )
        } else {
            None
        };
        inv.insert(
            b,
            Stack {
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
        if self.context != Context::Home {
            return Err(Error::Unavailable);
        }
        let m = self
            .company
            .as_mut()
            .and_then(|t| t.members.iter_mut().find(|v| v.key() == member))
            .ok_or(Error::Unavailable)?;
        let pack = self.inventory.as_mut().ok_or(Error::Unavailable)?;
        if slot.is_some() && key < TONIC_KEY {
            let idx = pack
                .stacks
                .iter()
                .position(|s| {
                    s.key == key && s.worn.is_none() && !s.found && s.room.is_none() && s.count == 1
                })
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
                .extract_if(.., |s| s.key < TONIC_KEY && s.worn.is_none()),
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
        preview
            .inventory
            .as_mut()
            .ok_or(Error::Unavailable)?
            .stacks
            .push(Stack {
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
