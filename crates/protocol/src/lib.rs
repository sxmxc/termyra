pub mod account;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const VERSION: u16 = 1;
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
