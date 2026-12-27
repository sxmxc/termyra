//! Turn order, action eligibility and d20 attacks. The caller defines participants,
//! available actions, targeting pools, condition meanings and reactions.
use crate::resolution::{Dice, Edge, Roll, Stream};
use serde::{Deserialize, Serialize};
use std::{cmp::Reverse, collections::VecDeque};

/// Counts can represent intensity, duration or charges. Zero means absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conditions<K, S = ()>(Vec<(K, u8, Option<S>)>);

impl<K, S> Default for Conditions<K, S> {
    fn default() -> Self {
        Self(Vec::new())
    }
}
impl<K: Copy + Eq, S: Copy> Conditions<K, S> {
    pub fn valid(&self) -> bool {
        self.0
            .iter()
            .enumerate()
            .all(|(i, (key, n, _))| *n > 0 && !self.0[..i].iter().any(|(other, _, _)| other == key))
    }
    pub fn values(&self) -> impl Iterator<Item = (K, u8)> + '_ {
        self.0.iter().map(|&(k, n, _)| (k, n))
    }
    pub fn sources(&self) -> impl Iterator<Item = (K, Option<S>)> + '_ {
        self.0.iter().map(|&(k, _, s)| (k, s))
    }
    pub fn get(&self, key: K) -> u8 {
        self.0.iter().find(|x| x.0 == key).map_or(0, |x| x.1)
    }
    pub fn source(&self, key: K) -> Option<S> {
        self.0.iter().find(|x| x.0 == key).and_then(|x| x.2)
    }
    pub fn take(&mut self, key: K) -> u8 {
        let n = self.get(key);
        self.0.retain(|x| x.0 != key);
        n
    }
    pub fn set(&mut self, key: K, n: u8) {
        self.set_by(key, n, None)
    }
    /// Replacing a condition replaces its source. Spending charges preserves it.
    pub fn set_by(&mut self, key: K, n: u8, source: Option<S>) {
        self.take(key);
        if n > 0 {
            self.0.push((key, n, source));
        }
    }
    /// Spend up to the remaining charges and report how many were spent,
    /// including whether this use removed the condition.
    pub fn spend(&mut self, key: K, count: u8) -> (u8, bool) {
        let Some(i) = self.0.iter().position(|x| x.0 == key) else {
            return (0, false);
        };
        let amount = count.min(self.0[i].1);
        self.0[i].1 -= amount;
        if self.0[i].1 == 0 {
            self.0.remove(i);
            (amount, true)
        } else {
            (amount, false)
        }
    }
    pub fn absorb(&mut self, key: K, damage: i16) -> (i16, bool) {
        let (blocked, expired) = self.spend(key, damage.clamp(0, 255) as u8);
        (i16::from(blocked), expired)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Initiative<Id> {
    pub actor: Id,
    pub score: i16,
    pub priority: u8,
    pub delayed: bool,
}
/// Supply each eligible actor once. Ties prefer higher priority, then lower ID.
pub fn order<Id: Ord>(actors: impl IntoIterator<Item = Initiative<Id>>) -> VecDeque<Id> {
    let mut keys: Vec<_> = actors
        .into_iter()
        .map(|a| (a.delayed, Reverse(a.score), Reverse(a.priority), a.actor))
        .collect();
    keys.sort_unstable();
    keys.into_iter().map(|k| k.3).collect()
}

#[derive(Debug, Clone, Copy)]
pub enum Targets {
    /// Require this many distinct, eligible selections. Zero permits untargeted actions.
    Select(usize),
    /// No explicit selection. Include the full nonempty pool in its original order.
    All,
}
#[derive(Debug, Clone, Copy)]
pub struct Action {
    pub cost: u8,
    pub quick: bool,
    pub targets: Targets,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    Spent,
    Depleted,
    Targets,
}
/// An accepted action. Commit the returned balance and either advance
/// initiative or retain the actor with the quick action spent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    pub remaining: u8,
    pub quick_spent: bool,
    pub targets: Vec<usize>,
}
impl Action {
    pub fn available(self, balance: u8, quick_spent: bool) -> Result<u8, Rejection> {
        if self.quick && quick_spent {
            return Err(Rejection::Spent);
        }
        balance.checked_sub(self.cost).ok_or(Rejection::Depleted)
    }
    /// Resolve against a snapshot of (roster index, stable identity) pairs.
    /// An invalid selection never spends a resource or advances randomness.
    pub fn authorize<Id: Eq>(
        self,
        balance: u8,
        quick_spent: bool,
        eligible: impl IntoIterator<Item = (usize, Id)>,
        selected: &[Id],
    ) -> Result<Payment, Rejection> {
        let remaining = self.available(balance, quick_spent)?;
        let pool: Vec<_> = eligible.into_iter().collect();
        if pool
            .iter()
            .enumerate()
            .any(|(i, (slot, id))| pool[..i].iter().any(|(s, k)| s == slot || k == id))
        {
            return Err(Rejection::Targets);
        }
        let targets = match self.targets {
            Targets::Select(count) if count == selected.len() => {
                let mut result = Vec::with_capacity(count);
                for id in selected {
                    let &(slot, _) = pool
                        .iter()
                        .find(|(_, k)| k == id)
                        .ok_or(Rejection::Targets)?;
                    if result.contains(&slot) {
                        return Err(Rejection::Targets);
                    }
                    result.push(slot);
                }
                result
            }
            Targets::All if selected.is_empty() && !pool.is_empty() => {
                pool.into_iter().map(|(i, _)| i).collect()
            }
            _ => return Err(Rejection::Targets),
        };
        Ok(Payment {
            remaining,
            quick_spent: self.quick,
            targets,
        })
    }
}

