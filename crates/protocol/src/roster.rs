//! Request/response extension after authenticated v2 admission. IDs are decimal
//! strings because a database key can exceed JavaScript's safe integer range.
use super::*;
use crate::creation::*;

#[derive(Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct CharacterRequest {
    pub version: u16,
    pub request: u32,
    pub command: CharacterCommand,
}
#[derive(Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CharacterCommand {
    Play {
        id: String,
        revision: Option<String>,
        action: Option<crate::play::Move>,
    },
    List {
        archive: bool,
        after: String,
    },
    Inspect {
        id: String,
        select: bool,
    },
    Prepare {
        id: String,
        change: Lifecycle,
    },
    Confirm {
        token: String,
    },
    Explore {
        category: Category,
        offset: u16,
        slot: u16,
    },
    Options {
        category: Category,
        offset: u16,
    },
    Recommend {
        race: u16,
        class: u16,
    },
    Edit {
        category: Category,
        index: u16,
        slot: u16,
    },
    Suggest,
    Review {
        name: String,
        pronouns: Option<String>,
    },
}
#[derive(Clone, Copy, Serialize, Deserialize, TS, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Lifecycle {
    Delete,
    Restore,
    Retire,
}

#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub profile: Option<Box<Preview>>,

    pub id: String,
    pub attributes: [u8; 6],
    pub pronouns: Option<String>,
    pub items: u32,
    pub trained: u32,
}
impl Sheet {
    pub fn valid(&self) -> bool {
        self.profile.as_deref().is_none_or(Preview::valid)
            && character_key(&self.id).is_some()
            && self.attributes.iter().all(|v| (8..=17).contains(v))
            && self.pronouns.as_ref().is_none_or(|s| {
                !s.is_empty()
                    && s.trim() == s
                    && s.len() <= 48
                    && s.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
            })
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, TS, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CharacterState {
    Active,
    Recoverable,
    Expired,
    Retired,
    Deceased,
}

#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    pub background: Option<String>,
    pub attributes: Option<[u8; 6]>,
    pub trained: Option<u32>,
    pub items: u32,
    pub package: Option<String>,
    pub recover_until: Option<String>,
}
#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct CharacterRow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub summary: Option<Box<Summary>>,

    pub id: String,
    pub name: String,
    pub race: Option<String>,
    pub class: Option<String>,
    pub level: Option<u8>,
    pub state: CharacterState,
}
#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RosterPage {
    pub slots: u8,
    pub used: u32,
    pub archive: bool,
    pub more: bool,
    pub rows: Vec<CharacterRow>,
}
#[derive(Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CharacterReply {
    Playing {
        request: u32,
        scene: Box<crate::play::Scene>,
    },
    Roster {
        request: u32,
        page: RosterPage,
    },
    Options {
        request: u32,
        choices: Vec<Choice>,
        more: bool,
    },
    Preview {
        request: u32,
        build: Box<Preview>,
    },
    Suggestion {
        request: u32,
        name: Option<String>,
    },
    Inspected {
        request: u32,
        sheet: Sheet,
        selected: bool,
    },
    Prepared {
        request: u32,
        token: String,
    },
    Saved {
        request: u32,
        id: String,
    },
    Failed {
        request: u32,
        code: CharacterError,
    },
}
#[derive(Clone, Copy, Serialize, Deserialize, TS, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum CharacterError {
    Incompatible,
    Invalid,
    Unavailable,
    RateLimited,
    NoSlot,
    NameTaken,
    Stale,
    InvalidName,
    InvalidPronouns,
    OverBudget,
    Conflict,
    InvalidSkill,
}

pub fn character_key(text: &str) -> Option<std::num::NonZeroU64> {
    let id = text.parse::<std::num::NonZeroU64>().ok()?;
    (id.to_string() == text && i64::try_from(id.get()).is_ok()).then_some(id)
}
impl RosterPage {
    pub fn valid(&self, archive: bool, after: &str) -> bool {
        let mut last = if after.is_empty() {
            0
        } else if let Some(id) = character_key(after) {
            id.get()
        } else {
            return false;
        };
        let label = |value: &String| {
            !value.is_empty()
                && value.len() <= 200
                && value.trim() == value
                && !value.chars().any(char::is_control)
        };
        self.archive == archive
            && self.slots > 0
            && self.rows.len() <= 8
            && (!self.more || !self.rows.is_empty())
            && self.rows.iter().all(|row| {
                let Some(id) = character_key(&row.id) else {
                    return false;
                };
                if id.get() <= last {
                    return false;
                }
                last = id.get();
                row.summary.as_ref().is_none_or(|s| {
                    s.background.as_ref().is_none_or(label)
                        && s.package.as_ref().is_none_or(label)
                        && s.recover_until.as_ref().is_none_or(label)
                        && s.attributes
                            .is_none_or(|a| a.iter().all(|v| (8..=17).contains(v)))
                }) && (row.state == CharacterState::Active) != archive
                    && row.level.is_none_or(|level| (1..=30).contains(&level))
                    && (3..=24).contains(&row.name.len())
                    && valid_label(&row.name)
                    && row.race.as_ref().is_none_or(label)
                    && row.class.as_ref().is_none_or(label)
            })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_roster() {
        let raw =
            r#"{"version":2,"request":1,"command":{"type":"list","archive":false,"after":""}}"#;
        let input: CharacterRequest = serde_json::from_str(raw).unwrap();
        assert_eq!(serde_json::to_string(&input).unwrap(), raw);
        assert!(
            serde_json::from_str::<CharacterRequest>(
                &raw.replace("\"archive\"", "\"owner\":9,\"archive\"")
            )
            .is_err()
        );
        for value in ["0", "+2", "02", "-1", "9223372036854775808"] {
            assert!(character_key(value).is_none())
        }
        let mut page = RosterPage {
            slots: 5,
            used: 1,
            archive: false,
            more: false,
            rows: vec![CharacterRow {
                summary: None,
                id: "9007199254740993".into(),
                name: "Aren".into(),
                race: None,
                class: None,
                level: Some(1),
                state: CharacterState::Active,
            }],
        };
        assert!(page.valid(false, ""));
        assert!(!page.valid(true, ""));
        assert!(!page.valid(false, "9007199254740993"));
        page.rows[0].class = Some("invalid\x1b".into());
        assert!(!page.valid(false, ""));
    }
}
