//! Persistent instance links use immutable room slots. Cross-room references
//! use unique placement keys. Multiple slots may share one definition.
use super::*;
mod actions;
mod compose;
mod validate;

/// Predicates read live state. An outcome can require all of one set and
/// at least one alternative from another, without prescribing a command path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Condition {
    Collected(String),
    Accessible(String),
    Examined(String),
    Disabled(String),
    Friendly(String),
    Helped(String),
    Learned(String),
    Read(String),
    Contacted(String),
    Survey(u8),
    Defeated(String),
    Peace(String),
    DefeatedAll(Vec<String>),
}
impl Condition {
    pub fn key(&self) -> Option<&str> {
        use self::Condition::*;
        match self {
            Collected(k) | Accessible(k) | Examined(k) | Disabled(k) | Friendly(k) | Helped(k)
            | Learned(k) | Read(k) | Contacted(k) => Some(k),
            Defeated(_) | Peace(_) | DefeatedAll(_) | Survey(_) => None,
        }
    }
    fn entity<'a>(&self, run: &'a Expedition) -> Option<(&'a Room, &'a Object, &'a State)> {
        let key = self.key()?;
        run.rooms.iter().find_map(|r| {
            r.objects.iter().find_map(|o| {
                let s = o.state.as_ref()?;
                (s.key == key).then_some((r, o, s))
            })
        })
    }

    /// Talk and examination work through an obstruction. Other interactions
    /// require access. Only disabling a hazard can force the target directly.
    fn forced(&self, run: &Expedition) -> bool {
        let Some((room, object, state)) = self.entity(run) else {
            return false;
        };
        if matches!(self, Self::Examined(_) | Self::Contacted(_)) {
            return false;
        }
        matches!(self, Self::Disabled(_)) && object.tried.contains(&Verb::Force)
            || state
                .source
                .and_then(|n| room.objects.get(usize::from(n)))
                .is_some_and(|o| o.state.is_some() && o.tried.contains(&Verb::Force))
    }

    pub fn holds(&self, run: &Expedition) -> bool {
        use self::Condition::*;
        let entity = || self.entity(run);
        match self {
            Collected(_) => entity().is_some_and(|(_, o, _)| o.collected),
            Accessible(_) => {
                entity().is_some_and(|(r, _, s)| s.source.is_none_or(|n| !r.obstructed(n)))
            }
            Examined(_) => entity().is_some_and(|(_, o, _)| o.examined),
            Disabled(_) => entity().is_some_and(|(_, _, s)| s.disabled == Some(true)),
            Friendly(_) => {
                entity().is_some_and(|(_, _, s)| s.disposition == Some(Disposition::Friendly))
            }
            Helped(_) => entity().is_some_and(|(_, _, s)| s.helped == Some(true)),
            Learned(_) => entity().is_some_and(|(_, _, s)| s.proven == Some(true)),
            Read(_) => entity().is_some_and(|(_, o, _)| o.tried.contains(&Verb::Read)),
            Contacted(_) => {
                entity().is_some_and(|(_, o, s)| s.contacted || o.tried.contains(&Verb::Talk))
            }
            Survey(n) => {
                run.position == 0
                    && run.rooms.iter().filter(|r| !r.visited).count() <= usize::from(*n)
            }
            Defeated(id) => run
                .focus_group(id)
                .is_some_and(|g| g.resolution == GroupResolution::Victory),
            Peace(id) => run
                .focus_group(id)
                .is_some_and(|g| g.resolution == GroupResolution::Peace),
            DefeatedAll(ids) => {
                run.groups.iter().any(|g| ids.contains(&g.lead))
                    && run
                        .groups
                        .iter()
                        .filter(|g| ids.contains(&g.lead))
                        .all(|g| g.resolution == GroupResolution::Victory)
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    #[serde(default)]
    pub sites: Vec<String>,
    #[serde(default)]
    pub families: Vec<String>,
    pub id: String,
    pub source: Option<u32>,
    pub npc: Option<u32>,
    #[serde(default)]
    pub when: Requirements,
    #[serde(default)]
    pub bonus: u16,
    pub finish: Option<(u32, u32)>,
    pub request: String,
    pub task: String,
    pub ending: String,
    pub skill: String,
    #[serde(default)]
    pub all: Vec<Condition>,
    #[serde(default)]
    pub any: Vec<Condition>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub id: String,
    pub families: Vec<String>,
    pub weight: u16,
    #[serde(default)]
    pub requires: Vec<String>,
    pub members: Vec<Placement>,
    #[serde(default)]
    pub location: LocationRule,
}
#[derive(Default, Debug, Serialize, Deserialize)]
pub enum LocationRule {
    #[default]
    Interior,
    Anywhere,
    Approach,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub key: String,
    pub choose: Vec<String>,
    pub knows: Option<String>,
    #[serde(default)]
    pub access: Vec<Access>,
    pub subject: Option<String>,
    pub support: Option<Condition>,
    pub owner: Option<String>,
    #[serde(default)]
    pub needs_help: bool,
}
#[derive(Debug, Serialize, Deserialize)]
pub enum Access {
    Open,
    Locked,
    /// Place another entity controlling access.
    Through(String),
    /// Reuse an existing instance in this group.
    Local(String),
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entity {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    #[serde(default)]
    pub portable: bool,
    /// Offer Free on this subject when its linked obstacle can be moved.
    #[serde(default)]
    pub can_free: bool,
    pub investigate: Option<Attempt>,
    pub shift: Option<Attempt>,
    pub disarm: Option<Attempt>,
    pub calm: Option<Attempt>,
    #[serde(default)]
    pub reveals_on_help: bool,
    pub persuade: Option<Attempt>,
    pub observation: Vec<String>,
    #[serde(default)]
    pub accounts: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub blocked: Vec<String>,
    #[serde(default)]
    pub trapped_dialogue: Vec<String>,
    #[serde(default)]
    pub after: Vec<String>,
    #[serde(default)]
    pub dialogue: Vec<String>,
    #[serde(default)]
    pub reply: Vec<String>,
    pub reading: Option<String>,
    pub force: Option<Exposure>,
    pub forced: Option<String>,
    pub treats: Option<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attempt {
    pub skill: String,
    pub dc: i16,
    pub success: String,
    pub failure: String,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Disposition {
    Unwilling,
    Friendly,
    Intimidated,
}

/// Independent links and progress. The source stays pinned for provenance
/// after collection. It restricts access only while the item remains here.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub key: String,
    pub owner: Option<String>,
    pub source: Option<u8>,
    pub subject: Option<u8>,
    pub support: Option<Condition>,
    #[serde(default)]
    pub contacted: bool,
    pub knows: Option<String>,
    pub proven: Option<bool>,
    pub cleared: Option<bool>,
    pub disabled: Option<bool>,
    pub helped: Option<bool>,
    pub disposition: Option<Disposition>,
}
impl State {
    pub(super) fn new(d: &Entity) -> Self {
        Self {
            cleared: d.shift.as_ref().map(|_| false),
            disabled: d.disarm.as_ref().map(|_| false),
            disposition: d.persuade.as_ref().map(|_| Disposition::Unwilling),
            ..Self::default()
        }
    }
}
impl Book {
    pub fn site(&self, id: &str) -> Option<&Site> {
        self.sites.iter().find(|s| s.id == id)
    }
    pub fn entity(&self, id: &str) -> Option<&Entity> {
        self.entities.iter().find(|d| d.id == id)
    }
}
impl Expedition {
    // The lowest home slot is a stable tie-breaker, even after a retreat,
    // a change of leader in combat, or movement by another identical group.
    pub(super) fn focus_group(&self, id: &str) -> Option<&Group> {
        self.groups
            .iter()
            .filter(|g| g.lead == id)
            .min_by_key(|g| g.home)
    }
    fn instances(&self) -> impl Iterator<Item = &Object> {
        self.rooms.iter().flat_map(|r| &r.objects)
    }
    fn heard(&self, key: &str) -> bool {
        self.instances().any(|o| {
            o.state.as_ref().and_then(|s| s.knows.as_deref()) == Some(key)
                && o.tried.contains(&Verb::Talk)
        })
    }
    pub(super) fn pressure(&self, alert_room: usize) -> i16 {
        if self.spec.generated().is_none() {
            return 0;
        }
        let nearby = self.neighbors(self.position);
        let local = |test: fn(&State) -> bool| {
            std::iter::once(&self.position)
                .chain(&nearby)
                .flat_map(|&i| &self.rooms[i].objects)
                .filter_map(|o| o.state.as_ref())
                .any(test)
        };
        if local(|s| s.disabled == Some(false)) && self.trail.len() >= alert_room
            || local(|s| s.disposition == Some(Disposition::Intimidated))
                && !local(|s| s.disabled == Some(true))
        {
            1
        } else if local(|s| s.disabled == Some(true)) {
            -1
        } else {
            0
        }
    }
    fn reward(&self) -> Option<&Reward> {
        self.spec.generated()?.quest.as_deref()
    }
    fn progress(&self) -> (usize, usize) {
        let Some(q) = self.reward() else {
            return (0, 0);
        };
        (
            q.all.iter().filter(|c| c.holds(self)).count()
                + usize::from(q.any.iter().any(|c| c.holds(self))),
            q.all.len() + usize::from(!q.any.is_empty()),
        )
    }
    pub fn quest_complete(&self) -> bool {
        let (done, total) = self.progress();
        total > 0 && done == total
    }
    /// A forced route matters only when a required condition depends on it
    /// or no satisfied alternative provides an independent route.
    pub(super) fn forced_objective(&self) -> bool {
        self.reward().is_some_and(|q| {
            q.all.iter().any(|c| c.forced(self))
                || q.any.iter().any(|c| c.forced(self))
                    && !q.any.iter().any(|c| c.holds(self) && !c.forced(self))
        })
    }
}
impl Room {
    fn obstructed(&self, n: u8) -> bool {
        self.objects
            .get(usize::from(n))
            .is_none_or(|o| match &o.state {
                None => !o.open,
                Some(s) => {
                    s.cleared == Some(false) || s.disposition == Some(Disposition::Unwilling)
                }
            })
    }
    fn cleared_obstacle(&self, slot: u8) -> bool {
        self.objects
            .get(usize::from(slot))
            .and_then(|o| o.state.as_ref())
            .is_some_and(|s| s.cleared == Some(true))
    }
}
