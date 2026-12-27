//! Recommendations and custom choices pass through the same grant resolver.
use crate::{
    Allocation, AllocationError, NameError, Rank,
    content::{Background, Class, Definitions, Race},
    name_key,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Build {
    pub race: String,
    pub class: String,
    pub background: String,
    pub allocation: Allocation,
    pub skills: Vec<String>,
    pub traits: Vec<String>,
    pub package: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub name: String,
    pub pronouns: Option<String>,
    pub build: Build,
}
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Race,
    Class,
    Background,
}
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Training {
    pub skill: String,
    pub rank: Rank,
    pub source: Source,
    pub selected: bool,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Actor {
    pub attributes: [u8; 6],
    pub training: Vec<Training>,
    pub equipment_proficiencies: Vec<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Grant {
    pub item: String,
    pub source: Source,
}
/// Snapshot resolved at confirmation. Inventory rows get their own IDs on commit.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Character {
    draft: Draft,
    level: u8,
    actor: Actor,
    grants: Vec<Grant>,
    version: u32,
}
impl Character {
    pub fn draft(&self) -> &Draft {
        &self.draft
    }
    pub fn actor(&self) -> &Actor {
        &self.actor
    }
    pub fn grants(&self) -> &[Grant] {
        &self.grants
    }
    pub fn version(&self) -> u32 {
        self.version
    }
    pub fn level(&self) -> u8 {
        self.level
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum Invalid {
    Name(NameError),
    Pronouns,
    Allocation(AllocationError),
    Race,
    Class,
    Background,
    Skills,
    Traits,
    Conflict,
    Package,
}

struct Origins<'a> {
    race: &'a Race,
    class: &'a Class,
    background: &'a Background,
}
impl Definitions {
    fn origins(
        &self,
        race: &str,
        class: &str,
        background: Option<&str>,
    ) -> Result<Origins<'_>, Invalid> {
        let d = self;
        let race = d.races.iter().find(|r| r.id == race).ok_or(Invalid::Race)?;
        let class = d
            .classes
            .iter()
            .find(|c| c.id == class)
            .ok_or(Invalid::Class)?;
        let background = d
            .backgrounds
            .iter()
            .find(|b| b.id == background.unwrap_or(&class.recommended_background))
            .ok_or(Invalid::Background)?;
        Ok(Origins {
            race,
            class,
            background,
        })
    }
    /// Iterate the pool once, starting at the caller-supplied draw. The realm
    /// checks availability. This never draws from gameplay randomness.
    pub fn suggestions(
        &self,
        race: &str,
        draw: u64,
    ) -> Result<impl ExactSizeIterator<Item = String> + '_, Invalid> {
        let r = self
            .races
            .iter()
            .find(|r| r.id == race)
            .ok_or(Invalid::Race)?;
        let pool = self
            .names
            .iter()
            .find(|pool| pool.id == r.name_pool)
            .ok_or(Invalid::Race)?;
        let count = pool.given_names.len();
        let total = count * pool.surnames.len();
        if total == 0 {
            return Err(Invalid::Race);
        }
        let first = (draw % total as u64) as usize;
        Ok((0..total).map(move |offset| {
            let n = (first + offset) % total;
            format!(
                "{} {}",
                pool.given_names[n % count],
                pool.surnames[n / count]
            )
        }))
    }
    pub fn suggest(&self, race: &str, draw: u64) -> Result<String, Invalid> {
        self.suggestions(race, draw)?.next().ok_or(Invalid::Race)
    }
    pub fn recommend(
        &self,
        race: &str,
        class: &str,
        background: Option<&str>,
    ) -> Result<Build, Invalid> {
        let origins = self.origins(race, class, background)?;
        let skills = self
            .training(&origins, None, &[])?
            .into_iter()
            .filter(|g| g.selected)
            .map(|g| g.skill)
            .collect();
        Ok(Build {
            race: race.into(),
            class: class.into(),
            background: origins.background.id.clone(),
            allocation: origins.class.recommended_attributes.allocation(),
            package: origins
                .class
                .starting_packages
                .first()
                .ok_or(Invalid::Package)?
                .clone(),
            skills,
            traits: vec![],
        })
    }
    /// Reconcile changed grants without discarding independent player choices.
    pub fn revise(
        &self,
        previous: &Build,
        race: &str,
        class: &str,
        background: &str,
    ) -> Result<Build, Invalid> {
        let o = self.origins(race, class, Some(background))?;
        let mut next = previous.clone();
        next.race = race.into();
        next.class = class.into();
        next.background = background.into();
        if !o.class.starting_packages.contains(&next.package) {
            next.package = o
                .class
                .starting_packages
                .first()
                .ok_or(Invalid::Package)?
                .clone();
        }
        next.skills = self
            .training(&o, None, &previous.skills)?
            .into_iter()
            .filter(|t| t.selected)
            .map(|t| t.skill)
            .collect();
        Ok(next)
    }
    // Resolve all fixed grants before any choice. A duplicate produces one
    // alternative for its source, never an automatic proficiency upgrade.
    fn training(
        &self,
        o: &Origins<'_>,
        choices: Option<&[String]>,
        preferred: &[String],
    ) -> Result<Vec<Training>, Invalid> {
        let mut grants: Vec<Training> = vec![];
        let mut open = vec![Source::Class];
        for (source, fixed) in [
            (Source::Race, o.race.trained_skills.as_slice()),
            (Source::Class, &o.class.trained_skills),
            (Source::Background, &o.background.trained_skills),
        ] {
            for skill in fixed {
                if grants.iter().any(|g| g.skill == *skill) {
                    open.push(source.clone())
                } else {
                    grants.push(Training {
                        skill: skill.clone(),
                        rank: Rank::Trained,
                        source: source.clone(),
                        selected: false,
                    });
                }
            }
        }
        if o.race.additional_trained_skill_choices == 1 {
            open.push(Source::Race)
        }
        if choices.is_some_and(|v| v.len() != open.len()) {
            return Err(Invalid::Skills);
        }
        for (index, source) in open.into_iter().enumerate() {
            let free = |s: &&String| !grants.iter().any(|g| g.skill == **s);
            let mut eligible: Vec<_> = o.class.skill_options.iter().filter(free).collect();
            if index != 0 || eligible.is_empty() {
                eligible = self.skills.iter().map(|s| &s.id).filter(free).collect();
            }
            let skill = match choices {
                Some(values) if eligible.contains(&&values[index]) => values[index].clone(),
                Some(_) => return Err(Invalid::Skills),
                None => preferred
                    .get(index)
                    .filter(|id| eligible.contains(id))
                    .or_else(|| preferred.iter().find(|id| eligible.contains(id)))
                    .or_else(|| eligible.first().copied())
                    .ok_or(Invalid::Skills)?
                    .clone(),
            };
            grants.push(Training {
                skill,
                source,
                rank: Rank::Trained,
                selected: true,
            });
        }
        Ok(grants)
    }
    pub fn review(&self, draft: Draft) -> Result<Character, Invalid> {
        name_key(&draft.name).map_err(Invalid::Name)?;
        if draft.pronouns.as_ref().is_some_and(|p| {
            p.is_empty()
                || p.trim() != p
                || p.len() > 48
                || !p.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
        }) {
            return Err(Invalid::Pronouns);
        }
        let (actor, grants) = self.resolve(&draft.build)?;
        Ok(Character {
            draft,
            level: 1,
            actor,
            grants,
            version: self.version,
        })
    }

    /// Resolve a build before identity entry, using the same rules as confirmation.
    pub fn resolve(&self, b: &Build) -> Result<(Actor, Vec<Grant>), Invalid> {
        let o = self.origins(&b.race, &b.class, Some(&b.background))?;
        let attributes = b.allocation.starting().map_err(Invalid::Allocation)?;
        let training = self.training(&o, Some(&b.skills), &[])?;
        let d = self;
        if b.traits.len() > 2 {
            return Err(Invalid::Traits);
        }
        for (i, id) in b.traits.iter().enumerate() {
            let t = d
                .traits
                .iter()
                .find(|t| t.id == *id)
                .ok_or(Invalid::Traits)?;
            if b.traits[..i].contains(id) {
                return Err(Invalid::Traits);
            }
            if t.conflicts.iter().any(|x| b.traits.contains(x)) {
                return Err(Invalid::Conflict);
            }
        }
        if !o.class.starting_packages.contains(&b.package) {
            return Err(Invalid::Package);
        }
        let kit = d
            .packages
            .iter()
            .find(|k| k.id == b.package)
            .ok_or(Invalid::Package)?;
        let grants = kit
            .items
            .iter()
            .map(|item| Grant {
                item: item.clone(),
                source: Source::Class,
            })
            .chain(o.background.starting_possessions.iter().map(|item| Grant {
                item: item.clone(),
                source: Source::Background,
            }))
            .collect();
        Ok((
            Actor {
                attributes,
                training,
                equipment_proficiencies: o.class.equipment_proficiencies.clone(),
            },
            grants,
        ))
    }
}
