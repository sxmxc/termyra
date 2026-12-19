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
    families: Vec<String>,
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
    pub(super) fn initiative(&self) -> i16 {
        i16::from(self.traits.contains(&Tradeoff::Watch))
            - i16::from(self.traits.contains(&Tradeoff::Dreamer))
    }
    fn adjustment(&self, skill: &str, travel: usize) -> i16 {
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
            (!skills.is_empty())
                .then(|| format!("Field +2: {}", skills.join(", ").replace('_', " ")))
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
    pub fn prepare(&mut self, families: &[Family], d: &Definitions) -> Result<(), String> {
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
        let mut ids = BTreeSet::new();
        for c in &self.cases {
            if !valid(&c.id, 32)
                || !ids.insert(&c.id)
                || !valid(&c.title, 28)
                || !valid(&c.target, 20)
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
            if self.hazards[..i].iter().any(|v| v.effect == h.effect) {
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
            .as_ref()?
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
                .as_ref()
                .ok_or(Error::InvalidDefinition)?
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

    pub(super) fn assign(&mut self, b: &Book, recent: &[String]) {
        let Some(g) = b.guide.as_ref().filter(|_| b.release.version >= 7) else {
            return;
        };
        let mut goals = vec![];
        for e in &mut self.entries {
            let s = &mut e.spec;
            let mut pool: Vec<_> = g
                .cases
                .iter()
                .filter(|c| c.families.contains(&s.family))
                .collect();
            let mut rng = Stream::new(s.seed ^ 0xce83);
            if !pool.is_empty() {
                let n = rng.index(pool.len());
                pool.rotate_left(n);
            }
            if let Some(c) = pool
                .into_iter()
                .min_by_key(|c| (recent.contains(&c.id), goals.contains(&c.goal)))
            {
                s.case = Some(c.id.clone());
                goals.push(c.goal);
            }
        }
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
    witness: usize,
    hazard: usize,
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
    pub(super) fn place(b: &Book, s: &Offer, rooms: &[Room]) -> Result<Option<Self>, Error> {
        if s.case.is_none() {
            return Ok(None);
        }
        let c = s.case(b).ok_or(Error::InvalidDefinition)?;
        let guide = b.guide.as_ref().ok_or(Error::InvalidDefinition)?;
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
                    .position(|r| r.at == at && r.enemy.as_deref() != Some(s.boss(b)))
                    && !path.contains(&j)
                {
                    path.push(j)
                }
            }
        }
        if path.len() < 3 {
            return Err(Error::InvalidDefinition);
        }
        let index = match c.goal {
            Goal::Rescue | Goal::Contain => 2 + rng.index(path.len() - 2),
            Goal::Recover => path.len() - 1,
            Goal::Investigate => 1,
            Goal::Negotiate | Goal::Prevent => path.len() / 2 + 1,
        };
        let target = path.remove(index);
        let skip = usize::from(c.goal == Goal::Negotiate);
        let witness = path.remove(skip + rng.index((path.len() - skip).min(3)));
        let hazard = path[rng.index(path.len().min(4))];
        Ok(Some(Self {
            target,
            witness,
            hazard,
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
        if p == self.witness {
            Some(Site::Witness)
        } else if p == self.hazard {
            Some(Site::Hazard)
        } else if p == self.target {
            Some(Site::Target)
        } else {
            None
        }
    }
    fn hazard<'a>(&self, b: &'a Book) -> Option<&'a HazardSite> {
        b.guide
            .as_ref()?
            .hazards
            .iter()
            .find(|h| h.effect == self.peril)
    }
    pub fn note(&self) -> String {
        let mut notes = vec![];
        match self.disposition {
            Disposition::Friendly => notes.push("ally won"),
            Disposition::Hostile => notes.push("witness threatened"),
            Disposition::Heard => notes.push("testimony"),
            Disposition::Unknown => {}
        }
        if self.evidence {
            notes.push("proof found")
        }
        if self.safe {
            notes.push("danger stopped")
        }
        if self.alarm {
            notes.push("alarm")
        }
        if self.solved {
            notes.push("job done")
        }
        notes.join(", ")
    }
    pub fn ally(&self) -> bool {
        self.disposition == Disposition::Friendly
    }
    pub(super) fn pressure(&self, visited: usize) -> i16 {
        if self.safe {
            -1
        } else if self.alarm || visited >= 4 && !matches!(self.peril, Peril::Curse | Peril::Sleep) {
            1
        } else {
            0
        }
    }
    pub fn contact(&self, b: &Book, s: &Offer, p: usize) -> Option<Contact> {
        use Verb::*;
        let c = s.case(b)?;
        let h = self.hazard(b)?;
        let (name, alias, state, detail, mut actions) = match self.site(p)? {
            Site::Witness => {
                let (label, actions) = match self.disposition {
                    Disposition::Unknown => ("waiting", vec![Talk]),
                    Disposition::Heard => ("needs help", vec![Help, Persuade, Threaten]),
                    Disposition::Friendly => ("ally", vec![]),
                    Disposition::Hostile => ("refuses you", vec![]),
                };
                (
                    &c.witness,
                    "witness",
                    label.to_owned(),
                    (self.disposition != Disposition::Unknown).then(|| c.testimony.clone()),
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
                    format!("{} DC {}", c.skill.replace('_', " "), self.dc(s))
                },
                self.evidence.then(|| c.evidence.clone()),
                if self.solved {
                    vec![]
                } else {
                    vec![Investigate, Resolve, Force]
                },
            ),
        };
        actions.retain(|v| !self.tried.contains(&(p, *v)));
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
        let c = self.spec.case(b)?;
        let f = self.field.as_ref()?;
        if self.alternative == Some(Alternative::Survey) && !self.boss_defeated && !f.solved {
            let left = self.rooms.iter().filter(|r| !r.visited).count();
            if self.complete() {
                return Some("Survey ready · type return to settle".into());
            }
            if left <= 1 {
                return Some("Survey mapped · walk back to E, then type return".into());
            }
            if left == 2 {
                return Some("One more room · unknown exits may lead to the keeper".into());
            }
        }
        if self.can_parley(b) {
            return Some("parley to spare keeper or continue the job".into());
        }
        if self.complete() {
            return Some("Complete / return to secure finds".into());
        }
        let danger = if f.safe {
            "foes -1 initiative"
        } else if f.pressure(self.trail.len()) > 0 {
            "foes +1 initiative"
        } else {
            "seek witnesses"
        };
        Some(format!("{:?} {} / {danger}", c.goal, c.target))
    }
    pub(super) fn field_action(
        &mut self,
        b: &Book,
        hero: &mut Hero,
        v: Verb,
        help: &BTreeSet<String>,
        origin: &Background,
    ) -> Result<Outcome, Error> {
        use Verb::*;
        let p = self.position;
        let contact = self
            .contact(b)
            .filter(|o| o.actions.contains(&v))
            .ok_or(Error::Unavailable)?;
        let f = self.field.as_mut().ok_or(Error::Unavailable)?;
        let g = b.guide.as_ref().ok_or(Error::InvalidDefinition)?;
        let c = self.spec.case(b).ok_or(Error::InvalidDefinition)?;
        let h = f.hazard(b).ok_or(Error::InvalidDefinition)?;
        let site = f.site(p).ok_or(Error::Unavailable)?;
        f.tried.push((p, v));
        let test = match v {
            Help => Some((c.aid.as_str(), 11)),
            Persuade => Some(("persuasion", if self.spec.followup { 8 } else { 13 })),
            Secure => Some((h.skill.as_str(), 12)),
            Investigate => Some(("investigation", 10)),
            Resolve => Some((c.skill.as_str(), f.dc(&self.spec))),
            _ => None,
        };
        let mut out = Outcome {
            verb: v,
            text: String::new(),
            check: None,
            damage: 0,
            gold: 0,
            discovery: false,
        };
        if let Some((skill, dc)) = test {
            let attr = *g.attributes.get(skill).ok_or(Error::InvalidDefinition)?;
            let extra = origin.adjustment(skill, self.trail.len());
            let edge = Edge {
                advantage: help.contains(skill),
                disadvantage: false,
            };
            let bonus = hero.check_bonus(skill, hero.attributes[attr]) + extra;
            let mut roll = edge.check(&mut self.checks, bonus, dc);
            if origin.luck && !f.luck_used && roll.kept + bonus < dc {
                f.luck_used = true;
                roll = edge.check(&mut self.checks, bonus, dc);
                out.text.push_str("Luck reroll. ");
            }
            out.check = Some((
                skill.into(),
                hero.skills.get(skill).copied().unwrap_or(0),
                roll,
            ));
            if extra != 0 {
                out.text.push_str(&format!("Field background {extra:+}. "))
            }
            if roll.kept + bonus < dc {
                out.text.push_str(match v {
                    Resolve => {
                        f.alarm = true;
                        "Noise alerts foes (+1 initiative unless secured). Force job at a cost."
                    }
                    Secure => "Force danger costs 1 HP and causes fever.",
                    Investigate => {
                        "A torn scrap hints at a cover-up. Ask the witness or resolve job."
                    }
                    _ => "Trust slips. Try another approach or proceed without help.",
                });
                return Ok(out);
            }
        }
        let text = match v {
            Examine => contact.detail.unwrap_or_else(|| match site {
                Site::Witness => {
                    "Talk to witness. Help or persuade for support, threaten for proof.".into()
                }
                Site::Target => {
                    "Investigate for proof. Resolve for treasure or force for fever and 1 HP."
                        .into()
                }
                Site::Hazard => h.warning.clone(),
            }),
            Talk => {
                f.disposition = Disposition::Heard;
                let aid = c.aid.replace('_', " ");
                format!("{} Help ({aid} DC 11) or persuade.", c.testimony)
            }
            Threaten => {
                f.disposition = Disposition::Hostile;
                f.alarm = true;
                f.evidence = true;
                format!(
                    "{} They sound the alarm (+1 foe initiative unless safe).",
                    c.evidence
                )
            }
            Help | Persuade => {
                f.disposition = Disposition::Friendly;
                out.discovery = true;
                if c.goal == Goal::Negotiate && v == Persuade && !f.solved {
                    f.solved = true;
                    "Terms signed without a fight. Return for pay.".into()
                } else if f.solved || self.spec.followup {
                    "An ally offers a local referral on completion.".into()
                } else {
                    "A guide joins your cause. Job DC -3. Complete for a local referral.".into()
                }
            }
            Investigate => {
                f.evidence = true;
                out.discovery = true;
                format!("{} Proof lowers job DC by 2.", c.evidence)
            }
            Secure | Force if site == Site::Hazard => {
                f.safe = true;
                out.damage = u8::from(v == Force);
                out.discovery = true;
                let bonus =
                    h.effect
                        .secure(&mut self.rooms, self.spec.boss(b), hero, b, &mut out)?;
                format!("{bonus} New foes lose 1 initiative.")
            }
            Resolve | Force => {
                f.solved = true;
                if v == Force {
                    out.damage = 1;
                    f.alarm = true;
                    format!("{} Forced through. No prize.", c.result)
                } else {
                    match c.goal {
                        Goal::Contain => f.safe = true,
                        Goal::Rescue => f.disposition = Disposition::Friendly,
                        Goal::Prevent => f.alarm = false,
                        Goal::Investigate => f.evidence = true,
                        Goal::Recover | Goal::Negotiate => {}
                    }
                    out.discovery = true;
                    out.gold = if f.evidence || c.goal == Goal::Recover {
                        6
                    } else {
                        2
                    };
                    format!("{} A prize lies here. Take all.", c.result)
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
                hero.health.sick = false;
                "Clean air clears prior fever."
            }
            Self::Sleep => {
                let class = book
                    .classes
                    .iter()
                    .find(|k| k.id == hero.class)
                    .ok_or(Error::InvalidDefinition)?;
                hero.points = hero.points.saturating_add(1).min(class.capacity);
                "The lead regains up to one point."
            }
            Self::Curse | Self::Snare | Self::Fire => {
                for room in rooms {
                    for object in &mut room.objects {
                        object.hazard = None;
                    }
                }
                "The linked traps fall silent."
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
