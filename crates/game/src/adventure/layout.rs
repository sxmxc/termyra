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

    pub at: Place,

    #[serde(default)]
    pub objects: Vec<Object>,
    #[serde(default)]
    pub clue: bool,
    pub archetype: String,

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
pub fn construct(book: &Book, spec: &Offer, places: &[Place]) -> Result<Vec<RoomPlan>, Error> {
    generation::populate(book.region(spec)?, spec, places, spec.seed)
}
pub(super) fn generate(book: &Book, spec: &Offer) -> Result<Vec<RoomPlan>, Error> {
    visit(book, spec, spec.seed)
}

/// A posting pins its terms and targets. A subsequent visit can have a
/// different map without drawing new terms or changing the board.
pub(super) fn visit(book: &Book, spec: &Offer, seed: u64) -> Result<Vec<RoomPlan>, Error> {
    plan(book.region(spec)?, spec, seed)
}
fn plan(book: Region<'_>, spec: &Offer, seed: u64) -> Result<Vec<RoomPlan>, Error> {
    let mut rng = Stream::new(seed ^ 0x834b2a39);
    generation::populate(
        book,
        spec,
        &generation::grow(usize::from(spec.size), &mut rng)?,
        seed,
    )
}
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

/// Construction only. Commit consumes both directed descriptions of an edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomPlan {
    pub room: Room,
    pub links: Option<Vec<Passage>>,
    pub enemy: Option<String>,
}
impl std::ops::Deref for RoomPlan {
    type Target = Room;
    fn deref(&self) -> &Room {
        &self.room
    }
}
impl std::ops::DerefMut for RoomPlan {
    fn deref_mut(&mut self) -> &mut Room {
        &mut self.room
    }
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

pub fn connections(plan: &[RoomPlan], family: Option<&Family>) -> Result<Vec<Connection>, Error> {
    let mut paths = vec![];
    for (i, r) in plan.iter().enumerate() {
        for p in r.links.iter().flatten() {
            let j = plan
                .iter()
                .position(|z| z.at == r.at.step(p.dir))
                .ok_or(Error::InvalidDefinition)?;
            if !plan[j]
                .links
                .iter()
                .flatten()
                .any(|q| plan[j].at.step(q.dir) == r.at && q.barrier == p.barrier)
            {
                return Err(Error::InvalidDefinition);
            }
            if i >= j {
                continue;
            }
            let visible = ![i, j].iter().any(|&k| {
                family.is_some_and(|f| {
                    f.rooms
                        .iter()
                        .any(|t| t.id == plan[k].archetype && t.obscured)
                })
            });
            paths.push(Connection {
                ends: [i, j],
                barrier: p.barrier,
                visible,
                audible: true,
            });
        }
    }
    Ok(paths)
}

impl Expedition {
    pub fn passages(&self, index: usize) -> Vec<Passage> {
        self.paths
            .iter()
            .filter_map(|p| {
                let j = p.other(index)?;
                let at = self.rooms.get(index)?.at;
                let to = self.rooms.get(j)?.at;
                Some(Passage {
                    dir: DIRECTIONS.into_iter().find(|&d| at.step(d) == to)?,
                    barrier: p.barrier,
                })
            })
            .collect()
    }
    pub fn neighbors(&self, index: usize) -> Vec<usize> {
        self.paths
            .iter()
            .filter(|p| p.open())
            .filter_map(|p| p.other(index))
            .collect()
    }
    pub fn can_walk(&self, dir: Direction) -> bool {
        self.passages(self.position)
            .iter()
            .any(|p| p.dir == dir && p.barrier.passable())
    }
    pub(super) fn reveal(&mut self, slot: usize, barrier: Barrier) -> Result<(), Error> {
        let to = self.rooms[self.position].objects[slot]
            .passage_to
            .ok_or(Error::Unavailable)?;
        let p = self
            .paths
            .iter_mut()
            .find(|p| p.other(self.position) == Some(to) && p.barrier == barrier)
            .ok_or(Error::Unavailable)?;
        p.barrier = match barrier {
            Barrier::Hidden => Barrier::Secret,
            Barrier::Open => Barrier::Closed,
            Barrier::Locked | Barrier::Closed => Barrier::Open,
            Barrier::Secret => return Err(Error::Unavailable),
        };
        Ok(())
    }
}

/// Borrow one environment and its placement tables. Omit combat data for
/// uninhabited environments. All IDs refer to definitions in these slices.
#[derive(Clone, Copy)]
pub struct Region<'a> {
    pub family: &'a Family,
    pub sites: &'a [Site],
    pub entities: &'a [Entity],
    pub tonics: &'a [Tonic],
    pub forces: Option<Forces<'a>>,
}

impl Book {
    pub fn region(&self, spec: &Offer) -> Result<Region<'_>, Error> {
        Ok(Region {
            family: spec.definition(self).ok_or(Error::InvalidDefinition)?,
            sites: &self.sites,
            entities: &self.entities,
            tonics: &self.tonics,
            forces: Some(self.forces()),
        })
    }
}

impl<'a> Region<'a> {
    pub(super) fn entity(&self, id: &str) -> Option<&'a Entity> {
        self.entities.iter().find(|d| d.id == id)
    }

    /// Generate a solo visit from validated definitions, including geography,
    /// site relationships, encounter rosters and the continuation streams.
    pub fn generate(self, seed: u64, size: u8, level: u8, threat: u8) -> Result<Expedition, Error> {
        let f = self.family;
        if f.names.is_empty() || threat > 5 || !f.rooms.iter().any(|r| r.id == f.entry) {
            return Err(Error::InvalidDefinition);
        }
        let mut spec = Offer {
            seed,
            size,
            level,
            threat,
            family: f.id.clone(),
            name: f.names[Stream::new(seed ^ 0xf022).index(f.names.len())].clone(),
            quest: None,
            sites: vec![],
            inhabitants: vec![],
        };
        if !f.inhabitants.is_empty() {
            let forces = self.forces.ok_or(Error::InvalidDefinition)?;
            if f.inhabitants.iter().any(|id| {
                !forces
                    .enemies
                    .iter()
                    .any(|e| &e.id == id && e.weight > 0 && e.valid_formation())
            }) {
                return Err(Error::InvalidDefinition);
            }
            spec.draw_inhabitants(f, forces, &mut Stream::new(seed ^ 0xe14c));
        }
        spec.populate_sites(self.sites);
        let rooms = plan(self, &spec, seed)?;
        Expedition::start(
            Destination::Generated(spec),
            rooms,
            Some(f),
            self.forces,
            100,
            0,
            &[],
        )
    }
}

impl Expedition {
    /// Move through an open passage and apply passive perception on first entry.
    /// Returns whether the room was visited. Hosts own turn and encounter policy.
    pub fn walk(
        &mut self,
        dir: Direction,
        perception: i16,
        family: Option<&Family>,
    ) -> Result<bool, Error> {
        if self.encounter.is_some() {
            return Err(Error::Unavailable);
        }
        if !self.can_walk(dir) {
            return Err(Error::Unavailable);
        }
        let at = self
            .rooms
            .get(self.position)
            .ok_or(Error::InvalidDefinition)?
            .at
            .step(dir);

        let position = self
            .rooms
            .iter()
            .position(|r| r.at == at)
            .ok_or(Error::Unavailable)?;

        self.position = position;
        if !self.trail.contains(&position) {
            self.trail.push(position)
        }

        let room = &mut self.rooms[position];
        let revisit = room.visited;
        if !revisit {
            room.observe(perception, family);
        }
        room.visited = true;
        Ok(revisit)
    }
}
