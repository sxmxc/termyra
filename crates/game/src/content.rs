//! Immutable inputs to creation. The game-content crate resolves and checks the collection.
use crate::{Allocation, Attribute};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub id: String,
    pub display_name: String,
    pub attribute: Attribute,
    pub recommendation_order: u16,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NamePool {
    pub id: String,
    pub given_names: Vec<String>,
    pub surnames: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Race {
    #[serde(skip_serializing)]
    pub opening: String,
    pub id: String,
    pub display_name: String,
    pub lore: String,
    pub description: String,
    pub trained_skills: Vec<String>,
    pub additional_trained_skill_choices: u8,
    pub pending_capabilities: Vec<String>,
    pub name_pool: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scores {
    pub strength: u8,
    pub dexterity: u8,
    pub constitution: u8,
    pub intelligence: u8,
    pub wisdom: u8,
    pub charisma: u8,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    pub purchased: Scores,
    pub plus_two: Attribute,
    pub plus_one: Attribute,
}
impl Preset {
    pub fn allocation(&self) -> Allocation {
        let s = &self.purchased;
        Allocation {
            purchased: [
                s.strength,
                s.dexterity,
                s.constitution,
                s.intelligence,
                s.wisdom,
                s.charisma,
            ],
            plus_two: self.plus_two,
            plus_one: self.plus_one,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    #[serde(skip_serializing)]
    pub opening: String,
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub trained_skills: Vec<String>,
    pub skill_options: Vec<String>,
    pub equipment_proficiencies: Vec<String>,
    pub specializations: [String; 3],
    pub starting_packages: Vec<String>,
    pub recommended_attributes: Preset,
    pub recommended_background: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Background {
    #[serde(skip_serializing)]
    pub opening: String,
    pub id: String,
    pub display_name: String,
    pub lore: String,
    pub trained_skills: [String; 2],
    pub pending_capability: String,
    pub starting_possessions: Vec<String>,
    pub starting_knowledge: String,
    pub adventure_hook: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Trait {
    pub id: String,
    pub display_name: String,
    pub pending_benefit: String,
    pub pending_drawback: String,
    pub conflicts: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub display_name: String,
    pub required_proficiencies: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub id: String,
    pub display_name: String,
    pub items: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Definitions {
    pub version: u32,
    pub skills: Vec<Skill>,
    pub races: Vec<Race>,
    pub names: Vec<NamePool>,
    pub classes: Vec<Class>,
    pub backgrounds: Vec<Background>,
    pub traits: Vec<Trait>,
    pub items: Vec<Item>,
    pub packages: Vec<Package>,
    pub specializations: Vec<Named>,
    pub proficiencies: Vec<Named>,
}
