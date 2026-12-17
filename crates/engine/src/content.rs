//! Immutable, ordered definitions. Only validated catalogs can drive creation.
use crate::{Allocation, Attribute, name_key};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub id: String,
    pub attribute: Attribute,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Race {
    pub id: String,
    pub lore: String,
    pub trained: Vec<String>,
    pub extra: u8,
    pub capabilities: Vec<String>,
    pub names: Vec<String>,
    pub surnames: Vec<String>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Class {
    pub id: String,
    pub lore: String,
    pub trained: Vec<String>,
    pub choices: Vec<String>,
    pub proficiencies: Vec<String>,
    pub specializations: [String; 3],
    pub packages: Vec<String>,
    pub recommended: Allocation,
    pub background: String,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Background {
    pub id: String,
    pub lore: String,
    pub trained: [String; 2],
    pub capability: String,
    pub possessions: Vec<String>,
    pub knowledge: String,
    pub hook: String,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Trait {
    pub id: String,
    pub benefit: String,
    pub drawback: String,
    pub conflicts: Vec<String>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub requires: Option<String>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub id: String,
    pub items: Vec<String>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Definitions {
    pub version: u32,
    pub skills: Vec<Skill>,
    pub races: Vec<Race>,
    pub classes: Vec<Class>,
    pub backgrounds: Vec<Background>,
    pub traits: Vec<Trait>,
    pub items: Vec<Item>,
    pub packages: Vec<Package>,
    pub specializations: Vec<String>,
    pub proficiencies: Vec<String>,
}
#[derive(Debug)]
pub struct Registry(Definitions);
fn ids<'a>(
    kind: &str,
    values: impl Iterator<Item = &'a String>,
) -> Result<BTreeSet<&'a String>, String> {
    let mut set = BTreeSet::new();
    for id in values {
        if !(1..=48).contains(&id.len())
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(format!("{kind}: invalid identifier {id:?}"));
        }
        if !set.insert(id) {
            return Err(format!("{kind}: duplicate {id}"));
        }
    }
    if !(1..=1024).contains(&set.len()) {
        return Err(format!("{kind}: expected 1–1024 entries"));
    }
    Ok(set)
}
fn refs(owner: &str, values: &[String], known: &BTreeSet<&String>) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for value in values {
        if !known.contains(value) {
            return Err(format!("{owner}: missing reference {value}"));
        }
        if !seen.insert(value) {
            return Err(format!("{owner}: repeated reference {value}"));
        }
    }
    Ok(())
}
fn text(owner: &str, values: &[&str]) -> Result<(), String> {
    for value in values {
        if value.trim() != *value
            || !(1..=200).contains(&value.len())
            || value.chars().any(char::is_control)
        {
            return Err(format!("{owner}: invalid display text"));
        }
    }
    Ok(())
}

impl Registry {
    pub fn parse(source: &str, bytes: &[u8]) -> Result<Self, String> {
        let data: Definitions =
            serde_json::from_slice(bytes).map_err(|e| format!("{source}: {e}"))?;
        let registry = Self(data);
        registry.validate().map_err(|e| format!("{source}: {e}"))?;
        Ok(registry)
    }
    pub fn data(&self) -> &Definitions {
        &self.0
    }
    fn validate(&self) -> Result<(), String> {
        let d = &self.0;
        if d.version != 1 {
            return Err(format!("unsupported content version {}", d.version));
        }
        let skills = ids("skills", d.skills.iter().map(|x| &x.id))?;
        let backgrounds = ids("backgrounds", d.backgrounds.iter().map(|x| &x.id))?;
        let traits = ids("traits", d.traits.iter().map(|x| &x.id))?;
        let items = ids("items", d.items.iter().map(|x| &x.id))?;
        let packages = ids("packages", d.packages.iter().map(|x| &x.id))?;
        let specializations = ids("specializations", d.specializations.iter())?;
        let proficiencies = ids("proficiencies", d.proficiencies.iter())?;
        ids("races", d.races.iter().map(|x| &x.id))?;
        ids("classes", d.classes.iter().map(|x| &x.id))?;
        for item in &d.items {
            refs(&item.id, item.requires.as_slice(), &proficiencies)?;
        }
        for kit in &d.packages {
            if kit.items.is_empty() {
                return Err(format!("{}: empty kit", kit.id));
            }
            refs(&kit.id, &kit.items, &items)?;
        }
        for t in &d.traits {
            text(&t.id, &[&t.benefit, &t.drawback])?;
            refs(&t.id, &t.conflicts, &traits)?;
            if t.conflicts.contains(&t.id) {
                return Err(format!("{}: self conflict", t.id));
            }
        }
        for b in &d.backgrounds {
            text(&b.id, &[&b.lore, &b.capability, &b.knowledge, &b.hook])?;
            refs(&b.id, &b.trained, &skills)?;
            refs(&b.id, &b.possessions, &items)?;
            if d.items
                .iter()
                .any(|item| b.possessions.contains(&item.id) && item.requires.is_some())
            {
                return Err(format!(
                    "{}: background possessions must be usable by every class",
                    b.id
                ));
            }
            if b.possessions.is_empty() {
                return Err(format!("{}: no possessions", b.id));
            }
        }
        for race in &d.races {
            text(&race.id, &[&race.lore])?;
            for description in &race.capabilities {
                text(&race.id, &[description])?;
            }
            refs(&race.id, &race.trained, &skills)?;
            if race.extra > 1
                || race.capabilities.is_empty()
                || race.names.is_empty()
                || race.surnames.is_empty()
                || race.names.len() > 128
                || race.surnames.len() > 128
            {
                return Err(format!("{}: invalid grant or name pool size", race.id));
            }
            for name in &race.names {
                for surname in &race.surnames {
                    if name_key(&format!("{name} {surname}")).is_err() {
                        return Err(format!(
                            "{}: invalid suggested name {name} {surname}",
                            race.id
                        ));
                    }
                }
            }
        }
        let mut used = BTreeSet::new();
        for c in &d.classes {
            text(&c.id, &[&c.lore])?;
            refs(&c.id, &c.trained, &skills)?;
            refs(&c.id, &c.choices, &skills)?;
            refs(&c.id, &c.proficiencies, &proficiencies)?;
            refs(&c.id, &c.specializations, &specializations)?;
            refs(&c.id, &c.packages, &packages)?;
            refs(&c.id, std::slice::from_ref(&c.background), &backgrounds)?;
            if c.recommended.remaining() != Ok(0)
                || c.packages.is_empty()
                || c.choices.is_empty()
                || c.trained.is_empty()
            {
                return Err(format!("{}: invalid preset or empty selection", c.id));
            }
            for spec in &c.specializations {
                if !used.insert(spec) {
                    return Err(format!("{}: shared specialization {spec}", c.id));
                }
            }
            for kit in d.packages.iter().filter(|k| c.packages.contains(&k.id)) {
                for item in d.items.iter().filter(|i| kit.items.contains(&i.id)) {
                    if item
                        .requires
                        .as_ref()
                        .is_some_and(|p| !c.proficiencies.contains(p))
                    {
                        return Err(format!("{}: missing proficiency for {}", c.id, item.id));
                    }
                }
            }
            for race in &d.races {
                if race.trained.len() + usize::from(race.extra) + c.trained.len() + 3 > skills.len()
                {
                    return Err(format!(
                        "{} and {}: insufficient distinct skills",
                        race.id, c.id
                    ));
                }
            }
        }
        Ok(())
    }
}
