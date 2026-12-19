//! Private revision-scoped pages, never included in combat pushes.
use serde::{Deserialize, Serialize};
pub use tactics::InventoryAction;
pub const VERSION: u16 = 13;
pub const PAGE: usize = 5;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bag {
    pub revision: String,
    pub more: bool,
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
    pub lost: bool,
    pub gold: u32,
    pub bounty: u16,
    pub keys: u8,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Stats {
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
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub key: u32,
    pub name: String,
    pub description: String,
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
    pub tonic: Option<u8>,
    pub healed: Option<i16>,
    pub receipt: bool,
}
impl Bag {
    pub fn valid(&self) -> bool {
        let safe = |s: &str| s.len() <= 160 && !s.chars().any(char::is_control);
        let stats = |s: &Stats| {
            safe(&s.element)
                && safe(&s.off)
                && s.range[0] >= 0
                && s.range[0] <= s.range[1]
                && (4..=20).contains(&s.die)
                && (-100..=100).contains(&s.bonus)
        };
        self.rows.len() <= PAGE
            && (!self.more || self.rows.len() == PAGE)
            && stats(&self.current)
            && self.rows.iter().all(|r| {
                r.quantity > 0
                    && r.risk <= r.quantity
                    && r.category <= 4
                    && r.worn.into_iter().chain(r.slot).all(|i| i < 10)
                    && [&r.name, &r.description, &r.quality, &r.requirement]
                        .into_iter()
                        .all(|x| safe(x))
                    && r.proposed.as_ref().is_none_or(stats)
                    && r.second.as_ref().is_none_or(stats)
            })
    }
}
