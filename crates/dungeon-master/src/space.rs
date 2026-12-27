//! Connected four-neighbour grid with optional loops and a single inter-floor crossing.
use rpg::resolution::Stream;
use serde::{Deserialize, Serialize};
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidLayout;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
pub struct Place(pub i16, pub i16);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    North,
    South,
    East,
    West,
}
impl Place {
    pub fn step(self, dir: Direction) -> Self {
        use Direction::*;
        let (x, y) = match dir {
            North => (0, -1),
            South => (0, 1),
            East => (1, 0),
            West => (-1, 0),
        };
        Self(self.0.saturating_add(x), self.1.saturating_add(y))
    }
}
pub const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::South,
    Direction::East,
    Direction::West,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Barrier {
    Open,
    Locked,
    Closed,
    Hidden,
    Secret,
}
impl Barrier {
    pub fn passable(self) -> bool {
        matches!(self, Self::Open | Self::Secret)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    pub dir: Direction,
    pub barrier: Barrier,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    pub ends: [usize; 2],
    pub barrier: Barrier,
    pub visible: bool,
    pub audible: bool,
}
impl Connection {
    pub fn other(&self, i: usize) -> Option<usize> {
        let [a, b] = self.ends;
        if a == i {
            Some(b)
        } else if b == i {
            Some(a)
        } else {
            None
        }
    }
    pub fn open(&self) -> bool {
        self.barrier.passable()
    }
}

use std::collections::VecDeque;

pub fn choose<T>(pool: &mut Vec<T>, rng: &mut Stream) -> Option<T> {
    (!pool.is_empty()).then(|| pool.swap_remove(rng.index(pool.len())))
}

pub fn grow(n: usize, rng: &mut Stream) -> Result<Vec<Place>, InvalidLayout> {
    if !(1..=81).contains(&n) {
        return Err(InvalidLayout);
    }
    let length = (n / 2 + 1 + rng.index(3)).min(n - 1).min(24);
    let mut places = vec![Place(0, 0)];
    for i in 1..=length {
        let mut next: Vec<_> = DIRECTIONS
            .map(|d| places[i - 1].step(d))
            .into_iter()
            .filter(|p| !places.contains(p) && p.0.abs() <= 4 && p.1.abs() <= 4)
            .collect();
        if let Some(p) = choose(&mut next, rng) {
            places.push(p)
        } else {
            // A walk can curl back on itself. A folded corridor fits every
            // supported size and still receives the usual branches and loops.
            places = (0..=length as i16)
                .map(|j| Place(if j / 5 % 2 == 0 { j % 5 } else { 4 - j % 5 }, j / 5))
                .collect();
            break;
        }
    }
    while places.len() < n {
        let frontier: Vec<_> = places
            .iter()
            .flat_map(|p| DIRECTIONS.map(|d| p.step(d)))
            .filter(|p| !places.contains(p) && p.0.abs() <= 4 && p.1.abs() <= 4)
            .collect();
        places.push(
            *frontier
                .get(rng.index(frontier.len()))
                .ok_or(InvalidLayout)?,
        );
    }
    Ok(places)
}

pub type Graph = Vec<Vec<usize>>;
pub fn distances(edges: &[Vec<usize>], blocked: Option<usize>) -> Vec<usize> {
    let mut distance = vec![usize::MAX; edges.len()];
    if edges.is_empty() || blocked == Some(0) {
        return distance;
    }
    distance[0] = 0;
    let mut queue = VecDeque::from([0]);
    while let Some(i) = queue.pop_front() {
        for &j in &edges[i] {
            if j < edges.len() && distance[j] == usize::MAX && Some(j) != blocked {
                distance[j] = distance[i] + 1;
                queue.push_back(j)
            }
        }
    }
    distance
}

fn connect(places: &[Place], loops: u8, rng: &mut Stream) -> Result<Graph, InvalidLayout> {
    if places.first() != Some(&Place(0, 0))
        || places.iter().enumerate().any(|(i, p)| {
            p.0.unsigned_abs() > 4 || p.1.unsigned_abs() > 4 || places[..i].contains(p)
        })
    {
        return Err(InvalidLayout);
    }
    let mut graph = vec![vec![]; places.len()];
    let mut shortcuts = vec![];
    for (i, p) in places.iter().enumerate().skip(1) {
        let mut near: Vec<_> = (0..i)
            .filter(|&j| DIRECTIONS.iter().any(|&d| p.step(d) == places[j]))
            .collect();
        let parent = near.pop().ok_or(InvalidLayout)?;
        graph[i].push(parent);
        graph[parent].push(i);
        shortcuts.extend(near.into_iter().map(|j| (i, j)));
    }
    let minimum = (places.len() / 2).max(3);
    for (i, j) in shortcuts {
        if rng.index(100) >= usize::from(loops) {
            continue;
        }
        graph[i].push(j);
        graph[j].push(i);
        if distances(&graph, None).into_iter().max().unwrap_or(0) < minimum {
            graph[i].pop();
            graph[j].pop();
        }
    }
    Ok(graph)
}

/// Split a shortest route at a seeded stair, then attach side branches to
/// their nearest route room. Cross-floor shortcuts cannot bypass the stair.
fn floors(
    graph: &mut Graph,
    dist: &[usize],
    far: usize,
    seed: u64,
) -> Result<Vec<bool>, InvalidLayout> {
    let mut spine = vec![far];
    let mut at = far;
    while at != 0 {
        at = *graph[at]
            .iter()
            .find(|&&j| dist[j] + 1 == dist[at])
            .ok_or(InvalidLayout)?;
        spine.push(at);
    }
    let mut rng = Stream::new(seed);
    let stair = if spine.len() >= 4 {
        1 + rng.index(spine.len() - 3)
    } else {
        0
    };
    let mut queue = VecDeque::new();
    let mut lower = vec![false; graph.len()];
    let mut seen = vec![false; graph.len()];
    for (n, &i) in spine.iter().enumerate() {
        queue.push_back(i);
        lower[i] = n <= stair;
        seen[i] = true;
    }
    while let Some(i) = queue.pop_front() {
        for &j in &graph[i] {
            if !seen[j] && dist[j] == dist[i] + 1 {
                seen[j] = true;
                lower[j] = lower[i];
                queue.push_back(j);
            }
        }
    }
    let ends = [spine[stair], spine[stair + 1]];
    for (i, links) in graph.iter_mut().enumerate() {
        links.retain(|&j| lower[i] == lower[j] || ends.contains(&i) && ends.contains(&j));
    }
    Ok(lower)
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Layout {
    pub graph: Graph,
    pub dist: Vec<usize>,
    pub far: usize,
    pub lower: Vec<bool>,
}
impl Layout {
    /// Place zero is the origin. Each subsequent place must border an earlier
    /// one. Loop probability is a percentage. The floor seed is independent.
    pub fn connect(
        places: &[Place],
        loops: u8,
        split: bool,
        seed: u64,
        rng: &mut Stream,
    ) -> Result<Self, InvalidLayout> {
        if loops > 100 || places.len() > 81 {
            return Err(InvalidLayout);
        }
        let mut graph = connect(places, loops, rng)?;
        let dist = distances(&graph, None);
        let far = (0..places.len())
            .max_by_key(|&i| dist[i])
            .ok_or(InvalidLayout)?;
        let lower = if split && far != 0 {
            floors(&mut graph, &dist, far, seed)?
        } else {
            vec![false; places.len()]
        };
        let dist = distances(&graph, None);
        Ok(Self {
            graph,
            dist,
            far,
            lower,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    proptest! {
       #[test]
       fn connected(seed in any::<u64>(), n in 1usize..=81, loops in 0u8..=100, split in any::<bool>()){
           let build=||{let mut rng=Stream::new(seed);let points=grow(n,&mut rng).unwrap(); Layout::connect(&points,loops,split,seed,&mut rng).unwrap()};
           let map=build();
           prop_assert_eq!(&map,&build());
           prop_assert!(map.dist.iter().all(|d|*d<n));
           for (i,edges) in map.graph.iter().enumerate(){for &j in edges {prop_assert!(map.graph[j].contains(&i));}}
       }
    }
}
