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

    /// Follow only links that actually supplied a successful action. Learning
    /// about another route later cannot change how an earlier check succeeded.
    fn forced(&self, run: &Expedition) -> bool {
        let mut pending = vec![self];
        let mut seen = vec![];
        while let Some(term) = pending.pop() {
            if seen.contains(&term) {
                continue;
            }
            seen.push(term);
            let Some((room, _, state)) = term.entity(run) else {
                continue;
            };
            let mark = match term {
                Self::Examined(_) | Self::Contacted(_) => continue,
                Self::Friendly(_) => Some(Verb::Present),
                Self::Learned(_) => Some(Verb::Investigate),
                Self::Helped(_) => Some(Verb::Calm),
                Self::Disabled(_) => {
                    if state.disabled == Some(Gate::Resolved(Verb::Force)) {
                        return true;
                    }
                    Some(Verb::Disarm)
                }
                _ => None,
            };
            if let Some(v) = mark
                && let Some(link) = state.used_support(v)
            {
                pending.push(link);
            }
            if let Some(source) = state.source.and_then(|n| room.objects.get(usize::from(n))) {
                if source.lock == Gate::Resolved(Verb::Force) {
                    return true;
                }
                if let Some(gate) = &source.state {
                    if gate.cleared == Some(Gate::Resolved(Verb::Force)) {
                        return true;
                    }
                    if let Some(link) = gate
                        .used_support(Verb::Move)
                        .or_else(|| gate.used_support(Verb::Present))
                    {
                        pending.push(link);
                    }
                }
            }
        }
        false
    }

    pub fn holds(&self, run: &Expedition) -> bool {
        use self::Condition::*;
        let entity = || self.entity(run);
        match self {
            Collected(_) => entity().is_some_and(|(_, o, _)| o.collected()),
            Accessible(_) => {
                entity().is_some_and(|(r, _, s)| s.source.is_none_or(|n| !r.obstructed(n)))
            }
            Examined(_) => entity().is_some_and(|(_, o, _)| o.examined),
            Disabled(_) => {
                entity().is_some_and(|(_, _, s)| s.disabled.is_some_and(|gate| gate.resolved()))
            }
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
    pub custody: Custody<()>,
    /// Successful action marks that relied on the linked support condition.
    pub assisted: Vec<Verb>,
    pub key: String,
    pub owner: Option<String>,
    pub source: Option<u8>,
    pub subject: Option<u8>,
    pub support: Option<Condition>,
    #[serde(default)]
    pub contacted: bool,
    pub knows: Option<String>,
    pub proven: Option<bool>,
    pub cleared: Option<Gate<Verb>>,
    pub disabled: Option<Gate<Verb>>,
    pub helped: Option<bool>,
    pub disposition: Option<Disposition>,
}
impl State {
    fn used_support(&self, mark: Verb) -> Option<&Condition> {
        self.support
            .as_ref()
            .filter(|_| self.assisted.contains(&mark))
    }

    pub(super) fn new(d: &Entity) -> Self {
        Self {
            cleared: d.shift.as_ref().map(|_| Gate::Pending),
            disabled: d.disarm.as_ref().map(|_| Gate::Pending),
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
    /// Run-only possessions keep their room and immutable source slot. There
    /// is no second inventory entry to lose or duplicate during recovery.
    pub fn possessions<'a>(&'a self, book: &'a Book) -> impl Iterator<Item = &'a Entity> {
        self.instances()
            .filter(|o| o.state.is_some() && o.collected())
            .filter_map(|o| book.entity(&o.id))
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
        if local(|s| s.disabled == Some(Gate::Pending)) && self.trail.len() >= alert_room
            || local(|s| s.disposition == Some(Disposition::Intimidated))
                && !local(|s| s.disabled.is_some_and(|gate| gate.resolved()))
        {
            1
        } else if local(|s| s.disabled.is_some_and(|gate| gate.resolved())) {
            -1
        } else {
            0
        }
    }
    fn reward(&self) -> Option<&Reward> {
        self.spec.generated()?.quest.as_deref()
    }
    fn progress(&self) -> dungeon_master::interaction::Progress {
        self.reward()
            .map(|q| {
                dungeon_master::interaction::Progress::evaluate(
                    &q.all,
                    &q.any,
                    |c| c.holds(self),
                    |c| c.forced(self),
                )
            })
            .unwrap_or_default()
    }
    pub fn quest_complete(&self) -> bool {
        self.progress().complete()
    }
    pub(super) fn forced_objective(&self) -> bool {
        self.progress().dependent
    }
    pub(super) fn eligible_for_bonus(&self) -> bool {
        let progress = self.progress();
        progress.complete() && !progress.dependent
    }
}
impl Room {
    fn obstructed(&self, n: u8) -> bool {
        self.objects
            .get(usize::from(n))
            .is_none_or(|o| match &o.state {
                None => !o.open,
                Some(s) => {
                    s.cleared == Some(Gate::Pending)
                        || s.disposition == Some(Disposition::Unwilling)
                }
            })
    }
    fn cleared_obstacle(&self, slot: u8) -> bool {
        self.objects
            .get(usize::from(slot))
            .and_then(|o| o.state.as_ref())
            .is_some_and(|s| s.cleared.is_some_and(|gate| gate.resolved()))
    }
}
