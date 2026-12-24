//! Private knowledge is independent of expedition receipts. Only explicit
//! choices traverse edges. Opening a greeting never runs an effect.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub journal: Vec<Note>,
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
    pub dialogue: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    #[serde(default)]
    pub when: Requirements,

    pub source: NoteSource,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteSource {
    Discovery(u32),
    Outcome(u32, u32),
    Text(String),
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dialogue {
    #[serde(rename = "conversation")]
    pub id: String,
    pub greetings: Vec<Greeting>,
    pub nodes: Vec<Node>,
}
impl Book {
    pub fn conversation_for(&self, p: &Person) -> Option<&Dialogue> {
        self.dialogue.iter().find(|d| d.id == p.dialogue)
    }
    pub(super) fn replies(&self) -> impl Iterator<Item = &Response> {
        self.dialogue
            .iter()
            .flat_map(|d| &d.nodes)
            .flat_map(|n| &n.responses)
    }
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Greeting {
    #[serde(default)]
    pub when: Requirements,
    pub next: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(untagged)]
pub enum PassageText {
    Speech(String),
    Sequence(Vec<tactics::Utterance>),
}
impl PassageText {
    pub fn lines(&self) -> Vec<tactics::Utterance> {
        match self {
            Self::Speech(s) => vec![tactics::Utterance::Speech(s.clone())],
            Self::Sequence(lines) => lines.clone(),
        }
    }
    pub fn valid(&self) -> bool {
        tactics::Utterance::valid(&self.lines())
    }
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub text: PassageText,
    #[serde(default)]
    pub reuse: Option<String>,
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
    pub text: PassageText,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    pub id: u32,
    pub label: String,
    #[serde(default)]
    pub when: Requirements,
    pub next: Option<String>,
    pub service: Option<tactics::Service>,
    pub check: Option<Test>,
    #[serde(default)]
    pub effects: Vec<ResponseEffect>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Test {
    pub skill: String,
    pub dc: i16,
    pub failure: String,
    #[serde(default)]
    pub assist: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Knowledge {
    pub opening: bool,
    pub tutor: bool,
    pub finished: BTreeSet<u32>,
    pub met: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub enemies: BTreeMap<String, Vec<(tactics::Element, tactics::Affinity)>>,
    pub discoveries: BTreeSet<u32>,
    pub decisions: BTreeSet<String>,
    pub quests: BTreeMap<u32, Option<u32>>,
    pub(super) used: BTreeSet<u32>,
    attempts: BTreeMap<u32, bool>,
    pub conversation: Option<(u32, String)>,
    checks: Stream,
}
impl Knowledge {
    pub(super) fn new(seed: u64) -> Self {
        Self {
            opening: false,
            tutor: false,
            finished: BTreeSet::new(),
            met: BTreeSet::new(),
            enemies: BTreeMap::new(),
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
        let (person, node) = self.story.conversation.as_ref()?;
        let p = b.npcs.iter().find(|p| p.id == *person)?;
        Some((
            p,
            b.conversation_for(p)?
                .nodes
                .iter()
                .find(|n| n.id == *node)?,
        ))
    }
    pub fn responses<'a>(&self, b: &'a Book) -> Vec<&'a Response> {
        let Some((p, n)) = self.conversation(b) else {
            return vec![];
        };
        if n.end || !self.present(b, p) {
            return vec![];
        }
        let source = if let Some(key) = &n.reuse {
            let Some(shared) = b
                .conversation_for(p)
                .and_then(|d| d.nodes.iter().find(|v| v.id == *key))
            else {
                return vec![];
            };
            shared
        } else {
            n
        };
        source
            .responses
            .iter()
            .filter(|r| self.can_reply(b, r))
            .collect()
    }

    fn can_reply(&self, b: &Book, r: &Response) -> bool {
        use ResponseEffect::*;
        if self.story.used.contains(&r.id) || !r.when.allows(self) {
            return false;
        }
        if let Some(service) = r.service {
            return service == tactics::Service::Retrain && self.context == Context::Home
                || self.services().contains(&service);
        }
        let mut exchange = false;
        for effect in &r.effects {
            match effect {
                Accept(id) => {
                    if self.story.quests.contains_key(id)
                        || !b.quests.iter().any(|q| q.id == *id && q.when.allows(self))
                        || b.chapter(*id).is_some_and(|(c, _)| !c.when.allows(self))
                    {
                        return false;
                    }
                }
                Finish(id, _) if self.story.quests.get(id) != Some(&None) => return false,
                Finish(..) | Discover(_) | Decide(_) => (),
                Take(_) | Deliver(_) | Give(_) | Gold(_) | Xp(_) => exchange = true,
            }
        }
        // Only home exchanges can fail after the conditions above. Reuse execution
        // so earlier quantities, capacity and overflow affect subsequent operations.
        !exchange || self.context == Context::Home && self.clone().apply_response(b, r).is_ok()
    }
    pub(super) fn speak(&mut self, b: &Book, cmd: Command) -> Result<Event, Error> {
        let mut result = None;
        match cmd {
            Command::Talk(id) if self.story.conversation.is_none() => {
                let p = b
                    .npcs
                    .iter()
                    .find(|p| p.id == id && self.present(b, p))
                    .ok_or(Error::Unavailable)?;
                let first = b
                    .conversation_for(p)
                    .ok_or(Error::InvalidDefinition)?
                    .greetings
                    .iter()
                    .find(|g| g.when.allows(self))
                    .ok_or(Error::InvalidDefinition)?;
                self.story.conversation = Some((id, first.next.clone()));
                self.story.met.insert(id);
            }
            Command::Leave if self.story.conversation.is_some() => self.story.conversation = None,
            Command::Reply(id) => {
                let person = self
                    .story
                    .conversation
                    .as_ref()
                    .ok_or(Error::Unavailable)?
                    .0;
                let r = self
                    .responses(b)
                    .into_iter()
                    .find(|r| r.id == id)
                    .ok_or(Error::Unavailable)?;
                if let Some(service) = r.service {
                    self.story.conversation = None;
                    self.story.tutor = service == tactics::Service::Retrain;
                    return Ok(Event::Open(service));
                }
                if !r.effects.is_empty() {
                    self.story.used.insert(id);
                }
                let mut next = r.next.clone().ok_or(Error::InvalidDefinition)?;
                let mut success = true;
                if let Some(test) = &r.check {
                    if let Some(&success) = self.story.attempts.get(&id) {
                        self.story.conversation =
                            Some((person, if success { next } else { test.failure.clone() }));
                        return Ok(Event::Dialogue(None));
                    }
                    let index = *b
                        .guide
                        .attributes
                        .get(&test.skill)
                        .ok_or(Error::InvalidDefinition)?;
                    let score = |h: &Hero| {
                        h.origin.check(
                            h,
                            &test.skill,
                            h.attributes[index],
                            match &self.context {
                                Context::Dungeon(r) => r.trail.len(),
                                _ => 0,
                            },
                        )
                    };
                    let mut bonus = score(&self.hero);
                    if test.assist
                        && let Some(t) = &self.company
                    {
                        for m in t.active().filter(|m| m.hero.hp > 0) {
                            bonus = bonus.max(score(&m.hero));
                        }
                    }
                    let roll = Edge::default().check(&mut self.story.checks, bonus, test.dc);
                    success = roll.kept + roll.bonus >= roll.target;
                    self.story.attempts.insert(id, success);
                    if !success {
                        next.clone_from(&test.failure);
                    }
                    result = Some(roll);
                }
                if success {
                    self.apply_response(b, r)?;
                }
                self.story.conversation = Some((person, next));
            }
            _ => return Err(Error::Unavailable),
        }
        Ok(Event::Dialogue(result))
    }
    fn apply_response(&mut self, b: &Book, r: &Response) -> Result<(), Error> {
        for effect in &r.effects {
            self.story_effect(b, effect)?;
        }
        if r.effects.iter().any(|e| {
            matches!(
                e,
                ResponseEffect::Take(_) | ResponseEffect::Give(_) | ResponseEffect::Deliver(_)
            )
        }) {
            self.inventory.apply(b, &mut self.hero)?;
        }
        Ok(())
    }
    fn story_effect(&mut self, b: &Book, e: &ResponseEffect) -> Result<(), Error> {
        match e {
            ResponseEffect::Discover(id) => {
                if self.story.discoveries.insert(*id)
                    && let Context::Dungeon(run) = &mut self.context
                {
                    run.findings.push(b.discovery_text(*id)?);
                }
            }
            ResponseEffect::Decide(id) => {
                self.story.decisions.insert(id.clone());
            }
            ResponseEffect::Accept(id) => {
                self.story.quests.insert(*id, None);
            }
            ResponseEffect::Finish(id, n) => {
                self.story.finish(*id, *n)?;
                if let Context::Dungeon(run) = &mut self.context {
                    let ending = b
                        .quests
                        .iter()
                        .find(|q| q.id == *id)
                        .and_then(|q| q.outcomes.iter().find(|o| o.id == *n))
                        .ok_or(Error::InvalidDefinition)?;
                    run.findings.push(ending.text.clone());
                }
            }
            ResponseEffect::Xp(n) => {
                self.xp = self.xp.checked_add(u64::from(*n)).ok_or(Error::Limit)?
            }
            ResponseEffect::Gold(n) => {
                self.gold = self.gold.checked_add(u64::from(*n)).ok_or(Error::Limit)?
            }
            ResponseEffect::Take(_) | ResponseEffect::Deliver(_) => {
                let key = match e {
                    ResponseEffect::Take(item) => self
                        .inventory
                        .exchange_key(|s| s.unique.is_none() && &s.item == item),
                    ResponseEffect::Deliver(id) => {
                        self.inventory.exchange_key(|s| s.unique == Some(*id))
                    }
                    _ => None,
                }
                .ok_or(Error::Unavailable)?;
                self.inventory.remove_for_exchange(key, 1)?;
            }
            ResponseEffect::Give(id) => {
                self.inventory.insert(
                    b,
                    Stack {
                        unique: None,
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
        let k = &self.story;
        let mut unique = BTreeSet::new();
        if !self.owned_stacks().all(|stack| {
            stack.unique.is_none_or(|id| {
                stack.count == 1
                    && unique.insert(id)
                    && b.adventures
                        .iter()
                        .flat_map(|a| &a.rooms)
                        .any(|r| r.unique == Some(id) && r.item.as_ref() == Some(&stack.item))
            })
        }) {
            return false;
        }
        k.finished
            .iter()
            .all(|id| b.adventures.iter().any(|a| a.id == *id))
            && k.enemies.iter().all(|(id, facts)| {
                b.enemies.iter().any(|e| {
                    e.id == *id
                        && facts.iter().enumerate().all(|(i, &(el, a))| {
                            !facts[..i].contains(&(el, a))
                                && Some(el)
                                    == match a {
                                        tactics::Affinity::Weak => e.weak,
                                        tactics::Affinity::Resist => e.resist,
                                        tactics::Affinity::Immune => e.immune,
                                    }
                        })
                })
            })
            && k.met.iter().all(|id| b.npcs.iter().any(|p| p.id == *id))
            && k.decisions
                .iter()
                .all(|id| b.decision_keys().any(|key| key == id))
            && k.discoveries
                .iter()
                .all(|id| b.discoveries().any(|d| d.id == *id))
            && k.quests.iter().all(|(id, end)| {
                b.quests.iter().any(|q| {
                    q.id == *id && end.is_none_or(|n| q.outcomes.iter().any(|e| e.id == n))
                })
            })
            && k.attempts.keys().all(|id| {
                b.replies().any(|r| {
                    r.id == *id && r.check.is_some() && k.used.contains(id) != r.effects.is_empty()
                })
            })
            && k.used.iter().all(|id| {
                b.replies().any(|r| {
                    r.id == *id
                        && !r.effects.is_empty()
                        && (r.check.is_none() || k.attempts.contains_key(id))
                })
            })
            && k.conversation.as_ref().is_none_or(|(id, _)| {
                k.met.contains(id)
                    && self.conversation(b).is_some()
                    && (self.context == Context::Home || self.field_management())
            })
    }
}
