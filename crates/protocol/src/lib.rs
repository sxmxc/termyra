pub mod account;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const VERSION: u16 = 1;
pub const ENTRY_VERSION: u16 = 2;
pub const LIMIT: usize = 4096;

#[derive(Debug, Copy, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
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
#[derive(Debug, Serialize, Deserialize, TS, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Client {
    Hello { version: u16 },
}

#[derive(Debug, Serialize, Deserialize, TS, PartialEq)]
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
#[derive(Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RealmInfo {
    pub endpoint: String,
    pub id: String,
    pub name: String,
    pub ruleset: Ruleset,
    pub available: bool,
}

#[derive(Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub version: u16,
    pub ticket: String,
}

#[derive(Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Admission {
    Entered { realm: String, ruleset: Ruleset },
    Rejected,
    Unavailable,
    Incompatible { version: u16 },
}

/// Private account to realm response. Never serialize to players or logs.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lease {
    pub account: i64,
    pub secret: String,
    pub seconds: u16,
}

pub fn valid_secret(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|b| b.is_ascii_hexdigit())
}
