//! Choose a compatible group within a cost budget. Filter candidates for
//! habitat, level or allegiance before composition. Repeated definitions are
//! separate candidates and can receive different values.
use rpg::resolution::Stream;

#[derive(Clone, Copy, Debug)]
pub struct Candidate<'a, T, R> {
    pub kind: &'a str,
    pub role: R,
    pub cost: u16,
    pub value: T,
}

#[derive(Clone, Copy, Debug)]
pub struct Budget {
    /// Available points and slots *after* placing any fixed members.
    pub points: u16,
    pub slots: usize,
    /// How far below the best spend to look for a less repetitive group.
    pub slack: u16,
}

/// At most 4,096 subsets per draw. A larger pool is rejected before any draw.
pub const MAX_POOL: usize = 12;

impl Budget {
    /// Pick additional members. Fixed members influence comparisons but are
    /// not returned. History is oldest first, each entry sorted by kind.
    /// Empty pools or insufficient budgets give an empty group. Returns None
    /// on invalid cost or pool size, without changing the stream.
    pub fn compose<T: Copy, R: Eq>(
        self,
        fixed: &[(&str, R)],
        pool: &[Candidate<'_, T, R>],
        previous: &[Vec<String>],
        rng: &mut Stream,
    ) -> Option<Vec<T>> {
        if pool.len() > MAX_POOL || pool.iter().any(|c| c.cost == 0) {
            return None;
        }
        if pool.is_empty() {
            return Some(vec![]);
        }
        let offset = rng.index(pool.len());
        let members = |mask: usize| {
            (0..pool.len())
                .filter(move |i| mask & (1 << i) != 0)
                .map(move |i| &pool[(offset + i) % pool.len()])
        };
        let mut best = 0;
        let mut feasible = Vec::new();
        for mask in 0..(1usize << pool.len()) {
            if mask.count_ones() as usize > self.slots {
                continue;
            }
            let Some(cost) = members(mask).try_fold(0u16, |n, m| n.checked_add(m.cost)) else {
                continue;
            };
            if cost <= self.points {
                best = best.max(cost);
                feasible.push((mask, cost));
            }
        }
        let recent = previous.last();
        let (mask, _) = feasible
            .into_iter()
            .filter(|&(_, cost)| best - cost <= self.slack && (cost > 0 || best == 0))
            .min_by_key(|&(mask, cost)| {
                let line = fixed
                    .iter()
                    .map(|(k, r)| (*k, r))
                    .chain(members(mask).map(|m| (m.kind, &m.role)));
                let mut kinds = Vec::new();
                let mut roles = Vec::new();
                let mut duplicates = 0;
                let mut overlap = 0;
                for (kind, role) in line {
                    kinds.push(kind);
                    duplicates += usize::from(roles.contains(&role));
                    roles.push(role);
                    overlap += usize::from(recent.is_some_and(|old| old.iter().any(|s| s == kind)));
                }
                kinds.sort_unstable();
                let same =
                    |old: &Vec<String>| old.iter().map(String::as_str).eq(kinds.iter().copied());
                let repeated = previous.iter().filter(|old| same(old)).count();
                (
                    recent.is_some_and(same),
                    repeated,
                    (best - cost) / 2,
                    overlap,
                    duplicates,
                )
            })?;
        Some(members(mask).map(|m| m.value).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn within_budget_and_deterministic(seed in any::<u64>(),costs in prop::collection::vec(1u16..=30000,0..10),slots in 0usize..10,points in any::<u16>()) {
            let pool:Vec<_>=costs.iter().enumerate().map(|(i,&cost)| Candidate {kind:"unit",role:(),value:i,cost}).collect();
            let budget=Budget{points,slots,slack:0};
            let mut rng=Stream::new(seed);
            let mut replay=rng;
            let result=budget.compose(&[],&pool,&[],&mut rng).unwrap();
            let repeated = budget.compose(&[],&pool,&[],&mut replay).unwrap();
            prop_assert_eq!(&result, &repeated);
            prop_assert_eq!(rng,replay);
            prop_assert!(result.len()<=slots);
            prop_assert!(result.iter().map(|&i|u32::from(costs[i])).sum::<u32>()<=u32::from(points));
            prop_assert!(result.iter().enumerate().all(|(i,n)|!result[..i].contains(n)));
        }
    }
    #[test]
    fn recent_repetition_and_rejection() {
        let budget = Budget {
            points: 4,
            slots: 1,
            slack: 1,
        };
        let mut pool = [
            Candidate {
                kind: "a",
                role: 1,
                cost: 4,
                value: 8,
            },
            Candidate {
                kind: "b",
                role: 1,
                cost: 3,
                value: 9,
            },
        ];
        let mut rng = Stream::new(3);
        assert_eq!(
            budget.compose(&[], &pool, &[vec!["a".into()]], &mut rng),
            Some(vec![9])
        );
        let before = rng;
        pool[1].cost = 0;
        assert!(budget.compose(&[], &pool, &[], &mut rng).is_none());
        assert_eq!(rng, before);
    }
}
