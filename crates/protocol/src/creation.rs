//! Indices are scoped to the immutable catalog of one admitted connection.
use super::*;
#[derive(Clone, Copy, Serialize, Deserialize, TS, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Race,
    Class,
    Background,
    Package,
    Trait,
    Skill,
    Purchase,
    PlusTwo,
    PlusOne,
}
#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub index: u16,
    pub name: String,
    pub description: String,
    pub effects: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub race: String,
    pub class: String,
    pub background: String,
    pub package: String,
    pub attributes: [u8; 6],
    pub purchased: [u8; 6],
    pub bonuses: [u8; 6],
    pub modifiers: [i16; 6],
    pub costs: [u8; 6],
    pub remaining: u8,
    pub skills: Vec<String>,
    pub choices: Vec<String>,
    pub traits: Vec<String>,
    pub items: Vec<String>,
    pub proficiencies: Vec<String>,
    pub pending: Vec<String>,
}
fn text(s: &str) -> bool {
    !s.is_empty() && s.len() <= 200 && s.trim() == s && !s.chars().any(char::is_control)
}
impl Choice {
    pub fn valid(&self) -> bool {
        text(&self.name) && text(&self.description) && self.effects.iter().all(|s| text(s))
    }
}
impl Preview {
    pub fn valid(&self) -> bool {
        [&self.race, &self.class, &self.background, &self.package]
            .into_iter()
            .all(|s| text(s))
            && [
                &self.skills,
                &self.choices,
                &self.traits,
                &self.items,
                &self.proficiencies,
                &self.pending,
            ]
            .into_iter()
            .flatten()
            .all(|s| text(s))
            && self.attributes.iter().all(|x| (8..=17).contains(x))
            && self.purchased.iter().all(|x| (8..=15).contains(x))
            && self.bonuses.iter().all(|x| *x <= 2)
            && self.modifiers.iter().all(|x| (-1..=3).contains(x))
            && self.costs.iter().all(|x| *x <= 9)
            && self.remaining <= 27
            && self.traits.len() <= 2
    }
}