/// Positive hits deal at least one point unless explicitly negated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Response {
    #[default]
    Normal,
    Half,
    IncreaseHalf,
    Negate,
}
impl Response {
    pub fn apply(self, raw: i16) -> i16 {
        let n = raw.max(1);
        match self {
            Self::Normal => n,
            Self::Half => (n / 2).max(1),
            Self::IncreaseHalf => n.saturating_add(n / 2),
            Self::Negate => 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Attack<'a> {
    pub edge: Edge,
    pub accuracy: i16,
    pub dice: &'a Dice,
    pub power: i16,
    pub response: Response,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Impact {
    pub roll: Roll,
    /// None denotes a miss. A hit can still be negated.
    pub damage: Option<i16>,
}
impl Attack<'_> {
    fn damage(self, rolled: i16) -> i16 {
        self.response.apply(rolled.saturating_add(self.power))
    }
    /// Chance in basis points, plus noncritical damage bounds. No draws.
    pub fn preview(self, defense: i16) -> (u16, [i16; 2]) {
        (
            self.edge.attack_chance(self.accuracy, defense),
            self.dice.range().map(|n| self.damage(n)),
        )
    }
    pub fn resolve(self, defense: i16, rng: &mut Stream) -> Impact {
        let roll = self.edge.check(rng, self.accuracy, defense);
        let damage = roll
            .hits()
            .then(|| self.damage(self.dice.roll(rng, roll.kept == 20)));
        Impact { roll, damage }
    }
}

/// Subtract up to the remaining hit points, returning actual loss.
pub fn harm(current: &mut i16, amount: i16) -> i16 {
    let loss = amount.max(0).min((*current).max(0));
    *current -= loss;
    loss
}
/// Restore hit points, returning actual gain.
pub fn restore(current: &mut i16, maximum: i16, amount: u8) -> i16 {
    let gain = i16::from(amount).min(maximum.saturating_sub(*current).max(0));
    *current += gain;
    gain
}
/// Restore a bounded resource, returning actual gain.
pub fn recover(current: &mut u8, maximum: u8, amount: u8) -> u8 {
    let gain = amount.min(maximum.saturating_sub(*current));
    *current += gain;
    gain
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    #[test]
    fn attribution_lasts_until_replacement_or_expiry() {
        let mut effects = Conditions::default();
        effects.set_by(5, 3, Some(12));
        assert_eq!(effects.spend(5, 1), (1, false));
        assert_eq!(effects.source(5), Some(12));
        effects.set_by(5, 2, Some(10));
        assert_eq!(effects.source(5), Some(10));
        assert_eq!(effects.spend(5, 3), (2, true));
        assert_eq!(effects.source(5), None);
        effects.set(5, 3);
        assert_eq!(effects.source(5), None);
    }
    #[test]
    fn ambiguous_rosters_cannot_double_hit() {
        for pool in [[(0, 7), (0, 8)], [(0, 7), (1, 7)]] {
            for (targets, selected) in [(Targets::All, &[][..]), (Targets::Select(2), &[7, 8][..])]
            {
                let a = Action {
                    cost: 0,
                    quick: false,
                    targets,
                };
                assert_eq!(
                    a.authorize(0, false, pool, selected),
                    Err(Rejection::Targets)
                );
            }
        }
    }
    proptest! {
        #[test]
        fn eligibility_uses_identity_and_retains_selection_order(
            balance in any::<u8>(), cost in any::<u8>(), quick in any::<bool>(), spent in any::<bool>(),
            ids in prop::array::uniform2(0u8..5),
        ) {
            let action=Action{cost,quick,targets:Targets::Select(2)};
            let result=action.authorize(balance,spent,[(2,1),(0,2),(7,4)],&ids);
            let expected=balance>=cost && !(quick && spent) && ids[0]!=ids[1]
                && ids.iter().all(|id| [1,2,4].contains(id));
            prop_assert_eq!(result.is_ok(),expected);
            if let Ok(payment)=result {
                prop_assert_eq!(payment.remaining,balance-cost);
                prop_assert_eq!(payment.targets,ids.map(|n| [0,2,0,0,7][usize::from(n)]));
            }
        }
        #[test]
        fn preview_matches_resolved_rolls(seed in any::<u64>(), power in any::<i16>(), defense in -30i16..40) {
            let dice="2d6-2".parse::<Dice>().unwrap();
            for response in [Response::Normal, Response::Half, Response::IncreaseHalf, Response::Negate] {
                let attack=Attack{dice:&dice,edge:Edge::default(),accuracy:3,power,response};
                let (_, [min,max])=attack.preview(defense);
                let mut rng=Stream::new(seed);
                let mut replay=rng;
                let impact=attack.resolve(defense,&mut rng);
                prop_assert_eq!(impact,attack.resolve(defense,&mut replay));
                prop_assert_eq!(rng,replay);
                prop_assert_eq!(impact.damage.is_some(),impact.roll.hits());
                if let Some(n)=impact.damage && impact.roll.kept != 20 {
                    prop_assert!((min..=max).contains(&n));
                }
            }
        }
    }
}
