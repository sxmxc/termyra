//! Resolve once at discovery. Owned effects never look up a modifier in a newer book.
use super::*;
use crate::content::Definitions;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Forge {
    pub bane_damage: u8,
    value_per_effect: u8,
    pub modifier_strength: u8,
    pub(super) pools: Pools,
    tuning: Quality,
    pub materials: Vec<Material>,
    pub modifiers: Vec<Affix>,
    pub relics: Vec<Relic>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Pools {
    pub uncommon: u8,
    pub rare: u8,
    pub threat: u8,
    pub source: u8,
    pub advanced_tier: u8,
    pub advanced_one_in: u8,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Quality {
    patrol: u8,
    cache: u8,
    assignment: u8,
    keeper: u8,
    threat: u8,
    thresholds: [u8; 4],
    unique: u8,
    relevance: u8,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub name: String,
    families: Vec<String>,
    pub bases: Vec<String>,
    pub weight: i8,
    pub value: u8,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Affix {
    pub name: String,
    pub slots: Vec<Slot>,
    #[serde(default)]
    pub bases: Vec<String>,
    weight: u8,
    suffix: bool,
    pub effect: Effect,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relic {
    pub name: String,
    pub base: String,
    pub family: String,
    pub effects: Vec<Effect>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Edge,
    Spell,
    Guard,
    Frail,
    Heavy,
    Skill(String),
    Hunt(String),
    On(Trigger, u8),
    Class(String, Trigger, u8),
    Path(String, Trigger, u8),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workmanship {
    pub quality: String,
    name: String,
    origin: String,
    weight: u8,
    premium: u16,
    effects: Vec<(Effect, u8)>,
}
impl Effect {
    fn trigger(&self) -> Option<(Trigger, u8)> {
        match self {
            Self::On(t, n) | Self::Class(_, t, n) | Self::Path(_, t, n) => Some((*t, *n)),
            _ => None,
        }
    }
    fn inactive(&self, h: &Hero, b: &Book) -> Option<String> {
        let (trigger, _) = self.trigger()?;
        match self {
            Self::Class(id, ..) if *id != h.class => return Some(format!("needs {id}")),
            Self::Path(id, ..) if Some(id) != h.path.as_ref() => {
                return Some(format!("needs {id}"));
            }
            _ => {}
        }
        if trigger == Trigger::Disrupt
            && !b
                .classes
                .iter()
                .find(|c| c.id == h.class)?
                .skills
                .iter()
                .filter(|s| {
                    s.unlock.unwrap_or(1) <= h.level && (s.path.is_none() || s.path == h.path)
                })
                .any(|s| {
                    s.effective(h).is_ok_and(|s| {
                        s.aim == Aim::One && s.effect == crate::combat::Effect::Interrupt
                    })
                })
        {
            return Some("needs single-foe interrupt".into());
        }
        None
    }
}
impl Workmanship {
    pub fn triggers(&self) -> impl Iterator<Item = (Trigger, u8)> + '_ {
        self.effects.iter().filter_map(|(e, _)| e.trigger())
    }
    pub fn details(&self, d: &Good, h: &Hero, b: &Book) -> String {
        let mut parts = vec![format!("{} / {}", d.name, self.origin)];
        for (effect, n) in &self.effects {
            parts.push(match effect {
                Effect::On(t, v) | Effect::Class(_, t, v) | Effect::Path(_, t, v) => {
                    let state = effect.inactive(h, b).map_or_else(
                        || match effect {
                            Effect::Class(id, ..) | Effect::Path(id, ..) => {
                                format!("Active ({id})")
                            }
                            _ => "Active".into(),
                        },
                        |why| format!("Inactive ({why})"),
                    );
                    let benefit = match t {
                        Trigger::BreakMark => format!("Single hit consumes Mark: +{v} damage"),
                        Trigger::Brace => format!("Defend: Ward {v} on self"),
                        Trigger::Rescue => format!("Heal ally: Ward {v} on them"),
                        Trigger::Disrupt => format!("Single interrupt: +{v} point to wearer"),
                    };
                    format!("{state} · {benefit}")
                }
                Effect::Edge => format!("+{n} weapon"),
                Effect::Spell => format!("+{n} magic"),
                Effect::Guard => format!("+{n} AC"),
                Effect::Frail => format!("-{n} AC"),
                Effect::Heavy => format!("-{n} magic"),
                Effect::Skill(s) => format!("+{n} {}", s.replace('_', " ")),
                Effect::Hunt(s) => format!(
                    "+{n} weapon vs {}",
                    b.enemies
                        .iter()
                        .find(|e| e.id == *s)
                        .map_or(s.as_str(), |e| &e.name)
                ),
            })
        }
        if self.triggers().next().is_some() {
            parts.push("Once/action, strongest only".into());
        }
        parts.join(" / ")
    }
}
impl Stack {
    pub fn title(&self, d: &Good) -> String {
        self.roll
            .as_ref()
            .map_or_else(|| d.name.clone(), |r| r.name.clone())
    }
    pub fn weight(&self, b: &Book) -> Result<u8, Error> {
        Ok(self
            .roll
            .as_ref()
            .map_or(b.good(&self.item)?.weight, |r| r.weight))
    }
    pub fn sale(&self, m: &Market) -> Option<u16> {
        if self.unique.is_some() {
            return None;
        }
        m.sale(&self.item)?
            .checked_add(self.roll.as_ref().map_or(0, |r| r.premium))
    }
    pub fn skill_bonus(&self, id: &str) -> u8 {
        self.roll
            .iter()
            .flat_map(|r| &r.effects)
            .find_map(|(e, n)| match e {
                Effect::Skill(s) if s == id => Some(*n),
                _ => None,
            })
            .unwrap_or(0)
    }
}
#[derive(Default)]
pub(super) struct Bonuses {
    triggers: Vec<(Trigger, u8)>,
    edge: u8,
    spell: u8,
    guard: u8,
    frail: i16,
    heavy: i16,
    skills: BTreeMap<String, u8>,
    hunt: BTreeSet<String>,
}
impl Bonuses {
    pub(super) fn add(&mut self, s: &Stack, h: &Hero, b: &Book) {
        for (effect, n) in s.roll.iter().flat_map(|r| &r.effects) {
            match effect {
                Effect::On(t, n) | Effect::Class(_, t, n) | Effect::Path(_, t, n) => {
                    if effect.inactive(h, b).is_none() {
                        self.triggers.push((*t, *n))
                    }
                }
                Effect::Edge => self.edge = self.edge.max(*n),
                Effect::Spell => self.spell = self.spell.max(*n),
                Effect::Guard => self.guard = self.guard.max(*n),
                Effect::Frail => self.frail += i16::from(*n),
                Effect::Heavy => self.heavy += i16::from(*n),
                Effect::Skill(k) => {
                    let v = self.skills.entry(k.clone()).or_default();
                    *v = (*v).max(*n);
                }
                Effect::Hunt(k) => {
                    self.hunt.insert(k.clone());
                }
            }
        }
    }
    pub(super) fn apply(self, h: &mut Hero) {
        h.triggers = self.triggers;
        h.ac += i16::from(self.guard) - self.frail;
        h.weapon_modifier += i16::from(self.edge);
        h.ability_modifier += i16::from(self.spell) - self.heavy;
        for (k, n) in self.skills {
            *h.skills.entry(k).or_default() += i16::from(n)
        }
        for k in self.hunt {
            if !h.bane.contains(&k) {
                h.bane.push(k)
            }
        }
    }
}
impl Forge {
    pub fn validate(&self, b: &Book, c: &Definitions) -> Result<(), String> {
        let p = &self.pools;
        if !(1..=5).contains(&self.bane_damage)
            || !(1..=3).contains(&self.modifier_strength)
            || self.value_per_effect > 10
            || p.uncommon >= p.rare
            || p.rare > 100
            || p.threat > 10
            || p.source > 20
            || p.advanced_tier > 5
            || p.advanced_one_in == 0
        {
            return Err("invalid treasure pools".into());
        }
        let q = &self.tuning;
        if [q.patrol, q.cache, q.assignment, q.keeper]
            .into_iter()
            .any(|v| v > 60)
            || q.threat > 10
            || !(1..=10).contains(&q.relevance)
            || !(1..=160).contains(&q.unique)
            || q.thresholds[0] == 0
            || q.thresholds[3] > 200
            || q.thresholds.windows(2).any(|w| w[0] >= w[1])
        {
            return Err("invalid quality tuning".into());
        }
        let mut names = BTreeSet::new();
        let mut valid = |s: &str| {
            !s.is_empty()
                && s.len() <= 24
                && s.chars().all(|v| v.is_ascii_alphabetic() || v == ' ')
                && names.insert(s.to_owned())
        };
        let family = |id: &str| b.families.iter().any(|f| f.id == id);
        let effect = |e: &Effect| match e {
            Effect::Class(_, t, n) | Effect::Path(_, t, n) => {
                (1..=if *t == Trigger::Disrupt { 1 } else { 4 }).contains(n)
                    && c.classes.iter().any(|class| match e {
                        Effect::Class(id, ..) => class.id == *id,
                        Effect::Path(id, ..) => class.specializations.contains(id),
                        _ => false,
                    })
            }
            Effect::On(Trigger::Disrupt, n) => *n == 1,
            Effect::On(_, n) => (1..=4).contains(n),
            Effect::Skill(s) => c.skills.iter().any(|k| k.id == *s),
            Effect::Hunt(s) => b.enemies.iter().any(|k| k.id == *s),
            _ => true,
        };
        for m in &self.materials {
            if !valid(&m.name)
                || m.weight.abs_diff(0) > 3
                || m.value > 10
                || m.families.is_empty()
                || m.families.iter().any(|s| !family(s))
                || m.bases.is_empty()
                || m.bases
                    .iter()
                    .any(|id| !b.good(id).is_ok_and(|d| d.slot.is_some() && d.stack <= 1))
            {
                return Err(format!("invalid material {}", m.name));
            }
        }
        for a in &self.modifiers {
            if !valid(&a.name)
                || a.slots.is_empty()
                || a.bases.iter().any(|id| {
                    !b.good(id)
                        .is_ok_and(|g| g.slot.is_some_and(|slot| a.slots.contains(&slot)))
                })
                || match &a.effect {
                    Effect::Class(..) | Effect::Path(..) => !c.classes.iter().any(|class| {
                        let eligible = match &a.effect {
                            Effect::Class(id, ..) => class.id == *id,
                            Effect::Path(id, ..) => class.specializations.contains(id),
                            _ => false,
                        };
                        eligible
                            && !a.bases.is_empty()
                            && a.bases.iter().all(|id| {
                                b.good(id).is_ok_and(|g| {
                                    g.requires
                                        .iter()
                                        .all(|p| class.equipment_proficiencies.contains(p))
                                })
                            })
                    }),
                    _ => false,
                }
                || a.weight == 0
                || !effect(&a.effect)
                || matches!(a.effect, Effect::Hunt(_) | Effect::Edge) && a.slots != [Slot::Main]
            {
                return Err(format!("invalid modifier {}", a.name));
            }
        }
        let mut pairs = BTreeSet::new();
        for u in &self.relics {
            let base = b
                .good(&u.base)
                .map_err(|_| format!("invalid relic base {}", u.base))?;
            let reachable = b.treasures.iter().any(|t| {
                t.id == u.family && t.rare.iter().chain(&t.advanced).any(|id| id == &u.base)
            });
            if !valid(&u.name)
                || !family(&u.family)
                || !reachable
                || !pairs.insert((&u.family, &u.base))
                || u.effects
                    .iter()
                    .any(|e| matches!(e,Effect::Hunt(k) if base.bane.contains(k)))
                || !(2..=4).contains(&u.effects.len())
                || u.effects.iter().filter(|e| e.trigger().is_some()).count() > 1
                || !u.effects.iter().all(effect)
                || u.effects
                    .iter()
                    .enumerate()
                    .any(|(i, e)| u.effects[..i].contains(e))
                || u.effects.contains(&Effect::Guard) && u.effects.contains(&Effect::Frail)
                || u.effects.contains(&Effect::Heavy) && u.effects.contains(&Effect::Spell)
                || !self
                    .materials
                    .iter()
                    .any(|m| m.bases.contains(&u.base) && m.families.contains(&u.family))
            {
                return Err(format!("invalid relic {}", u.name));
            }
        }
        for t in &b.treasures {
            for id in t
                .common
                .iter()
                .chain(&t.uncommon)
                .chain(&t.rare)
                .chain(&t.advanced)
            {
                if b.good(id).is_ok_and(|d| d.slot.is_some())
                    && !self
                        .materials
                        .iter()
                        .any(|m| m.bases.contains(id) && m.families.contains(&t.id))
                {
                    return Err(format!("no material for {} / {id}", t.id));
                }
            }
        }
        Ok(())
    }
    /// Bases eligible for a merchant roll from a given route. Unique effects
    /// are restricted to expedition rewards.
    pub fn consignment_bases<'a>(
        b: &'a Book,
        table: &'a Treasure,
    ) -> impl Iterator<Item = &'a Good> {
        table
            .uncommon
            .iter()
            .chain(&table.rare)
            .filter_map(|id| b.good(id).ok())
            .filter(|d| d.slot.is_some() && b.market.sale(&d.id).is_some())
    }

    pub(super) fn consignment(
        &self,
        b: &Book,
        spec: &Offer,
        hero: &Hero,
        rng: &mut Stream,
    ) -> Option<(Stack, u16)> {
        let table = b.treasures.iter().find(|t| t.id == spec.family)?;
        let bases: Vec<_> = Self::consignment_bases(b, table).collect();
        for _ in 0..12 {
            let d = *bases.get(rng.index(bases.len().max(1)))?;
            let Some(mut roll) = self.roll(d, spec, b, (1, false), hero, rng) else {
                continue;
            };
            if roll.effects.is_empty()
                || roll
                    .effects
                    .iter()
                    .any(|(e, _)| e.inactive(hero, b).is_some())
            {
                continue;
            }
            roll.origin = format!("{} · {}", b.market.name, spec.definition(b)?.title);
            let effects = roll.effects.len() as u16;
            let stack = Stack {
                key: 0,
                item: d.id.clone(),
                count: 1,
                room: None,
                worn: None,
                found: false,
                unique: None,
                roll: Some(roll),
            };
            let base = b.market.listings.iter().find(|l| l.item == d.id)?.price;
            let price = base
                .checked_add(12 * effects * effects)?
                .max(stack.sale(&b.market)?.checked_add(1)?);
            return Some((stack, price));
        }
        None
    }

    pub(super) fn roll(
        &self,
        d: &Good,
        spec: &Offer,
        book: &Book,
        (source, keeper): (usize, bool),
        hero: &Hero,
        rng: &mut Stream,
    ) -> Option<Box<Workmanship>> {
        let slot = d.slot?;
        let weight = |a: &Affix| {
            let relevant = source > 0
                && matches!(a.effect, Effect::Class(..) | Effect::Path(..))
                && a.effect.inactive(hero, book).is_none()
                || matches!(&a.effect,Effect::Skill(k) if spec.incident(book).is_some_and(|c| c.skill == *k))
                || matches!(&a.effect,Effect::Hunt(k) if Some(k.as_str()) == spec.boss(book));
            usize::from(a.weight)
                * if relevant {
                    usize::from(self.tuning.relevance)
                } else {
                    1
                }
        };
        let options: Vec<_> = self
            .materials
            .iter()
            .filter(|m| m.bases.contains(&d.id) && m.families.contains(&spec.family))
            .collect();
        let m = options.get(rng.index(options.len().max(1)))?;
        let site = match source {
            0 => "trail",
            1 if keeper => "keeper",
            1 => "patrol",
            32 => "bounty",
            _ => "cache",
        };
        let mut item = Workmanship {
            quality: "Common".into(),
            name: format!("{} {}", m.name, d.name),
            origin: format!(
                "{} · {}",
                if keeper {
                    book.enemies
                        .iter()
                        .find(|e| Some(e.id.as_str()) == spec.boss(book))?
                        .name
                        .clone()
                } else {
                    format!("{} {site}", spec.definition(book)?.title)
                },
                match spec.threat {
                    0 => "Low",
                    1 => "Standard",
                    2 => "Hard",
                    3 => "Deadly",
                    4 => "Dire",
                    _ => "Mythic",
                }
            ),
            weight: d.weight.saturating_add_signed(m.weight).max(1),
            premium: m.value.into(),
            effects: vec![],
        };
        let q = &self.tuning;
        let bonus = match source {
            _ if keeper => q.keeper,
            0 => 0,
            1 => q.patrol,
            32 => q.assignment,
            _ => q.cache,
        };
        let score =
            rng.index(100) + usize::from(spec.threat) * usize::from(q.threat) + usize::from(bonus);
        if (keeper || source >= 2)
            && score >= usize::from(q.unique)
            && let Some(u) = self
                .relics
                .iter()
                .find(|u| u.family == spec.family && u.base == d.id)
        {
            item.quality = "Unique".into();
            item.name.clone_from(&u.name);
            item.origin = format!("{} {}", m.name, item.origin);
            item.effects = u
                .effects
                .iter()
                .map(|e| {
                    (
                        e.clone(),
                        match e {
                            Effect::Skill(_) => 2,
                            Effect::Hunt(_) => self.bane_damage,
                            _ => self.modifier_strength,
                        },
                    )
                })
                .collect();
        } else {
            let count = q
                .thresholds
                .partition_point(|&cut| score >= usize::from(cut));
            let mut prefix = None;
            let mut suffix = None;
            for _ in 0..count {
                let pool: Vec<_> = self
                    .modifiers
                    .iter()
                    .filter(|a| {
                        a.slots.contains(&slot)
                            && (a.bases.is_empty() || a.bases.contains(&d.id))
                            && !item.effects.iter().any(|(e, _)| {
                                *e == a.effect
                                    || matches!(
                                        (e, &a.effect),
                                        (Effect::Guard, Effect::Frail)
                                            | (Effect::Frail, Effect::Guard)
                                            | (Effect::Heavy, Effect::Spell)
                                            | (Effect::Spell, Effect::Heavy)
                                    )
                            })
                            && match &a.effect {
                                Effect::On(..) | Effect::Class(..) | Effect::Path(..) => {
                                    count >= 2 && item.triggers().next().is_none()
                                }
                                Effect::Hunt(k) => !d.bane.contains(k),
                                Effect::Skill(k) => d.skill.as_ref() != Some(k),
                                Effect::Guard => d.defense == 0,
                                Effect::Edge => d.power == 0,
                                Effect::Spell => d.magic == 0,
                                _ => true,
                            }
                    })
                    .collect();
                let total = pool.iter().map(|a| weight(a)).sum();
                if total == 0 {
                    break;
                }
                let mut pick = rng.index(total);
                let a = pool.into_iter().find(|a| {
                    let w = weight(a);
                    if pick < w {
                        true
                    } else {
                        pick -= w;
                        false
                    }
                })?;
                let tier = match a.effect {
                    Effect::Skill(_) if spec.threat >= 2 => 1 + rng.index(2) as u8,
                    Effect::Skill(_) => 1,
                    Effect::Hunt(_) => self.bane_damage,
                    _ => self.modifier_strength,
                };
                item.effects.push((a.effect.clone(), tier));
                if a.suffix {
                    suffix.get_or_insert(&a.name);
                } else {
                    prefix.get_or_insert(&a.name);
                }
            }
            item.quality =
                ["Common", "Uncommon", "Rare", "Epic", "Legendary"][item.effects.len()].into();
            if item.effects.len() == 4 {
                // Legendary armor and tools can grant the family bane too.
                let boss = spec.boss(book)?;
                let bane = Effect::Hunt(boss.to_owned());
                if !d.bane.iter().any(|k| k == boss)
                    && !item.effects.iter().any(|(e, _)| *e == bane)
                {
                    item.effects.push((bane, self.bane_damage));
                }
            }
            if let Some(p) = prefix {
                item.name = format!("{p} {}", item.name)
            } else if let Some(s) = suffix
                && !item.name.contains(" of ")
            {
                item.name = format!("{} of {s}", item.name)
            }
        }
        item.premium += item.effects.len() as u16 * u16::from(self.value_per_effect);
        Some(Box::new(item))
    }
}
