//! Pure character rules. All entropy, time, ownership and I/O live outside the engine.
pub mod adventure;
pub mod combat;
pub mod content;
pub mod creation;
pub mod resolution;
use serde::{Deserialize, Serialize};

pub const LEVEL_CAP: u8 = 20;
pub const SPECIALIZATION_LEVEL: u8 = 5;
pub const NATURAL_CAP: u8 = 20;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Attribute {
    Strength,
    Dexterity,
    Constitution,
    Intelligence,
    Wisdom,
    Charisma,
}
pub const ATTRIBUTES: [Attribute; 6] = [
    Attribute::Strength,
    Attribute::Dexterity,
    Attribute::Constitution,
    Attribute::Intelligence,
    Attribute::Wisdom,
    Attribute::Charisma,
];

pub fn modifier(score: u8) -> i16 {
    (i16::from(score) - 10).div_euclid(2)
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rank {
    Untrained,
    Trained,
    Expert,
    Master,
}
impl Rank {
    pub fn bonus(self, proficiency: i16) -> i16 {
        match self {
            Self::Untrained => 0,
            Self::Trained => proficiency,
            Self::Expert => proficiency * 3 / 2,
            Self::Master => proficiency * 2,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Allocation {
    pub purchased: [u8; 6],
    pub plus_two: Attribute,
    pub plus_one: Attribute,
}
#[derive(Debug, PartialEq, Eq)]
pub enum AllocationError {
    OutOfRange,
    OverBudget,
    SameAttribute,
}
pub const PURCHASE_COSTS: [u8; 8] = [0, 1, 2, 3, 4, 5, 7, 9];
impl Allocation {
    pub fn remaining(&self) -> Result<u8, AllocationError> {
        if self.plus_one == self.plus_two {
            return Err(AllocationError::SameAttribute);
        }
        self.purchased.iter().try_fold(27u8, |left, score| {
            let cost = PURCHASE_COSTS
                .get(usize::from(score.wrapping_sub(8)))
                .ok_or(AllocationError::OutOfRange)?;
            left.checked_sub(*cost).ok_or(AllocationError::OverBudget)
        })
    }
    pub fn starting(&self) -> Result<[u8; 6], AllocationError> {
        self.remaining()?;
        let mut result = self.purchased;
        result[self.plus_two as usize] += 2;
        result[self.plus_one as usize] += 1;
        Ok(result)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum NameError {
    Length,
    Format,
    Reserved,
}
/// Return the canonical uniqueness key without modifying the display spelling.
pub fn name_key(name: &str) -> Result<String, NameError> {
    if !(3..=24).contains(&name.len()) {
        return Err(NameError::Length);
    }
    let mut previous = true;
    let mut space = false;
    for c in name.bytes() {
        if c.is_ascii_alphabetic() {
            previous = false;
            continue;
        }
        if previous || !matches!(c, b' ' | b'-' | 39) || (c == b' ' && space) {
            return Err(NameError::Format);
        }
        previous = true;
        space |= c == b' ';
    }
    if previous {
        return Err(NameError::Format);
    }
    let key = name.to_ascii_lowercase();
    let joined: String = key.chars().filter(char::is_ascii_alphabetic).collect();
    if [
        "admin",
        "administrator",
        "moderator",
        "gamemaster",
        "system",
        "server",
        "support",
        "staff",
        "developer",
        "dungeonmaster",
    ]
    .iter()
    .any(|role| joined.contains(role))
        || key.split(' ').any(|part| {
            let compact: String = part.chars().filter(char::is_ascii_alphabetic).collect();
            matches!(compact.as_str(), "gm" | "dm" | "mod" | "root" | "dev")
        })
        || key
            .split([' ', '-', char::from(39)])
            .any(|word| matches!(word, "gm" | "dm" | "mod" | "root" | "dev"))
    {
        return Err(NameError::Reserved);
    }
    Ok(key)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CharacterId(pub std::num::NonZeroU64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CompanionId(pub std::num::NonZeroU64);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Company {
    founder: CharacterId,
    roster: Vec<CompanionId>,
    active: Vec<CompanionId>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum PartyError {
    Full,
    Duplicate,
    Unknown,
}
impl Company {
    pub fn new(founder: CharacterId) -> Self {
        Self {
            founder,
            roster: vec![],
            active: vec![],
        }
    }
    pub fn founder(&self) -> CharacterId {
        self.founder
    }
    pub fn roster(&self) -> &[CompanionId] {
        &self.roster
    }
    pub fn active(&self) -> &[CompanionId] {
        &self.active
    }
    pub fn add(&mut self, id: CompanionId) -> Result<(), PartyError> {
        if self.roster.contains(&id) {
            return Err(PartyError::Duplicate);
        }
        if self.roster.len() >= 12 {
            return Err(PartyError::Full);
        }
        self.roster.push(id);
        Ok(())
    }
    pub fn dismiss(&mut self, id: CompanionId) -> Result<(), PartyError> {
        if !self.roster.contains(&id) {
            return Err(PartyError::Unknown);
        }
        self.roster.retain(|v| *v != id);
        self.active.retain(|v| *v != id);
        Ok(())
    }
    pub fn deploy(&mut self, ids: &[CompanionId]) -> Result<(), PartyError> {
        if ids.len() > 3 {
            return Err(PartyError::Full);
        }
        for (i, id) in ids.iter().enumerate() {
            if !self.roster.contains(id) {
                return Err(PartyError::Unknown);
            }
            if ids[..i].contains(id) {
                return Err(PartyError::Duplicate);
            }
        }
        self.active = ids.to_vec();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert_eq!(name_key("Maer O'Kell").unwrap(), "maer o'kell");
        for s in [
            "Li",
            "-Ada",
            "Ada ",
            "Ada--Lee",
            "Ada- Li",
            "A B C",
            "Åda",
            "Ada1",
            "Ada_Lee",
            "A'd-min",
            "Game Master",
            "GM Tal",
            "G-M Tal",
            "M-od",
            "Support",
            "Lord MoDerAtOr",
            "abcdefghijklmnopqrstuvwxyz",
        ] {
            assert!(name_key(s).is_err(), "{s}")
        }
    }
    #[test]
    fn points() {
        assert_eq!(
            [7, 8, 9, 10, 11, 12, 17].map(modifier),
            [-2, -1, -1, 0, 0, 1, 3]
        );
        assert_eq!(
            [Rank::Untrained, Rank::Trained, Rank::Expert, Rank::Master].map(|rank| rank.bonus(2)),
            [0, 2, 3, 4]
        );
        let mut a = Allocation {
            purchased: [8; 6],
            plus_two: Attribute::Strength,
            plus_one: Attribute::Wisdom,
        };
        for score in 0..=255 {
            a.purchased[0] = score;
            assert_eq!(
                a.remaining().ok(),
                (8..=15)
                    .zip([27, 26, 25, 24, 23, 22, 20, 18])
                    .find(|(n, _)| *n == score)
                    .map(|x| x.1)
            );
        }
        a.purchased = [15; 6];
        assert_eq!(a.remaining(), Err(AllocationError::OverBudget));
        a.purchased = [15, 15, 15, 8, 8, 8];
        assert_eq!(a.starting().unwrap(), [17, 15, 15, 8, 9, 8]);
        a.plus_one = a.plus_two;
        assert_eq!(a.remaining(), Err(AllocationError::SameAttribute));
    }
    #[test]
    fn company() {
        let mut party = Company::new(CharacterId(1.try_into().unwrap()));
        let members: Vec<_> = (1u64..=13)
            .map(|n| CompanionId(n.try_into().unwrap()))
            .collect();
        assert!(party.roster().is_empty() && party.active().is_empty());
        for id in &members[..12] {
            party.add(*id).unwrap()
        }
        party.deploy(&members[..3]).unwrap();
        let old = party.clone();
        assert_eq!(party.add(members[12]), Err(PartyError::Full));
        assert_eq!(party.deploy(&members[..4]), Err(PartyError::Full));
        assert_eq!(party.deploy(&members[12..]), Err(PartyError::Unknown));
        assert_eq!(party.deploy(&[members[1]; 2]), Err(PartyError::Duplicate));
        assert_eq!(party, old);
        party.deploy(&[]).unwrap();
    }
}
pub mod encounter;
