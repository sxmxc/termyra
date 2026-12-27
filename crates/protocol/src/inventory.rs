//! Private revision-scoped pages, never included in combat pushes.
use serde::{Deserialize, Serialize};
pub use tactics::{InventoryAction, Trade};
pub const VERSION: u16 = 26;
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Custody {
    Personal,
    Loan,
    Pack,
}
pub const PAGE: usize = 48;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bag {
    #[serde(default)]
    pub archived: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acting: Option<(String, String, u8)>,
    #[serde(default)]
    pub journal: Vec<String>,
    #[serde(default)]
    pub xp: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<(u64, String)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop: Option<Shop>,
    pub revision: String,
    pub more: bool,
    #[serde(with = "page")]
    pub rows: Vec<Row>,
    pub load: u16,
    pub capacity: u16,
    pub current: Stats,
    pub gold: u64,
    pub carried: Option<u32>,
    pub bounty: u16,
    pub exit: bool,
    pub combat: bool,
    pub spent: bool,
    pub receipt: Option<Settlement>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Settlement {
    #[serde(default)]
    pub abandoned: bool,
    pub lost: bool,
    pub gold: u32,
    pub bounty: u16,
    pub keys: u8,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stats {
    /// Signed skill, conditional trigger and technique power changes outside the standard rows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<(String, i16, i16)>,
    pub attack: i16,
    pub ac: i16,
    pub die: u8,
    pub bonus: i16,
    pub range: [i16; 2],
    /// Athletics, Stealth and Perception modifiers from training and gear.
    pub skills: [i16; 3],
    pub element: String,
    pub ability: i16,
    pub off: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Treatment {
    pub id: Option<u64>,
    pub name: String,
    pub hp: i16,
    pub after: i16,
    pub cure: Option<String>,
    pub points: u8,
    pub resource: String,
}
impl Treatment {
    pub fn useful(&self) -> bool {
        self.hp > 0 && (self.after > self.hp || self.cure.is_some() || self.points > 0)
    }
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// Custody is independent of expedition loss risk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custody: Option<Custody>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub treatments: Vec<Treatment>,
    /// Only a quick item competes with the acting character's quick action.
    pub quick_use: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient_load: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<Quote>,
    pub key: u32,
    pub name: String,
    pub description: String,
    pub properties: String,
    pub quality: String,
    pub category: u8,
    pub weight: u8,
    pub quantity: u8,
    pub risk: u8,
    pub loose: bool,
    pub worn: Option<u8>,
    pub slot: Option<u8>,
    pub two: bool,
    pub requirement: String,
    pub proposed: Option<Stats>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<Stats>,
    pub receipt: bool,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shop {
    /// Actual equipment of the fitting subject. Sale rows belong to the buyer.
    #[serde(default)]
    pub equipped: Vec<(u8, String)>,
    /// Optional fitting subject. Transaction capacity still belongs to the buyer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fitting: Option<[u16; 2]>,
    pub name: String,
    pub used: u16,
    pub slots: u16,
    pub upgrade: Option<u16>,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quote {
    pub kind: Trade,
    pub unit: u16,
    pub favorite: bool,
    pub deposit_limit: u8,
}
impl Bag {
    pub fn valid(&self) -> bool {
        let safe = |s: &str| s.len() <= 160 && !s.chars().any(char::is_control);
        let stats = |s: &Stats| {
            s.changes.len() <= 64
                && s.changes.iter().all(|(name, a, b)| {
                    safe(name)
                        && !name.is_empty()
                        && a != b
                        && (-100..=100).contains(a)
                        && (-100..=100).contains(b)
                })
                && safe(&s.element)
                && safe(&s.off)
                && s.range[0] >= 0
                && s.range[0] <= s.range[1]
                && (4..=20).contains(&s.die)
                && (-100..=100).contains(&s.bonus)
        };
        self.acting.as_ref().is_none_or(|(name, class, level)| {
            self.combat && safe(name) && safe(class) && (1..=20).contains(level)
        }) && self.archived <= 8
            && self.journal.len() <= 12
            && self.journal.iter().all(|s| tactics::prose(s, 4096))
            && self
                .member
                .as_ref()
                .is_none_or(|(id, name)| *id > 0 && safe(name) && self.carried.is_none())
            && self.shop.as_ref().is_none_or(|s| {
                safe(&s.name)
                    && s.equipped.len() <= 10
                    && s.equipped.iter().enumerate().all(|(i, (slot, name))| {
                        *slot < 10 && safe(name) && !s.equipped[..i].iter().any(|(n, _)| n == slot)
                    })
                    && s.fitting.is_some() == self.member.is_some()
                    && s.used <= s.slots
                    && s.slots <= 90
                    && self.carried.is_none()
                    && !self.combat
            })
            && self.rows.len() <= PAGE
            && (!self.more || !self.rows.is_empty())
            && stats(&self.current)
            && self.rows.iter().all(|r| {
                r.quantity > 0
                    && r.custody.is_none_or(|c| {
                        self.member.is_some()
                            && self.shop.is_none()
                            && !r.receipt
                            && match c {
                                Custody::Personal => true,
                                Custody::Loan => r.worn.is_some(),
                                Custody::Pack => r.worn.is_none(),
                            }
                    })
                    && (!r.quick_use || self.combat && !r.treatments.is_empty())
                    && (r.treatments.is_empty()
                        || (r.key != 0 && !r.loose && !r.receipt && self.shop.is_none()))
                    && r.treatments.len() <= if self.combat { 1 } else { 4 }
                    && r.treatments.iter().enumerate().all(|(i, t)| {
                        safe(&t.name)
                            && !t.name.is_empty()
                            && t.cure.as_deref().is_none_or(safe)
                            && safe(&t.resource)
                            && t.hp >= 0
                            && t.after >= t.hp
                            && t.id != Some(0)
                            && t.id.is_none() == (i == 0)
                            && !r.treatments[..i].iter().any(|x| x.id == t.id)
                    })
                    && match (&self.shop, &r.quote) {
                        (None, None) => true,
                        (Some(_), Some(q)) => {
                            !r.receipt
                                && !r.loose
                                && matches!(
                                    q.kind,
                                    Trade::Buy | Trade::Sell | Trade::Withdraw | Trade::Buyback
                                )
                        }
                        _ => false,
                    }
                    && r.risk <= r.quantity
                    && r.category <= 4
                    && r.worn.into_iter().chain(r.slot).all(|i| i < 10)
                    && r.description.len() <= 320
                    && !r.description.chars().any(char::is_control)
                    && [&r.name, &r.properties, &r.quality, &r.requirement]
                        .into_iter()
                        .all(|x| safe(x))
                    && r.proposed.as_ref().is_none_or(stats)
                    && r.second.as_ref().is_none_or(stats)
            })
    }
}

// Consecutive identical projections differ only by their instance key.
// A reference always denotes one row, never a repeat count.
mod page {
    use super::*;
    use serde::{Deserializer, Serializer, de::Error, ser::SerializeSeq};
    pub fn serialize<S: Serializer>(rows: &[Row], s: S) -> Result<S::Ok, S::Error> {
        let mut out = s.serialize_seq(Some(rows.len()))?;
        let mut previous: Option<Row> = None;
        for row in rows {
            if let Some(p) = &mut previous {
                p.key = row.key;
            }
            if previous.as_ref() == Some(row) {
                out.serialize_element(&row.key)?;
            } else {
                out.serialize_element(row)?;
                previous = Some(row.clone());
            }
        }
        out.end()
    }
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Entry {
        Key(u32),
        Full(Box<Row>),
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Row>, D::Error> {
        let entries = Vec::<Entry>::deserialize(d)?;
        if entries.len() > PAGE {
            return Err(D::Error::custom("inventory page too large"));
        }
        let mut rows: Vec<Row> = Vec::new();
        for entry in entries {
            rows.push(match entry {
                Entry::Full(row) => *row,
                Entry::Key(key) => Row {
                    key,
                    ..rows
                        .last()
                        .ok_or_else(|| D::Error::custom("missing inventory row"))?
                        .clone()
                },
            });
        }
        Ok(rows)
    }
}
