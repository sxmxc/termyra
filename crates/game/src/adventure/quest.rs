//! Shared eligibility, undertakings and campaign membership.
use super::*;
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
    Home(bool),
    Adventure(u32),
    Visited(String),
    Cleared(String),
    Examined(String),
    Read(String),
    Disabled(String),
    Moved(String),
    Possession(u32),
    Completed(u32),
    Met(u32),
    Discovered(u32),
    Undiscovered(u32),
    Decided(String),
    Active(u32),
    Resolved(u32),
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
    MemberClass(String),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum StoryEffect {
    Service(tactics::Service),
    Check {
        skill: String,
        dc: i16,
        #[serde(default)]
        assist: bool,
    },
    Discover(u32),
    Decide(String),
    Accept(u32),
    Finish(u32, u32),
    Gold(u16),
    Xp(u16),
    Give(String),
    Take(String),
    Deliver(u32),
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
    pub quests: Vec<u32>,
    pub id: u32,
    pub title: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quest {
    #[serde(default)]
    pub discoveries: Vec<Discovery>,
    pub id: u32,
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

impl Requirements {
    pub fn unconditional(&self) -> bool {
        self.all.is_empty() && self.any.is_empty() && self.none.is_empty()
    }
    pub fn allows(&self, g: &Game) -> bool {
        rpg::eligible(&self.all, &self.any, &self.none, |f| f.holds(g))
    }
}
impl Fact {
    pub fn holds(&self, g: &Game) -> bool {
        let run = match &g.context {
            Context::Dungeon(r) => Some(r),
            _ => None,
        };
        let entity = |key: &str, predicate: fn(&Object) -> bool| {
            run.is_some_and(|r| {
                r.rooms
                    .iter()
                    .filter(|room| room.visited)
                    .flat_map(|room| &room.objects)
                    .any(|o| o.id == key && predicate(o))
            })
        };
        match self {
            Fact::Home(home) => matches!(
                (&g.context, home),
                (Context::Home, true) | (Context::Dungeon(_), false)
            ),
            Fact::Adventure(id) => {
                run.is_some_and(|r| matches!(&r.spec,Destination::Authored{id:n,..} if id==n))
            }
            Fact::Visited(key) | Fact::Cleared(key) => run.is_some_and(|r| {
                r.rooms.iter().enumerate().any(|(index, room)| {
                    room.archetype == *key
                        && room.visited
                        && (matches!(self, Fact::Visited(_)) || r.secured(index))
                })
            }),
            Fact::Examined(key) => entity(key, |o| o.examined),
            Fact::Read(key) => entity(key, |o| o.tried.contains(&Verb::Read)),
            Fact::Disabled(key) => entity(key, |o| {
                o.state
                    .as_ref()
                    .is_some_and(|s| s.disabled.is_some_and(|gate| gate.resolved()))
            }),
            Fact::Moved(key) => entity(key, |o| {
                o.state
                    .as_ref()
                    .is_some_and(|s| s.cleared.is_some_and(|gate| gate.resolved()))
            }),
            Fact::Possession(id) => g
                .inventory
                .stacks
                .iter()
                .any(|s| s.room.is_none() && s.unique == Some(*id)),
            Fact::Completed(id) => g.story.finished.contains(id),
            Fact::Met(id) => g.story.met.contains(id),
            Fact::Undiscovered(id) => !g.story.discoveries.contains(id),
            Fact::Discovered(id) => g.story.discoveries.contains(id),
            Fact::Decided(id) => g.story.decisions.contains(id),
            Fact::Resolved(id) => g.story.quests.get(id).is_some_and(Option::is_some),
            Fact::Active(id) => g.story.quests.get(id) == Some(&None),
            Fact::Outcome(id, n) => g.story.quests.get(id) == Some(&Some(*n)),
            Fact::Class(v) => g.hero.class == *v,
            Fact::Race(v) => g.hero.origin.race == *v,
            Fact::Background(v) => g.hero.origin.background == *v,
            Fact::Trait(v) => g.hero.origin.selected.contains(v),
            Fact::Path(v) => g.hero.path.as_ref() == Some(v),
            Fact::Level(n) => g.hero.level >= *n,
            Fact::Trained(v) => g.hero.trained(v),
            Fact::Item(v) => g
                .inventory
                .stacks
                .iter()
                .any(|s| s.room.is_none() && s.item == *v),
            Fact::MemberClass(v) => g
                .company
                .as_ref()
                .is_some_and(|t| t.members.iter().any(|m| m.hero.class == *v)),
            Fact::CompanionClass(v) => g
                .company
                .as_ref()
                .is_some_and(|t| t.active().any(|m| m.hero.class == *v)),
        }
    }
}

impl Book {
    pub(super) fn discovery_text(&self, id: u32) -> Result<String, Error> {
        self.discoveries()
            .find(|x| x.id == id)
            .map(|x| x.text.clone())
            .ok_or(Error::InvalidDefinition)
    }
    pub fn discoveries(&self) -> impl Iterator<Item = &Discovery> {
        self.quests
            .iter()
            .flat_map(|q| &q.discoveries)
            .chain(self.adventures.iter().flat_map(|a| &a.discoveries))
    }
    pub fn decision_keys(&self) -> impl Iterator<Item = &str> {
        self.adventures
            .iter()
            .flat_map(|a| {
                a.completed
                    .iter()
                    .chain(&a.returned)
                    .chain(a.rooms.iter().flat_map(|r| {
                        r.victory.iter().chain(r.work.iter().flat_map(|w| {
                            std::iter::once(&w.id).chain(w.check.iter().map(|c| &c.failed))
                        }))
                    }))
            })
            .chain(
                self.options()
                    .flat_map(|(_, o)| dialogue::effects(o))
                    .filter_map(|e| match e {
                        StoryEffect::Decide(k) => Some(k),
                        _ => None,
                    }),
            )
            .map(String::as_str)
    }
    pub fn chapter(&self, quest: u32) -> Option<(&Campaign, &Chapter)> {
        self.campaigns.iter().find_map(|c| {
            c.chapters
                .iter()
                .find(|ch| ch.quests.contains(&quest))
                .map(|ch| (c, ch))
        })
    }
}

impl dialogue::Knowledge {
    pub(super) fn finish(&mut self, quest: u32, outcome: u32) -> Result<(), Error> {
        let state = self
            .quests
            .get_mut(&quest)
            .filter(|s| s.is_none())
            .ok_or(Error::Unavailable)?;
        *state = Some(outcome);
        Ok(())
    }
}
