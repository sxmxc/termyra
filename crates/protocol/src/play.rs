//! Gameplay extension after v3 selection. The realm alone enumerates legal actions.
use super::*;
pub const PLAY_VERSION: u16 = 4;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    Depart0,
    Depart1,
    Depart2,
    Depart3,
    North,
    South,
    East,
    West,
    Attack,
    Ability,
    Defend,
    Take,
    Drink,
    Extract,
    Rest,
    DeathSave,
}

#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ChoiceView {
    pub action: Move,
    pub label: String,
}
#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub revision: String,
    pub location: String,
    pub description: String,
    pub hp: u16,
    pub max_hp: u16,
    pub armor: u16,
    pub resource: String,
    pub points: u8,
    pub capacity: u8,
    pub gold: String,
    pub xp: String,
    pub details: Vec<String>,
    pub log: Vec<String>,
    pub choices: Vec<ChoiceView>,
}
impl Scene {
    pub fn valid(&self) -> bool {
        let number = |n: &String| n.parse::<u64>().is_ok_and(|i| i.to_string() == *n);
        let label = |s: &str| {
            !s.is_empty() && s.trim() == s && s.len() <= 200 && !s.chars().any(char::is_control)
        };
        number(&self.revision)
            && number(&self.gold)
            && number(&self.xp)
            && self.hp <= self.max_hp
            && self.max_hp > 0
            && self.points <= self.capacity
            && self.capacity > 0
            && self.details.len() <= 8
            && self.log.len() <= 6
            && self.choices.len() <= 9
            && [&self.location, &self.description, &self.resource]
                .into_iter()
                .chain(&self.details)
                .chain(&self.log)
                .all(|s| label(s))
            && self.choices.iter().enumerate().all(|(i, c)| {
                label(&c.label) && !self.choices[..i].iter().any(|b| b.action == c.action)
            })
    }
}
