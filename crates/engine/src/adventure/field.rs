//! Board contracts and room-local encounters. Only discovered sites are projected.
use super::*;
use crate::{content::Definitions, creation::Build};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guide {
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
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Tradeoff {
    Porter,
    Dreamer,
    Watch,
    Memory,
    Resolve,
    Anchor,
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
    skills: Vec<String>,
    traits: Vec<Tradeoff>,
    luck: bool,
}
impl Background {
    pub(super) fn capacity(&self) -> u16 {
        if self.traits.contains(&Tradeoff::Porter) {
            6
        } else {
            0
        }
    }
    pub fn initiative(&self) -> i16 {
        i16::from(self.traits.contains(&Tradeoff::Watch))
            - i16::from(self.traits.contains(&Tradeoff::Dreamer))
    }
    pub fn check(&self, hero: &Hero, skill: &str, score: u8, travel: usize) -> i16 {
        hero.check_bonus(skill, score) + self.adjustment(skill, travel)
    }
    pub fn adjustment(&self, skill: &str, travel: usize) -> i16 {
        let mut n = if self.skills.iter().any(|s| s == skill) {
            2
        } else {
            0
        };
        for t in &self.traits {
            n += match (t, skill) {
                (Tradeoff::Memory, "history" | "investigation")
                | (Tradeoff::Resolve, "insight" | "intimidation") => 2,
                (Tradeoff::Resolve, "history" | "investigation")
                | (Tradeoff::Memory, "insight" | "intimidation") => -2,
                (Tradeoff::Anchor, "athletics") => 2,
                (Tradeoff::Anchor, "acrobatics" | "stealth") => -2,
                (Tradeoff::Porter, _) if travel >= 5 => -1,
                (Tradeoff::Dreamer, "medicine" | "survival") => 2,
                (Tradeoff::Watch, "medicine" | "survival") => -2,
                _ => 0,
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
                    "Active checks +2 (no overlap): {}",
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
                .filter_map(|s| self.traits.get(s).copied())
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
        let mut ids = BTreeSet::new();
        for c in &self.cases {
            if !valid(&c.id, 32)
                || !ids.insert(&c.id)
                || !valid(&c.title, 28)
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
            if !valid(&h.name, 20)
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
            Disposition::Friendly => notes.push("ally won"),
            Disposition::Hostile => notes.push("witness threatened"),
            Disposition::Heard => notes.push("testimony"),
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
    pub fn awaiting_talk(&self) -> bool {
        self.witness.is_some() && self.disposition == Disposition::Unknown && !self.solved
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
        let (name, alias, mut state, mut detail, mut actions) = match site {
            Site::Witness => {
                let (label, actions) = match self.disposition {
                    Disposition::Unknown => ("waiting", vec![Talk]),
                    Disposition::Heard => ("heard", vec![Help, Persuade, Threaten]),
                    Disposition::Friendly
                        if c.goal == Goal::Negotiate
                            && !self.solved
                            && plan.as_ref().is_none_or(|p| p.mission == Mission::Direct) =>
                    {
                        ("ally · Persuade signs terms without prize", vec![Persuade])
                    }
                    Disposition::Friendly => ("ally", vec![]),
                    Disposition::Hostile => ("refuses you", vec![]),
                };
                (
                    &c.witness,
                    "witness",
                    label.to_owned(),
                    (self.disposition == Disposition::Heard).then(|| c.testimony.clone()),
                    actions,
                )
            }
            Site::Hazard => (
                &h.name,
                "danger",
                if self.safe {
                    "safe".into()
                } else {
                    format!("{} DC 12", h.skill.replace('_', " "))
                },
                Some(h.warning.clone()),
                if self.safe {
                    vec![]
                } else {
                    vec![Secure, Force]
                },
            ),
            Site::Target => (
                &c.target,
                "job",
                if self.solved {
                    "resolved".into()
                } else {
                    if self.automatic(plan.as_ref()) {
                        "resolve job · no roll needed".into()
                    } else {
                        format!(
                            "{} DC {}",
                            plan.as_ref()
                                .filter(|p| p.mission != Mission::Direct)
                                .map_or(&c.skill, |p| &p.cause.skill)
                                .replace('_', " "),
                            self.dc(s)
                        )
                    }
                },
                self.evidence.then(|| c.evidence.clone()),
                if self.solved {
                    vec![]
                } else {
                    let mut v = vec![Resolve, Force];
                    if plan.as_ref().is_none_or(|p| {
                        !self.evidence
                            && p.proof != Proof::Testimony
                            && (p.proof != Proof::Contradiction
                                || self.disposition != Disposition::Unknown)
                    }) {
                        v.insert(0, Investigate)
                    }
                    v
                },
            ),
        };
        actions.retain(|v| {
            !self.tried.contains(&(p, *v)) || *v == Resolve && self.automatic(plan.as_ref())
        });
        match site {
            Site::Witness if actions.contains(&Threaten) => {
                state = match (actions.contains(&Help), actions.contains(&Persuade)) {
                    (true, true) => "Help or Persuade wins trust and closes other options",
                    (true, false) => "Persuasion failed · Help for trust",
                    (false, true) => "Aid failed · Persuade for trust",
                    _ => "Aid and persuasion failed",
                }
                .into();
                if actions.contains(&Persuade)
                    && !self.solved
                    && c.goal == Goal::Negotiate
                    && plan.as_ref().is_none_or(|s| s.mission == Mission::Direct)
                {
                    state = "Persuade signs terms without prize · Help keeps talks open".into();
                    if !actions.contains(&Help) {
                        state = "Aid failed · Persuade signs terms without prize".into();
                    }
                }
                state.push_str(" · Threaten costs trust and raises alarm");
                if !actions.contains(&Help) {
                    detail = Some("Threaten for proof or leave the witness in peace.".into());
                }
            }
            Site::Witness if actions.contains(&Talk) => {
                detail = Some("Type “talk witness” for leads.".into());
            }
            Site::Hazard if self.safe => detail = Some("No intervention needed.".into()),
            Site::Hazard if !actions.contains(&Secure) => {
                state = "Secure failed · Force · lose 1 HP and gain Fever".into();
            }
            Site::Target if self.solved => detail = self.ending(b, s),
            Site::Target if !actions.contains(&Resolve) => {
                state = "Resolve failed · Force · lose 1 HP, gain Fever, forfeit prize and bonus"
                    .into();
            }
            _ => {}
        }
        if site == Site::Target && !self.solved && self.automatic(plan.as_ref()) {
            actions.sort_by_key(|v| *v != Resolve);
            if actions.contains(&Investigate) {
                state.push_str(" · investigation optional")
            }
        }
        if !self.tried.contains(&(p, Examine)) {
            actions.push(Examine)
        }
        Some(Contact {
            name: name.clone(),
            alias: alias.into(),
            state,
            detail,
            actions,
        })
    }
    pub(super) fn ending(&self, b: &Book, s: &Offer) -> Option<String> {
        let c = s.case(b)?;
        if self.tried.contains(&(self.target, Verb::Force)) {
            return Some(format!(
                "You forced a solution to “{}” and gave up the prize.",
                s.task(b)?
            ));
        }
        Some(match Director::new(b).situation(s).map(|p| p.mission) {
            Some(Mission::Audit) => {
                let subject = if c.audit.is_empty() {
                    &c.target
                } else {
                    &c.audit
                };
                if self.evidence {
                    format!("You reported on {subject}. {}", c.evidence)
                } else {
                    format!("You filed a report on {subject}.")
                }
            }
            Some(Mission::Contain) => {
                let site = if c.perimeter.is_empty() {
                    &c.target
                } else {
                    &c.perimeter
                };
                format!("You set a safety cordon around {site}.")
            }
            _ if c.goal == Goal::Negotiate => format!("Terms signed. {}", c.result),
            _ => c.result.clone(),
        })
    }
    fn next_job(&self, b: &Book, s: &Offer) -> &'static str {
        use Verb::*;
        if self.solved {
            return "Job complete.";
        }
        let plan = Director::new(b).situation(s);
        if self.automatic(plan.as_ref()) {
            return "Resolve job without a roll.";
        }
        let available = |pos, verb| {
            self.contact(b, s, pos)
                .is_some_and(|c| c.actions.contains(&verb))
        };
        let resolve = available(self.target, Resolve);
        if let Some(plan) = plan {
            if plan.mission == Mission::Contain {
                return "Stop the danger to skip the job roll.";
            }
            if !self.evidence && (resolve || plan.mission == Mission::Audit) {
                if available(self.target, Investigate) {
                    return "Try “investigate job” for proof.";
                }
                if let Some(w) = self.witness {
                    if available(w, Talk) {
                        return "Type “talk witness” for leads.";
                    }
                    if plan.proof == Proof::Testimony && available(w, Help) {
                        return "“Help witness” can secure proof.";
                    }
                    if plan.mission == Mission::Audit && available(w, Threaten) {
                        return "Threaten witness · proof but alarm.";
                    }
                }
            }
        }
        if resolve {
            if self.evidence {
                "Resolve job with proof."
            } else {
                "Try “resolve job”."
            }
        } else if s.followup {
            "Force job at a cost or withdraw at E."
        } else {
            "Force job at a cost or switch route."
        }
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
            let left = if route == Route::Job {
                String::new()
            } else {
                format!(" / optional: {task}")
            };
            return Some(format!(
                "{} · type return for {} gold{left}",
                route.label(),
                self.spec.bounty
            ));
        }
        let director = Director::new(b);
        let plan = director.situation(&self.spec);
        let mut danger = if f.safe {
            "foes -1 initiative".into()
        } else if f.pressure(b, self.trail.len()) > 0 {
            if self.spec.threat >= 2 {
                "foes +1 init, mixed patrols armored".into()
            } else {
                "foes +1 initiative".into()
            }
        } else if f.hazard.is_some() && plan.is_some() {
            format!("alert at room {}", director.alert_room())
        } else {
            String::new()
        };
        if let Some(h) = f.hazard
            && !f.safe
        {
            danger.push_str(
                if f.contact(b, &self.spec, h)?.actions.contains(&Verb::Secure) {
                    " · secure danger"
                } else {
                    " · force danger (-1 HP, fever)"
                },
            );
        }
        if self.alternative == Some(Alternative::Survey)
            && self.rooms.iter().filter(|r| !r.visited).count() <= 1
        {
            return Some(format!(
                "Survey ready · walk back to E, then type return for {} gold",
                self.spec.bounty
            ));
        }
        let goal = if f.automatic(plan.as_ref()) {
            f.next_job(b, &self.spec)
        } else if self.can_parley(b) {
            "parley or job"
        } else if self.alternative == Some(Alternative::Survey)
            && self.rooms.iter().filter(|r| !r.visited).count() == 2
        {
            "Survey one more room · beware keeper"
        } else {
            f.next_job(b, &self.spec)
        }
        .to_owned();
        Some(
            [task, goal, danger]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" / "),
        )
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
            Secure => Some((h.skill.as_str(), 12)),
            Investigate => Some(("investigation", 10)),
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
            let extra = origin.adjustment(skill, self.trail.len());
            let edge = Edge {
                advantage: help.contains_key(skill),
                disadvantage: false,
            };
            let bonus = origin.check(hero, skill, hero.attributes[attr], self.trail.len());
            let mut roll = edge.check(&mut self.checks, bonus, dc);
            if origin.luck && !f.luck_used && roll.kept + bonus < dc {
                f.luck_used = true;
                if let Some(other) = roll.second {
                    out.text
                        .push_str(&format!("Luck rerolls {}/{}. ", roll.first, other));
                } else {
                    out.text.push_str(&format!("Luck rerolls {}. ", roll.kept));
                }
                roll = edge.check(&mut self.checks, bonus, dc);
            }
            out.check = Some((
                skill.into(),
                hero.skills.get(skill).copied().unwrap_or(0),
                roll,
            ));
            let stat = crate::modifier(hero.attributes[attr]);
            out.text.push_str(&format!("Stat {stat:+}. "));
            let matches = origin.skills.iter().filter(|s| s.as_str() == skill).count();
            let base = if matches > 0 { 2 } else { 0 };
            let traits = extra - base;
            if base > 0 {
                out.text.push_str(if matches > 1 {
                    "Origin +2 (overlap). "
                } else {
                    "Origin +2. "
                })
            }
            if traits != 0 {
                out.text.push_str(&format!("Traits {traits:+}. "))
            }
            if hero.health.exhausted {
                out.text.push_str("Exhausted -1. ")
            }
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
                    Secure => "Secure failed. Force danger to lose 1 HP and gain Fever.",
                    Investigate => "You found a lead, but it proves nothing yet.",
                    _ => "The witness hesitates. Examine witness for other approaches.",
                };
                out.text.push_str(failure);
                if v != Secure {
                    out.text.push(' ');
                    out.text.push_str(f.next_job(b, &self.spec));
                }
                return Ok(out);
            }
        }
        let text = match v {
            Examine => match site {
                Site::Target if !f.solved => format!(
                    "{} {}",
                    contact.detail.unwrap_or_else(|| c.target.clone()),
                    f.next_job(b, &self.spec)
                ),
                Site::Hazard if !contact.actions.contains(&Secure) => contact.state,
                _ => contact.detail.unwrap_or(contact.state),
            },
            Talk => {
                f.disposition = Disposition::Heard;
                let aid = c.aid.replace('_', " ");
                if self.spec.followup && plan.is_some()
                    || plan
                        .as_ref()
                        .is_some_and(|s| origin.skills.contains(&s.cause.skill))
                {
                    f.evidence = true;
                    out.followup.push(format!(
                        "{} secured proof. {}",
                        if self.spec.followup {
                            "Your referral"
                        } else {
                            "Your field training"
                        },
                        f.next_job(b, &self.spec)
                    ));
                    format!("The {} confirms it. {}", c.witness, c.evidence)
                } else {
                    out.followup
                        .push(format!("Help witness ({aid} DC 11) or persuade witness."));
                    format!("“{}”", c.testimony)
                }
            }
            Threaten => {
                f.disposition = Disposition::Hostile;
                f.alarm = true;
                f.evidence = true;
                out.followup.push(format!(
                    "{} {}",
                    if f.safe {
                        "The alarm has no effect here."
                    } else {
                        "Alarm! Enemies gain +1 initiative."
                    },
                    f.next_job(b, &self.spec)
                ));
                format!("The {} gives in. {}", c.witness, c.evidence)
            }
            Help | Persuade => {
                f.disposition = Disposition::Friendly;
                out.discovery = true;
                if v == Help && proof == Some(Proof::Testimony) {
                    f.evidence = true;
                    {
                        out.followup
                            .push(format!("Sworn proof. {}", f.next_job(b, &self.spec)));
                        format!("The {} testifies. {}", c.witness, c.evidence)
                    }
                } else if direct && c.goal == Goal::Negotiate && v == Persuade && !f.solved {
                    f.solved = true;
                    format!("Terms signed. {} Return for pay.", c.result)
                } else if f.solved {
                    "An ally may offer a referral on completion.".into()
                } else {
                    format!(
                        "Ally won. Possible referral on completion. {}",
                        f.next_job(b, &self.spec)
                    )
                }
            }
            Investigate => {
                f.evidence = true;
                out.discovery = true;
                {
                    out.followup.push(f.next_job(b, &self.spec).into());
                    c.evidence.clone()
                }
            }
            Secure | Force if site == Site::Hazard => {
                f.safe = true;
                out.damage = u8::from(v == Force);
                out.discovery = true;
                let bonus = h.effect.secure(
                    &mut self.rooms,
                    self.spec.boss(b).ok_or(Error::InvalidDefinition)?,
                    hero,
                    b,
                    &mut out,
                )?;
                let next = if !f.solved && f.automatic(plan.as_ref()) {
                    " Resolve job: no roll."
                } else {
                    ""
                };
                format!("{bonus} New foes -1 initiative.{next}")
            }
            Resolve | Force => {
                f.solved = true;
                if v == Force {
                    out.damage = 1;
                    f.alarm = true;
                    format!(
                        "Force completes the job without prize or bonus gold. Alarm{}.",
                        if f.safe {
                            " has no effect here"
                        } else {
                            " gives enemies +1 initiative"
                        }
                    )
                } else {
                    if !direct {
                        if plan.as_ref().is_some_and(|s| s.mission == Mission::Contain) {
                            f.safe = true
                        }
                    } else {
                        match c.goal {
                            Goal::Contain => f.safe = true,
                            Goal::Rescue => f.disposition = Disposition::Friendly,
                            Goal::Prevent => f.alarm = false,
                            Goal::Investigate => f.evidence = true,
                            Goal::Recover | Goal::Negotiate => {}
                        }
                    }
                    out.discovery = true;
                    out.gold = if f.evidence || direct && c.goal == Goal::Recover {
                        6
                    } else {
                        2
                    };
                    format!(
                        "{} A prize lies here. Take all.",
                        f.ending(b, &self.spec).ok_or(Error::InvalidDefinition)?
                    )
                }
            }
            _ => return Err(Error::Unavailable),
        };
        if out.damage > 0 {
            hero.hp = (hero.hp - 1).max(0)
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
            Self::Spores | Self::Gas => {
                if out.damage == 0 {
                    hero.health.sick = false;
                }
                "Air clears."
            }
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
            skills: vec!["engineering".into(), "engineering".into()],
            ..Background::default()
        };
        assert_eq!(lead.adjustment("engineering", 1), 2);
        lead.traits = vec![Tradeoff::Porter];
        assert_eq!(lead.capacity(), 6);
        assert_eq!(lead.adjustment("engineering", 4), 2);
        assert_eq!(lead.adjustment("engineering", 5), 1);
        for (positive, negative) in [(Tradeoff::Watch, 1), (Tradeoff::Dreamer, -1)] {
            lead.traits = vec![positive];
            assert_eq!(lead.initiative(), negative);
            assert_eq!(lead.adjustment("medicine", 1), -2 * negative);
        }
        for (choice, good, bad) in [
            (Tradeoff::Memory, "investigation", "insight"),
            (Tradeoff::Resolve, "intimidation", "history"),
            (Tradeoff::Anchor, "athletics", "stealth"),
        ] {
            lead.traits = vec![choice];
            assert_eq!(lead.adjustment(good, 1), 2);
            assert_eq!(lead.adjustment(bad, 1), -2);
        }
    }
}
