//! Incident definitions and persistent room-local relationships. A room and
//! immutable slot identify an instance. Slots are never removed or reordered.
use super::*;
mod actions;
mod compose;
mod validate;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goal {
    Recover,
    Rescue,
    Investigate,
    Negotiate,
    Prevent,
    Contain,
    Explore,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Incident {
    pub id: String,
    pub title: String,
    pub families: Vec<String>,
    /// Relevant skill for forged equipment.
    pub skill: String,
    pub requires: Option<String>,
    pub affects: String,
    pub report: String,
    #[serde(default)]
    pub obstructions: Vec<String>,
    pub add: Option<String>,
    #[serde(default)]
    pub causes: Vec<Cause>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    /// An uncommon setting can still supply the only viable assignment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub availability_percent: Option<u8>,
    pub id: String,
    pub families: Vec<String>,
    pub sites: Vec<String>,
    pub locals: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Employer {
    /// An independent posting alongside the ordinary seeded draw.
    pub source: Option<u32>,
    pub npc: Option<u32>,
    #[serde(default)]
    pub when: Requirements,
    #[serde(default)]
    pub bonus: u16,
    pub finish: Option<(u32, u32)>,
    pub request: String,
    pub goals: Vec<Objective>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub change: Goal,
    pub targets: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cause {
    pub id: String,
    pub trace: String,
    pub conclusion: String,
    pub weight: u8,
}
/// Each group occupies one reachable room. Keys refer to instances, not definitions.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub id: String,
    pub members: Vec<Placement>,
    pub proposal: Option<String>,
    #[serde(default)]
    pub employers: Vec<Employer>,
    pub chance: Option<Frequency>,
    #[serde(default)]
    pub location: LocationRule,
}
#[derive(Debug, Serialize, Deserialize)]
pub enum Frequency {
    Danger,
    Assistance,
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
    #[serde(default)]
    pub access: Vec<Access>,
    pub subject: Option<String>,
    pub reference: Option<String>,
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
    pub investigate: Option<Attempt>,
    pub shift: Option<Attempt>,
    pub disarm: Option<Attempt>,
    pub calm: Option<Attempt>,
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
#[derive(Debug, Serialize, Deserialize)]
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
    pub reference: Option<u8>,
    pub knows: bool,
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
    pub fn setting(&self, id: &str) -> Option<&Setting> {
        self.settings.iter().find(|s| s.id == id)
    }
    pub fn entity(&self, id: &str) -> Option<&Entity> {
        self.entities.iter().find(|d| d.id == id)
    }
}
impl Offer {
    pub fn incident<'a>(&self, b: &'a Book) -> Option<&'a Incident> {
        let terms = self.quest.as_ref()?;
        b.incidents
            .iter()
            .find(|c| c.id == terms.incident && c.families.contains(&self.family))
    }
}
impl Expedition {
    fn instances(&self) -> impl Iterator<Item = &Object> {
        self.rooms.iter().flat_map(|r| &r.objects)
    }
    fn any(&self, predicate: impl Fn(&State) -> bool) -> bool {
        self.instances()
            .filter_map(|o| o.state.as_ref())
            .any(predicate)
    }
    // A generated incident has one cause. Only its assigned witnesses
    // and trace receive knows/proven during placement.
    fn heard(&self) -> bool {
        self.instances()
            .any(|o| o.state.as_ref().is_some_and(|s| s.knows) && o.tried.contains(&Verb::Talk))
    }
    /// Only a linked handler can assist with an assigned obstruction.
    fn handler_subjects(&self) -> impl Iterator<Item = &Object> {
        self.rooms.iter().flat_map(|r| {
            r.objects
                .iter()
                .filter_map(|o| r.objects.get(usize::from(o.state.as_ref()?.subject?)))
        })
    }
    pub(super) fn handler_help(&self) -> bool {
        self.spec.generated().is_some()
            && self
                .handler_subjects()
                .any(|o| o.state.as_ref().is_some_and(|s| s.helped == Some(true)))
    }
    pub(super) fn pressure(&self, b: &Book) -> i16 {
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
        if local(|s| s.disabled == Some(false)) && self.trail.len() >= Director::new(b).alert_room()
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
    fn targeted(&self, s: &State) -> bool {
        self.spec
            .generated()
            .and_then(|s| s.quest.as_ref())
            .is_some_and(|c| c.targets.contains(&s.key))
    }
    fn achieved(&self, r: &Room, o: &Object, s: &State) -> bool {
        let Some(contract) = self.spec.generated().and_then(|s| s.quest.as_ref()) else {
            return false;
        };
        match contract.goal {
            Goal::Recover => o.collected,
            Goal::Rescue => s.source.is_some_and(|n| r.cleared_obstacle(n)),
            Goal::Investigate => s.proven == Some(true),
            Goal::Negotiate => {
                s.reference.is_some()
                    && (o.tried.contains(&Verb::Present)
                        || o.tried.contains(&Verb::Persuade)
                            && s.disposition == Some(Disposition::Friendly))
            }
            Goal::Contain | Goal::Prevent => s.disabled == Some(true),
            Goal::Explore => false,
        }
    }
    fn progress(&self) -> usize {
        self.rooms
            .iter()
            .map(|r| {
                r.objects
                    .iter()
                    .filter(|o| {
                        o.state
                            .as_ref()
                            .is_some_and(|s| self.targeted(s) && self.achieved(r, o, s))
                    })
                    .count()
            })
            .sum()
    }
    pub(super) fn fulfilled(&self) -> bool {
        self.spec
            .generated()
            .and_then(|s| s.quest.as_ref())
            .is_some_and(|c| !c.targets.is_empty() && self.progress() == c.targets.len())
    }
    pub(super) fn earned_referral(&self) -> bool {
        self.heard() && self.any(|s| self.targeted(s) && s.proven == Some(true))
            || self.handler_help()
            || self.rooms.iter().any(|room| {
                room.objects.iter().enumerate().any(|(i, o)| {
                    self.relevant_force(room, i)
                        && o.state
                            .as_ref()
                            .is_some_and(|s| s.disposition == Some(Disposition::Friendly))
                })
            })
            || self
                .spec
                .generated()
                .and_then(|s| s.quest.as_ref())
                .is_some_and(|c| c.goal == Goal::Rescue)
                && self.fulfilled()
                && !self.forced_objective()
    }
    pub(super) fn relevant_force(&self, r: &Room, slot: usize) -> bool {
        r.objects.iter().enumerate().any(|(i, o)| {
            o.state
                .as_ref()
                .is_some_and(|s| self.targeted(s) && (i == slot || s.source == Some(slot as u8)))
        })
    }
    pub(super) fn forced_objective(&self) -> bool {
        self.rooms.iter().any(|r| {
            r.objects.iter().enumerate().any(|(i, o)| {
                o.state.is_some() && o.tried.contains(&Verb::Force) && self.relevant_force(r, i)
            })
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
