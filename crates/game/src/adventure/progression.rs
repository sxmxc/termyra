//! Earn experience at settlement. Level choices are separate, revision-bound
//! actions at safety. Recompute features with equipment to avoid stacking.
use super::*;
use crate::Rank as Training;
use crate::{content::Definitions, modifier, resolution::proficiency};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Difficulty {
    pub attack_levels: u8,
    pub damage_levels: u8,
    pub armor_levels: u8,
}
impl Difficulty {
    pub(crate) fn valid(&self) -> bool {
        (2..=10).contains(&self.attack_levels)
            && (2..=10).contains(&self.damage_levels)
            && (3..=10).contains(&self.armor_levels)
    }
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progression {
    pub regrowth_hp: u8,
    pub burn_hp: u8,
    pub burn_turns: u8,
    pub training_levels: [u8; 4],
    pub difficulty: Difficulty,
    pub fatal_wounds: u8,
    thresholds: [u32; 20],
    pub encounter: u16,
    pub discovery: u16,
    pub completion: Vec<u16>,
    attributes: Vec<u8>,
    mastery: Vec<u8>,
    expert: Vec<u8>,
    master: u8,
    pub path_levels: [u8; 4],
    pub retraining_per_level: u16,
    pub schools: Vec<School>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct School {
    pub id: String,
    pub feature: Feature,
    pub paths: Vec<Specialization>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Specialization {
    pub id: String,
    pub skill: String,
    pub first: Feature,
    pub late: Feature,
    pub description: String,
    pub directions: [Feature; 2],
    pub capstone: [Feature; 2],
}
impl Specialization {
    pub fn capstone_label(&self) -> String {
        match self.capstone {
            [a, b] if a == b => format!("{} twice", a.label()),
            [a, b] => format!("{} and {}", a.label(), b.label()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Feature {
    Strike,
    Guard,
    Spell,
    Vitality,
}
impl Feature {
    pub fn label(self) -> &'static str {
        match self {
            Self::Strike => "+1 weapon attack and damage",
            Self::Guard => "+1 AC",
            Self::Spell => "+1 ability attack/damage",
            Self::Vitality => "Vitality · +4 bonus HP",
        }
    }
}
// Local to a single edit of one member's plan against one book. Never persisted.
#[derive(PartialEq)]
enum Pick {
    Attribute(usize),
    Path(usize),
    Direction(String, u8),
    Mastery(u8, usize),
    Training(String),
}

impl Progression {
    pub fn thresholds(&self) -> [u32; 20] {
        self.thresholds
    }
    pub fn rider(&self, skill: &CombatSkill, level: u8) -> Option<Rider> {
        if level >= self.path_levels[3] {
            skill.capstone_rider.or(skill.rider)
        } else {
            skill.rider
        }
    }
    pub fn validate(&self, d: &Definitions) -> Result<(), Error> {
        let mut seen = std::collections::BTreeSet::new();
        if !self
            .attributes
            .iter()
            .chain(&self.mastery)
            .chain(&self.expert)
            .chain([&self.master, &self.path_levels[0], &self.path_levels[2]])
            .all(|&l| (2..=20).contains(&l) && seen.insert(l))
            || self.path_levels.windows(2).any(|w| w[0] >= w[1])
            || self.path_levels[3] > 20
            || self.mastery.is_empty()
            || !self.mastery.is_sorted()
            || self.expert.is_empty()
            || self.expert.len() > 3
            || !self.expert.is_sorted()
            || self.expert[0] >= self.master
            || !(1..=100).contains(&self.retraining_per_level)
            || [self.regrowth_hp, self.burn_hp, self.burn_turns]
                .iter()
                .any(|n| !(1..=10).contains(n))
            || self.training_levels.windows(2).any(|p| p[0] >= p[1])
            || self.training_levels[0] < 2
            || self.training_levels[3] > 20
            || self.completion.len() != 6
            || !self.difficulty.valid()
            || !(2..=9).contains(&self.fatal_wounds)
            || self.thresholds[0] != 0
            || self.thresholds.windows(2).any(|v| v[0] >= v[1])
            || self.completion.contains(&0)
            || self.encounter == 0
            || self.discovery == 0
            || self.attributes.iter().any(|v| !(2..=20).contains(v))
            || !self.attributes.is_sorted()
            || self.schools.len() != d.classes.len()
        {
            return Err(Error::InvalidDefinition);
        }
        for c in &d.classes {
            let school = self.school(&c.id)?;
            if !(1..=tactics::MAX_OPTIONS).contains(&school.paths.len())
                || school.paths.len() != c.specializations.len()
            {
                return Err(Error::InvalidDefinition);
            }
            for (path, key) in school.paths.iter().zip(&c.specializations) {
                if path.description.trim().is_empty()
                    || path.description.len() > 180
                    || path.description.chars().any(char::is_control)
                    || path.directions[0] == path.directions[1]
                    || &path.id != key
                    || !d.skills.iter().any(|s| s.id == path.skill)
                {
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
            let [_, second, fork, cap] = self.path_levels;
            *h.skills.entry(path.skill.clone()).or_default() += if h.level >= fork { 4 } else { 2 };
            apply(path.first);
            if h.level >= second {
                apply(path.late)
            }
            if let Some(i) = h.development {
                apply(
                    *path
                        .directions
                        .get(usize::from(i))
                        .ok_or(Error::InvalidDefinition)?,
                )
            }
            if h.level >= cap {
                for f in path.capstone {
                    apply(f)
                }
            }
        }
        Ok(())
    }
    pub fn earned(&self, xp: u64) -> u8 {
        rpg::attained(&self.thresholds, xp) as u8
    }
    pub(super) fn floor(&self, xp: u64) -> u64 {
        u64::from(self.thresholds[usize::from(self.earned(xp).saturating_sub(3))])
    }
    /// Announce automatic gains from the same promotion used by the review.
    /// A plan with unresolved decisions can promise only categories of rewards.
    pub fn pending_gains(&self, hero: &Hero, earned: u8, b: &Book) -> String {
        if earned == hero.level + 1
            && !self.decision(earned)
            && let Ok(step) = self.raise(&mut hero.clone(), 0, b)
            && !step.gains.is_empty()
        {
            return step.gains.join(" · ");
        }
        self.opportunities(hero.level, earned)
    }

    pub fn opportunities(&self, from: u8, earned: u8) -> String {
        let mut labels = vec![];
        for l in from + 1..=earned {
            let name = if self.attributes.contains(&l) {
                "Attributes"
            } else if l == self.path_levels[0] {
                "Specialization"
            } else if self.mastery.contains(&l) {
                "Mastery"
            } else if self.expert.contains(&l) {
                "Expert"
            } else if l == self.master {
                "Master"
            } else if l == self.path_levels[2] {
                "Path choice"
            } else if l == self.path_levels[3] {
                "Capstone"
            } else if self.training_levels.contains(&l) {
                "Class training"
            } else {
                "New technique"
            };
            if !labels.contains(&name) {
                labels.push(name)
            }
        }
        labels.join(" · ")
    }
    pub fn decision(&self, l: u8) -> bool {
        self.attributes.contains(&l)
            || self.mastery.contains(&l)
            || self.expert.contains(&l)
            || [self.master, self.path_levels[0], self.path_levels[2]].contains(&l)
    }
    /// A snapshot must refer to earned decisions in the pinned discipline.
    pub(super) fn valid_build(&self, h: &Hero, book: &Book) -> bool {
        let Some(c) = book.classes.iter().find(|c| c.id == h.class) else {
            return false;
        };
        let [entry, _, direction, _] = self.path_levels;
        let masters = usize::from(h.level >= self.master);
        (1..=20).contains(&h.level)
            && h.max_hp > 0
            && (0..=h.max_hp).contains(&h.hp)
            && h.points <= h.capacity(c)
            && h.health.condition.is_none_or(|(id, attack)| {
                book.guide.condition(id).is_some_and(|c| c.attack == attack)
            })
            && h.initial
                .iter()
                .zip(h.attributes)
                .all(|(&base, current)| (8..=17).contains(&base) && (base..=20).contains(&current))
            && h.path.is_some() == (h.level >= entry)
            && h.path.as_ref().is_none_or(|id| {
                self.school(&h.class)
                    .is_ok_and(|school| school.paths.iter().any(|p| &p.id == id))
            })
            && h.development.is_some() == (h.level >= direction)
            && h.development.is_none_or(|i| i < 2)
            && h.training
                .values()
                .filter(|&&r| r == Training::Master)
                .count()
                == masters
            && h.training
                .values()
                .filter(|&&r| matches!(r, Training::Master | Training::Expert))
                .count()
                == self.expert.partition_point(|l| *l <= h.level)
            && h.mastery.len() == self.mastery.partition_point(|l| *l <= h.level)
            && h.mastery.iter().all(|(&id, &choice)| {
                c.skills.iter().any(|s| {
                    s.id == id
                        && s.unlock.unwrap_or(1) < h.level
                        && (s.path.is_none() || s.path == h.path)
                        && usize::from(choice) < s.mastery.len()
                })
            })
    }
    pub fn validate_class(&self, c: &Discipline) -> bool {
        let levels = &self.path_levels;
        c.capacity > 0
            && c.growth.windows(2).all(|p| p[0].0 < p[1].0)
            && c.growth
                .iter()
                .all(|(l, n)| (2..=20).contains(l) && (1..=5).contains(n))
            && u16::from(c.capacity) + c.growth.iter().map(|p| u16::from(p.1)).sum::<u16>() <= 30
            && self.school(&c.id).is_ok_and(|school| {
                school.paths.iter().all(|p| {
                    levels[..2].iter().all(|l| {
                        c.skills
                            .iter()
                            .any(|s| s.path.as_ref() == Some(&p.id) && s.unlock == Some(*l))
                    }) && self.mastery.iter().enumerate().all(|(i, l)| {
                        c.skills
                            .iter()
                            .filter(|s| {
                                !s.mastery.is_empty()
                                    && s.unlock.unwrap_or(1) < *l
                                    && (s.path.is_none() || s.path.as_ref() == Some(&p.id))
                            })
                            .count()
                            > i
                    })
                })
            })
    }
    fn preview(&self, skill: &CombatSkill, class: &Discipline, level: u8) -> TechniquePreview {
        TechniquePreview {
            damage_modifier: 0,
            name: skill.name.clone(),
            level: skill.unlock.unwrap_or(1),
            resource: class.resource.clone(),
            cost: skill.cost,
            quick: skill.quick,
            aim: skill.aim,
            damage: skill.damage.clone().zip(skill.element),
            healing: skill.healing,
            effect: skill.effect,
            strength: skill.strength,
            regrowth_hp: self.regrowth_hp,
            rider: self.rider(skill, level),
        }
    }
    pub(super) fn raise(&self, h: &mut Hero, pick: u8, b: &Book) -> Result<Promotion, Error> {
        self.raise_with_options(h, pick, b, |_| {})
    }
    fn raise_with_options(
        &self,
        h: &mut Hero,
        pick: u8,
        b: &Book,
        mut option: impl FnMut(Pick),
    ) -> Result<Promotion, Error> {
        let level = h
            .level
            .checked_add(1)
            .filter(|l| *l <= 20)
            .ok_or(Error::Limit)?;
        let class = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::InvalidDefinition)?;
        let school = self.school(&h.class)?;
        let [first, second, fork, cap] = self.path_levels;
        let con = modifier(h.attributes[2]);
        let before = h.capacity(class);
        let mut techniques = vec![];

        let mut options = vec![];
        let mut gains = vec![];
        let mut features = vec![];
        let i = usize::from(pick);
        if self.attributes.contains(&level) {
            let primary = class.attribute as usize;
            let mut order = vec![primary];
            for j in [2, 1, 0, 4, 3, 5] {
                if j != primary {
                    order.push(j)
                }
            }
            order.retain(|&j| h.attributes[j] < 20);
            for &j in &order {
                option(Pick::Attribute(j));
                let score = h.attributes[j];
                let new = (score + 2).min(20);
                let name = ["STR", "DEX", "CON", "INT", "WIS", "CHA"][j];
                options.push(format!(
                    "{name} {score} → {new} · modifier {:+} → {:+} · saves and related checks",
                    modifier(score),
                    modifier(new)
                ));
            }
            let j = *order.get(i).ok_or(Error::Unavailable)?;
            h.attributes[j] = (h.attributes[j] + 2).min(20);
            h.dexterity = h.attributes[1];
        } else if level == first {
            for (index, path) in school.paths.iter().enumerate() {
                option(Pick::Path(index));
                let mut label = format!(
                    "{} · {} · {} +2 · {} · L{second} {} · L{fork} {} or {} · L{cap} {}",
                    path.id.replace('_', " "),
                    path.description,
                    path.skill,
                    path.first.label(),
                    path.late.label(),
                    path.directions[0].label(),
                    path.directions[1].label(),
                    path.capstone_label()
                );
                for skill in class
                    .skills
                    .iter()
                    .filter(|s| s.path.as_ref() == Some(&path.id))
                {
                    label.push_str(&format!(" · L{} {}", skill.unlock.unwrap_or(1), skill.name));
                }
                options.push(label)
            }
            h.path = Some(school.paths.get(i).ok_or(Error::Unavailable)?.id.clone());
        } else if self.mastery.contains(&level) {
            let mut selected = None;
            for skill in class.skills.iter().filter(|s| {
                s.unlock.unwrap_or(1) < level
                    && (s.path.is_none() || s.path == h.path)
                    && !h.mastery.contains_key(&s.id)
            }) {
                for (j, m) in skill.mastery.iter().enumerate() {
                    option(Pick::Mastery(skill.id, j));
                    if options.len() == i {
                        selected = Some((skill.id, j as u8));
                        techniques.push(self.preview(skill, class, level));
                        techniques.push(self.preview(
                            &skill.improved(m).ok_or(Error::InvalidDefinition)?,
                            class,
                            level,
                        ));
                    }
                    let improvement = match m {
                        Improvement::Efficient => "cost −1".into(),
                        Improvement::Healing(n) => format!("heal +{n}"),
                        Improvement::Strength(n) => format!("potency {n}"),
                        Improvement::Control(e) => format!("{e:?}"),
                        Improvement::Pair(d) => format!("two foes {d}"),
                        Improvement::Focus(d) => format!("one foe {d}"),
                        Improvement::Damage(d) => format!("damage {d}"),
                    };
                    options.push(format!("Mastery · {} · {improvement}", skill.name));
                }
            }
            let (id, upgrade) = selected.ok_or(Error::Unavailable)?;
            h.mastery.insert(id, upgrade);
        } else if self.expert.contains(&level) || self.master == level {
            let (rank, promoted, title) = if self.master == level {
                (Training::Expert, Training::Master, "Expert → Master")
            } else {
                (Training::Trained, Training::Expert, "Trained → Expert")
            };
            let prof = proficiency(level).ok_or(Error::Limit)?;
            let mut eligible: Vec<_> = h
                .training
                .iter()
                .filter(|(_, r)| **r == rank)
                .map(|(k, _)| k.clone())
                .collect();
            eligible.sort_by_key(|k| {
                std::cmp::Reverse(b.guide.attributes.get(k).map(|&j| h.attributes[j]))
            });
            for k in &eligible {
                option(Pick::Training(k.clone()));
                options.push(format!(
                    "{} · {title} · training +{} → +{}",
                    k.replace('_', " "),
                    rank.bonus(prof),
                    promoted.bonus(prof)
                ));
            }
            h.training
                .insert(eligible.get(i).ok_or(Error::Unavailable)?.clone(), promoted);
        } else if level != fork && pick != 0 {
            return Err(Error::Unavailable);
        }
        if self.training_levels.contains(&level) {
            features.push(school.feature)
        }
        if self.path_levels.contains(&level) {
            let path = school
                .paths
                .iter()
                .find(|p| Some(&p.id) == h.path.as_ref())
                .ok_or(Error::InvalidDefinition)?;
            if level == first {
                features.push(path.first)
            }
            if level == second {
                features.push(path.late)
            }
            if level == fork {
                for n in 0..2 {
                    option(Pick::Direction(path.id.clone(), n));
                }
                gains.push(format!("{} +2", path.skill));
                options.extend(
                    path.directions
                        .iter()
                        .map(|f| format!("{} · {}", path.id, f.label())),
                );
                features.push(*path.directions.get(i).ok_or(Error::Unavailable)?);
                h.development = Some(pick);
            }
            if level == cap {
                gains.push(format!("{} · Capstone", path.id.replace('_', " ")));
                features.extend(path.capstone)
            }
        }
        for skill in class
            .skills
            .iter()
            .filter(|s| s.unlock == Some(level) && (s.path.is_none() || s.path == h.path))
        {
            gains.push(format!("Learn {}", skill.name));
        }
        if level == cap {
            for skill in &class.skills {
                if let Some(Rider::Aegis(n)) = skill.capstone_rider
                    && (skill.path.is_none() || skill.path == h.path)
                {
                    gains.push(format!("{} · Ward {n}", skill.name));
                }
            }
        }
        let new_con = modifier(h.attributes[2]);
        let mut gain =
            (class.hit_die as i16 / 2 + 1 + new_con).max(1) + (new_con - con) * i16::from(h.level);
        for f in &features {
            if *f == Feature::Vitality {
                gain += 4
            }
        }
        match features.as_slice() {
            [a, b] if a == b => gains.push(format!("{} twice", a.label())),
            _ => gains.extend(features.into_iter().map(|f| f.label().to_owned())),
        }
        let hp = h.max_hp;
        let prof = h.proficiency;
        h.proficiency = proficiency(level).ok_or(Error::Limit)?;
        h.max_hp = h.max_hp.checked_add(gain).ok_or(Error::Limit)?;
        h.hp = h.hp.checked_add(gain).ok_or(Error::Limit)?;
        h.level = level;
        Ok(Promotion {
            level,
            hp: [hp, h.max_hp],
            proficiency: [prof, h.proficiency],
            capacity: [before, h.capacity(class)],
            mastery: self.mastery.contains(&level),
            techniques,
            gains,
            options,
        })
    }
    fn start(
        &self,
        h: &Hero,
        b: &Book,
        xp: u64,
        target: u8,
        retrain: bool,
    ) -> Result<(Hero, u64), Error> {
        let mut next = h.clone();
        let c = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::InvalidDefinition)?;
        let mut fee = 0;
        if retrain {
            if target != h.level || !(2..=h.level).any(|l| self.decision(l)) {
                return Err(Error::Unavailable);
            }
            if h.retrained {
                fee = u64::from(h.level) * u64::from(self.retraining_per_level)
            }
            next.level = 1;
            next.retrained = true;
            next.path = None;
            next.mastery.clear();
            next.development = None;
            next.attributes = h.initial;
            next.dexterity = h.initial[1];
            next.proficiency = 2;
            next.max_hp = (c.hit_die as i16 + modifier(h.initial[2])).max(1);
            next.hp = next.max_hp;
            for rank in next.training.values_mut() {
                if *rank != Training::Untrained {
                    *rank = Training::Trained
                }
            }
        }
        if target <= next.level || target > self.earned(xp) {
            return Err(Error::Unavailable);
        }
        Ok((next, fee))
    }

    /// Rebuild the old and edited paths in lockstep. A valid index can mean a
    /// different skill after an edit, so compare the identity at each level.
    /// The returned plan still requires normal projection and locked validation.
    pub fn revise(
        &self,
        h: &Hero,
        b: &Book,
        xp: u64,
        mut plan: Development,
        level: u8,
        choice: u8,
    ) -> Result<(Development, Vec<u8>), Error> {
        let target = if plan.retrain {
            h.level
        } else {
            self.earned(xp)
        };
        let (mut old, _) = self.start(h, b, xp, target, plan.retrain)?;
        if level <= old.level || level > target || !self.decision(level) {
            return Err(Error::Unavailable);
        }
        let mut new = old.clone();
        let mut replaced = Vec::new();
        for n in old.level + 1..=target {
            let pick = &mut plan.picks[usize::from(n - 2)];
            let mut keys = Vec::new();
            self.raise_with_options(&mut old, *pick, b, |key| keys.push(key))?;
            if n == level {
                *pick = choice;
            } else if n > level
                && let Some(key) = keys.get(usize::from(*pick))
            {
                let mut eligible = Vec::new();
                // Probe the same authoritative alternatives on a scratch hero.
                self.raise_with_options(&mut new.clone(), 0, b, |key| eligible.push(key))?;
                *pick = if let Some(index) = eligible.iter().position(|k| k == key) {
                    u8::try_from(index).map_err(|_| Error::Limit)?
                } else {
                    replaced.push(n);
                    0
                };
            }
            self.raise(&mut new, *pick, b)?;
        }
        Ok((plan, replaced))
    }
    /// Both the read-only review and the locked command project from the same original hero.
    pub fn project(
        &self,
        h: &Hero,
        kit: &Inventory,
        xp: u64,
        b: &Book,
        target: u8,
        plan: Development,
    ) -> Result<(Hero, Advancement), Error> {
        let (mut next, fee) = self.start(h, b, xp, target, plan.retrain)?;
        let c = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::InvalidDefinition)?;
        let mut steps = vec![];
        for (i, &pick) in plan.picks.iter().enumerate() {
            let level = i as u8 + 2;
            if level <= next.level || level > target {
                if pick != 0 {
                    return Err(Error::Unavailable);
                }
                continue;
            }
            steps.push(self.raise(&mut next, pick, b)?);
        }
        if plan.retrain {
            next.hp = h.hp.min(next.max_hp)
        }
        kit.apply(b, &mut next)?;
        // Keep both sides of a mastery decision. Elsewhere show the final build.
        for step in &mut steps {
            if !step.mastery {
                for skill in c.skills.iter().filter(|s| {
                    if step.level == self.path_levels[0] {
                        s.path.is_some() && s.path == next.path
                    } else {
                        s.unlock == Some(step.level) && (s.path.is_none() || s.path == next.path)
                    }
                }) {
                    step.techniques.push(self.preview(
                        skill.effective(&next)?.as_ref(),
                        c,
                        next.level,
                    ));
                }
            }
            for technique in &mut step.techniques {
                technique.damage_modifier = crate::encounter::damage_power(
                    technique.aim,
                    next.technique_modifier(technique.damage.as_ref().map(|d| d.1)),
                );
            }
        }
        Ok((next, Advancement { plan, fee, steps }))
    }
}
impl Game {
    pub(super) fn advance_member(
        &mut self,
        b: &Book,
        key: u64,
        target: u8,
        plan: Development,
    ) -> Result<(), Error> {
        if plan.retrain && !self.story.tutor {
            return Err(Error::Unavailable);
        }
        let (h, i, xp) = if key == 0 {
            (&mut self.hero, &self.inventory, self.xp)
        } else {
            let m = self
                .company
                .as_mut()
                .and_then(|t| t.members.iter_mut().find(|v| v.key() == key))
                .ok_or(Error::Unavailable)?;
            (&mut m.hero, &m.kit, m.xp)
        };
        let (proposed, review) = b.progression.project(h, i, xp, b, target, plan)?;
        self.gold = self
            .gold
            .checked_sub(review.fee)
            .ok_or(Error::Unavailable)?;
        *h = proposed;
        if self.load(b)? > self.capacity()
            || self.company.as_ref().is_some_and(|t| {
                t.members
                    .iter()
                    .any(|m| !m.load(b).is_ok_and(|n| n <= m.capacity()))
            })
        {
            return Err(Error::Unavailable);
        }
        Ok(())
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
            .generated()
            .and_then(|c| c.definition(b))
            .filter(|f| self.helped(f))
            .and_then(|f| f.relief.as_ref())
            .map_or(0, |r| u32::from(r.bonus));
        Ok((
            u32::from(completion),
            relief + self.spec.adventure(b).map_or(0, |a| u32::from(a.bonus_xp)),
        ))
    }
}
