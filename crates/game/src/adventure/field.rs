//! Character origins and field training.
use super::*;
use crate::{content::Definitions, creation::Build};
use std::collections::BTreeMap;

#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guide {
    #[serde(skip)]
    openings: BTreeMap<String, String>,
    pub conditions: Vec<Affliction>,
    checks: Vec<(Verb, String)>,
    training_bonus: i16,
    pub races: BTreeMap<String, Knack>,
    pub backgrounds: BTreeMap<String, Vec<String>>,
    traits: BTreeMap<String, Tradeoff>,
    #[serde(default)]
    pub(super) attributes: BTreeMap<String, usize>,
    #[serde(default)]
    pub trait_text: BTreeMap<String, (String, String)>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Knack {
    pub skills: Vec<String>,
    luck: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
struct Tradeoff {
    skills: BTreeMap<String, i16>,
    initiative: i16,
    capacity: u16,
    travel: Option<(u8, i16)>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Background {
    pub(super) race: String,
    pub(super) background: String,
    pub(super) selected: Vec<String>,
    training_bonus: i16,
    skills: Vec<String>,
    traits: Vec<Tradeoff>,
    pub(super) luck: bool,
}
impl Background {
    pub(super) fn capacity(&self) -> u16 {
        self.traits.iter().map(|t| t.capacity).sum()
    }
    pub fn initiative(&self) -> i16 {
        self.traits.iter().map(|t| t.initiative).sum()
    }
    pub fn check(&self, hero: &Hero, skill: &str, score: u8, travel: usize) -> i16 {
        hero.check_bonus(skill, score) + self.adjustment(skill, travel)
    }
    pub fn adjustment(&self, skill: &str, travel: usize) -> i16 {
        let mut n = if self.skills.iter().any(|s| s == skill) {
            self.training_bonus
        } else {
            0
        };
        for t in &self.traits {
            n += t.skills.get(skill).copied().unwrap_or_default();
            if let Some((after, modifier)) = t.travel
                && travel >= usize::from(after)
            {
                n += modifier;
            }
        }
        n
    }
}
impl Guide {
    /// Define field skills directly when a host supplies its own characters.
    pub fn for_skills(
        skills: impl IntoIterator<Item = (String, crate::Attribute)>,
        checks: Vec<(Verb, String)>,
    ) -> Result<Self, Error> {
        let mut guide = Self {
            checks,
            ..Default::default()
        };
        for (id, attribute) in skills {
            if id.is_empty() || guide.attributes.insert(id, attribute as usize).is_some() {
                return Err(Error::InvalidDefinition);
            }
        }
        if guide.checks.iter().enumerate().any(|(i, (verb, key))| {
            !guide.attributes.contains_key(key) || guide.checks[..i].iter().any(|(v, _)| v == verb)
        }) {
            return Err(Error::InvalidDefinition);
        }
        Ok(guide)
    }

    /// Standard field actions name an RPG skill. The creation catalogue sets
    /// its attribute, just as for an authored technique or entity check.
    pub fn field_skill(&self, verb: Verb) -> Option<(&str, usize)> {
        let (_, skill) = self.checks.iter().find(|(v, _)| *v == verb)?;
        Some((skill, *self.attributes.get(skill)?))
    }

    /// Passive perception bonus before the base score of ten.
    pub fn perception(&self, hero: &Hero) -> Result<i16, Error> {
        let (skill, index) = self
            .field_skill(Verb::Search)
            .ok_or(Error::InvalidDefinition)?;
        Ok(hero.check_bonus(skill, hero.attributes[index]))
    }

    pub fn opening(&self, h: &Hero) -> Option<[String; 3]> {
        let get = |kind: &str, key: &str| self.openings.get(&format!("{kind}/{key}")).cloned();
        Some([
            get("race", &h.origin.race)?,
            get("background", &h.origin.background)?,
            get("class", &h.class)?,
        ])
    }
    /// Old creation snapshots may describe deferred powers. Use the active play rules.
    pub fn training(&self, build: &Build) -> [Option<String>; 2] {
        let list = |skills: &[String]| {
            (!skills.is_empty()).then(|| {
                format!(
                    "Active checks {:+} (no overlap): {}",
                    self.training_bonus,
                    skills.join(", ").replace('_', " ")
                )
            })
        };
        [
            self.races.get(&build.race).and_then(|r| {
                if r.luck {
                    Some("Reroll first failed field check.".into())
                } else {
                    list(&r.skills)
                }
            }),
            self.backgrounds
                .get(&build.background)
                .and_then(|s| list(s)),
        ]
    }
    pub fn background(&self, build: &Build) -> Background {
        let race = self.races.get(&build.race);
        Background {
            race: build.race.clone(),
            background: build.background.clone(),
            selected: build.traits.clone(),
            training_bonus: self.training_bonus,
            skills: race
                .into_iter()
                .flat_map(|k| &k.skills)
                .chain(
                    self.backgrounds
                        .get(&build.background)
                        .into_iter()
                        .flatten(),
                )
                .cloned()
                .collect(),
            traits: build
                .traits
                .iter()
                .filter_map(|s| self.traits.get(s).cloned())
                .collect(),
            luck: race.is_some_and(|k| k.luck),
        }
    }
    pub fn prepare(&mut self, d: &Definitions, settings: &Settings) -> Result<(), String> {
        self.openings = d
            .races
            .iter()
            .map(|r| (format!("race/{}", r.id), r.opening.clone()))
            .chain(
                d.backgrounds
                    .iter()
                    .map(|r| (format!("background/{}", r.id), r.opening.clone())),
            )
            .chain(
                d.classes
                    .iter()
                    .map(|r| (format!("class/{}", r.id), r.opening.clone())),
            )
            .collect();
        self.trait_text = d
            .traits
            .iter()
            .map(|t| {
                (
                    t.id.clone(),
                    (t.pending_benefit.clone(), t.pending_drawback.clone()),
                )
            })
            .collect();
        self.attributes = d
            .skills
            .iter()
            .map(|s| (s.id.clone(), s.attribute as usize))
            .collect();
        let skill = |s: &String| self.attributes.contains_key(s);
        let valid = |s: &str, n| {
            !s.is_empty() && s.len() <= n && s.trim() == s && !s.chars().any(char::is_control)
        };
        settings.validate()?;
        let required = [
            Verb::Investigate,
            Verb::Search,
            Verb::Pick,
            Verb::Force,
            Verb::Disarm,
            Verb::Move,
        ];
        if self.checks.len() != required.len() {
            return Err("expected one skill per field action".into());
        }
        for verb in required {
            if self.field_skill(verb).is_none() {
                return Err(format!("missing skill for {verb:?}"));
            }
        }
        for (i, c) in self.conditions.iter().enumerate() {
            if c.id == 0
                || !valid(&c.name, 20)
                || !valid(&c.description, 80)
                || !(-5..=5).contains(&c.attack)
                || self.conditions[..i]
                    .iter()
                    .any(|o| o.id == c.id || o.name == c.name)
            {
                return Err(format!("invalid condition {}", c.id));
            }
        }
        if !(1..=5).contains(&self.training_bonus)
            || self.traits.values().any(|t| {
                t.capacity > 20
                    || !(-5..=5).contains(&t.initiative)
                    || t.skills
                        .iter()
                        .any(|(k, n)| !skill(k) || !(-5..=5).contains(n))
                    || t.travel.is_some_and(|(n, m)| {
                        n == 0
                            || !(-5..=5).contains(&m)
                            || t.skills.values().any(|v| !(-5..=5).contains(&(v + m)))
                    })
            })
        {
            return Err("invalid trait or field check modifier".into());
        }
        if !d.races.iter().all(|r| self.races.contains_key(&r.id))
            || !d
                .backgrounds
                .iter()
                .all(|r| self.backgrounds.contains_key(&r.id))
            || !d.traits.iter().all(|r| self.traits.contains_key(&r.id))
            || !self
                .races
                .values()
                .flat_map(|r| &r.skills)
                .chain(self.backgrounds.values().flatten())
                .all(skill)
        {
            return Err("invalid field training".into());
        }
        Ok(())
    }
}
/// Only field checks and hazards need skill and class definitions. An empty
/// guide and class slice suffice for interactions without checks or hazards.
#[derive(Clone, Copy)]
pub struct FieldRules<'a> {
    pub family: Option<&'a Family>,
    pub entities: &'a [Entity],
    pub guide: &'a Guide,
    pub classes: &'a [Discipline],
    pub alert_room: usize,
}
impl<'a> FieldRules<'a> {
    pub(super) fn entity(self, id: &str) -> Option<&'a Entity> {
        self.entities.iter().find(|e| e.id == id)
    }
}
impl Book {
    pub fn field_rules(&self, destination: &Destination) -> FieldRules<'_> {
        FieldRules {
            family: destination.definition(self),
            entities: &self.entities,
            guide: &self.guide,
            classes: &self.classes,
            alert_room: Director::new(self).alert_room(),
        }
    }
}
impl Expedition {
    /// Resolve one solo interaction. Commit the actor, world and check stream
    /// together. Hosts handle time, tactical contact and durable rewards.
    pub fn interact_solo(
        &mut self,
        rules: FieldRules<'_>,
        hero: &mut Hero,
        slot: u8,
        verb: Verb,
    ) -> Result<Outcome, Error> {
        if self.encounter.is_some()
            || hero.hp <= 0
            || self
                .spec
                .generated()
                .is_none_or(|s| rules.family.is_none_or(|f| f.id != s.family))
        {
            return Err(Error::Unavailable);
        }
        let mut next = self.clone();
        let mut actor = hero.clone();
        let outcome = next.interact(
            rules,
            &mut actor,
            slot,
            verb,
            &BTreeMap::new(),
            &hero.origin,
        )?;
        *self = next;
        *hero = actor;
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_overlap_and_tradeoffs() {
        let mut lead = Background {
            training_bonus: 2,
            skills: vec!["engineering".into(), "engineering".into()],
            ..Background::default()
        };
        assert_eq!(lead.adjustment("engineering", 1), 2);
        lead.traits = vec![Tradeoff {
            capacity: 6,
            travel: Some((5, -1)),
            ..Default::default()
        }];
        assert_eq!(lead.capacity(), 6);
        assert_eq!(lead.adjustment("engineering", 4), 2);
        assert_eq!(lead.adjustment("engineering", 5), 1);
        for (positive, negative) in [
            (
                Tradeoff {
                    initiative: 1,
                    skills: [("medicine".into(), -2), ("survival".into(), -2)].into(),
                    ..Default::default()
                },
                1,
            ),
            (
                Tradeoff {
                    initiative: -1,
                    skills: [("medicine".into(), 2), ("survival".into(), 2)].into(),
                    ..Default::default()
                },
                -1,
            ),
        ] {
            lead.traits = vec![positive];
            assert_eq!(lead.initiative(), negative);
            assert_eq!(lead.adjustment("medicine", 1), -2 * negative);
        }
        for (choice, good, bad) in [
            (
                Tradeoff {
                    skills: [
                        ("insight".into(), -2),
                        ("intimidation".into(), -2),
                        ("history".into(), 2),
                        ("investigation".into(), 2),
                    ]
                    .into(),
                    ..Default::default()
                },
                "investigation",
                "insight",
            ),
            (
                Tradeoff {
                    skills: [
                        ("insight".into(), 2),
                        ("intimidation".into(), 2),
                        ("history".into(), -2),
                        ("investigation".into(), -2),
                    ]
                    .into(),
                    ..Default::default()
                },
                "intimidation",
                "history",
            ),
            (
                Tradeoff {
                    skills: [
                        ("athletics".into(), 2),
                        ("acrobatics".into(), -2),
                        ("stealth".into(), -2),
                    ]
                    .into(),
                    ..Default::default()
                },
                "athletics",
                "stealth",
            ),
        ] {
            lead.traits = vec![choice];
            assert_eq!(lead.adjustment(good, 1), 2);
            assert_eq!(lead.adjustment(bad, 1), -2);
        }
    }
}
