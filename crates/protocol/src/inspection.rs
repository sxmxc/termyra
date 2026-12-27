//! Private read at a selected play revision, or a roster snapshot without control.
use crate::play::{Condition, OptionView};
use serde::{Deserialize, Serialize};

pub const VERSION: u16 = 22;
/// A revision-bound preview. Only the resulting validated plan can be applied.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub base: tactics::Development,
    pub edit: Option<(u8, u8)>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaced: Vec<u8>,
    pub class_id: String,
    pub advancement: Option<tactics::Advancement>,
    pub id: String,
    pub revision: Option<String>,
    pub name: String,
    pub level: u8,
    pub pronouns: Option<String>,
    pub race: String,
    pub class: String,
    pub background: String,
    pub package: String,
    pub attributes: [Score; 6],
    /// Skill index, specialization bonus and worn gear bonus, excluding training.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boosts: Vec<(u8, u8, u8)>,
    pub skills: Vec<Training>,
    pub items: Vec<Item>,
    pub knowledge: Option<String>,
    pub pending: Vec<(String, String)>,
    pub traits: Vec<(String, String, String)>,
    pub combat: Option<Statistics>,
}
/// Base, effective score, modifier and trained or untrained save total, chosen bonus and save proficiency.
#[derive(Clone, Serialize, Deserialize)]
pub struct Score(pub u8, pub u8, pub i16, pub i16, pub u8, pub bool);
/// Skill key, name, attribute index, training, total, grant source and choice.
#[derive(Clone, Serialize, Deserialize)]
pub struct Training(
    pub String,
    pub String,
    pub u8,
    pub i16,
    pub i16,
    pub Option<String>,
    pub bool,
    pub TrainingRank,
);
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum TrainingRank {
    Untrained,
    Trained,
    Expert,
    Master,
}
/// Current possession, provenance, proficiency requirements and equipment or supply category.
#[derive(Clone, Serialize, Deserialize)]
pub struct Item(pub String, pub String, pub Vec<String>, pub Option<Gear>);
#[derive(Clone, Serialize, Deserialize)]
pub enum Gear {
    Accessory,
    Weapon(String),
    Armor(String, i16, i16),
    Shield(i16),
    Usable(String, u8),
    Key,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Statistics {
    pub gain: Option<tactics::ResourceGain>,
    #[serde(default)]
    pub reset_after_battle: bool,
    pub fatal_wounds: u8,
    pub condition: Option<(String, i8, String)>,
    #[serde(default)]
    pub initiative: i16,
    pub formation: i16,
    /// AC beyond armor, DEX and shield, weapon and ability adjustments beyond their attributes.
    #[serde(default)]
    pub adjustments: [i16; 3],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub situational: Vec<(u8, i16)>,
    #[serde(default)]
    pub passive: i16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<String>,
    pub release: u32,
    pub location: String,
    pub dungeon: Option<String>,
    pub carried: Option<u64>,
    pub gold: u64,
    pub xp: u64,
    pub hp: i16,
    pub max_hp: i16,
    pub resource: String,
    pub points: u8,
    pub capacity: u8,
    pub supplies: u16,
    pub ac: i16,
    pub proficiency: i16,
    pub attack: i16,
    pub weapon_stat: u8,
    pub ability_attack: i16,
    pub ability_stat: u8,
    pub menu: String,
    pub actions: Vec<Technique>,
    pub effects: Vec<(Condition, u8)>,
    pub fighting: bool,
    pub reclaimed: bool,
}
/// Base damage before target-specific effects, affinities or critical hits.
/// The final field is this technique's attack bonus before situational effects.
#[derive(Clone, Serialize, Deserialize)]
pub struct Technique(
    pub OptionView,
    pub Option<(String, i16, [i16; 2])>,
    pub Option<i16>,
);
impl Report {
    pub fn valid(&self) -> bool {
        let safe =
            |s: &str| !s.trim().is_empty() && s.len() <= 512 && !s.chars().any(char::is_control);
        self.replaced.len() <= 19
            && self.replaced.iter().all(|level| {
                self.advancement.as_ref().is_some_and(|a| {
                    a.steps
                        .iter()
                        .any(|step| step.level == *level && !step.options.is_empty())
                })
            })
            && self.advancement.as_ref().is_none_or(|a| {
                (1..=19).contains(&a.steps.len())
                    && a.steps.iter().enumerate().all(|(j, s)| {
                        let start = if a.plan.retrain { 1 } else { self.level };
                        usize::from(s.level) == usize::from(start) + j + 1
                            && (2..=20).contains(&s.level)
                            && s.hp[0] > 0
                            && s.hp[1] > s.hp[0]
                            && s.proficiency.iter().all(|v| (2..=6).contains(v))
                            && s.capacity.iter().all(|v| (1..=30).contains(v))
                            && (!s.mastery || s.techniques.len() == 2)
                            && s.techniques.len() <= 16
                            && s.techniques.iter().all(|t| {
                                safe(&t.name)
                                    && safe(&t.resource)
                                    && (1..=20).contains(&t.level)
                                    && t.damage.as_ref().is_none_or(|(v, _)| safe(v))
                                    && t.rider.is_none_or(tactics::Rider::valid)
                            })
                            && s.options.len() <= tactics::MAX_OPTIONS
                            && usize::from(a.plan.picks[usize::from(s.level - 2)])
                                < s.options.len().max(1)
                            && s.gains.len() <= 16
                            && s.options.iter().chain(&s.gains).all(|v| {
                                !v.is_empty() && v.len() <= 1024 && !v.chars().any(char::is_control)
                            })
                    })
            })
            && safe(&self.class_id)
            && crate::roster::character_key(&self.id).is_some()
            && (1..=20).contains(&self.level)
            && self
                .revision
                .as_ref()
                .is_none_or(|v| v.parse::<u64>().is_ok_and(|n| n.to_string() == *v))
            && [
                &self.name,
                &self.race,
                &self.class,
                &self.background,
                &self.package,
            ]
            .into_iter()
            .all(|s| safe(s))
            && self.pronouns.iter().chain(&self.knowledge).all(|s| safe(s))
            && self
                .attributes
                .iter()
                .all(|s| (8..=15).contains(&s.0) && s.4 <= 2 && (s.0 + s.4..=20).contains(&s.1))
            && self.skills.len() <= 64
            && self.boosts.len() <= self.skills.len()
            && self.boosts.iter().all(|&(i, path, gear)| {
                usize::from(i) < self.skills.len() && matches!(path, 0 | 2 | 4) && gear <= 10
            })
            && self
                .skills
                .iter()
                .all(|s| safe(&s.0) && safe(&s.1) && s.2 < 6 && s.5.as_deref().is_none_or(safe))
            && self.traits.len() <= 2
            && self.pending.len() <= 32
            && self.pending.iter().all(|(a, b)| safe(a) && safe(b))
            && self
                .traits
                .iter()
                .all(|(a, b, c)| safe(a) && safe(b) && safe(c))
            && self.items.len() <= 64
            && self.items.iter().all(|i| {
                safe(&i.0)
                    && safe(&i.1)
                    && i.2.iter().all(|s| safe(s))
                    && match &i.3 {
                        Some(Gear::Usable(s, count)) => safe(s) && *count > 0,
                        Some(Gear::Weapon(s) | Gear::Armor(s, ..)) => safe(s),
                        _ => true,
                    }
            })
            && self.combat.as_ref().is_none_or(|c| {
                (2..=9).contains(&c.fatal_wounds)
                    && c.condition.as_ref().is_none_or(|(name, n, text)| {
                        safe(name) && (-5..=5).contains(n) && safe(text)
                    })
                    && c.health.as_deref().is_none_or(safe)
                    && c.ability_stat < 6
                    && c.weapon_stat < 6
                    && safe(&c.menu)
                    && safe(&c.location)
                    && c.dungeon.as_deref().is_none_or(safe)
                    && safe(&c.resource)
                    && c.max_hp > 0
                    && (0..=c.max_hp).contains(&c.hp)
                    && c.points <= c.capacity
                    && c.capacity > 0
                    && c.proficiency == 2 + i16::from((self.level - 1) / 4)
                    && c.adjustments.iter().all(|v| (-64..=64).contains(v))
                    && (-32..=32).contains(&c.initiative)
                    && (-32..=64).contains(&c.passive)
                    && c.effects.len() <= 16
                    && c.effects.iter().all(|(_, n)| *n > 0)
                    && c.situational.len() <= self.skills.len()
                    && c.situational
                        .iter()
                        .all(|(i, n)| usize::from(*i) < self.skills.len() && (-15..=15).contains(n))
                    && c.actions.len() <= tactics::MAX_TECHNIQUES + 1
                    && c.actions.iter().all(|a| {
                        a.0.item_effect.is_none()
                            && a.0.rider.is_none_or(|r| r.valid())
                            && a.0.strength <= 10
                            && (1..=10).contains(&a.0.regrowth_hp)
                            && safe(&a.0.name)
                            && a.0.previews.is_empty()
                            && a.1.is_some() == a.2.is_some()
                            && a.2.is_none_or(|bonus| (-100..=100).contains(&bonus))
                            && a.1.as_ref().is_none_or(|(d, _, [l, h])| safe(d) && l <= h)
                    })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roster::{CharacterCommand, CharacterReply, CharacterRequest};
    use serde_json::json;

    #[test]
    fn private_character_contract() {
        let accessory = Item(
            "Charm".into(),
            "Secured".into(),
            vec![],
            Some(Gear::Accessory),
        );
        assert_eq!(
            serde_json::to_value(accessory).unwrap(),
            json!(["Charm", "Secured", [], "Accessory"])
        );
        assert!(
            serde_json::from_value::<Item>(json!(["Charm", "Secured", [], true, null])).is_err()
        );
        let req = CharacterRequest {
            version: VERSION,
            request: 17,
            command: CharacterCommand::Character {
                plan: None,
                member: None,
                id: "4".into(),
                revision: Some("0".into()),
            },
        };
        let mut wire = serde_json::to_value(req).unwrap();
        assert_eq!(
            wire,
            json!({"version":22,"request":17,"command":{"type":"character","id":"4","revision":"0"}})
        );
        let mut invalid = wire.clone();
        invalid["command"]["plan"] = json!({"retrain":true,"picks":vec![0;20]});
        assert!(serde_json::from_value::<CharacterRequest>(invalid).is_err());
        wire["command"]["action"] = json!("rest");
        assert!(serde_json::from_value::<CharacterRequest>(wire).is_err());
        let examples: std::collections::BTreeMap<String, Report> =
            serde_json::from_str(include_str!("../../../tests/support/sheet.json")).unwrap();
        for data in examples.values() {
            assert!(data.valid());
            let reply = CharacterReply::Character {
                request: u32::MAX,
                data: Box::new(data.clone()),
            };
            let bytes = serde_json::to_vec(&reply).unwrap();
            assert!(bytes.len() <= crate::MAX_SERVER_MESSAGE_BYTES);
            assert!(
                matches!(serde_json::from_slice(&bytes),Ok(CharacterReply::Character{data,..})if data.valid())
            );
        }
        let mut data = examples["sheet"].clone();
        data.level = 20;
        let combat = data.combat.as_mut().unwrap();
        combat.proficiency = 6;
        for value in [18, 19, 20, 21] {
            data.attributes[0].1 = value;
            assert_eq!(data.valid(), value <= 20);
        }
        data.attributes[0].1 = 20;
        data.items[0].3 = Some(Gear::Usable("Effect".into(), 0));
        assert!(!data.valid());
        let mut data = examples["sheet"].clone();
        data.skills[0].2 = 6;
        assert!(!data.valid());
        let mut data = examples["sheet"].clone();
        data.combat.as_mut().unwrap().actions[0].0.name.push('\x1b');
        assert!(!data.valid());
    }
}
