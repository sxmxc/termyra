use super::*;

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
    pub enemy: Option<String>,
    pub gold: u16,
    pub tonic: Option<String>,
    pub visited: bool,
}

pub(super) const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::South,
    Direction::East,
    Direction::West,
];
pub fn construct(book: &Book, spec: &Offer, places: &[Place]) -> Result<Vec<Room>, Error> {
    generation::populate(book, spec, places)
}
pub(super) fn generate(book: &Book, spec: &Offer) -> Result<Vec<Room>, Error> {
    let mut rng = Stream::new(spec.seed ^ 0x834b2a39);
    construct(
        book,
        spec,
        &generation::grow(usize::from(spec.size), &mut rng)?,
    )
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
        room.links.clone().unwrap_or_default()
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
