//! Weighted composition with shared prerequisites and mutually exclusive placements.
use rpg::resolution::Stream;

pub trait Module: Sized {
    type Key: Eq;
    fn key(&self) -> &Self::Key;
    fn requires(&self) -> &[Self::Key];
    fn compatible(&self, other: &Self) -> bool;
    fn weight(&self) -> usize;
}

/// Extend a composition in dependency order. Reject missing, cyclic,
/// ambiguous and conflicting dependencies without changing the input.
pub fn include<'a, T: Module>(
    pool: &'a [T],
    chosen: &[&'a T],
    root: &'a T,
    limit: usize,
) -> Option<Vec<&'a T>> {
    let mut result = chosen.to_vec();
    let mut stack = vec![(root, 0)];
    while let Some((m, index)) = stack.pop() {
        if result.iter().any(|t| t.key() == m.key()) {
            continue;
        }
        if result.len() + stack.len() >= limit || stack.iter().any(|(t, _)| t.key() == m.key()) {
            return None;
        }
        if let Some(k) = m.requires().get(index) {
            let mut matching = pool.iter().filter(|t| t.key() == k);
            let dep = matching.next()?;
            if matching.next().is_some() {
                return None;
            }
            stack.push((m, index + 1));
            stack.push((dep, 0));
        } else {
            if result.iter().any(|t| !m.compatible(t) || !t.compatible(m)) {
                return None;
            }
            result.push(m);
        }
    }
    Some(result)
}

/// Select compatible subgraphs. A selected module can bring prerequisites
/// beyond the target count. The limit and host capacity are hard bounds.
pub fn compose<'a, T: Module>(
    pool: &'a [T],
    pinned: Option<&'a T>,
    target: usize,
    limit: usize,
    fits: impl Fn(&[&T]) -> bool,
    rng: &mut Stream,
) -> Option<Vec<&'a T>> {
    let mut chosen = match pinned {
        Some(m) => include(pool, &[], m, limit).filter(|c| fits(c))?,
        None => vec![],
    };
    while chosen.len() < target && chosen.len() < limit {
        let choices: Vec<_> = pool
            .iter()
            .filter(|m| m.weight() > 0 && !chosen.iter().any(|t| t.key() == m.key()))
            .filter_map(|m| {
                Some((
                    m.weight(),
                    include(pool, &chosen, m, limit).filter(|c| fits(c))?,
                ))
            })
            .collect();
        let Some((_, next)) = rng.weighted(&choices, |(w, _)| *w) else {
            break;
        };
        chosen.clone_from(next);
    }
    Some(chosen)
}

/// Breadth-first order and minimum exposure along shortest open routes.
pub struct Reachable {
    order: Vec<usize>,
    pressure: Vec<usize>,
}
impl Reachable {
    /// Exclude protected or unreachable destinations in the neighbor function.
    /// A room's risk is charged on entry.
    pub fn survey<I: IntoIterator<Item = usize>>(
        rooms: usize,
        start: usize,
        exits: impl Fn(usize) -> I,
        risk: impl Fn(usize) -> usize,
    ) -> Option<Self> {
        if start >= rooms {
            return None;
        }
        let mut order = vec![start];
        let mut distance = vec![usize::MAX; rooms];
        let mut pressure = distance.clone();
        distance[start] = 0;
        pressure[start] = 0;
        let mut cursor = 0;
        while let Some(&i) = order.get(cursor) {
            cursor += 1;
            for j in exits(i) {
                if j >= rooms {
                    return None;
                }
                if distance[j] == usize::MAX {
                    order.push(j);
                    distance[j] = distance[i] + 1;
                }
                if distance[j] == distance[i] + 1 {
                    pressure[j] =
                        pressure[j].min(pressure[i].saturating_add(1).saturating_add(risk(j)));
                }
            }
        }
        Some(Self { order, pressure })
    }
    pub fn rooms(&self) -> impl Iterator<Item = usize> + '_ {
        self.order.iter().copied()
    }
    /// Sample reachable placements, then prefer the least crowded with at
    /// least the sampled exposure. Zero bias ignores pressure entirely.
    pub fn place(
        &self,
        window: usize,
        bias: u8,
        occupancy: impl Fn(usize) -> Option<usize>,
        rng: &mut Stream,
    ) -> Option<usize> {
        let mut eligible: Vec<_> = self
            .rooms()
            .filter_map(|i| Some((i, occupancy(i)?)))
            .take(window)
            .collect();
        if eligible.is_empty() {
            return None;
        }
        let shift = rng.index(eligible.len());
        eligible.rotate_left(shift);
        if bias > 0 {
            let sample = usize::from(bias) + 1;
            let score = |i: usize| self.pressure[i].min(sample);
            let best = eligible.iter().take(sample).map(|&(i, _)| score(i)).max()?;
            eligible.retain(|&(i, _)| score(i) >= best);
        }
        eligible.into_iter().min_by_key(|&(_, n)| n).map(|(i, _)| i)
    }
}
