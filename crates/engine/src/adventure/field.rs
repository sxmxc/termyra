//! Board contracts and room-local encounters. Only discovered sites are projected.
use super::*;
use crate::{content::Definitions, creation::Build};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guide {
    pub conditions: Vec<Affliction>,
    pub force: Exposure,
    training_bonus: i16,
    secure_dc: i16,
    investigate_dc: i16,

    pub cases: Vec<Case>,
    hazards: Vec<HazardSite>,
    races: BTreeMap<String, Knack>,
    backgrounds: BTreeMap<String, Vec<String>>,
    traits: BTreeMap<String, Tradeoff>,
    #[serde(default)]
    attributes: BTreeMap<String, usize>,
    #[serde(default)]
    pub trait_text: BTreeMap<String, (String, String)>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Knack {
    skills: Vec<String>,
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
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Goal {
    Rescue,
    Recover,
    Investigate,
    Contain,
    Negotiate,
    Prevent,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub id: String,
    pub title: String,
    pub premise: String,
    site: String,
    subject: String,
    forced: String,
    introduction: String,
    pub goal: Goal,
    pub target: String,
    pub(super) families: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub(super) audit: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub(super) perimeter: String,
    witness: String,
    testimony: String,
    evidence: String,
    pub(super) skill: String,
    aid: String,
    pub(super) result: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HazardSite {
    name: String,
    family: String,
    skill: String,
    warning: String,
    effect: Peril,
    force: Option<Exposure>,
    treats: Option<u8>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Peril {
    Alarm,
    Curse,
    Spores,
    Gas,
    Flood,
    CaveIn,
    Snare,
    Fire,
    Sleep,
    Ambush,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Background {
    training_bonus: i16,
    skills: Vec<String>,
    traits: Vec<Tradeoff>,
    luck: bool,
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
    pub fn prepare(
        &mut self,
        families: &[Family],
        d: &Definitions,
        settings: &Settings,
    ) -> Result<(), String> {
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
        let family = |s: &String| families.iter().any(|f| f.id == *s);
        settings.validate(&self.attributes)?;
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
        for e in
            std::iter::once(&self.force).chain(self.hazards.iter().filter_map(|h| h.force.as_ref()))
        {
            if e.damage > 6
                || e.drain > 8
                || e.condition.is_some_and(|id| self.condition(id).is_none())
            {
                return Err("invalid force consequence".into());
            }
        }
        if !(1..=5).contains(&self.training_bonus)
            || [self.secure_dc, self.investigate_dc]
                .iter()
                .any(|dc| !(5..=25).contains(dc))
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
        let mut ids = BTreeSet::new();
        for c in &self.cases {
            if !valid(&c.id, 32)
                || !ids.insert(&c.id)
                || !valid(&c.title, 28)
                || !valid(&c.premise, 64)
                || !valid(&c.site, 86)
                || !valid(&c.subject, 24)
                || !valid(&c.forced, 86)
                || !valid(&c.introduction, 86)
                || !valid(&c.target, 20)
                || !valid(&c.audit, 24)
                || !valid(&c.perimeter, 24)
                || !valid(&c.witness, 18)
                || !skill(&c.skill)
                || !skill(&c.aid)
                || !c.families.iter().all(family)
                || c.families.is_empty()
                || [&c.testimony, &c.evidence, &c.result]
                    .iter()
                    .any(|s| !valid(s, 86))
            {
                return Err(format!("invalid case {}", c.id));
            }
        }
        for (i, h) in self.hazards.iter().enumerate() {
            if self.hazards[..i]
                .iter()
                .any(|v| v.family == h.family && v.effect == h.effect)
            {
                return Err(format!("duplicate peril {}", h.name));
            }
            if h.treats.is_some_and(|id| self.condition(id).is_none())
                || !valid(&h.name, 20)
                || !valid(&h.warning, 78)
                || !family(&h.family)
                || !skill(&h.skill)
            {
                return Err(format!("invalid hazard {}", h.name));
            }
        }
        for f in families {
            if !self.hazards.iter().any(|h| h.family == f.id)
                || !self.cases.iter().any(|c| c.families.contains(&f.id))
            {
                return Err(format!("no case or hazard for {}", f.id));
            }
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
impl Offer {
    pub fn case<'a>(&self, b: &'a Book) -> Option<&'a Case> {
        b.guide
            .cases
            .iter()
            .find(|v| Some(&v.id) == self.case.as_ref() && v.families.contains(&self.family))
    }
}
impl Board {
    /// Reserve a contact job only while issuing the replacement board.
    pub(super) fn refer(&mut self, b: &Book, family: &str, previous: &str) -> Result<(), Error> {
        let index = self
            .entries
            .iter()
            .position(|e| e.spec.family == family)
            .unwrap_or(0);
        let offer = &mut self
            .entries
            .get_mut(index)
            .ok_or(Error::InvalidDefinition)?
            .spec;
        if offer.family != family {
            let f = b
                .families
                .iter()
                .find(|f| f.id == family)
                .ok_or(Error::InvalidDefinition)?;
            let mut rng = Stream::new(offer.seed ^ 0xa11);
            offer.family = f.id.clone();
            offer.name = f.names[rng.index(f.names.len())].clone();
            let pool: Vec<_> = b
                .guide
                .cases
                .iter()
                .filter(|c| c.families.contains(&f.id))
                .collect();
            let start = rng.index(pool.len());
            offer.case = Some(
                pool.iter()
                    .cycle()
                    .skip(start)
                    .take(pool.len())
                    .find(|c| c.id != previous)
                    .unwrap_or(&pool[start])
                    .id
                    .clone(),
            );
        }
        offer.followup = true;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Disposition {
    #[default]
    Unknown,
    Heard,
    Friendly,
    Hostile,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    witness: Option<usize>,
    hazard: Option<usize>,
    target: usize,
    peril: Peril,
    disposition: Disposition,
    evidence: bool,
    safe: bool,
    alarm: bool,
    tried: Vec<(usize, Verb)>,
    pub solved: bool,
    luck_used: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Site {
    Witness,
    Hazard,
    Target,
}
pub struct Contact {
    pub name: String,
    pub alias: String,
    pub subject: Option<String>,
    pub state: String,
    pub detail: Option<String>,
    pub actions: Vec<Verb>,
}
impl Field {
    pub(super) fn place(
        b: &Book,
        s: &Offer,
        rooms: &[Room],
        situation: Option<Situation<'_>>,
    ) -> Result<Option<Self>, Error> {
        if s.case.is_none() {
            return Ok(None);
        }
        let c = s.case(b).ok_or(Error::InvalidDefinition)?;
        let guide = &b.guide;
        let mut rng = Stream::new(s.seed ^ 0x34ab);
        let hazards: Vec<_> = guide
            .hazards
            .iter()
            .filter(|h| h.family == s.family)
            .collect();
        let peril = hazards
            .get(rng.index(hazards.len().max(1)))
            .ok_or(Error::InvalidDefinition)?
            .effect;
        // BFS excludes the keeper and optional branches. Reserve distinct sites,
        // allowing the informant or hazard at the entrance on short routes.
        let mut path = vec![0];
        let mut cursor = 0;
        while let Some(&i) = path.get(cursor) {
            cursor += 1;
            for link in rooms[i]
                .links
                .iter()
                .flatten()
                .filter(|p| p.barrier == Barrier::Open)
            {
                let at = rooms[i].at.step(link.dir);
                if let Some(j) = rooms
                    .iter()
                    .position(|r| r.at == at && r.enemy.as_deref() != s.boss(b))
                    && !path.contains(&j)
                {
                    path.push(j)
                }
            }
        }
        if path.len() < 3 {
            return Err(Error::InvalidDefinition);
        }
        let index = if let Some(plan) = &situation {
            let start = if plan.mission == Mission::Audit { 2 } else { 1 };
            let window = (path.len() - start).min(plan.placement);
            // Keep a share of quick contracts even on long routes.
            let early = window / 5;
            start + rng.index(window + early).saturating_sub(early)
        } else {
            match c.goal {
                Goal::Rescue | Goal::Contain => 2 + rng.index(path.len() - 2),
                Goal::Recover => path.len() - 1,
                Goal::Investigate => 1,
                Goal::Negotiate | Goal::Prevent => path.len() / 2 + 1,
            }
        };
        let target = path.remove(index);
        let skip = usize::from(c.goal == Goal::Negotiate);
        let window = 3 + path.len().saturating_sub(10) / 2;
        let witness = path.remove(skip + rng.index((path.len() - skip).min(window)));
        let hazard = path[rng.index(path.len().min(window + 1))];
        Ok(Some(Self {
            target,
            witness: situation
                .as_ref()
                .is_none_or(|v| v.witness)
                .then_some(witness),
            hazard: situation
                .as_ref()
                .is_none_or(|v| v.danger)
                .then_some(hazard),
            peril,
            disposition: Disposition::Unknown,
            evidence: false,
            safe: false,
            alarm: false,
            tried: vec![],
            solved: false,
            luck_used: false,
        }))
    }
    fn site(&self, p: usize) -> Option<Site> {
        if Some(p) == self.witness {
            Some(Site::Witness)
        } else if Some(p) == self.hazard {
            Some(Site::Hazard)
        } else if p == self.target {
            Some(Site::Target)
        } else {
            None
        }
    }
    fn hazard<'a>(&self, b: &'a Book, s: &Offer) -> Option<&'a HazardSite> {
        b.guide
            .hazards
            .iter()
            .find(|h| h.family == s.family && h.effect == self.peril)
    }
    pub fn note(&self) -> String {
        let mut notes = vec![];
        match self.disposition {
            Disposition::Friendly => notes.push("local support"),
            Disposition::Hostile => notes.push("trust broken"),
            Disposition::Heard => notes.push("account heard"),
            Disposition::Unknown => {}
        }
        if !self.ally()
            && self
                .witness
                .is_some_and(|w| self.tried.contains(&(w, Verb::Help)))
        {
            notes.push("aid failed");
        }
        if self.evidence {
            notes.push("proof found")
        }
        if self.safe {
            notes.push("danger stopped")
        }
        if self.alarm && !self.safe {
            notes.push("alarm raised")
        }
        notes.join(", ")
    }
    pub(super) fn earned_referral(&self, b: &Book, s: &Offer) -> bool {
        // A rescued crew can refer the player without changing an unseen person's attitude.
        self.ally()
            || self.solved
                && self.tried.contains(&(self.target, Verb::Resolve))
                && !self.tried.contains(&(self.target, Verb::Force))
                && s.case(b).is_some_and(|c| c.goal == Goal::Rescue)
                && Director::new(b)
                    .situation(s)
                    .is_some_and(|p| p.mission == Mission::Direct)
    }
    pub fn ally(&self) -> bool {
        self.disposition == Disposition::Friendly
    }
    pub(super) fn pressure(&self, b: &Book, visited: usize) -> i16 {
        if self.safe {
            -1
        } else if self.alarm || self.hazard.is_some() && visited >= Director::new(b).alert_room() {
            1
        } else {
            0
        }
    }
    fn automatic(&self, plan: Option<&Situation<'_>>) -> bool {
        plan.is_some_and(|s| match s.mission {
            Mission::Audit => self.evidence,
            Mission::Contain => self.safe,
            Mission::Direct => false,
        })
    }
    pub fn contact(&self, b: &Book, s: &Offer, p: usize) -> Option<Contact> {
        use Verb::*;
        let c = s.case(b)?;
        let h = self.hazard(b, s)?;
        let plan = Director::new(b).situation(s);
        let site = self.site(p)?;
        let (name, alias, state, detail, mut actions) = match site {
            Site::Witness => {
                let (state, actions) = match self.disposition {
                    Disposition::Unknown => (c.introduction.clone(), vec![Talk]),
                    Disposition::Heard => (
                        format!("The {} waits for your answer.", c.witness),
                        vec![Help, Persuade, Threaten],
                    ),
                    Disposition::Friendly => {
                        let terms = c.goal == Goal::Negotiate
                            && !self.solved
                            && plan.as_ref().is_some_and(|p| p.mission == Mission::Direct);
                        (
                            format!("The {} greets you warmly.", c.witness),
                            if terms { vec![Persuade] } else { vec![] },
                        )
                    }
                    Disposition::Hostile => (format!("The {} turns away.", c.witness), vec![]),
                };
                (
                    &c.witness,
                    "witness",
                    state,
                    (self.disposition == Disposition::Heard).then(|| c.testimony.clone()),
                    actions,
                )
            }
            Site::Hazard => (
                &h.name,
                "danger",
                if self.safe {
                    format!("The {} poses no further threat.", h.name)
                } else {
                    format!("You notice a {}. {}", h.name, h.warning)
                },
                None,
                if self.safe {
                    vec![]
                } else {
                    vec![Secure, Force]
                },
            ),
            Site::Target => {
                let mut actions = vec![];
                if !self.solved {
                    actions.extend([Resolve, Force]);
                    if !self.evidence
                        && plan.as_ref().is_some_and(|p| {
                            p.proof != Proof::Testimony
                                && (p.proof != Proof::Contradiction
                                    || self.disposition != Disposition::Unknown)
                        })
                    {
                        actions.push(Investigate)
                    }
                }
                (
                    &c.target,
                    "job",
                    if self.solved {
                        self.ending(b, s)?
                    } else {
                        c.site.clone()
                    },
                    (self.evidence && !self.solved).then(|| c.evidence.clone()),
                    actions,
                )
            }
        };
        actions.retain(|v| {
            !self.tried.contains(&(p, *v)) || *v == Resolve && self.automatic(plan.as_ref())
        });
        if !self.tried.contains(&(p, Examine)) {
            actions.push(Examine)
        }
        Some(Contact {
            name: name.clone(),
            alias: alias.into(),
            subject: (site == Site::Target && c.subject != c.target).then(|| c.subject.clone()),
            state,
            detail,
            actions,
        })
    }
    pub(super) fn ending(&self, b: &Book, s: &Offer) -> Option<String> {
        let c = s.case(b)?;
        let plan = Director::new(b).situation(s)?;
        let forced = self.tried.contains(&(self.target, Verb::Force));
        Some(match plan.mission {
            Mission::Audit if forced => format!("You seize the evidence. {}", c.evidence),
            Mission::Audit => format!("You document {}. {}", c.audit, c.evidence),
            Mission::Contain => format!("A cordon now surrounds {}.", c.perimeter),
            Mission::Direct if forced => c.forced.clone(),
            Mission::Direct if c.goal == Goal::Investigate => {
                format!("{} {}", c.evidence, c.result)
            }
            Mission::Direct => c.result.clone(),
        })
    }
    fn dc(&self, s: &Offer) -> i16 {
        14 - i16::from(self.evidence) * 2 - i16::from(self.ally() || s.followup) * 3
            + i16::from(self.alarm)
    }
}
impl Expedition {
    pub fn contact(&self, b: &Book) -> Option<Contact> {
        self.field.as_ref()?.contact(b, &self.spec, self.position)
    }
    pub fn assignment(&self, b: &Book) -> Option<String> {
        let task = self.spec.task(b)?;
        let f = self.field.as_ref()?;
        if let Some(route) = self.route() {
            let outcome = if route == Route::Job {
                task
            } else {
                route.label().to_owned()
            };
            return Some(format!(
                "{outcome} · Complete · {} gold due",
                self.spec.bounty
            ));
        }
        let c = self.spec.case(b)?;
        let progress = if f.evidence {
            c.evidence.clone()
        } else if f.disposition != Disposition::Unknown {
            format!("The {} said “{}”", c.witness, c.testimony)
        } else if f.safe {
            "The immediate danger has passed.".into()
        } else if self.rooms.get(f.target)?.visited {
            format!(
                "You found the site in {}.",
                self.spec
                    .definition(b)?
                    .rooms
                    .iter()
                    .find(|r| r.id == self.rooms[f.target].archetype)?
                    .name
            )
        } else {
            return Some(task);
        };
        Some(format!("{task}. {progress}"))
    }
    pub fn terms(&self, b: &Book) -> Option<String> {
        if let Some(f) = &self.field
            && f.solved
        {
            return f.ending(b, &self.spec);
        }
        self.spec.other_terms(b).or_else(|| self.spec.brief(b))
    }
    pub(super) fn field_action(
        &mut self,
        b: &Book,
        hero: &mut Hero,
        v: Verb,
        help: &std::collections::BTreeMap<String, String>,
        origin: &Background,
    ) -> Result<Outcome, Error> {
        use Verb::*;
        let p = self.position;
        let contact = self
            .contact(b)
            .filter(|o| o.actions.contains(&v))
            .ok_or(Error::Unavailable)?;
        let f = self.field.as_mut().ok_or(Error::Unavailable)?;
        let g = &b.guide;
        let c = self.spec.case(b).ok_or(Error::InvalidDefinition)?;
        let h = f.hazard(b, &self.spec).ok_or(Error::InvalidDefinition)?;
        let site = f.site(p).ok_or(Error::Unavailable)?;
        let plan = Director::new(b).situation(&self.spec);
        let proof = plan.as_ref().map(|s| s.proof);
        let direct = plan.as_ref().is_none_or(|s| s.mission == Mission::Direct);

        f.tried.push((p, v));
        let test = match v {
            Help => Some((c.aid.as_str(), 11)),
            Persuade => Some(("persuasion", if self.spec.followup { 8 } else { 13 })),
            Secure => Some((h.skill.as_str(), b.guide.secure_dc)),
            Investigate => Some(("investigation", b.guide.investigate_dc)),
            Resolve if f.automatic(plan.as_ref()) => None,
            Resolve => Some((
                plan.as_ref()
                    .filter(|_| !direct)
                    .map_or(c.skill.as_str(), |s| s.cause.skill.as_str()),
                f.dc(&self.spec),
            )),
            _ => None,
        };
        let mut out = Outcome {
            rerolled: None,
            trap_save: None,
            followup: vec![],
            verb: v,
            text: String::new(),
            participants: None,
            check: None,
            damage: 0,
            gold: 0,
            discovery: false,
        };
        if let Some((skill, dc)) = test {
            let attr = *g.attributes.get(skill).ok_or(Error::InvalidDefinition)?;
            let edge = Edge {
                advantage: help.contains_key(skill),
                disadvantage: false,
            };
            let bonus = origin.check(hero, skill, hero.attributes[attr], self.trail.len());
            let mut roll = edge.check(&mut self.checks, bonus, dc);
            if origin.luck && !f.luck_used && roll.kept + bonus < dc {
                f.luck_used = true;
                out.rerolled = Some(roll);
                out.text.push_str("Luck grants a reroll. ");
                roll = edge.check(&mut self.checks, bonus, dc);
            }
            out.check = Some((
                skill.into(),
                hero.skills.get(skill).copied().unwrap_or(0),
                roll,
            ));
            if roll.kept + bonus < dc {
                let failure = match v {
                    Resolve => {
                        f.alarm = true;
                        if f.safe {
                            "Noise carries, but the site is safe."
                        } else {
                            "Alarm! Foes +1 initiative."
                        }
                    }
                    Secure => "The danger remains. You won’t get another clean attempt.",
                    Investigate => "You found a lead, but it proves nothing yet.",
                    _ => "Your offer falls flat. They hesitate to trust you.",
                };
                out.text.push_str(failure);
                return Ok(out);
            }
        }
        let text = match v {
            Examine => {
                let mut text = contact.detail.unwrap_or(contact.state);
                if site == Site::Target && contact.actions.contains(&Investigate) {
                    text.push_str(&format!(
                        " Evidence · investigation DC {}.",
                        b.guide.investigate_dc
                    ));
                }
                if site == Site::Hazard && contact.actions.contains(&Secure) {
                    text.push_str(&format!(
                        " Handling risk · {} DC {}.",
                        h.skill.replace('_', " "),
                        b.guide.secure_dc
                    ))
                }
                if site == Site::Target
                    && contact.actions.contains(&Resolve)
                    && !f.automatic(plan.as_ref())
                {
                    let skill = plan
                        .as_ref()
                        .filter(|_| !direct)
                        .map_or(&c.skill, |s| &s.cause.skill);
                    text.push_str(&format!(
                        " Assignment risk · {} DC {}.",
                        skill.replace('_', " "),
                        f.dc(&self.spec)
                    ))
                }
                text
            }
            Talk => {
                f.disposition = Disposition::Heard;
                if self.spec.followup
                    || plan
                        .as_ref()
                        .is_some_and(|s| origin.skills.contains(&s.cause.skill))
                {
                    f.evidence = true;
                    let reason = if self.spec.followup {
                        "Your introduction earns a confidence.".into()
                    } else {
                        format!(
                            "Your knowledge of {} fills in the gaps.",
                            plan.as_ref()
                                .ok_or(Error::InvalidDefinition)?
                                .cause
                                .skill
                                .replace('_', " ")
                        )
                    };
                    out.followup.push(format!("{reason} {}", c.evidence))
                }
                format!("“{}”", c.testimony)
            }
            Threaten => {
                f.disposition = Disposition::Hostile;
                f.alarm = true;
                f.evidence = true;
                out.followup.push(
                    if f.safe {
                        "The alarm has no effect here."
                    } else {
                        "Alarm! Enemies gain +1 initiative."
                    }
                    .into(),
                );
                format!("The {} gives in. {}", c.witness, c.evidence)
            }
            Help | Persuade => {
                f.disposition = Disposition::Friendly;
                out.discovery = true;
                if v == Help && proof == Some(Proof::Testimony) {
                    f.evidence = true;
                    format!("The {} testifies. {}", c.witness, c.evidence)
                } else if direct && c.goal == Goal::Negotiate && v == Persuade && !f.solved {
                    f.solved = true;
                    format!("Terms signed. {}", c.result)
                } else {
                    format!("“You can count on me,” says the {}.", c.witness)
                }
            }
            Investigate => {
                f.evidence = true;
                out.discovery = true;
                c.evidence.clone()
            }
            Secure | Force if site == Site::Hazard => {
                f.safe = true;
                if v == Force {
                    h.force
                        .as_ref()
                        .unwrap_or(&b.guide.force)
                        .apply(hero, b, &mut out)?;
                }
                out.discovery = true;
                if v == Secure
                    && hero
                        .health
                        .condition
                        .is_some_and(|(id, _)| h.treats == Some(id))
                {
                    hero.health.condition = None;
                }
                let bonus = h.effect.secure(
                    &mut self.rooms,
                    self.spec.boss(b).ok_or(Error::InvalidDefinition)?,
                    hero,
                    b,
                    &mut out,
                )?;
                format!("{bonus} New foes -1 initiative.")
            }
            Resolve | Force => {
                f.solved = true;
                let ending = f.ending(b, &self.spec).ok_or(Error::InvalidDefinition)?;
                if v == Force {
                    b.guide.force.apply(hero, b, &mut out)?;
                    f.alarm = true;
                    out.followup
                        .push("You forfeit the prize and bonus gold.".into());
                } else {
                    out.discovery = true;
                    if direct && c.goal == Goal::Prevent {
                        f.alarm = false
                    }
                    out.gold = if f.evidence
                        || direct && matches!(c.goal, Goal::Recover | Goal::Investigate)
                    {
                        6
                    } else {
                        2
                    };
                    out.followup.push("A prize lies here.".into());
                }
                if direct && c.goal == Goal::Investigate
                    || plan.as_ref().is_some_and(|p| p.mission == Mission::Audit)
                {
                    f.evidence = true
                }
                if direct && c.goal == Goal::Contain
                    || plan.as_ref().is_some_and(|p| p.mission == Mission::Contain)
                {
                    f.safe = true
                }
                ending
            }
            _ => return Err(Error::Unavailable),
        };
        if v == Force && f.alarm && !f.safe {
            out.followup
                .push("Alarm! Enemies gain +1 initiative.".into());
        }
        self.gold = self.gold.checked_add(out.gold.into()).ok_or(Error::Limit)?;
        out.text.push_str(&text);
        Ok(out)
    }
}

impl Peril {
    fn secure(
        self,
        rooms: &mut [Room],
        boss: &str,
        hero: &mut Hero,
        book: &Book,
        out: &mut Outcome,
    ) -> Result<&'static str, Error> {
        Ok(match self {
            Self::Alarm | Self::Ambush => {
                if let Some(room) = rooms
                    .iter_mut()
                    .find(|r| !r.visited && r.enemy.is_some() && r.enemy.as_deref() != Some(boss))
                {
                    room.enemy = None;
                    room.gold = 0;
                    room.tonic = None;
                    "A patrol withdraws."
                } else {
                    "The watch falls silent."
                }
            }
            Self::Flood | Self::CaveIn => {
                out.gold = 4;
                "You salvage four gold."
            }
            Self::Spores | Self::Gas => "The air clears.",
            Self::Sleep => {
                let class = book
                    .classes
                    .iter()
                    .find(|k| k.id == hero.class)
                    .ok_or(Error::InvalidDefinition)?;
                hero.points = hero.points.saturating_add(1).min(class.capacity);
                "Lead regains up to 1 point."
            }
            Self::Curse | Self::Snare | Self::Fire => {
                for room in rooms {
                    for object in &mut room.objects {
                        object.hazard = None;
                    }
                }
                "Linked traps fall silent."
            }
        })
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
