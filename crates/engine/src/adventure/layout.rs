use super::*;
use std::collections::BTreeSet;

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
        Self(self.0 + x, self.1 + y)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Room {
    #[serde(default)]
    pub lower: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cleared: Option<String>,
    pub at: Place,
    #[serde(default)]
    pub links: Option<Vec<Passage>>,
    #[serde(default)]
    pub objects: Vec<Object>,
    #[serde(default)]
    pub clue: bool,
    pub archetype: String,
    pub feature: String,
    pub enemy: Option<String>,
    pub gold: u16,
    pub tonic: Option<String>,
    pub visited: bool,
    pub hazard: bool,
}

pub(super) const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::South,
    Direction::East,
    Direction::West,
];
/// All adjacent cells connect. Grow from the frontier, never retry occupied cells.
fn layout(size: usize, rng: &mut Stream) -> Vec<Place> {
    let mut places = vec![Place(0, 0)];
    while places.len() < size {
        let frontier: Vec<_> = places
            .iter()
            .flat_map(|p| DIRECTIONS.map(|d| p.step(d)))
            .filter(|p| !places.contains(p))
            .collect();
        places.push(frontier[rng.index(frontier.len())]);
    }
    places
}
/// Release 2 preserves the original ordered roles. Release 3 derives roles from the graph.
/// Legacy releases retain their breadth-first, all-adjacent interpretation.
/// Authored and generated coordinates share connectivity and population checks.
pub fn construct(book: &Book, spec: &Offer, places: &[Place]) -> Result<Vec<Room>, Error> {
    if book.release.version >= 3 {
        return generation::populate(book, spec, places);
    }
    if !spec.family.is_empty() {
        return populate(book, spec, places);
    }
    if !(5..=8).contains(&places.len())
        || places.len() != usize::from(spec.size)
        || places.first() != Some(&Place(0, 0))
        || places
            .iter()
            .any(|Place(x, y)| x.unsigned_abs() > 8 || y.unsigned_abs() > 8)
        || spec.threat > 3
        || book.rooms.len() < places.len()
        || book.features.is_empty()
        || book.tonics.is_empty()
    {
        return Err(Error::InvalidDefinition);
    }
    let mut queue = vec![places[0]];
    let mut seen = BTreeSet::from([places[0]]);
    let mut i = 0;
    while i < queue.len() {
        for dir in DIRECTIONS {
            let p = queue[i].step(dir);
            if places.contains(&p) && seen.insert(p) {
                queue.push(p)
            }
        }
        i += 1;
    }
    if queue.len() != places.len() {
        return Err(Error::InvalidDefinition);
    }
    let mut root = Stream::new(spec.seed);
    let (mut rooms, mut population, mut loot, mut flavor) =
        (root.fork(), root.fork(), root.fork(), root.fork());
    let mut pool: Vec<_> = book.rooms.iter().collect();
    let enemies: Vec<_> = book
        .enemies
        .iter()
        .filter(|e| book.release.inhabitants.contains(&e.id))
        .collect();
    let weight: usize = enemies.iter().map(|e| usize::from(e.weight)).sum();
    if weight == 0 || !book.enemies.iter().any(|e| e.id == book.release.boss) {
        return Err(Error::InvalidDefinition);
    }
    let mut result = Vec::new();
    let last = queue.len() - 1;
    let guards = (1 + usize::from(spec.threat)).min(last - 1);
    for (index, at) in queue.into_iter().enumerate() {
        let enemy = if index == last {
            Some(book.release.boss.clone())
        } else if index > 0 && index <= guards {
            let mut pick = population.index(weight);
            let chosen = enemies
                .iter()
                .find(|e| {
                    if pick < usize::from(e.weight) {
                        return true;
                    }
                    pick -= usize::from(e.weight);
                    false
                })
                .ok_or(Error::InvalidDefinition)?;
            Some(chosen.id.clone())
        } else {
            None
        };
        result.push(Room {
            cleared: None,
            lower: false,
            at,
            links: None,
            objects: vec![],
            clue: false,
            archetype: pool.swap_remove(rooms.index(pool.len())).id.clone(),
            feature: book.features[flavor.index(book.features.len())].id.clone(),
            enemy,
            gold: if index == 0 {
                0
            } else {
                1 + loot.index(6) as u16
            },
            tonic: (index == 1 || index == last || (index > 1 && loot.index(4) == 0))
                .then(|| book.tonics[loot.index(book.tonics.len())].id.clone()),
            visited: index == 0,
            hazard: index == last - 1 && spec.threat > 0,
        });
    }
    Ok(result)
}
pub(super) fn generate(book: &Book, spec: &Offer) -> Result<Vec<Room>, Error> {
    let mut rng = Stream::new(spec.seed ^ 0x834b2a39);
    if !spec.family.is_empty() {
        let places = if book.release.version >= 3 {
            generation::grow(usize::from(spec.size), &mut rng)?
        } else {
            graph(usize::from(spec.size), &mut rng)?
        };
        return construct(book, spec, &places);
    }
    let places = layout(usize::from(spec.size), &mut rng);
    construct(book, spec, &places)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Barrier {
    Open,
    Locked,
    Hidden,
    Secret,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    pub dir: Direction,
    pub barrier: Barrier,
}

impl Expedition {
    pub fn passages(&self, index: usize) -> Vec<Passage> {
        let Some(room) = self.rooms.get(index) else {
            return vec![];
        };
        room.links.clone().unwrap_or_else(|| {
            DIRECTIONS
                .into_iter()
                .filter(|d| self.rooms.iter().any(|r| r.at == room.at.step(*d)))
                .map(|dir| Passage {
                    dir,
                    barrier: Barrier::Open,
                })
                .collect()
        })
    }
    pub fn can_walk(&self, dir: Direction) -> bool {
        self.passages(self.position)
            .iter()
            .any(|p| p.dir == dir && matches!(p.barrier, Barrier::Open | Barrier::Secret))
    }
    pub(super) fn reveal(&mut self, barrier: Barrier) -> Result<(), Error> {
        let here = self.rooms[self.position].at;
        let dir = self
            .passages(self.position)
            .into_iter()
            .find(|p| p.barrier == barrier)
            .ok_or(Error::Unavailable)?
            .dir;
        let there = here.step(dir);
        for (a, b) in [(here, there), (there, here)] {
            let link = self
                .rooms
                .iter_mut()
                .find(|r| r.at == a)
                .and_then(|r| r.links.as_mut())
                .and_then(|links| {
                    links
                        .iter_mut()
                        .find(|p| a.step(p.dir) == b && p.barrier == barrier)
                })
                .ok_or(Error::InvalidDefinition)?;
            link.barrier = if barrier == Barrier::Hidden {
                Barrier::Secret
            } else {
                Barrier::Open
            };
        }
        Ok(())
    }
}

// Reserve two leaves before frontier growth. The core can always expand
// inside a 9 by 7 grid. Limit the entrance to a guard and a hidden branch.
fn graph(n: usize, rng: &mut Stream) -> Result<Vec<Place>, Error> {
    if !(5..=22).contains(&n) {
        return Err(Error::InvalidDefinition);
    }
    let start = Place(0, 0);
    let guard = start.step(DIRECTIONS[rng.index(4)]);
    let side: Vec<_> = DIRECTIONS
        .map(|d| start.step(d))
        .into_iter()
        .filter(|p| *p != guard)
        .collect();
    let secret = side[rng.index(3)];
    let side: Vec<_> = DIRECTIONS
        .map(|d| guard.step(d))
        .into_iter()
        .filter(|p| *p != start)
        .collect();
    let vault = side[rng.index(3)];
    let mut core = vec![start, guard];
    while core.len() < n - 2 {
        let frontier: Vec<_> = core[1..]
            .iter()
            .flat_map(|p| DIRECTIONS.map(|d| p.step(d)))
            .filter(|p| {
                p.0.abs() <= 4 && p.1.abs() <= 3 && !core.contains(p) && *p != secret && *p != vault
            })
            .collect();
        if frontier.is_empty() {
            return Err(Error::InvalidDefinition);
        }
        let mut pick = frontier[rng.index(frontier.len())];
        if core.len() == n - 3 {
            // Prefer a distant frontier for the lair, with seeded tie breaking.
            let distance = |p: Place| p.0.abs() + p.1.abs();
            for &candidate in &frontier {
                if distance(candidate) > distance(pick) {
                    pick = candidate
                }
            }
        }
        core.push(pick);
    }
    let boss = core.pop().ok_or(Error::InvalidDefinition)?;
    core.extend([secret, vault, boss]);
    Ok(core)
}

fn connect(places: &[Place], rng: &mut Stream) -> Result<Vec<Vec<Passage>>, Error> {
    let n = places.len();
    if !(5..=22).contains(&n)
        || places[0] != Place(0, 0)
        || places.iter().enumerate().any(|(i, p)| {
            p.0.unsigned_abs() > 4 || p.1.unsigned_abs() > 3 || places[..i].contains(p)
        })
    {
        return Err(Error::InvalidDefinition);
    }
    let mut links = vec![vec![]; n];
    // Every ordinary room has an open predecessor. Neither optional
    // leaf can be a predecessor, so locks and failed rolls cannot cut the route.
    for i in 1..n {
        let (parents, barrier) = if i == n - 3 {
            (0..1, Barrier::Hidden)
        } else if i == n - 2 {
            (1..2, Barrier::Locked)
        } else if i == 1 {
            (0..1, Barrier::Open)
        } else {
            (1..i.min(n - 3), Barrier::Open)
        };
        let mut adjacent: Vec<_> = parents
            .filter(|&j| DIRECTIONS.iter().any(|&d| places[j].step(d) == places[i]))
            .collect();
        if adjacent.is_empty() {
            return Err(Error::InvalidDefinition);
        }
        let first = rng.index(adjacent.len());
        adjacent.swap(0, first);
        for (k, j) in adjacent.into_iter().enumerate() {
            if k > 0 && rng.index(3) != 0 {
                continue;
            }
            for (a, b) in [(i, j), (j, i)] {
                let dir = DIRECTIONS
                    .into_iter()
                    .find(|&d| places[a].step(d) == places[b])
                    .ok_or(Error::InvalidDefinition)?;
                links[a].push(Passage { dir, barrier });
            }
        }
    }
    Ok(links)
}

fn populate(book: &Book, spec: &Offer, places: &[Place]) -> Result<Vec<Room>, Error> {
    use Kind::*;
    let f = spec.definition(book).ok_or(Error::InvalidDefinition)?;
    let n = places.len();
    if n != usize::from(spec.size)
        || spec.threat > 3
        || !f.names.contains(&spec.name)
        || book.tonics.is_empty()
    {
        return Err(Error::InvalidDefinition);
    }
    let mut root = Stream::new(spec.seed);
    let links = connect(places, &mut root.fork())?;
    let (mut flavor, mut enemies, mut loot) = (root.fork(), root.fork(), root.fork());
    let templates: Vec<_> = f
        .rooms
        .iter()
        .filter(|r| r.id != f.entry && r.id != f.lair)
        .collect();
    let mut pool = templates.clone();
    let inhabitants: Vec<_> = book
        .enemies
        .iter()
        .filter(|e| f.inhabitants.contains(&e.id))
        .collect();
    let weight: usize = inhabitants.iter().map(|e| usize::from(e.weight)).sum();
    if weight == 0 || !book.enemies.iter().any(|e| e.id == f.boss) || templates.is_empty() {
        return Err(Error::InvalidDefinition);
    }
    let guards = (1 + usize::from(spec.threat) + (n - 5) / 8).min(n - 4);
    let mut rooms = Vec::new();
    for (i, links) in links.into_iter().enumerate() {
        let boss = i == n - 1;
        let secret = i == n - 3;
        let vault = i == n - 2;
        let archetype = if i == 0 {
            f.entry.clone()
        } else if boss {
            f.lair.clone()
        } else {
            if pool.is_empty() {
                pool.clone_from(&templates)
            }
            pool.swap_remove(flavor.index(pool.len())).id.clone()
        };
        let enemy = if boss {
            Some(f.boss.clone())
        } else if i > 0 && i <= guards {
            let mut pick = enemies.index(weight);
            Some(
                inhabitants
                    .iter()
                    .find(|e| {
                        let w = usize::from(e.weight);
                        if pick < w {
                            return true;
                        }
                        pick -= w;
                        false
                    })
                    .ok_or(Error::InvalidDefinition)?
                    .id
                    .clone(),
            )
        } else {
            None
        };
        let mut objects = vec![];
        let mut add = |kind, locked, trap, random: &mut Stream| -> Result<(), Error> {
            let pool: Vec<_> = f
                .objects
                .iter()
                .filter(|o| o.kind == kind && !objects.iter().any(|v: &Object| v.id == o.id))
                .collect();
            let Some(def) = pool.get(random.index(pool.len())) else {
                return Err(Error::InvalidDefinition);
            };
            let hazard = if trap {
                Some(
                    f.hazards
                        .get(random.index(f.hazards.len()))
                        .ok_or(Error::InvalidDefinition)?
                        .clone(),
                )
            } else {
                None
            };
            objects.push(Object {
                id: def.id.clone(),
                locked,
                hazard,
                key: secret.then_some(Key::Iron),
                ..Default::default()
            });
            Ok(())
        };
        if i == 0 {
            add(BookPage, false, false, &mut flavor)?;
            add(Lever, false, false, &mut flavor)?
        } else if i == 1 {
            add(Gate, true, false, &mut flavor)?;
            add(Chest, true, true, &mut flavor)?
        } else if vault || secret {
            add(Chest, false, !secret, &mut flavor)?;
            if vault && f.objects.iter().filter(|o| o.kind == Chest).count() > 1 {
                add(Chest, false, false, &mut flavor)?
            }
        } else if !boss {
            let kind = [Clue, Rubble, Shrine, Chest][flavor.index(4)];
            add(kind, false, kind == Chest || kind == Rubble, &mut flavor)?
        }
        rooms.push(Room {
            cleared: None,
            lower: false,
            at: places[i],
            archetype,
            feature: String::new(),
            links: Some(links),
            objects,
            clue: false,
            enemy,
            gold: if i == 0 || (!boss && i > guards && !secret) {
                0
            } else {
                1 + loot.index(5) as u16
            },
            tonic: (i == 1 || boss || secret)
                .then(|| book.tonics[loot.index(book.tonics.len())].id.clone()),
            visited: i == 0,
            hazard: false,
        });
    }
    Ok(rooms)
}
