//! Ephemeral events multiplexed with realm replies. Never replay a send.
use super::*;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Player {
    #[serde(default)]
    pub role: Role,
    pub username: String,
    pub id: String,
    pub name: String,
    pub class: String,
    pub level: u8,
}
impl Player {
    pub fn valid(&self) -> bool {
        roster::character_key(&self.id).is_some()
            && public_username(&self.username)
            && valid_label(&self.name)
            && valid_label(&self.class)
            && self.level > 0
    }
}
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Channel {
    Report {
        character: String,
        message: Option<String>,
        reason: u8,
        block: bool,
    },
    Preferences(Participation),
    Block(String),
    Unblock(String),
    Tavern,
    Realm,
    Whisper(String),
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SendChat {
    pub social_version: u8,
    pub request: u32,
    pub channel: Channel,
    pub body: String,
}
pub const REASONS: [&str; 7] = [
    "Harassment or abuse",
    "Hate or discrimination",
    "Threats or disclosure of personal information",
    "Sexual or inappropriate content",
    "Spam or advertising",
    "Inappropriate character or account name",
    "Other",
];
pub fn public_username(s: &str) -> bool {
    (3..=24).contains(&s.len())
        && s.as_bytes()[0].is_ascii_alphabetic()
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && !s.ends_with('_')
        && !s.contains("__")
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Participation {
    pub enabled: bool,
    pub realm: bool,
    pub whispers: bool,
}
impl Default for Participation {
    fn default() -> Self {
        Self {
            enabled: true,
            realm: true,
            whispers: true,
        }
    }
}
pub fn safe(body: &str) -> bool {
    body.len() <= 320
        && !body.trim().is_empty()
        && !body
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "social", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    Notice {
        text: String,
    },
    Staff {
        output: String,
    },
    Reported {
        reference: String,
        verified: bool,
    },
    Preferences {
        role: Role,
        settings: Participation,
        blocked: Vec<Player>,
    },
    Presence {
        online: u16,
        players: Vec<Player>,
        first: bool,
    },
    Message {
        id: String,
        sender: Player,
        channel: Channel,
        body: String,
        minute: u16,
        request: u32,
    },
    Failed {
        request: u32,
    },
}

#[test]
fn no_spoofing_or_unsafe_text() {
    for raw in [
        r#"{"social_version":1,"request":1,"body":"hi","channel":"system"}"#,
        r#"{"social_version":1,"request":1,"body":"hi","channel":"realm","sender":"admin"}"#,
    ] {
        assert!(serde_json::from_str::<SendChat>(raw).is_err());
    }
    for bad in ["", "  ", "\x1b[31m", "a\nb", "a\u{202e}", "\u{9b}"] {
        assert!(!safe(bad));
    }
    assert!(safe(&"é".repeat(160)));
    assert!(!safe(&"é".repeat(161)));
}

#[derive(Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    #[default]
    Player,
    Moderator,
    Administrator,
}
impl Role {
    pub fn badge(self) -> &'static str {
        match self {
            Self::Player => "",
            Self::Moderator => "[MOD] ",
            Self::Administrator => "[ADMIN] ",
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "staff", rename_all = "snake_case", deny_unknown_fields)]
pub enum StaffRequest {
    Login { credential: String },
    Command { line: String },
}
