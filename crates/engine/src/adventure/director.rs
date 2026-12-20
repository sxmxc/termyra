//! Stateless coordination over pinned content. Separate draws from topology,
//! loot and checks, so inspecting an offer never advances simulation.
use super::*;
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    memory: u8,
    placement: u8,
    danger_percent: u8,
    witness_percent: u8,
    followup_percent: u8,
    alert_room: u8,
    guard_limit: u8,
    causes: Vec<Cause>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cause {
    pub name: String,
    pub skill: String,
    weight: u8,
}
impl Settings {
    pub(super) fn validate(&self, skills: &BTreeMap<String, usize>) -> Result<(), String> {
        if !(1..=8).contains(&self.memory)
            || !(1..=22).contains(&self.placement)
            || [
                self.danger_percent,
                self.witness_percent,
                self.followup_percent,
            ]
            .into_iter()
            .any(|n| n > 100)
            || !(3..=8).contains(&self.alert_room)
            || !(1..=3).contains(&self.guard_limit)
            || !(1..=32).contains(&self.causes.len())
            || self.causes.iter().enumerate().any(|(i, c)| {
                c.weight == 0
                    || c.name.trim().is_empty()
                    || c.name.len() > 24
                    || c.name.chars().any(char::is_control)
                    || !skills.contains_key(&c.skill)
                    || self.causes[..i].iter().any(|a| a.name == c.name)
            })
        {
            return Err("director.json: invalid settings or cause".into());
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mission {
    Direct,
    Audit,
    Contain,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    Trace,
    Testimony,
    Contradiction,
}
pub struct Situation<'a> {
    pub cause: &'a Cause,
    pub mission: Mission,
    pub proof: Proof,
    pub witness: bool,
    pub danger: bool,
    pub(super) placement: usize,
}
pub struct Director<'a>(&'a Book);
impl<'a> Director<'a> {
    pub fn new(book: &'a Book) -> Self {
        Self(book)
    }
    pub(super) fn issue(&self, board: &mut Board, recent: &[String]) {
        let b = self.0;
        let g = &b.guide;
        let mut goals = vec![];
        for e in &mut board.entries {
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
                s.case_only = true;
                goals.push(c.goal);
            }
        }
    }
    pub(super) fn memory(&self) -> usize {
        self.0.director.memory.into()
    }
    pub(super) fn place(&self, s: &Offer, rooms: &[Room]) -> Result<Option<Field>, Error> {
        Field::place(self.0, s, rooms, self.situation(s))
    }
    pub fn situation(&self, s: &Offer) -> Option<Situation<'a>> {
        let cfg = &self.0.director;
        let case = s.case(self.0)?;
        let mut rng = Stream::new(s.seed ^ 0xf163);
        let mut n = rng.index(cfg.causes.iter().map(|c| usize::from(c.weight)).sum());
        let cause = cfg.causes.iter().find(|c| {
            if n < usize::from(c.weight) {
                true
            } else {
                n -= usize::from(c.weight);
                false
            }
        })?;
        let danger = rng.index(100) < usize::from(cfg.danger_percent);
        let witness = s.followup || rng.index(100) < usize::from(cfg.witness_percent);
        let mission = match rng.index(3) {
            1 => Mission::Audit,
            2 if danger => Mission::Contain,
            _ => Mission::Direct,
        };
        // A direct negotiation must have a counterpart, even on a sparse board.
        let witness = witness || mission == Mission::Direct && case.goal == Goal::Negotiate;
        let proof = match rng.index(3) {
            _ if s.followup => Proof::Testimony,
            1 if witness => Proof::Testimony,
            2 if witness => Proof::Contradiction,
            _ => Proof::Trace,
        };
        Some(Situation {
            cause,
            mission,
            proof,
            danger,
            witness,
            placement: cfg.placement.into(),
        })
    }
    pub(super) fn referral(&self, s: &Offer) -> bool {
        Stream::new(s.seed ^ 0xcabb).index(100) < usize::from(self.0.director.followup_percent)
    }
    pub(super) fn alert_room(&self) -> usize {
        self.0.director.alert_room.into()
    }
    pub fn guards(&self) -> usize {
        self.0.director.guard_limit.into()
    }
}

impl Offer {
    pub fn brief(&self, b: &Book) -> Option<String> {
        let c = self.case(b)?;
        let purpose = match Director::new(b).situation(self)?.mission {
            Mission::Audit => "Bring back evidence of what happened.",
            Mission::Contain => "Establish a cordon to keep people out.",
            Mission::Direct => match c.goal {
                Goal::Investigate => "Find proof and document the fraud.",
                Goal::Negotiate => "Get both sides to agree to terms.",
                Goal::Rescue => "Get the people out alive.",
                Goal::Prevent => "Stop it before it happens.",
                Goal::Recover => "Secure the goods for their owners.",
                Goal::Contain => "Bring the threat under control.",
            },
        };
        Some(format!("{} {purpose}", c.premise))
    }
    pub fn other_terms(&self, b: &Book) -> Option<String> {
        if self.case_only || self.followup {
            return None;
        }
        let f = self.definition(b)?;
        let option = match f.alternative {
            Some(Alternative::Survey) => " or map all but one room and reach the entrance",
            Some(Alternative::Patrol) => " or clear the patrols",
            None if f.accord.is_some() => " or reach an accord",
            None => "",
        };
        Some(format!("Also payable for defeating the Keeper{option}."))
    }
    pub fn task(&self, b: &Book) -> Option<String> {
        let c = self.case(b)?;
        Some(match Director::new(b).situation(self).map(|s| s.mission) {
            Some(Mission::Audit) if !c.audit.is_empty() => format!("Investigate {}", c.audit),
            Some(Mission::Contain) if !c.perimeter.is_empty() => {
                format!("Cordon off {}", c.perimeter)
            }
            Some(Mission::Audit) => format!("Audit {}", c.target),
            Some(Mission::Contain) => format!("Cordon: {}", c.target),
            _ => format!(
                "{} {}",
                match c.goal {
                    Goal::Rescue => "Rescue the",
                    Goal::Recover => "Recover the",
                    Goal::Investigate => "Investigate",
                    Goal::Contain => "Contain the",
                    Goal::Prevent => "Stop the",
                    Goal::Negotiate => "Negotiate",
                },
                c.target
            ),
        })
    }
}
