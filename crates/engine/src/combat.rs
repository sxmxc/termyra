//! Solo combat. Actor construction consumes resolved grants, never reissues them.
use crate::{
    Attribute,
    creation::{Actor, Grant},
    modifier,
    resolution::*,
};
use serde::{Deserialize, Serialize};
pub use tactics::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Resource {
    Rage,
    Conviction,
    Focus,
    Mana,
    Energy,
    Inspiration,
    PactCharges,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Discipline {
    #[serde(default)]
    pub menu: String,
    #[serde(default)]
    pub element: Option<Element>,
    #[serde(default)]
    pub skills: Vec<CombatSkill>,
    pub id: String,
    pub hit_die: Die,
    pub saves: [Attribute; 2],
    pub resource: Resource,
    pub capacity: u8,
    pub cost: u8,
    pub ability: String,
    pub attribute: Attribute,
    pub damage: String,
    pub healing: u8,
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

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enemy {
    #[serde(default)]
    pub pattern: Vec<Intent>,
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
    pub charge_every: Option<u8>,
    pub weight: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hero {
    #[serde(default, skip_serializing_if = "crate::adventure::Health::clear")]
    pub health: crate::adventure::Health,
    #[serde(default = "first_level")]
    pub level: u8,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub ranged: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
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
    pub ability_modifier: i16,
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
impl Hero {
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
        gear: &[Gear],
    ) -> Result<Self, Error> {
        let proficiency = proficiency(level).ok_or(Error::InvalidDefinition)?;
        let [strength, dexterity, constitution, ..] = actor.attributes;
        let dex = modifier(dexterity);
        let con = modifier(constitution);
        let die = class.hit_die as i16;
        let max_hp = (die + con).max(1) + i16::from(level - 1) * (die / 2 + 1 + con).max(1);
        let mut armor = None;
        let mut shield = None;
        let mut weapon = None;
        for grant in grants {
            let Some(item) = gear.iter().find(|g| g.id == grant.item) else {
                continue;
            };
            let duplicate = match item.effect {
                Equipment::Light(base) | Equipment::Medium(base) | Equipment::Heavy(base) => {
                    armor.replace(base + item.effect.armor_dex(dex)).is_some()
                }
                Equipment::Shield(value) => shield.replace(value).is_some(),
                Equipment::Weapon { style, die } => {
                    let bonus =
                        modifier(actor.attributes[style.attribute(actor.attributes) as usize]);
                    weapon
                        .replace((die, bonus, item.element, matches!(style, Weapon::Ranged)))
                        .is_some()
                }
            };
            if duplicate {
                return Err(Error::InvalidDefinition);
            }
        }
        // A legacy snapshot may have no weapon. An unarmed strike never grants an item.
        let (weapon, weapon_modifier, element, ranged) =
            weapon.unwrap_or((Die::D4, modifier(strength), None, false));
        let mut hero = Self {
            health: Default::default(),
            level,
            path: None,
            ranged,
            bane: vec![],
            class: class.id.clone(),
            attributes: actor.attributes,
            skills: actor
                .training
                .iter()
                .map(|t| (t.skill.clone(), i16::from(t.rank.bonus() / 2) * proficiency))
                .collect(),
            max_hp,
            hp: max_hp,
            ac: armor.unwrap_or(10 + dex) + shield.unwrap_or(0),
            dexterity,
            element,
            weapon,
            weapon_modifier,
            ability_modifier: modifier(actor.attributes[class.attribute as usize]),
            proficiency,
            points: 0,
        };
        hero.rest(class);
        Ok(hero)
    }
    pub fn accuracy(&self) -> i16 {
        self.proficiency - i16::from(self.health.sick)
    }
    pub fn attack_bonus(&self) -> i16 {
        self.accuracy() + self.weapon_modifier
    }
    pub fn ability_bonus(&self) -> i16 {
        self.accuracy() + self.ability_modifier
    }
    pub fn heal(&mut self, amount: u8) -> i16 {
        let restored = i16::from(amount).min(self.max_hp - self.hp);
        self.hp += restored;
        restored
    }
    pub fn rest(&mut self, class: &Discipline) {
        self.health = Default::default();
        self.hp = self.max_hp;
        self.points = Self::rest_points(class);
    }
    pub fn rest_points(class: &Discipline) -> u8 {
        match class.resource {
            Resource::Rage | Resource::Conviction => 0,
            _ => class.capacity,
        }
    }
    pub(crate) fn recover(&mut self, class: &Discipline, amount: u8) {
        self.points = self.points.saturating_add(amount).min(class.capacity);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Battle {
    pub enemy: String,
    pub hp: i16,
    pub round: u32,
    pub initiative: [i16; 2],
    pub enemy_first: bool,
    /// Saves preceding quick actions have spent none this round.
    #[serde(default)]
    pub quick_spent: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Attack,
    Ability,
    Defend,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Strike {
    pub roll: Roll,
    pub damage: i16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub player: Option<Strike>,
    pub healed: i16,
    pub enemy: Option<Strike>,
}

fn strike(rng: &mut Stream, edge: Edge, bonus: i16, ac: i16, dice: &Dice, flat: i16) -> Strike {
    let roll = edge.check(rng, bonus, ac);
    let damage = if roll.hits() {
        (dice.roll(rng, roll.kept == 20) + flat).max(0)
    } else {
        0
    };
    Strike { roll, damage }
}
impl Battle {
    pub fn start(
        hero: &mut Hero,
        enemy: &Enemy,
        rng: &mut Stream,
    ) -> Result<(Self, Option<Strike>), Error> {
        let dice = enemy.damage.parse().map_err(|_| Error::InvalidDefinition)?;
        let player = rng.roll(Die::D20) + modifier(hero.dexterity);
        let foe = rng.roll(Die::D20) + modifier(enemy.dexterity);
        let enemy_first = (foe, enemy.dexterity) > (player, hero.dexterity);
        let battle = Self {
            enemy: enemy.id.clone(),
            hp: enemy.hp,
            round: 1,
            initiative: [player, foe],
            enemy_first,
            quick_spent: false,
        };
        let opening = enemy_first.then(|| battle.respond(hero, enemy, rng, &dice, false));
        Ok((battle, opening))
    }
    pub fn charging(&self, enemy: &Enemy) -> bool {
        enemy
            .charge_every
            .is_some_and(|n| n >= 2 && self.round.is_multiple_of(u32::from(n)))
    }
    fn respond(
        &self,
        hero: &mut Hero,
        enemy: &Enemy,
        rng: &mut Stream,
        dice: &Dice,
        guard: bool,
    ) -> Strike {
        let mut hit = strike(
            rng,
            Edge {
                advantage: false,
                disadvantage: guard,
            },
            enemy.attack,
            hero.ac,
            dice,
            0,
        );
        if self.charging(enemy) {
            hit.damage = if guard { 0 } else { hit.damage * 2 };
        }
        hero.hp = (hero.hp - hit.damage).max(0);
        hit
    }
    /// Advance from one player decision to the next, including the enemy's next
    /// initiative slot. A killing blow ends combat before retaliation.
    pub fn act(
        &mut self,
        hero: &mut Hero,
        class: &Discipline,
        enemy: &Enemy,
        action: Action,
        rng: &mut Stream,
    ) -> Result<Turn, Error> {
        if self.hp <= 0 || hero.hp <= 0 || self.enemy != enemy.id || hero.class != class.id {
            return Err(Error::Unavailable);
        }
        let next = self.round.checked_add(1).ok_or(Error::Limit)?;
        let retaliation = enemy.damage.parse().map_err(|_| Error::InvalidDefinition)?;
        let mut healed = 0;
        let player = match action {
            Action::Defend => None,
            Action::Attack => {
                let dice = Dice::single(hero.weapon);
                Some(strike(
                    rng,
                    Edge::default(),
                    hero.attack_bonus(),
                    enemy.ac,
                    &dice,
                    hero.weapon_modifier,
                ))
            }
            Action::Ability => {
                let dice = class.damage.parse().map_err(|_| Error::InvalidDefinition)?;
                hero.points = hero
                    .points
                    .checked_sub(class.cost)
                    .ok_or(Error::Exhausted)?;
                healed = hero.heal(class.healing);
                Some(strike(
                    rng,
                    Edge::default(),
                    hero.ability_bonus(),
                    enemy.ac,
                    &dice,
                    hero.ability_modifier,
                ))
            }
        };
        if let Some(hit) = &player {
            self.hp = (self.hp - hit.damage).max(0)
        }
        let enemy_hit = (self.hp > 0)
            .then(|| self.respond(hero, enemy, rng, &retaliation, action == Action::Defend));
        match class.resource {
            Resource::Rage if self.hp == 0 => hero.points = 0,
            Resource::Rage | Resource::Conviction if action != Action::Ability => {
                hero.recover(class, 1)
            }
            Resource::Focus => hero.recover(class, 1),
            Resource::Energy => hero.recover(class, 2),
            _ => {}
        }
        self.quick_spent = false;
        self.round = next;
        Ok(Turn {
            player,
            healed,
            enemy: enemy_hit,
        })
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CombatSkill {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rider: Option<Rider>,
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
impl CombatSkill {
    pub fn valid_shape(&self) -> bool {
        use Effect::*;
        match self.effect {
            Iron | Sanctuary | Cleanse | Regrowth | Veil | Ward => {
                self.aim == Aim::SelfOnly && self.damage.is_none() && !self.quick
            }
            Mark | Curse => self.aim == Aim::One && self.damage.is_none() && self.quick,
            _ => self.aim != Aim::SelfOnly && self.damage.is_some() && !self.quick,
        }
    }
}

pub const BANE_DAMAGE: i16 = 2;
fn first_level() -> u8 {
    1
}
