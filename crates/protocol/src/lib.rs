pub mod account;
pub mod company;
pub mod creation;
pub mod inspection;
pub mod inventory;
pub mod play;
pub mod roster;
pub mod social;
use serde::{Deserialize, Serialize};

pub const VERSION: u16 = 1;
pub const ENTRY_VERSION: u16 = 3;
/// UTF-8 bytes per complete WebSocket message, including its JSON envelope.
pub const MAX_CLIENT_MESSAGE_BYTES: usize = 8 * 1024;
/// A populated journal and the current scene travel together. Requests remain
/// small even when the character has accumulated many paragraphs of prose.
pub const MAX_SERVER_MESSAGE_BYTES: usize = 256 * 1024;
/// Separate HTTP response ceiling for account and directory requests.
pub const MAX_ACCOUNT_RESPONSE_BYTES: usize = 4096;

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Ruleset {
    NormalV1,
    HardcoreV1,
}

impl Ruleset {
    pub fn permanent_death(self) -> bool {
        matches!(self, Self::HardcoreV1)
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::NormalV1 => "normal_v1",
            Self::HardcoreV1 => "hardcore_v1",
        }
    }
}
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Client {
    Hello { version: u16 },
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Server {
    Welcome {
        version: u16,
        title: String,
        realm: String,
        ruleset: Ruleset,
    },
    Incompatible {
        version: u16,
    },
}
/// Title metadata shared by native configuration and the public branding route.
pub fn abbreviation(title: &str, configured: Option<&str>) -> Option<String> {
    match configured {
        Some(value)
            if (1..=6).contains(&value.len())
                && value.bytes().all(|b| b.is_ascii_alphanumeric()) =>
        {
            Some(value.to_ascii_uppercase())
        }
        Some(_) => None,
        None => Some(
            title
                .split_ascii_whitespace()
                .filter_map(|word| word.bytes().find(u8::is_ascii_alphanumeric))
                .take(3)
                .map(char::from)
                .collect::<String>()
                .to_ascii_uppercase(),
        ),
    }
}

pub fn valid_label(value: &str) -> bool {
    (1..=48).contains(&value.len())
        && value.trim() == value
        && value.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directory_matches_account_contract() {
        let api: serde_json::Value =
            serde_json::from_str(include_str!("../../../docs/api/openapi.json")).unwrap();
        let schema = &api["components"]["schemas"]["RealmInfo"];
        let value = serde_json::to_value(RealmInfo {
            id: "western-isles".into(),
            name: "Western Isles".into(),
            endpoint: "wss://west.example.org:9443/play".into(),
            ruleset: Ruleset::NormalV1,
            available: true,
            details: None,
        })
        .unwrap();
        let fields = value.as_object().unwrap();
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(fields.len(), schema["required"].as_array().unwrap().len());
        for (name, field) in fields {
            assert!(
                schema["required"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|key| key == name)
            );
            assert_eq!(
                schema["properties"][name]["type"],
                if field.is_boolean() {
                    "boolean"
                } else {
                    "string"
                }
            );
        }
        assert_ne!(VERSION, ENTRY_VERSION);
        assert!(
            serde_json::from_str::<Entry>(r#"{"version":2,"ticket":"invalid","owner":1}"#).is_err()
        );
    }

    #[test]
    fn branding() {
        assert_eq!(
            abbreviation("The Broken Crown", None).as_deref(),
            Some("TBC")
        );
        assert_eq!(abbreviation("Example", Some("ag2")).as_deref(), Some("AG2"));
        assert_eq!(abbreviation("Example", Some("a\nb")), None);
    }

    #[test]
    fn closed_contract() {
        assert!(Ruleset::HardcoreV1.permanent_death());
        assert!(!Ruleset::NormalV1.permanent_death());
        for rule in [Ruleset::HardcoreV1, Ruleset::NormalV1] {
            assert_eq!(serde_json::to_value(rule).unwrap(), rule.key());
        }
        for raw in [
            r#"{"type":"hello","version":-1}"#,
            r#"{"type":"hello","version":1,"admin":true}"#,
            r#"{"type":"move"}"#,
        ] {
            assert!(serde_json::from_str::<Client>(raw).is_err());
        }
        assert_eq!(
            serde_json::to_string(&Client::Hello { version: 1 }).unwrap(),
            r#"{"type":"hello","version":1}"#
        );
        assert!(!valid_label("a\x1b[2J"));
    }
}

/// Public directory and entry protocol. Diagnostic hello v1 remains unchanged.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealmInfo {
    pub endpoint: String,
    pub id: String,
    pub name: String,
    pub ruleset: Ruleset,
    pub available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<RealmStatus>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealmStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software: Option<Software>,
    pub status: Availability,
    pub players: Option<u16>,
    pub capacity: std::num::NonZeroU16,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Availability {
    Provisioning,
    Starting,
    Online,
    Full,
    Draining,
    Maintenance,
    Offline,
    Disabled,
    Stale,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub version: u16,
    pub ticket: String,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Admission {
    Entered { realm: String, ruleset: Ruleset },
    Rejected,
    Restricted { notice: String },
    Unavailable,
    Incompatible { version: u16 },
}

/// Private account to realm response. Never serialize to players or logs.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lease {
    pub username: String,
    pub account: i64,
    pub secret: String,
    pub seconds: u16,
}

pub fn valid_secret(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod client_validation;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Software {
    pub accounts: String,
    pub server: Option<String>,
    pub content: Option<u32>,
    pub contracts: Option<Contracts>,
}
impl Software {
    pub fn valid(&self) -> bool {
        std::iter::once(&self.accounts)
            .chain(self.server.iter())
            .all(|s| {
                (1..=64).contains(&s.len())
                    && s.bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b".+-".contains(&c))
            })
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contracts {
    pub base: u16,
    pub entry: u16,
    pub character: u16,
    pub roster: u16,
    pub gameplay: u16,
    pub inspection: u16,
    pub inventory: u16,
}
pub const CONTRACTS: Contracts = Contracts {
    base: VERSION,
    entry: ENTRY_VERSION,
    character: creation::CHARACTER_VERSION,
    roster: roster::ROSTER_VERSION,
    gameplay: play::PLAY_VERSION,
    inspection: inspection::VERSION,
    inventory: inventory::VERSION,
};
