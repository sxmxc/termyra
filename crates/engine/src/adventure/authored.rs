//! Only construction and source-specific terms vary. Movement, encounters,
//! possession custody, recovery and settlement operate on the same Expedition.
use super::*;
use std::collections::BTreeSet;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adventure {
    #[serde(default)]
    pub discoveries: Vec<Discovery>,
    pub id: u32,
    pub name: String,
    pub description: String,
    pub objective: String,
    #[serde(default)]
    pub requires: Requirements,
    #[serde(default)]
    pub when: Requirements,
    pub level: u8,
    pub threat: u8,
    pub bounty: u16,
    pub destination: String,
    pub rooms: Vec<Chamber>,
    pub connections: Vec<[String; 2]>,
    pub features: Option<String>,
    pub completed: Option<String>,
    pub returned: Option<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chamber {
    pub id: String,
    pub name: String,
    pub description: String,
    pub at: Place,
    #[serde(default)]
    pub gold: u16,
    pub enemy: Option<String>,
    pub item: Option<String>,
    pub unique: Option<u32>,
    pub recovered: Option<u32>,
    #[serde(default)]
    pub entities: Vec<String>,
    #[serde(default)]
    pub people: Vec<u32>,
    #[serde(default)]
    pub objects: Vec<FeaturePlacement>,
    pub discovery: Option<u32>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeaturePlacement {
    pub feature: String,
    pub hazard: Option<String>,
    #[serde(default)]
    pub gold: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "source", deny_unknown_fields)]
pub enum Mission {
    Contract(Offer),
    Story {
        id: u32,
        seed: u64,
        level: u8,
        threat: u8,
        bounty: u16,
    },
}
impl Mission {
    pub fn contract(&self) -> Option<&Offer> {
        if let Self::Contract(c) = self {
            Some(c)
        } else {
            None
        }
    }
    pub fn adventure<'a>(&self, b: &'a Book) -> Option<&'a Adventure> {
        let Self::Story { id, .. } = self else {
            return None;
        };
        b.adventures.iter().find(|a| a.id == *id)
    }
    pub fn seed(&self) -> u64 {
        match self {
            Self::Contract(c) => c.seed,
            Self::Story { seed, .. } => *seed,
        }
    }
    pub fn level(&self) -> u8 {
        match self {
            Self::Contract(c) => c.level,
            Self::Story { level, .. } => *level,
        }
    }
    pub fn threat(&self) -> u8 {
        match self {
            Self::Contract(c) => c.threat,
            Self::Story { threat, .. } => *threat,
        }
    }
    pub fn bounty(&self) -> u16 {
        match self {
            Self::Contract(c) => c.bounty,
            Self::Story { bounty, .. } => *bounty,
        }
    }
    pub fn name<'a>(&'a self, b: &'a Book) -> Option<&'a str> {
        match self {
            Self::Contract(c) => Some(&c.name),
            Self::Story { .. } => Some(&self.adventure(b)?.name),
        }
    }
    pub fn definition<'a>(&self, b: &'a Book) -> Option<&'a Family> {
        match self {
            Self::Contract(c) => c.definition(b),
            Self::Story { .. } => self
                .adventure(b)?
                .features
                .as_ref()
                .and_then(|id| b.families.iter().find(|f| &f.id == id)),
        }
    }
    pub fn boss<'a>(&self, b: &'a Book) -> Option<&'a str> {
        self.contract()?.boss(b)
    }
    pub fn room<'a>(&self, b: &'a Book, key: &str) -> Option<(&'a str, &'a str)> {
        match self {
            Self::Contract(c) => c
                .definition(b)?
                .rooms
                .iter()
                .find(|r| r.id == key)
                .map(|r| (r.name.as_str(), r.description.as_str())),
            Self::Story { .. } => self
                .adventure(b)?
                .rooms
                .iter()
                .find(|r| r.id == key)
                .map(|r| (r.name.as_str(), r.description.as_str())),
        }
    }
    pub(super) fn construct(&self, b: &Book) -> Result<Vec<Room>, Error> {
        match self {
            Self::Contract(c) => layout::generate(b, c),
            Self::Story { seed, .. } => {
                let a = self.adventure(b).ok_or(Error::InvalidDefinition)?;
                if a.mission(*seed) != *self {
                    return Err(Error::InvalidDefinition);
                }
                a.construct(b)
            }
        }
    }
}
impl Adventure {
    pub fn available(&self, g: &Game) -> bool {
        !g.story.finished.contains(&self.id) && self.when.allows(g)
    }
    pub(super) fn mission(&self, seed: u64) -> Mission {
        Mission::Story {
            id: self.id,
            seed,
            level: self.level,
            threat: self.threat,
            bounty: self.bounty,
        }
    }
    pub fn construct(&self, b: &Book) -> Result<Vec<Room>, Error> {
        let invalid = Error::InvalidDefinition;
        if !(2..=22).contains(&self.rooms.len()) || self.connections.len() > 44 {
            return Err(invalid);
        }
        let mut rooms = Vec::new();
        let mut coords = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut keys = BTreeSet::new();
        let family = self.mission(0).definition(b);
        if self.features.is_some() && family.is_none() {
            return Err(invalid);
        }
        for chamber in &self.rooms {
            let entry = chamber.at == Place(0, 0);
            if !coords.insert(chamber.at)
                || !ids.insert(&chamber.id)
                || chamber.at.0.unsigned_abs() > 21
                || chamber.at.1.unsigned_abs() > 21
                || entry && (chamber.enemy.is_some() || chamber.id == self.destination)
                || chamber
                    .enemy
                    .as_ref()
                    .is_some_and(|k| !b.enemies.iter().any(|e| e.id == *k))
                || chamber.item.as_ref().is_some_and(|k| b.good(k).is_err())
                || chamber.objects.len() + chamber.entities.len() > 8
            {
                return Err(invalid);
            }
            let mut objects = vec![];
            for entity in &chamber.entities {
                let d = b.entity(entity).ok_or(Error::InvalidDefinition)?;
                if d.observation
                    .iter()
                    .chain(&d.dialogue)
                    .chain(&d.after)
                    .chain(&d.reply)
                    .any(|t| t.contains("{subject}"))
                    || d.investigate.is_some()
                    || !d.accounts.is_empty()
                    || !keys.insert(entity)
                {
                    return Err(invalid);
                }
                let mut state = State::new(d);
                state.helped = d.calm.as_ref().map(|_| false);
                state.key = entity.clone();
                objects.push(Object {
                    id: entity.clone(),
                    state: Some(state),
                    ..Default::default()
                });
            }
            for placement in &chamber.objects {
                let f = family.ok_or(Error::InvalidDefinition)?;
                if !keys.insert(&placement.feature)
                    || !f.objects.iter().any(|o| {
                        o.id == placement.feature
                            && matches!(
                                o.kind,
                                Kind::Chest | Kind::Rubble | Kind::Shrine | Kind::Clue
                            )
                    })
                    || placement
                        .hazard
                        .as_ref()
                        .is_some_and(|h| !f.exploration.traps.iter().any(|v| v.name == *h))
                {
                    return Err(invalid);
                }
                objects.push(Object {
                    id: placement.feature.clone(),
                    reward: placement.gold,
                    hazard: placement.hazard.clone(),
                    ..Default::default()
                });
            }
            rooms.push(Room {
                at: chamber.at,
                archetype: chamber.id.clone(),
                objects,
                links: Some(vec![]),
                visited: entry,
                enemy: chamber.enemy.clone(),
                cleared: None,
                lower: false,
                clue: false,
                gold: chamber.gold,
                tonic: None,
            });
        }
        if !ids.contains(&self.destination) {
            return Err(invalid);
        }
        rooms.sort_by_key(|r| (r.at != Place(0, 0), r.at));
        if rooms[0].at != Place(0, 0) {
            return Err(invalid);
        }
        for [a, z] in &self.connections {
            for (from, to) in [(a, z), (z, a)] {
                let dest = rooms
                    .iter()
                    .find(|r| r.archetype == *to)
                    .ok_or(Error::InvalidDefinition)?
                    .at;
                let room = rooms
                    .iter_mut()
                    .find(|r| r.archetype == *from)
                    .ok_or(Error::InvalidDefinition)?;
                let dir = layout::DIRECTIONS
                    .into_iter()
                    .find(|&d| room.at.step(d) == dest)
                    .ok_or(Error::InvalidDefinition)?;
                let links = room.links.as_mut().ok_or(Error::InvalidDefinition)?;
                if links.iter().any(|l| l.dir == dir) {
                    return Err(invalid);
                }
                links.push(Passage {
                    dir,
                    barrier: Barrier::Open,
                });
            }
        }
        let mut reached = BTreeSet::from([Place(0, 0)]);
        for _ in 0..rooms.len() {
            for r in &rooms {
                if reached.contains(&r.at) {
                    for l in r.links.iter().flatten() {
                        reached.insert(r.at.step(l.dir));
                    }
                }
            }
        }
        if reached.len() != rooms.len() {
            return Err(invalid);
        }
        Ok(rooms)
    }
}
