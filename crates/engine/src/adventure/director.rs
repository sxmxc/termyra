//! Stateless coordination over pinned content. Separate draws from topology,
//! loot and checks, so inspecting an offer never advances simulation.
use super::*;
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub(super) level_offsets: [i8; 4],
    pub rank_cost: [u8; 3],
    pub specialist: u8,
    pub keeper_divisor: u8,
    pub opening_armor: u8,
    pub alert_armor: u8,
    pub wave_size: u8,
    pub wave_health_percent: u8,
    pub company_threshold: u16,
    pub mend: u8,
    pub mend_limit: u8,
    pub cover: u8,
    pub brace: u8,
    pub armored: u8,
    pub frenzy: u8,
    pub frenzy_percent: u8,
    pub elite_escort_tier: u8,

    pub budget: [u8; 6],
    companion_percent: u8,
    elite_percent: [u8; 6],
    variant_percent: u8,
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
        if !self.level_offsets.is_sorted()
            || self.level_offsets.iter().any(|v| !(-5..=5).contains(v))
            || !self.rank_cost.is_sorted()
            || self.rank_cost[0] < 2
            || self.rank_cost[2] > 20
            || self.specialist > 5
            || !(50..=200).contains(&self.keeper_divisor)
            || !(100..=280).contains(&self.company_threshold)
            || !(1..=3).contains(&self.wave_size)
            || !(1..=5).contains(&self.elite_escort_tier)
            || [self.wave_health_percent, self.frenzy_percent]
                .iter()
                .any(|p| !(1..=100).contains(p))
            || [
                self.opening_armor,
                self.alert_armor,
                self.mend,
                self.cover,
                self.brace,
                self.armored,
                self.frenzy,
            ]
            .iter()
            .any(|n| !(1..=10).contains(n))
            || !(1..=5).contains(&self.mend_limit)
            || !self.budget.is_sorted()
            || self.budget[0] < 5
            || self.budget[5] > 30
            || self
                .elite_percent
                .iter()
                .zip(self.budget)
                .any(|(&p, b)| p > 100 || p > 0 && b < 10)
            || self.variant_percent > 100
            || !(1..=60).contains(&self.companion_percent)
            || !(1..=8).contains(&self.memory)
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

impl Enemy {
    pub fn eligible(&self, level: u8) -> bool {
        (self.levels[0]..=self.levels[1]).contains(&level)
    }
    /// Opening encounter cost including specialist and relative level adjustments.
    pub fn cost(&self, cfg: &Settings, level: u8, contract: u8) -> u16 {
        let base = u16::from(match self.rank {
            Rank::Minion => cfg.rank_cost[0],
            Rank::Standard => cfg.rank_cost[1],
            Rank::Elite => cfg.rank_cost[2],
            Rank::Keeper => 0,
        });
        let specialist = u16::from(
            self.pattern
                .iter()
                .any(|i| matches!(i, Intent::Mend | Intent::Cover | Intent::Alarm)),
        );
        (base + specialist * u16::from(cfg.specialist))
            .saturating_add_signed(i16::from(level) - i16::from(contract))
            .max(2)
    }
}

impl<'a> Director<'a> {
    /// Freeze deployed contribution at departure, including members who later fall.
    pub fn company_percent(&self, founder: u8, team: Option<&Household>) -> u16 {
        let level = u16::from(founder.max(1));
        100 + team
            .into_iter()
            .flat_map(Household::active)
            .map(|m| {
                u16::from(self.0.director.companion_percent) * u16::from(m.hero.level).min(level)
                    / level
            })
            .sum::<u16>()
    }
    pub(super) fn inhabitant(
        &self,
        s: &Offer,
        f: &Family,
        rng: &mut Stream,
        adjacent: impl Fn(&str) -> bool,
    ) -> Result<String, Error> {
        let elite =
            rng.index(100) < usize::from(self.0.director.elite_percent[usize::from(s.threat)]);
        let mut pool: Vec<_> = self
            .0
            .enemies
            .iter()
            .filter(|e| f.inhabitants.contains(&e.id) && e.eligible(s.level))
            .collect();
        if pool.iter().any(|e| (e.rank == Rank::Elite) == elite) {
            pool.retain(|e| (e.rank == Rank::Elite) == elite)
        }
        if pool.iter().any(|e| !adjacent(&e.id)) {
            pool.retain(|e| !adjacent(&e.id))
        }
        let total = pool.iter().map(|e| usize::from(e.weight)).sum();
        if total == 0 {
            return Err(Error::InvalidDefinition);
        }
        let mut draw = rng.index(total);
        for e in pool {
            if draw < usize::from(e.weight) {
                return Ok(e.id.clone());
            }
            draw -= usize::from(e.weight)
        }
        Err(Error::InvalidDefinition)
    }

    pub(crate) fn variant(&self, e: &Enemy, level: u8, rng: &mut Stream) -> Option<Variant> {
        e.variant
            .filter(|_| level >= 5 && rng.index(100) < usize::from(self.0.director.variant_percent))
    }

    /// The lead is guaranteed. Spend the remaining points on compatible escorts.
    /// Keepers have a separate escort allowance and a possible later wave.
    pub(crate) fn group(
        &self,
        lead: &'a Enemy,
        c: crate::encounter::Challenge,
        boss: bool,
        previous: &[String],
        rng: &mut Stream,
    ) -> Result<Vec<(&'a Enemy, u8)>, Error> {
        let base = *self
            .0
            .director
            .budget
            .get(usize::from(c.threat))
            .ok_or(Error::InvalidDefinition)?;
        let mut points = u16::from(base) * c.company_percent / 100;
        let mut group = vec![(lead, c.level)];
        if boss {
            points =
                points.saturating_sub(if c.threat >= 3 || lead.pattern.contains(&Intent::Banner) {
                    1
                } else {
                    7
                });
        } else {
            points = points.saturating_sub(lead.cost(&self.0.director, c.level, c.level));
        }
        let mut pool = Vec::new();
        for id in &lead.allies {
            let e = self
                .0
                .enemies
                .iter()
                .find(|e| e.id == *id)
                .ok_or(Error::InvalidDefinition)?;
            if (e.rank == Rank::Elite
                && (boss
                    || c.threat < self.0.director.elite_escort_tier
                    || (lead.rank == Rank::Elite && c.threat < 5)))
                || e.levels[0] > c.level
                || e.levels[1].saturating_add(2) < c.level
            {
                continue;
            }
            let level = c
                .level
                .saturating_sub(rng.index(2) as u8)
                .clamp(e.levels[0], e.levels[1]);
            pool.push((e, level));
        }
        if !boss && !pool.is_empty() {
            let offset = rng.index(pool.len());
            pool.rotate_left(offset)
        }
        let cap = if !boss && c.level < 4 && c.threat <= 2 {
            2
        } else {
            4
        };
        while group.len() < cap {
            let Some((i, &(e, l))) = pool
                .iter()
                .enumerate()
                .filter(|(_, (e, l))| e.cost(&self.0.director, *l, c.level) <= points)
                .min_by_key(|(_, (e, _))| {
                    (
                        e.rank != Rank::Elite,
                        previous.contains(&e.id),
                        group.iter().any(|(a, _)| a.role == e.role),
                    )
                })
            else {
                break;
            };
            points -= e.cost(&self.0.director, l, c.level);
            group.push((e, l));
            pool.remove(i);
        }
        Ok(group)
    }
}
