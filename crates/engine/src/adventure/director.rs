//! Stateless coordination over pinned content. Separate draws from topology,
//! loot and checks, so inspecting an offer never advances simulation.
use super::*;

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

    pub variety_slack: u8,
    pub budget: [u8; 6],
    companion_percent: u8,
    elite_percent: [u8; 6],
    variant_percent: u8,
    memory: u8,
    pub(super) placement: u8,
    pub(super) danger_percent: u8,
    pub(super) assistance_percent: u8,
    followup_percent: u8,
    alert_room: u8,
    guard_limit: u8,
}
impl Settings {
    pub(super) fn validate(&self) -> Result<(), String> {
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
            || self.variety_slack > self.rank_cost[0]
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
                self.assistance_percent,
                self.followup_percent,
            ]
            .into_iter()
            .any(|n| n > 100)
            || !(3..=8).contains(&self.alert_room)
            || !(1..=3).contains(&self.guard_limit)
        {
            return Err("director.json: invalid settings".into());
        }
        Ok(())
    }
}
pub struct Director<'a>(pub(super) &'a Book);
impl<'a> Director<'a> {
    pub fn new(book: &'a Book) -> Self {
        Self(book)
    }
    pub(super) fn memory(&self) -> usize {
        self.0.director.memory.into()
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
        frequency: impl Fn(&str) -> usize,
        adjacent: impl Fn(&str) -> bool,
    ) -> Result<String, Error> {
        let elite =
            rng.index(100) < usize::from(self.0.director.elite_percent[usize::from(s.threat)]);
        let mut pool: Vec<_> = self
            .0
            .enemies
            .iter()
            .filter(|e| {
                f.inhabitants.contains(&e.id)
                    && e.eligible(s.level)
                    && (e.rank != Rank::Elite
                        || self.0.director.elite_percent[usize::from(s.threat)] > 0)
            })
            .collect();
        // Rotate the population before honoring a rank draw. Allow an elite
        // to return once other leads have caught up.
        if let Some(min) = pool.iter().map(|e| frequency(&e.id)).min() {
            pool.retain(|e| frequency(&e.id) == min);
        }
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
        previous: &[Vec<String>],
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
        if !boss {
            // At most eight authored escorts and three free slots. Score
            // multisets, retaining the seeded order for ties and initiative.
            let mut candidates = Vec::new();
            for mask in 0..(1usize << pool.len()) {
                if mask.count_ones() >= cap as u32 {
                    continue;
                }
                let mut formation = group.clone();
                let mut cost = 0;
                for (i, &(enemy, level)) in pool.iter().enumerate() {
                    if mask & (1 << i) != 0 {
                        cost += enemy.cost(&self.0.director, level, c.level);
                        formation.push((enemy, level));
                    }
                }
                if cost <= points {
                    candidates.push((cost, formation))
                }
            }
            let best = candidates
                .iter()
                .map(|(cost, _)| *cost)
                .max()
                .unwrap_or_default();
            return candidates
                .into_iter()
                .filter(|(cost, _)| {
                    best - *cost
                        <= u16::from(self.0.director.variety_slack) * (1 + u16::from(c.threat >= 4))
                        && (*cost > 0 || best == 0)
                })
                .min_by_key(|(cost, line)| {
                    let mut ids: Vec<_> = line.iter().map(|(e, _)| e.id.as_str()).collect();
                    ids.sort_unstable();
                    let same =
                        |old: &Vec<String>| old.iter().map(String::as_str).eq(ids.iter().copied());
                    let recent = previous.last();
                    let repeated = previous.iter().filter(|old| same(old)).count();
                    let overlap = line
                        .iter()
                        .filter(|(e, _)| recent.is_some_and(|old| old.contains(&e.id)))
                        .count();
                    let duplicates = line
                        .iter()
                        .enumerate()
                        .filter(|(i, (e, _))| line[..*i].iter().any(|(a, _)| a.role == e.role))
                        .count();
                    (
                        recent.is_some_and(same),
                        repeated,
                        (best - cost) / 2,
                        overlap,
                        duplicates,
                    )
                })
                .map(|(_, line)| line)
                .ok_or(Error::InvalidDefinition);
        }
        while group.len() < cap {
            let Some((i, &(e, l))) = pool
                .iter()
                .enumerate()
                .filter(|(_, (e, l))| e.cost(&self.0.director, *l, c.level) <= points)
                .min_by_key(|(_, (e, _))| {
                    (
                        e.rank != Rank::Elite,
                        previous.last().is_some_and(|ids| ids.contains(&e.id)),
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

impl Expedition {
    /// Resolve a room's opening patrol without playing combat or advancing any stream.
    pub fn patrol<'a>(
        &self,
        b: &'a Book,
        i: usize,
        history: &[Vec<String>],
    ) -> Result<Vec<(&'a Enemy, u8)>, Error> {
        let id = self
            .rooms
            .get(i)
            .and_then(|r| r.enemy.as_ref())
            .ok_or(Error::Unavailable)?;
        let lead = b
            .enemies
            .iter()
            .find(|e| e.id == *id && e.rank != Rank::Keeper)
            .ok_or(Error::InvalidDefinition)?;
        Director::new(b).group(
            lead,
            self.challenge(),
            false,
            history,
            &mut self.challenge().formation_stream(i as u8),
        )
    }
}
