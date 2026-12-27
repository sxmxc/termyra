//! Solo combat. Actor construction consumes resolved grants, never reissues them.
use crate::{
    Attribute,
    creation::{Actor, Grant},
    modifier,
    resolution::*,
};
use serde::{Deserialize, Serialize};
pub use tactics::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Discipline {
    pub growth: Vec<(u8, u8)>,
    #[serde(default)]
    pub rest_empty: bool,
    #[serde(default)]
    pub reset_after_battle: bool,
    pub gain: Option<ResourceGain>,
    #[serde(default)]
    pub menu: String,
    pub skills: Vec<CombatSkill>,
    pub id: String,
    pub hit_die: Die,
    pub saves: [Attribute; 2],
    pub resource: String,
    pub capacity: u8,
    pub attribute: Attribute,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Weapon {
    Melee,
    Finesse,
    Ranged,
}
impl Weapon {
    pub fn attribute(self, scores: [u8; 6]) -> Attribute {
        match self {
            Self::Melee => Attribute::Strength,
            Self::Ranged => Attribute::Dexterity,
            Self::Finesse if modifier(scores[1]) > modifier(scores[0]) => Attribute::Dexterity,
            Self::Finesse => Attribute::Strength,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gear {
    #[serde(default)]
    pub element: Option<Element>,
    pub id: String,
    pub effect: Equipment,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Equipment {
    Weapon { style: Weapon, die: Die },
    Light(i16),
    Medium(i16),
    Heavy(i16),
    Shield(i16),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reach {
    #[default]
    Front,
    Any,
}
/// Ordered substitutions for an ordinary attack, at most once per enemy.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reaction {
    pub when: Circumstance,
    pub intent: Intent,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Circumstance {
    AllyWounded,
    Vulnerable,
    Outnumbered,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enemy {
    #[serde(default)]
    pub reach: Reach,
    pub mend: Option<u8>,
    pub levels: [u8; 2],
    pub role: Role,
    pub rank: Rank,
    /// Hit points gained per level in tenths, independent of formation cost.
    pub hp_tenths: u8,
    pub company_divisor: Option<u8>,
    /// Optional lead cost below threat three and from threat three onward.
    pub escort_cost: Option<[u8; 2]>,
    #[serde(default)]
    pub reserve_wave: bool,
    pub variant: Option<Variant>,
    #[serde(default)]
    pub pattern: Vec<Intent>,
    #[serde(default)]
    pub reactions: Vec<Reaction>,
    #[serde(default)]
    pub allies: Vec<String>,
    #[serde(default)]
    pub summon: Option<String>,
    #[serde(default)]
    pub weak: Option<Element>,
    #[serde(default)]
    pub resist: Option<Element>,
    #[serde(default)]
    pub immune: Option<Element>,
    pub id: String,
    pub name: String,
    pub hp: i16,
    pub ac: i16,
    pub dexterity: u8,
    pub attack: i16,
    pub damage: String,
    pub weight: u8,
}
impl Enemy {
    pub fn intents(&self) -> impl Iterator<Item = Intent> + '_ {
        self.pattern
            .iter()
            .copied()
            .chain(self.reactions.iter().map(|r| r.intent))
    }
    pub fn valid_pattern(&self) -> bool {
        (1..=8).contains(&self.pattern.len())
            && !self.intents().any(|i| i == Intent::Interrupted)
            && self
                .pattern
                .iter()
                .any(|i| *i == Intent::Attack || i.heavy())
            && (self.reactions.is_empty() || self.pattern.contains(&Intent::Attack))
            && self.reactions.iter().enumerate().all(|(i, r)| {
                !matches!(r.intent, Intent::Attack | Intent::Prepare)
                    && !self.reactions[..i].iter().any(|other| other.when == r.when)
            })
            && self
                .mend
                .is_none_or(|n| (1..=10).contains(&n) && self.intents().any(|i| i == Intent::Mend))
            && self
                .intents()
                .any(|i| matches!(i, Intent::Alarm | Intent::Toll))
                == self.summon.is_some()
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hero {
    pub initial: [u8; 6],
    pub retrained: bool,
    pub development: Option<u8>,
    pub mastery: std::collections::BTreeMap<u8, u8>,
    pub origin: crate::adventure::Background,
    pub training: std::collections::BTreeMap<String, crate::Rank>,
    pub proficiencies: Vec<String>,
    #[serde(default, skip_serializing_if = "crate::adventure::Health::clear")]
    pub health: crate::adventure::Health,
    #[serde(default = "first_level")]
    pub level: u8,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub ranged: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub triggers: Vec<(Trigger, u8)>,
    pub bane: Vec<String>,
    #[serde(default)]
    pub element: Option<Element>,
    pub class: String,
    #[serde(default)]
    pub attributes: [u8; 6],
    #[serde(default)]
    pub skills: std::collections::BTreeMap<String, i16>,
    pub max_hp: i16,
    pub hp: i16,
    pub ac: i16,
    pub dexterity: u8,
    pub weapon: Die,
    pub weapon_modifier: i16,
    pub(crate) ability_modifier: i16,
    pub(crate) magic: i16,
    pub proficiency: i16,
    pub points: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidDefinition,
    Unavailable,
    Exhausted,
    Limit,
}
impl Equipment {
    pub fn armor_dex(&self, dex: i16) -> i16 {
        match self {
            Self::Light(_) => dex,
            Self::Medium(_) => dex.min(2),
            Self::Heavy(_) | Self::Shield(_) | Self::Weapon { .. } => 0,
        }
    }
}
impl Discipline {
    pub fn valid_resource(&self) -> bool {
        self.gain.is_none_or(|gain| {
            (1..=self.capacity).contains(&gain.amount)
                && match gain.on {
                    GainOn::Defeat {
                        required_condition: None,
                        applied_by_recipient,
                    } => !applied_by_recipient,
                    GainOn::Defeat {
                        required_condition: Some(c),
                        ..
                    } => matches!(
                        c,
                        Condition::Curse
                            | Condition::Expose
                            | Condition::Mark
                            | Condition::Root
                            | Condition::Weaken
                            | Condition::Slow
                    ),
                    _ => true,
                }
        })
    }
    /// Use the applied level, even if XP qualifies the hero for further advancement.
    pub fn capacity_at(base: u8, growth: &[(u8, u8)], applied_level: u8) -> u8 {
        growth
            .iter()
            .filter(|(level, _)| *level <= applied_level)
            .fold(base, |n, (_, gain)| n.saturating_add(*gain))
    }
}
impl Hero {
    pub fn capacity(&self, c: &Discipline) -> u8 {
        Discipline::capacity_at(c.capacity, &c.growth, self.level)
    }
    pub(crate) fn reset_skills(&mut self) {
        self.skills.clear();
        self.skills.extend(
            self.training
                .iter()
                .map(|(key, rank)| (key.clone(), rank.bonus(self.proficiency))),
        );
    }
    pub fn trained(&self, skill: &str) -> bool {
        self.training
            .get(skill)
            .is_some_and(|n| *n != crate::Rank::Untrained)
    }
    pub fn permits(&self, requirements: &[String]) -> bool {
        requirements.iter().all(|p| self.proficiencies.contains(p))
    }
    pub fn trigger(&self, kind: Trigger) -> u8 {
        self.triggers
            .iter()
            .filter(|(k, _)| *k == kind)
            .map(|(_, n)| *n)
            .max()
            .unwrap_or_default()
    }
    pub fn save_bonus(&self, class: &Discipline, stat: Attribute, score: u8) -> i16 {
        modifier(score) - i16::from(self.health.wounds.min(2))
            + if class.saves.contains(&stat) {
                self.proficiency
            } else {
                0
            }
    }
    pub fn check_bonus(&self, key: &str, score: u8) -> i16 {
        modifier(score) + self.skills.get(key).copied().unwrap_or(0)
            - i16::from(self.health.exhausted)
    }

    pub fn initialize(
        actor: &Actor,
        grants: &[Grant],
        level: u8,
        class: &Discipline,
        book: &crate::adventure::Book,
    ) -> Result<Self, Error> {
        let proficiency = proficiency(level).ok_or(Error::InvalidDefinition)?;
        let [strength, dexterity, constitution, ..] = actor.attributes;
        let dex = modifier(dexterity);
        let con = modifier(constitution);
        let die = class.hit_die as i16;
        let max_hp = (die + con).max(1) + i16::from(level - 1) * (die / 2 + 1 + con).max(1);
        let mut hero = Self {
            initial: actor.attributes,
            retrained: false,
            development: None,
            mastery: Default::default(),
            origin: Default::default(),
            proficiencies: actor.equipment_proficiencies.clone(),
            health: Default::default(),
            level,
            path: None,
            ranged: false,
            triggers: vec![],
            bane: vec![],
            class: class.id.clone(),
            attributes: actor.attributes,
            skills: Default::default(),
            training: actor
                .training
                .iter()
                .map(|t| (t.skill.clone(), t.rank))
                .collect(),
            max_hp,
            hp: max_hp,
            ac: 10 + dex,
            dexterity,
            element: None,
            weapon: Die::D4,
            weapon_modifier: modifier(strength),
            magic: 0,
            ability_modifier: modifier(actor.attributes[class.attribute as usize]),
            proficiency,
            points: 0,
        };
        let owned = grants
            .iter()
            .map(|grant| grant.item.clone())
            .collect::<Vec<_>>();
        crate::adventure::Inventory::starting(book, &owned, &hero)?.apply(book, &mut hero)?;
        hero.rest(class);
        Ok(hero)
    }
    /// Resolve base equipment identically for creation grants and worn stacks.
    pub(crate) fn equip_base<'a>(
        &mut self,
        items: impl Iterator<Item = &'a Gear>,
    ) -> Result<(), Error> {
        let dex = modifier(self.dexterity);
        let mut armor = None;
        let mut shield = None;
        let mut weapon = None;
        for item in items {
            let duplicate = match item.effect {
                Equipment::Light(base) | Equipment::Medium(base) | Equipment::Heavy(base) => {
                    armor.replace(base + item.effect.armor_dex(dex)).is_some()
                }
                Equipment::Shield(value) => shield.replace(value).is_some(),
                Equipment::Weapon { style, die } => {
                    let bonus =
                        modifier(self.attributes[style.attribute(self.attributes) as usize]);
                    weapon
                        .replace((die, bonus, item.element, matches!(style, Weapon::Ranged)))
                        .is_some()
                }
            };
            if duplicate {
                return Err(Error::InvalidDefinition);
            }
        }
        // An unarmed strike never grants an item.
        let (weapon, weapon_modifier, element, ranged) =
            weapon.unwrap_or((Die::D4, modifier(self.attributes[0]), None, false));
        self.ac = armor.unwrap_or(10 + dex) + shield.unwrap_or(0);
        self.weapon = weapon;
        self.weapon_modifier = weapon_modifier;
        self.element = element;
        self.ranged = ranged;
        Ok(())
    }
    pub fn accuracy(&self) -> i16 {
        self.proficiency + self.health.condition.map_or(0, |(_, n)| i16::from(n))
    }
    pub fn attack_bonus(&self) -> i16 {
        self.accuracy() + self.weapon_modifier
    }
    /// Equipment magic alters spell attacks only. Training and the class
    /// attribute apply to every damaging technique, including physical ones.
    pub fn technique_modifier(&self, element: Option<Element>) -> i16 {
        match element {
            None | Some(Element::Piercing | Element::Bludgeoning | Element::Slashing) => {
                self.ability_modifier
            }
            Some(
                Element::Radiant
                | Element::Nature
                | Element::Sonic
                | Element::Void
                | Element::Arcane
                | Element::Cold,
            ) => self.ability_modifier + self.magic,
        }
    }
    pub fn heal(&mut self, amount: u8) -> i16 {
        rpg::combat::restore(&mut self.hp, self.max_hp, amount)
    }
    pub fn rest(&mut self, class: &Discipline) {
        self.health = Default::default();
        self.hp = self.max_hp;
        self.points = self.rest_points(class);
    }
    pub fn rest_points(&self, class: &Discipline) -> u8 {
        if class.rest_empty {
            0
        } else {
            self.capacity(class)
        }
    }
    pub(crate) fn recover(&mut self, class: &Discipline, amount: u8) {
        let cap = self.capacity(class);
        rpg::combat::recover(&mut self.points, cap, amount);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CombatSkill {
    #[serde(default)]
    pub mastery: Vec<Improvement>,
    #[serde(default)]
    pub strength: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rider: Option<Rider>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capstone_rider: Option<Rider>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlock: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub id: u8,
    pub name: String,
    pub cost: u8,
    pub damage: Option<String>,
    pub element: Option<Element>,
    pub effect: Effect,
    pub quick: bool,
    pub aim: Aim,
    pub healing: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Improvement {
    Efficient,
    Damage(String),
    Healing(u8),
    Strength(u8),
    Control(Effect),
    Pair(String),
    Focus(String),
}
impl CombatSkill {
    pub fn improved(&self, upgrade: &Improvement) -> Option<Self> {
        use Improvement::*;
        let mut s = self.clone();
        match upgrade {
            Efficient if s.cost > 1 => s.cost -= 1,
            Healing(n) if (1..=10).contains(n) && s.cost > 0 => {
                s.healing = s.healing.checked_add(*n)?
            }
            Strength(n) if s.strength > 0 && *n > s.strength => s.strength = *n,
            Control(effect)
                if s.damage.is_some()
                    && *effect != s.effect
                    && matches!(
                        effect,
                        Effect::Interrupt
                            | Effect::Expose
                            | Effect::Weaken
                            | Effect::Root
                            | Effect::Slow
                            | Effect::Entangle
                            | Effect::Leech
                    ) =>
            {
                s.effect = *effect
            }
            Damage(d) | Pair(d) | Focus(d)
                if s.damage.is_some() && d.len() <= 16 && d.parse::<Dice>().is_ok() =>
            {
                s.damage = Some(d.clone());
                match upgrade {
                    Pair(_) if self.aim == Aim::One && s.cost > 0 => s.aim = Aim::Pair,
                    Focus(_) if self.aim != Aim::One => s.aim = Aim::One,
                    Damage(_) if self.damage != s.damage => (),
                    _ => return None,
                }
            }
            _ => return None,
        }
        s.valid_shape().then_some(s)
    }
    pub fn effective(&self, h: &Hero) -> Result<std::borrow::Cow<'_, Self>, Error> {
        let Some(&i) = h.mastery.get(&self.id) else {
            return Ok(std::borrow::Cow::Borrowed(self));
        };
        self.mastery
            .get(usize::from(i))
            .and_then(|m| self.improved(m))
            .map(std::borrow::Cow::Owned)
            .ok_or(Error::InvalidDefinition)
    }
    pub fn valid_shape(&self) -> bool {
        use Effect::*;
        if self.capstone_rider.is_some_and(|r| {
            self.rider.is_none_or(|base| {
                !r.valid()
                    || r == base
                    || std::mem::discriminant(&r) != std::mem::discriminant(&base)
            })
        }) {
            return false;
        }
        if if matches!(self.effect, Iron | Ward | Sanctuary | Regrowth) {
            !(1..=10).contains(&self.strength)
        } else {
            self.strength != 0
        } {
            return false;
        }
        match self.effect {
            Iron | Sanctuary | Cleanse | Regrowth | Veil | Ward => {
                self.aim == Aim::SelfOnly && self.damage.is_none() && !self.quick
            }
            Mark | Curse => self.aim == Aim::One && self.damage.is_none() && self.quick,
            _ => self.aim != Aim::SelfOnly && self.damage.is_some() && !self.quick,
        }
    }
}

fn first_level() -> u8 {
    1
}
