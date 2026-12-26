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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unfinished: Vec<ConditionalText>,
    #[serde(default)]
    pub requires: Requirements,
    #[serde(default)]
    pub when: Requirements,
    pub level: u8,
    pub threat: u8,
    pub bounty: u16,
    #[serde(default)]
    pub bonus_xp: u16,
    /// One applicable ending is committed only on successful extraction.
    #[serde(default)]
    pub endings: Vec<AdventureEnding>,
    /// Accept this quest on departure, retaining it through withdrawal.
    pub assignment: Option<u32>,
    #[serde(default)]
    pub return_lines: Vec<ConditionalText>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub descriptions: Vec<ConditionalText>,
    #[serde(default)]
    pub access: Requirements,
    #[serde(default)]
    pub work: Vec<FieldAction>,
    #[serde(default)]
    pub gold: u16,
    pub enemy: Option<String>,
    /// Remember victory on later departures from this site.
    pub victory: Option<String>,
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
pub enum Destination {
    Generated(Offer),
    Authored {
        id: u32,
        seed: u64,
        level: u8,
        threat: u8,
        bounty: u16,
    },
}
impl Destination {
    pub fn generated(&self) -> Option<&Offer> {
        if let Self::Generated(c) = self {
            Some(c)
        } else {
            None
        }
    }
    pub fn adventure<'a>(&self, b: &'a Book) -> Option<&'a Adventure> {
        let Self::Authored { id, .. } = self else {
            return None;
        };
        b.adventures.iter().find(|a| a.id == *id)
    }
    pub fn seed(&self) -> u64 {
        match self {
            Self::Generated(c) => c.seed,
            Self::Authored { seed, .. } => *seed,
        }
    }
    pub fn level(&self) -> u8 {
        match self {
            Self::Generated(c) => c.level,
            Self::Authored { level, .. } => *level,
        }
    }
    pub fn threat(&self) -> u8 {
        match self {
            Self::Generated(c) => c.threat,
            Self::Authored { threat, .. } => *threat,
        }
    }
    pub fn bounty(&self) -> u16 {
        match self {
            Self::Generated(c) => c.quest.as_ref().map_or(0, |q| q.bounty),
            Self::Authored { bounty, .. } => *bounty,
        }
    }
    pub fn name<'a>(&'a self, b: &'a Book) -> Option<&'a str> {
        match self {
            Self::Generated(c) => Some(&c.name),
            Self::Authored { .. } => Some(&self.adventure(b)?.name),
        }
    }
    pub fn definition<'a>(&self, b: &'a Book) -> Option<&'a Family> {
        match self {
            Self::Generated(c) => c.definition(b),
            Self::Authored { .. } => self
                .adventure(b)?
                .features
                .as_ref()
                .and_then(|id| b.families.iter().find(|f| &f.id == id)),
        }
    }
    pub fn boss<'a>(&self, b: &'a Book) -> Option<&'a str> {
        self.generated()?.boss(b)
    }
    pub fn room<'a>(&self, b: &'a Book, key: &str) -> Option<(&'a str, &'a str)> {
        match self {
            Self::Generated(c) => c
                .definition(b)?
                .rooms
                .iter()
                .find(|r| r.id == key)
                .map(|r| (r.name.as_str(), r.description.as_str())),
            Self::Authored { .. } => self
                .adventure(b)?
                .rooms
                .iter()
                .find(|r| r.id == key)
                .map(|r| (r.name.as_str(), r.description.as_str())),
        }
    }
    pub(super) fn construct(&self, b: &Book) -> Result<Vec<RoomPlan>, Error> {
        match self {
            Self::Generated(c) => layout::generate(b, c),
            Self::Authored { seed, .. } => {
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
    /// On a later departure, durable outcomes may already satisfy every
    /// requirement even though the destination still needs to be reached.
    pub fn remaining(&self, g: &Game) -> Option<String> {
        if self.requires.unconditional() || !self.requires.allows(g) {
            return None;
        }
        let destination = self.rooms.iter().find(|r| r.id == self.destination)?;
        Some(format!(
            "Decision recorded. Reach {} and secure the area to finish.",
            destination.name
        ))
    }
    pub fn available(&self, g: &Game, book: &Book) -> bool {
        !g.story.finished.contains(&self.id)
            && self.when.allows(g)
            && self
                .assignment
                .is_none_or(|id| match g.story.quests.get(&id) {
                    Some(result) => result.is_none(),
                    None => {
                        book.quests.iter().any(|q| q.id == id && q.when.allows(g))
                            && book.chapter(id).is_none_or(|(c, _)| c.when.allows(g))
                    }
                })
    }
    pub(super) fn mission(&self, seed: u64) -> Destination {
        Destination::Authored {
            id: self.id,
            seed,
            level: self.level,
            threat: self.threat,
            bounty: self.bounty,
        }
    }
    pub fn construct(&self, b: &Book) -> Result<Vec<RoomPlan>, Error> {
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
                || chamber.objects.len() + chamber.entities.len() + chamber.work.len() > 8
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
                        .is_some_and(|h| !f.exploration.traps.iter().any(|v| v.id == *h))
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
            rooms.push(RoomPlan {
                enemy: chamber.enemy.clone(),
                links: Some(vec![]),
                room: Room {
                    at: chamber.at,
                    archetype: chamber.id.clone(),
                    objects,

                    visited: entry,

                    lower: false,
                    clue: false,
                    gold: chamber.gold,
                    tonic: None,
                },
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

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdventureEnding {
    pub quest: u32,
    pub outcome: u32,
    pub when: Requirements,
    pub text: String,
}

/// Persistent work at a specific placement. Eligibility is rechecked on the
/// command candidate. Slots follow the ordinary objects in the current room.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldAction {
    pub check: Option<FieldCheck>,
    pub id: String,
    pub name: String,
    pub hint: String,
    pub verb: Verb,
    pub result: String,
    #[serde(default)]
    pub cost: u16,
    #[serde(default)]
    pub reward: u8,
    #[serde(default)]
    pub when: Requirements,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldCheck {
    pub skill: String,
    pub dc: i16,
    pub failed: String,
    pub failure: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionalText {
    pub when: Requirements,
    pub text: String,
}

impl ConditionalText {
    /// First matching passage wins. Reading never consumes a fact.
    pub fn select<'a>(options: &'a [Self], game: &Game) -> Option<&'a str> {
        options
            .iter()
            .find(|v| v.when.allows(game))
            .map(|v| v.text.as_str())
    }
}

impl Game {
    /// Reconstruct the three arrival passages from durable facts, including on reconnect.
    pub fn homecoming(&self, b: &Book) -> Option<[String; 3]> {
        if !self.story.opening {
            return None;
        }
        let a = b
            .adventures
            .iter()
            .find(|a| !a.return_lines.is_empty() && self.story.finished.contains(&a.id))?;
        let ending = a
            .endings
            .iter()
            .find(|e| self.story.quests.get(&e.quest) == Some(&Some(e.outcome)))?;
        let mut lines = a.return_lines.iter().filter(|line| line.when.allows(self));
        let home = lines.next_back()?.text.clone();
        let news = lines.map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
        Some([ending.text.clone(), news, home])
    }

    pub fn field_actions<'a, 'b: 'a>(
        &'a self,
        b: &'b Book,
    ) -> impl Iterator<Item = &'b FieldAction> + 'a {
        let chamber = match &self.context {
            Context::Dungeon(r) => r
                .spec
                .adventure(b)
                .and_then(|a| a.rooms.iter().find(|c| c.at == r.rooms[r.position].at)),
            _ => None,
        };
        chamber
            .into_iter()
            .flat_map(|c| &c.work)
            .filter(|w| w.when.allows(self))
    }

    pub fn accessible(&self, b: &Book, to: Place) -> bool {
        let Context::Dungeon(r) = &self.context else {
            return false;
        };
        r.spec
            .adventure(b)
            .is_none_or(|a| a.rooms.iter().any(|c| c.at == to && c.access.allows(self)))
    }

    pub fn can_enter(&self, b: &Book, dir: Direction) -> bool {
        let Context::Dungeon(r) = &self.context else {
            return false;
        };
        r.can_walk(dir) && self.accessible(b, r.rooms[r.position].at.step(dir))
    }
}

impl FieldAction {
    pub fn observation(&self, story: &dialogue::Knowledge) -> (&str, bool) {
        if story.decisions.contains(&self.id) {
            return (&self.result, true);
        }
        if let Some(c) = &self.check
            && story.decisions.contains(&c.failed)
        {
            return (&c.failure, true);
        }
        (&self.hint, false)
    }

    pub(super) fn perform(
        &self,
        story: &mut dialogue::Knowledge,
        gold: &mut u64,
        verb: Verb,
        mut out: Outcome,
    ) -> Result<Outcome, Error> {
        let (description, spent) = self.observation(story);
        if verb == Verb::Examine {
            out.text = description.to_owned();
        } else if verb != self.verb || spent {
            return Err(Error::Unavailable);
        } else if let Some(c) = &self.check
            && out
                .check
                .as_ref()
                .is_some_and(|(_, _, r)| r.kept + r.bonus < r.target)
        {
            story.decisions.insert(c.failed.clone());
            out.text = c.failure.clone();
        } else {
            *gold = gold
                .checked_sub(u64::from(self.cost))
                .ok_or(Error::Unavailable)?
                .checked_add(u64::from(self.reward))
                .ok_or(Error::Limit)?;
            story.decisions.insert(self.id.clone());
            out.gold = self.reward;
            out.text = self.result.clone();
        }
        Ok(out)
    }
}
