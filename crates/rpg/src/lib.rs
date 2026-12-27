//! Deterministic d20 rules. Callers own the vocabulary and progression choices.
use serde::{Deserialize, Serialize};
pub mod resolution;
pub const LEVEL_CAP: u8 = 20;
pub mod combat;
pub mod inventory;
pub fn modifier(score: u8) -> i16 {
    (i16::from(score) - 10).div_euclid(2)
}

/// Number of attained milestones in a nondecreasing XP table.
pub fn attained(thresholds: &[u32], xp: u64) -> usize {
    thresholds.partition_point(|n| u64::from(*n) <= xp)
}

/// Shared eligibility for required, alternative and excluding predicates.
pub fn eligible<T>(all: &[T], any: &[T], none: &[T], holds: impl Fn(&T) -> bool) -> bool {
    all.iter().all(&holds) && (any.is_empty() || any.iter().any(&holds)) && !none.iter().any(holds)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Party<M, const ROSTER: usize, const ACTIVE: usize> {
    roster: Vec<M>,
    active: Vec<M>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum PartyError {
    Full,
    Duplicate,
    Unknown,
}
impl<M: Copy + Eq, const ROSTER: usize, const ACTIVE: usize> Default for Party<M, ROSTER, ACTIVE> {
    fn default() -> Self {
        Self::new()
    }
}
impl<M: Copy + Eq, const ROSTER: usize, const ACTIVE: usize> Party<M, ROSTER, ACTIVE> {
    pub fn new() -> Self {
        Self {
            roster: vec![],
            active: vec![],
        }
    }
    pub fn roster(&self) -> &[M] {
        &self.roster
    }
    pub fn active(&self) -> &[M] {
        &self.active
    }
    pub fn add(&mut self, id: M) -> Result<(), PartyError> {
        if self.roster.contains(&id) {
            return Err(PartyError::Duplicate);
        }
        if self.roster.len() >= ROSTER {
            return Err(PartyError::Full);
        }
        self.roster.push(id);
        Ok(())
    }
    pub fn dismiss(&mut self, id: M) -> Result<(), PartyError> {
        if !self.roster.contains(&id) {
            return Err(PartyError::Unknown);
        }
        self.roster.retain(|v| *v != id);
        self.active.retain(|v| *v != id);
        Ok(())
    }
    pub fn deploy(&mut self, ids: &[M]) -> Result<(), PartyError> {
        if ids.len() > ACTIVE {
            return Err(PartyError::Full);
        }
        for (i, id) in ids.iter().enumerate() {
            if !self.roster.contains(id) {
                return Err(PartyError::Unknown);
            }
            if ids[..i].contains(id) {
                return Err(PartyError::Duplicate);
            }
        }
        self.active = ids.to_vec();
        Ok(())
    }
}
