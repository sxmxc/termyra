//! Indices are scoped to the immutable catalog of one admitted connection.
use super::*;
pub const CHARACTER_VERSION: u16 = 5;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartingAbility {
    pub name: String,
    pub resource: String,
    pub cost: u8,
    pub damage: String,
    pub healing: u8,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Context {
    Race {
        lore: String,
        training: Vec<String>,
        extra: u8,
    },
    Class {
        class_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ability: Option<StartingAbility>,
        training: Vec<String>,
        options: Vec<String>,
        proficiencies: Vec<String>,
        packages: Vec<String>,
        recommended: [u8; 6],
        specialization_level: u8,
    },
    Background {
        training: Vec<String>,
        possessions: Vec<String>,
    },
    Trait {
        conflicts: Vec<String>,
    },
    Skill {
        eligible: bool,
    },
    Purchase {
        affordable: bool,
    },
}
impl Context {
    pub fn valid(&self) -> bool {
        let labels = |values: &[String]| values.iter().all(|v| text(v));
        match self {
            Self::Race {
                lore,
                training,
                extra,
            } => text(lore) && labels(training) && *extra <= 1,
            Self::Class {
                class_id,
                ability,
                training,
                options,
                proficiencies,
                packages,
                recommended,
                specialization_level,
            } => {
                text(class_id)
                    && ability
                        .as_ref()
                        .is_none_or(|a| text(&a.name) && text(&a.resource) && text(&a.damage))
                    && [training, options, proficiencies, packages]
                        .into_iter()
                        .all(|v| labels(v))
                    && recommended.iter().all(|v| (8..=17).contains(v))
                    && (1..=30).contains(specialization_level)
            }
            Self::Background {
                training,
                possessions,
            } => labels(training) && labels(possessions),
            Self::Trait { conflicts } => labels(conflicts),
            Self::Skill { .. } | Self::Purchase { .. } => true,
        }
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Race,
    Class,
    Background,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub skill: String,
    pub attribute: String,
    pub source: Origin,
    pub chosen: bool,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tradeoff {
    pub name: String,
    pub benefit: String,
    pub drawback: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breakdown {
    pub training: Vec<Lesson>,
    pub tradeoffs: Vec<Tradeoff>,
    pub knowledge: String,
    pub equipment: Vec<String>,
    pub possessions: Vec<String>,
    pub inventory: Vec<String>,
}
impl Breakdown {
    fn valid(&self) -> bool {
        self.training
            .iter()
            .all(|l| text(&l.skill) && text(&l.attribute))
            && self.tradeoffs.len() <= 2
            && self
                .tradeoffs
                .iter()
                .all(|t| text(&t.name) && text(&t.benefit) && text(&t.drawback))
            && text(&self.knowledge)
            && [&self.equipment, &self.possessions, &self.inventory]
                .into_iter()
                .flatten()
                .all(|s| text(s))
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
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
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub index: u16,
    pub name: String,
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<Context>,
    pub effects: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub class_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<Box<Breakdown>>,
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
        self.context.as_ref().is_none_or(Context::valid)
            && text(&self.name)
            && text(&self.description)
            && self.effects.iter().all(|s| text(s))
    }
}
impl Preview {
    pub fn valid(&self) -> bool {
        [
            &self.race,
            &self.class_id,
            &self.class,
            &self.background,
            &self.package,
        ]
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
            && self.details.as_deref().is_none_or(Breakdown::valid)
            && self.attributes.iter().all(|x| (8..=17).contains(x))
            && self.purchased.iter().all(|x| (8..=15).contains(x))
            && self.bonuses.iter().all(|x| *x <= 2)
            && self.modifiers.iter().all(|x| (-1..=3).contains(x))
            && self.costs.iter().all(|x| *x <= 9)
            && self.remaining <= 27
            && self.traits.len() <= 2
    }
}
