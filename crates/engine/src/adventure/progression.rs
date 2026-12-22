//! Earn experience at settlement. Level choices are separate, revision-bound
//! actions at safety. Recompute features with equipment to avoid stacking.
use super::*;
use crate::{content::Definitions, modifier, resolution::proficiency};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Difficulty {
    /// Minion, standard, elite and Keeper HP gained per level, in tenths.
    pub hp_tenths: [u8; 4],
    pub attack_levels: u8,
    pub damage_levels: u8,
    pub armor_levels: u8,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progression {
    pub regrowth_hp: u8,
    pub burn_hp: u8,
    pub burn_turns: u8,
    training_levels: [u8; 4],
    pub difficulty: Difficulty,
    pub fatal_wounds: u8,
    thresholds: [u32; 20],
    pub(super) encounter: u16,
    pub(super) discovery: u16,
    pub(super) completion: Vec<u16>,
    attributes: Vec<u8>,
    schools: Vec<School>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct School {
    id: String,
    feature: Feature,
    paths: [Path; 3],
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Path {
    id: String,
    skill: String,
    first: Feature,
    late: Feature,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
enum Feature {
    Strike,
    Guard,
    Spell,
    Vitality,
}
impl Feature {
    fn label(self) -> &'static str {
        match self {
            Self::Strike => "+1 weapon attack and damage",
            Self::Guard => "+1 AC",
            Self::Spell => "+1 ability attack/damage",
            Self::Vitality => "+4 HP",
        }
    }
}
impl Progression {
    pub fn validate(&self, d: &Definitions) -> Result<(), Error> {
        if [self.regrowth_hp, self.burn_hp, self.burn_turns]
            .iter()
            .any(|n| !(1..=10).contains(n))
            || self.training_levels.windows(2).any(|p| p[0] >= p[1])
            || self.training_levels[0] < 2
            || self.training_levels[3] > 20
            || self.completion.len() != 6
            || {
                let d = &self.difficulty;
                !d.hp_tenths.is_sorted()
                    || d.hp_tenths[0] == 0
                    || d.hp_tenths[3] > 60
                    || !(2..=10).contains(&d.attack_levels)
                    || !(2..=10).contains(&d.damage_levels)
                    || !(3..=10).contains(&d.armor_levels)
            }
            || !(2..=9).contains(&self.fatal_wounds)
            || self.thresholds[0] != 0
            || self.thresholds.windows(2).any(|v| v[0] >= v[1])
            || self.completion.contains(&0)
            || self.encounter == 0
            || self.discovery == 0
            || self
                .attributes
                .iter()
                .any(|v| !(2..=20).contains(v) || *v == 5)
            || !self.attributes.is_sorted()
            || self.schools.len() != d.classes.len()
        {
            return Err(Error::InvalidDefinition);
        }
        for c in &d.classes {
            let school = self.school(&c.id)?;
            for (path, key) in school.paths.iter().zip(&c.specializations) {
                if &path.id != key || !d.skills.iter().any(|s| s.id == path.skill) {
                    return Err(Error::InvalidDefinition);
                }
            }
        }
        Ok(())
    }
    fn school(&self, id: &str) -> Result<&School, Error> {
        self.schools
            .iter()
            .find(|s| s.id == id)
            .ok_or(Error::InvalidDefinition)
    }
    pub fn next(&self, h: &Hero) -> Option<u32> {
        self.thresholds.get(usize::from(h.level)).copied()
    }
    pub(super) fn apply_features(&self, h: &mut Hero) -> Result<(), Error> {
        let s = self.school(&h.class)?;
        let mut apply = |feature| match feature {
            Feature::Guard => h.ac += 1,
            Feature::Strike => h.weapon_modifier += 1,
            Feature::Spell => h.ability_modifier += 1,
            Feature::Vitality => {} // Maximum HP changes only on promotion.
        };
        for level in self.training_levels {
            if h.level >= level {
                apply(s.feature)
            }
        }
        if let Some(id) = &h.path {
            let path = s
                .paths
                .iter()
                .find(|p| p.id == *id)
                .ok_or(Error::InvalidDefinition)?;
            *h.skills.entry(path.skill.clone()).or_default() += if h.level >= 15 { 4 } else { 2 };
            apply(path.first);
            if h.level >= 10 {
                apply(path.late)
            }
            if h.level >= 20 {
                apply(path.first)
            }
        }
        Ok(())
    }
    pub fn choices(&self, h: &Hero, xp: u64, b: &Book) -> Result<Vec<tactics::Promotion>, Error> {
        if self.next(h).is_none_or(|n| xp < u64::from(n)) {
            return Ok(vec![]);
        }
        let mut out = vec![];
        let count = if h.level == 4 {
            3
        } else if self.attributes.contains(&(h.level + 1)) {
            6
        } else {
            1
        };
        let class = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::InvalidDefinition)?;
        let preview = |choice, proposed: &Hero, label| {
            let unlocks = class
                .skills
                .iter()
                .filter(|s| {
                    s.unlock.is_some_and(|level| {
                        level > h.level
                            && (level <= proposed.level || proposed.level == 5 && s.path.is_some())
                    }) && (s.path.is_none() || s.path == proposed.path)
                })
                .map(|s| tactics::Unlock {
                    level: s.unlock.unwrap_or_default(),
                    name: s.name.clone(),
                    cost: s.cost,
                    resource: format!("{:?}", class.resource),
                    aim: s.aim,
                    strength: s.strength,
                    regrowth_hp: self.regrowth_hp,
                    effect: s.effect,
                    rider: s.rider,
                })
                .collect();
            tactics::Promotion(
                choice,
                proposed.level,
                [h.max_hp, proposed.max_hp],
                [h.proficiency, proposed.proficiency],
                label,
                unlocks,
            )
        };
        for choice in 0..count {
            let mut proposed = h.clone();
            if let Some(label) = self.raise(&mut proposed, choice, b)? {
                out.push(preview(choice, &proposed, label));
            }
        }
        if let Some((proposed, label)) = self.recommended(h, xp, b)? {
            out.push(preview(6, &proposed, label));
        }
        Ok(out)
    }
    fn recommended(&self, h: &Hero, xp: u64, b: &Book) -> Result<Option<(Hero, String)>, Error> {
        if h.path.is_none() || h.level < 5 {
            return Ok(None);
        }
        let primary = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::InvalidDefinition)?
            .attribute as usize;
        let mut proposed = h.clone();
        while self.next(&proposed).is_some_and(|n| xp >= u64::from(n)) {
            let choice = if self.attributes.contains(&(proposed.level + 1)) {
                [primary, 2, 1, 0, 4, 3, 5]
                    .into_iter()
                    .find(|&i| proposed.attributes[i] < 20)
                    .ok_or(Error::Limit)? as u8
            } else {
                0
            };
            self.raise(&mut proposed, choice, b)?
                .ok_or(Error::InvalidDefinition)?;
        }
        if proposed.level <= h.level + 1 {
            return Ok(None);
        }
        let mut label = "Recommended".to_string();
        for (i, name) in ["STR", "DEX", "CON", "INT", "WIS", "CHA"]
            .iter()
            .enumerate()
        {
            if proposed.attributes[i] != h.attributes[i] {
                label.push_str(&format!(
                    " {name} {}>{}",
                    h.attributes[i], proposed.attributes[i]
                ));
            }
        }
        Ok(Some((proposed, label)))
    }
    pub(super) fn raise(
        &self,
        h: &mut Hero,
        choice: u8,
        b: &Book,
    ) -> Result<Option<String>, Error> {
        let level = h.level.checked_add(1).ok_or(Error::Limit)?;
        let school = self.school(&h.class)?;
        let class = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::InvalidDefinition)?;
        let mut labels = vec![];
        let mut features = vec![];
        let con = modifier(h.attributes[2]);
        if self.attributes.contains(&level) {
            let Some(score) = h.attributes.get_mut(usize::from(choice)) else {
                return Ok(None);
            };
            if *score >= 20 {
                return Ok(None);
            }
            let new = (*score + 2).min(20);
            labels.push(format!(
                "{} {} > {}",
                ["STR", "DEX", "CON", "INT", "WIS", "CHA"][usize::from(choice)],
                score,
                new
            ));
            *score = new;
            h.dexterity = h.attributes[1];
        } else if level == 5 {
            let Some(p) = school.paths.get(usize::from(choice)) else {
                return Ok(None);
            };
            h.path = Some(p.id.clone());
            labels.push(format!(
                "{} / {} +2 / now {} / Lv 10 {}",
                p.id.replace('_', " "),
                p.skill.replace('_', " "),
                p.first.label(),
                p.late.label()
            ));
            features.push(p.first)
        } else if choice != 0 {
            return Ok(None);
        }
        if self.training_levels.contains(&level) {
            features.push(school.feature)
        }
        if matches!(level, 10 | 15 | 20) {
            let p = school
                .paths
                .iter()
                .find(|p| Some(&p.id) == h.path.as_ref())
                .ok_or(Error::InvalidDefinition)?;
            match level {
                10 => features.push(p.late),
                15 => labels.push(format!("{} +2", p.skill)),
                _ => features.push(p.first),
            }
        }
        let new_con = modifier(h.attributes[2]);
        let mut gain =
            (class.hit_die as i16 / 2 + 1 + new_con).max(1) + (new_con - con) * i16::from(h.level);
        for f in features {
            if matches!(f, Feature::Vitality) {
                gain += 4
            }
            if level != 5 {
                labels.push(f.label().to_string());
            }
        }
        h.proficiency = proficiency(level).ok_or(Error::Limit)?;
        h.max_hp = h.max_hp.checked_add(gain).ok_or(Error::Limit)?;
        h.hp = h.hp.checked_add(gain).ok_or(Error::Limit)?;
        h.level = level;
        Ok(Some(labels.join(" / ")))
    }
}
impl Game {
    pub(super) fn advance_member(
        &mut self,
        b: &Book,
        key: u64,
        level: u8,
        choice: u8,
    ) -> Result<(), Error> {
        let p = &b.progression;
        let (h, i, xp) = if key == 0 {
            (&mut self.hero, &mut self.inventory, self.xp)
        } else {
            let m = self
                .company
                .as_mut()
                .and_then(|t| t.members.iter_mut().find(|v| v.key() == key))
                .ok_or(Error::Unavailable)?;
            (&mut m.hero, &mut m.kit, m.xp)
        };
        let previous = h.proficiency;
        if level != h.level + 1 || p.next(h).is_none_or(|n| u64::from(n) > xp) {
            return Err(Error::Unavailable);
        }
        if choice == 6 {
            *h = p.recommended(h, xp, b)?.ok_or(Error::Unavailable)?.0;
        } else if p.raise(h, choice, b)?.is_none() {
            return Err(Error::Unavailable);
        }
        for rank in i.skills.values_mut() {
            *rank = *rank / previous * h.proficiency
        }
        i.apply(b, h)
    }
}

impl Expedition {
    pub fn return_xp(&self, b: &Book, complete: bool) -> Result<u32, Error> {
        if !complete {
            return Ok(self.earned);
        }
        self.completion_xp(b)
    }
    pub(super) fn completion_xp(&self, b: &Book) -> Result<u32, Error> {
        let (completion, bonus) = self.completion_rewards(b)?;
        self.earned
            .checked_add(completion + bonus)
            .ok_or(Error::Limit)
    }
    pub fn settlement_xp(&self, b: &Book, complete: bool) -> Result<(u32, u32), Error> {
        if !complete {
            return Ok((0, 0));
        }
        self.completion_rewards(b)
    }
    fn completion_rewards(&self, b: &Book) -> Result<(u32, u32), Error> {
        let p = &b.progression;
        let completion = *p
            .completion
            .get(usize::from(self.spec.threat()))
            .ok_or(Error::InvalidDefinition)?;
        let relief = self
            .spec
            .contract()
            .and_then(|c| c.definition(b))
            .filter(|f| self.helped(f))
            .and_then(|f| f.relief.as_ref())
            .map_or(0, |r| u32::from(r.bonus));
        Ok((u32::from(completion), relief))
    }
}
