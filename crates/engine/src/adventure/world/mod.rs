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
    pub employers: Vec<Employer>,
    #[serde(default)]
    pub cargo: Vec<String>,
    #[serde(default)]
    pub custody: Vec<Custody>,
    #[serde(default)]
    pub captives: Vec<String>,
    #[serde(default)]
    pub barriers: Vec<String>,
    #[serde(default)]
    pub dangers: Vec<String>,
    #[serde(default)]
    pub causes: Vec<Cause>,
    pub dispute: Option<Dispute>,
    #[serde(default)]
    pub assistance: Vec<Assistance>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Employer {
    pub request: String,
    pub goals: Vec<Goal>,
}
#[derive(Debug, Serialize, Deserialize)]
pub enum Custody {
    Loose,
    Locked,
    Held(String),
    Blocked(String),
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cause {
    pub evidence: String,
    pub witness: String,
    pub conclusion: String,
    pub weight: u8,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dispute {
    pub parties: [String; 2],
    pub document: String,
    pub proposal: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assistance {
    pub speaker: String,
    pub frightened: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entity {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub property: Property,
    pub observation: Vec<String>,
    #[serde(default)]
    pub after: Vec<String>,
    #[serde(default)]
    pub dialogue: Vec<String>,
    #[serde(default)]
    pub reply: Vec<String>,
    pub reading: Option<String>,
    pub test: Option<Attempt>,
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
pub enum Property {
    Portable,
    Restrained,
    Obstruction,
    Hazard,
    Evidence,
    Speaker,
    Frightened,
    Custodian,
    Participant,
    Readable,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum State {
    Cargo { holder: Option<u8> },
    Captive { barrier: u8 },
    Obstacle { cleared: bool },
    Danger { disabled: bool },
    Evidence { proven: bool },
    Witness,
    Handler { subject: u8 },
    Animal { frightened: bool },
    Custodian { disposition: Disposition },
    Party { accepted: bool },
    Document,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Disposition {
    Guarding,
    Friendly,
    Intimidated,
}

impl Book {
    pub fn entity(&self, id: &str) -> Option<&Entity> {
        self.entities.iter().find(|d| d.id == id)
    }
}
impl Offer {
    pub fn incident<'a>(&self, b: &'a Book) -> Option<&'a Incident> {
        b.incidents
            .iter()
            .find(|c| c.id == self.incident && c.families.contains(&self.family))
    }
}
impl Expedition {
    fn instances(&self) -> impl Iterator<Item = &Object> {
        self.rooms.iter().flat_map(|r| &r.objects)
    }
    fn any(&self, predicate: impl Fn(State) -> bool) -> bool {
        self.instances().filter_map(|o| o.state).any(predicate)
    }
    fn heard(&self) -> bool {
        self.instances()
            .any(|o| o.state == Some(State::Witness) && o.tried.contains(&Verb::Talk))
    }
    fn read_terms(&self) -> bool {
        self.instances()
            .any(|o| o.state == Some(State::Document) && o.tried.contains(&Verb::Read))
    }
    fn support(&self) -> bool {
        self.any(|s| {
            matches!(
                s,
                State::Animal { frightened: false }
                    | State::Custodian {
                        disposition: Disposition::Friendly
                    }
            )
        })
    }
    pub(super) fn pressure(&self, b: &Book) -> i16 {
        if self.any(|s| matches!(s, State::Danger { disabled: true })) {
            -1
        } else if self.any(|s| {
            matches!(
                s,
                State::Custodian {
                    disposition: Disposition::Intimidated
                }
            )
        }) || self.any(|s| matches!(s, State::Danger { disabled: false }))
            && self.trail.len() >= Director::new(b).alert_room()
        {
            1
        } else {
            0
        }
    }
    pub(super) fn fulfilled(&self) -> bool {
        match self.spec.goal {
            Goal::Recover => self
                .instances()
                .any(|o| matches!(o.state, Some(State::Cargo { .. })) && o.collected),
            Goal::Rescue => self.rooms.iter().any(|r| {
                r.objects.iter().any(|o| match o.state {
                    Some(State::Captive { barrier }) => r.cleared_obstacle(barrier),
                    _ => false,
                })
            }),
            Goal::Investigate => self.any(|s| s == State::Evidence { proven: true }),
            Goal::Negotiate => {
                self.instances()
                    .filter(|o| o.state == Some(State::Party { accepted: true }))
                    .count()
                    == 2
            }
            Goal::Contain | Goal::Prevent => self.any(|s| s == State::Danger { disabled: true }),
            Goal::Explore => false,
        }
    }
    pub(super) fn earned_referral(&self) -> bool {
        (self.heard() && self.any(|s| s == State::Evidence { proven: true }))
            || self.support()
            || self.any(|s| matches!(s, State::Party { accepted: true }))
            || self.spec.goal == Goal::Rescue && self.fulfilled() && !self.forced_objective()
    }
    pub(super) fn relevant_force(&self, room: &Room, slot: usize) -> bool {
        match self.spec.goal {
            Goal::Contain | Goal::Prevent => {
                matches!(room.objects[slot].state, Some(State::Danger { .. }))
            }
            Goal::Rescue => room.objects.iter().any(
                |o| matches!(o.state,Some(State::Captive{barrier}) if usize::from(barrier)==slot),
            ),
            Goal::Recover => room.objects.iter().any(
                |o| matches!(o.state,Some(State::Cargo{holder:Some(h)}) if usize::from(h)==slot),
            ),
            _ => false,
        }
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
    fn cleared_obstacle(&self, slot: u8) -> bool {
        self.objects
            .get(usize::from(slot))
            .is_some_and(|o| o.state == Some(State::Obstacle { cleared: true }))
    }
}
