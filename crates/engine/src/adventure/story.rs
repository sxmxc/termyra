//! Private knowledge is independent of expedition receipts. Only explicit
//! choices traverse edges. Opening a greeting never runs an effect.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Stories {
    pub adventures: Vec<Adventure>,
    pub people: Vec<Person>,
    pub nodes: Vec<Node>,
    pub campaigns: Vec<Campaign>,
    pub quests: Vec<Quest>,
    pub discoveries: Vec<Discovery>,
    pub decisions: Vec<u32>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    pub id: u32,
    pub name: String,
    pub title: Option<String>,
    pub introduction: Option<String>,
    pub description: String,
    #[serde(default)]
    pub when: Requirements,
    /// The same person can also be present at an existing world entity.
    pub entity: Option<String>,
    #[serde(default)]
    pub tavern: bool,
    pub greetings: Vec<Greeting>,
    #[serde(default)]
    pub topics: Vec<Response>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Greeting {
    #[serde(default)]
    pub when: Requirements,
    pub next: u32,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: u32,
    pub person: u32,
    pub text: String,
    pub narration: Option<String>,
    #[serde(default)]
    pub variants: Vec<Line>,
    #[serde(default)]
    pub responses: Vec<Response>,
    #[serde(default)]
    pub end: bool,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub when: Requirements,
    pub text: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    pub id: u32,
    pub label: String,
    #[serde(default)]
    pub when: Requirements,
    pub next: u32,
    pub check: Option<Test>,
    #[serde(default)]
    pub effects: Vec<Effect>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Test {
    pub skill: String,
    pub dc: i16,
    pub failure: u32,
    #[serde(default)]
    pub assist: bool,
}
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Requirements {
    pub all: Vec<Fact>,
    pub any: Vec<Fact>,
    pub none: Vec<Fact>,
}
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fact {
    Completed(u32),
    Met(u32),
    Discovered(u32),
    Decided(u32),
    Active(u32),
    Outcome(u32, u32),
    Class(String),
    Race(String),
    Background(String),
    Trait(String),
    Path(String),
    Level(u8),
    Trained(String),
    Item(String),
    CompanionClass(String),
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Discover(u32),
    Decide(u32),
    Accept(u32),
    Finish(u32, u32),
    Gold(u16),
    Xp(u16),
    Give(String),
    Take(String),
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    pub id: u32,
    pub title: String,
    #[serde(default)]
    pub when: Requirements,
    pub chapters: Vec<Chapter>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chapter {
    pub id: u32,
    pub title: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quest {
    pub id: u32,
    pub campaign: u32,
    pub chapter: u32,
    pub title: String,
    #[serde(default)]
    pub when: Requirements,
    pub outcomes: Vec<Ending>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ending {
    pub id: u32,
    pub text: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Discovery {
    pub id: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Knowledge {
    pub finished: BTreeSet<u32>,
    pub met: BTreeSet<u32>,
    pub discoveries: BTreeSet<u32>,
    pub decisions: BTreeSet<u32>,
    pub quests: BTreeMap<u32, Option<u32>>,
    used: BTreeSet<u32>,
    attempts: BTreeMap<u32, bool>,
    pub conversation: Option<(u32, u32)>,
    checks: Stream,
}
impl Knowledge {
    pub(super) fn new(seed: u64) -> Self {
        Self {
            finished: BTreeSet::new(),
            met: BTreeSet::new(),
            discoveries: BTreeSet::new(),
            decisions: BTreeSet::new(),
            quests: BTreeMap::new(),
            used: BTreeSet::new(),
            attempts: BTreeMap::new(),
            conversation: None,
            checks: Stream::new(seed ^ 0x7734_7410_b73d_988a),
        }
    }
}
impl Requirements {
    pub fn unconditional(&self) -> bool {
        self.all.is_empty() && self.any.is_empty() && self.none.is_empty()
    }
    pub fn allows(&self, g: &Game) -> bool {
        let has = |f: &Fact| match f {
            Fact::Completed(id) => g.story.finished.contains(id),
            Fact::Met(id) => g.story.met.contains(id),
            Fact::Discovered(id) => g.story.discoveries.contains(id),
            Fact::Decided(id) => g.story.decisions.contains(id),
            Fact::Active(id) => g.story.quests.get(id) == Some(&None),
            Fact::Outcome(id, n) => g.story.quests.get(id) == Some(&Some(*n)),
            Fact::Class(v) => g.hero.class == *v,
            Fact::Race(v) => g.inventory.origin.race == *v,
            Fact::Background(v) => g.inventory.origin.background == *v,
            Fact::Trait(v) => g.inventory.origin.selected.contains(v),
            Fact::Path(v) => g.hero.path.as_ref() == Some(v),
            Fact::Level(n) => g.hero.level >= *n,
            Fact::Trained(v) => g.inventory.trained(v),
            Fact::Item(v) => g
                .inventory
                .stacks
                .iter()
                .any(|s| s.room.is_none() && s.item == *v),
            Fact::CompanionClass(v) => g
                .company
                .as_ref()
                .is_some_and(|t| t.active().any(|m| m.hero.class == *v)),
        };
        self.all.iter().all(has)
            && (self.any.is_empty() || self.any.iter().any(has))
            && !self.none.iter().any(has)
    }
}
impl Game {
    pub fn present(&self, b: &Book, p: &Person) -> bool {
        self.hero.hp > 0
            && p.when.allows(self)
            && match &self.context {
                Context::Home => p.tavern,
                Context::Dungeon(r) if r.encounter.is_none() => {
                    r.spec.adventure(b).is_some_and(|a| {
                        r.rooms.get(r.position).is_some_and(|room| {
                            a.rooms
                                .iter()
                                .any(|c| c.id == room.archetype && c.people.contains(&p.id))
                        })
                    }) || p.entity.as_ref().is_some_and(|id| {
                        r.rooms.get(r.position).is_some_and(|room| {
                            room.objects
                                .iter()
                                .any(|o| o.id == *id && o.state.is_some())
                        })
                    })
                }
                _ => false,
            }
    }
    pub fn conversation<'a>(&self, b: &'a Book) -> Option<(&'a Person, &'a Node)> {
        let (person, node) = self.story.conversation?;
        Some((
            b.stories.people.iter().find(|p| p.id == person)?,
            b.stories
                .nodes
                .iter()
                .find(|n| n.person == person && n.id == node)?,
        ))
    }
    pub fn responses<'a>(&self, b: &'a Book) -> Vec<&'a Response> {
        let Some((p, n)) = self.conversation(b) else {
            return vec![];
        };
        if n.end {
            return vec![];
        }
        let available = |r: &&Response| {
            !self.story.used.contains(&r.id)
                && r.when.allows(self)
                && r.effects.iter().all(|e| match e {
                    Effect::Accept(id) => {
                        !self.story.quests.contains_key(id)
                            && b.stories.quests.iter().any(|q| {
                                q.id == *id
                                    && q.when.allows(self)
                                    && b.stories
                                        .campaigns
                                        .iter()
                                        .any(|c| c.id == q.campaign && c.when.allows(self))
                            })
                    }
                    Effect::Finish(id, _) => self.story.quests.get(id) == Some(&None),
                    Effect::Take(id) => self.inventory.stacks.iter().any(|s| {
                        s.item == *id
                            && s.room.is_none()
                            && s.worn.is_none()
                            && s.roll.is_none()
                            && !s.found
                    }),
                    _ => true,
                })
        };
        let choices: Vec<_> = n.responses.iter().filter(available).collect();
        if choices.is_empty() {
            p.topics.iter().filter(available).collect()
        } else {
            choices
        }
    }
    pub(super) fn speak(&mut self, b: &Book, cmd: Command) -> Result<Event, Error> {
        let mut result = None;
        match cmd {
            Command::Talk(id) if self.story.conversation.is_none() => {
                let p = b
                    .stories
                    .people
                    .iter()
                    .find(|p| p.id == id && self.present(b, p))
                    .ok_or(Error::Unavailable)?;
                let first = p
                    .greetings
                    .iter()
                    .find(|g| g.when.allows(self))
                    .ok_or(Error::InvalidDefinition)?;
                self.story.conversation = Some((id, first.next));
                self.story.met.insert(id);
            }
            Command::Leave if self.story.conversation.is_some() => self.story.conversation = None,
            Command::Reply(id) => {
                let (person, _) = self.story.conversation.ok_or(Error::Unavailable)?;
                let r = self
                    .responses(b)
                    .into_iter()
                    .find(|r| r.id == id)
                    .ok_or(Error::Unavailable)?;
                if !r.effects.is_empty() {
                    self.story.used.insert(id);
                }
                let mut next = r.next;
                let mut success = true;
                if let Some(test) = &r.check {
                    if let Some(&success) = self.story.attempts.get(&id) {
                        self.story.conversation =
                            Some((person, if success { r.next } else { test.failure }));
                        return Ok(Event::Dialogue(None));
                    }
                    let index = *b
                        .guide
                        .attributes
                        .get(&test.skill)
                        .ok_or(Error::InvalidDefinition)?;
                    let score = |h: &Hero, i: &Inventory| {
                        i.origin.check(
                            h,
                            &test.skill,
                            h.attributes[index],
                            match &self.context {
                                Context::Dungeon(r) => r.trail.len(),
                                _ => 0,
                            },
                        )
                    };
                    let mut bonus = score(&self.hero, &self.inventory);
                    if test.assist
                        && let Some(t) = &self.company
                    {
                        for m in t.active().filter(|m| m.hero.hp > 0) {
                            bonus = bonus.max(score(&m.hero, &m.kit));
                        }
                    }
                    let roll = Edge::default().check(&mut self.story.checks, bonus, test.dc);
                    success = roll.kept + roll.bonus >= roll.target;
                    self.story.attempts.insert(id, success);
                    if !success {
                        next = test.failure;
                    }
                    result = Some(roll);
                }
                if success {
                    for e in &r.effects {
                        self.story_effect(b, e)?;
                    }
                    if r.effects
                        .iter()
                        .any(|e| matches!(e, Effect::Give(_) | Effect::Take(_)))
                    {
                        self.inventory.apply(b, &mut self.hero)?;
                    }
                }
                self.story.conversation = Some((person, next));
            }
            _ => return Err(Error::Unavailable),
        }
        Ok(Event::Dialogue(result))
    }
    fn story_effect(&mut self, b: &Book, e: &Effect) -> Result<(), Error> {
        match e {
            Effect::Discover(id) => {
                self.story.discoveries.insert(*id);
            }
            Effect::Decide(id) => {
                self.story.decisions.insert(*id);
            }
            Effect::Accept(id) => {
                self.story.quests.insert(*id, None);
            }
            Effect::Finish(id, n) => {
                self.story.quests.insert(*id, Some(*n));
            }
            Effect::Xp(n) => self.xp = self.xp.checked_add(u64::from(*n)).ok_or(Error::Limit)?,
            Effect::Gold(n) => {
                self.gold = self.gold.checked_add(u64::from(*n)).ok_or(Error::Limit)?
            }
            Effect::Take(item) => {
                let i = self
                    .inventory
                    .stacks
                    .iter()
                    .position(|s| {
                        s.item == *item
                            && s.room.is_none()
                            && s.worn.is_none()
                            && s.roll.is_none()
                            && !s.found
                    })
                    .ok_or(Error::Unavailable)?;
                let stack = &mut self.inventory.stacks[i];
                stack.count = stack.count.checked_sub(1).ok_or(Error::Unavailable)?;
                if stack.count == 0 {
                    self.inventory.stacks.remove(i);
                }
            }
            Effect::Give(id) => {
                self.inventory.insert(
                    b,
                    Stack {
                        item: id.clone(),
                        count: 1,
                        roll: None,
                        key: 0,
                        worn: None,
                        room: None,
                        found: false,
                    },
                )?;
                if self.load(b)? > self.capacity() {
                    return Err(Error::Limit);
                }
            }
        }
        Ok(())
    }
}

impl Game {
    pub(super) fn valid_story(&self, b: &Book) -> bool {
        let s = &b.stories;
        let k = &self.story;
        k.finished
            .iter()
            .all(|id| s.adventures.iter().any(|a| a.id == *id))
            && k.met.iter().all(|id| s.people.iter().any(|p| p.id == *id))
            && k.decisions.iter().all(|id| s.decisions.contains(id))
            && k.discoveries
                .iter()
                .all(|id| s.discoveries.iter().any(|d| d.id == *id))
            && k.quests.iter().all(|(id, end)| {
                s.quests.iter().any(|q| {
                    q.id == *id && end.is_none_or(|n| q.outcomes.iter().any(|e| e.id == n))
                })
            })
            && k.attempts.keys().all(|id| {
                s.nodes
                    .iter()
                    .flat_map(|n| &n.responses)
                    .chain(s.people.iter().flat_map(|p| &p.topics))
                    .any(|r| {
                        r.id == *id
                            && r.check.is_some()
                            && k.used.contains(id) != r.effects.is_empty()
                    })
            })
            && k.used.iter().all(|id| {
                s.nodes
                    .iter()
                    .flat_map(|n| &n.responses)
                    .chain(s.people.iter().flat_map(|p| &p.topics))
                    .any(|r| {
                        r.id == *id
                            && !r.effects.is_empty()
                            && (r.check.is_none() || k.attempts.contains_key(id))
                    })
            })
            && k.conversation.is_none_or(|(id, _)| {
                k.met.contains(&id)
                    && self.conversation(b).is_some()
                    && (self.context == Context::Home || self.field_management())
            })
    }
}
