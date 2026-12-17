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
    pub at: Place,
    pub archetype: String,
    pub feature: String,
    pub enemy: Option<String>,
    pub gold: u16,
    pub tonic: Option<String>,
    pub visited: bool,
    pub hazard: bool,
}

const DIRECTIONS: [Direction; 4] = [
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
/// Breadth-first order places the boss at maximum distance from the entrance.
/// Authored and generated coordinates share connectivity and population checks.
pub fn construct(book: &Book, spec: &Offer, places: &[Place]) -> Result<Vec<Room>, Error> {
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
            at,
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
    let places = layout(usize::from(spec.size), &mut rng);
    construct(book, spec, &places)
}
