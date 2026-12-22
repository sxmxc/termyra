//! Shared combat vocabulary. Actor zero denotes the hero. Foes receive
//! monotonically allocated IDs within the room, never recycled on defeat.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Element {
    Slashing,
    Piercing,
    Bludgeoning,
    Radiant,
    Nature,
    Sonic,
    Void,
    Arcane,
    Cold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Affinity {
    Weak,
    Resist,
    Immune,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Aim {
    One,
    Pair,
    All,
    SelfOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Effect {
    None,
    Interrupt,
    Expose,
    Iron,
    Sanctuary,
    Weaken,
    Root,
    Mark,
    Cleanse,
    Entangle,
    Regrowth,
    Veil,
    Curse,
    Leech,
    Slow,
    Ward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Intent {
    Attack,
    Distract,
    Brace,
    Cover,
    Crush,
    Mend,
    Alarm,
    Rally,
    Toll,
    Sing,
    Banner,
    Burrow,
    Surface,
    Interrupted,
    Prepare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Skill {
    Aid,
    Weapon,
    Ability(u8),
    Drink(u8),
    Defend,
    Flee,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Reason {
    Depleted,
    Full,
    Spent,
    NeedPair,
    Trapped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Condition {
    Guard,
    Ward,
    Counter,
    Weaken,
    Expose,
    Root,
    Mark,
    Burn,
    Slow,
    Curse,
    Regrowth,
    Veil,
    Armor,
    Exhaustion,
    Wounds,
    Downed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BattleResult {
    Victory,
    Escaped,
    Downed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Trigger {
    BreakMark,
    Brace,
    Rescue,
    Disrupt,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Fact {
    Initiative(i16),
    Used(Skill),
    Hit(i16, i16, i16, bool, i16),
    Miss(i16, i16, i16),
    Block,
    Absorb(i16),
    Trait(Element, Affinity),
    Heal(i16),
    Points(i16),
    Applied(Condition, u8),
    Expired(Condition),
    Intent(Intent),
    Interrupted,
    Gear(Trigger, u8),
    Fizzle,
    Summon,
    Defeated,
    Escape(i16, i16, i16, bool),
    Damage(i16),
    Ready,
    Empowered,
    Save(i16),
}
impl Intent {
    pub fn channel(self) -> bool {
        matches!(self, Self::Mend | Self::Alarm | Self::Toll | Self::Sing)
    }
    pub fn heavy(self) -> bool {
        matches!(self, Self::Crush | Self::Surface)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub encounter: u8,
    pub skill: Skill,
    /// Unused slots are zero. Area targets are derived at the supplied revision.
    pub targets: [u16; 2],
}
/// Round, source, recipient and result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record(pub u32, pub u16, pub u16, pub Fact);

/// Stack keys are scoped to a character and revision. The second ring is an
/// explicit choice. Other equipment has one authored destination.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum InventoryAction {
    /// Member, stack key and ring preference. None removes worn gear.
    Outfit(u64, u32, Option<bool>),
    Trade(Trade, u32, u8, u16),
    Equip(u32, bool),
    Remove(u32),
    Collect(u32, u8),
    Drop(u32, u8),
    /// Tonic index and deployed companion key, or None for the acting character.
    Drink(u8, Option<u64>),
}

/// The key identifies a listing within the locked revision. The realm
/// independently verifies both quantity and quoted unit price.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Trade {
    Buy,
    Sell,
    Buyback,
    Deposit,
    Withdraw,
    Expand,
    Favorite,
}

/// Stable, founder-scoped member keys. Zero denotes the founder for formation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum CompanyAction {
    Advance(u64, u8, u8),
    Hire(u64, u16),
    Reserve(u64),
    Deploy(u64),
    Swap(u64, u64),
    Rank(u64),
    Dismiss(u64),
}

/// Additional resolution for a trained technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rider {
    Aegis,
    Ambush(u8),
    Attune(u8),
    Bind,
    Bulwark,
    Cadence,
    Chorus,
    Decoy,
    Dread,
    Feint,
    Fury(u8),
    Hound,
    Parry,
    Pilfer,
    Quarry(u8),
    Reap(u8),
    Remnants(u8),
    Sacrifice,
    Sentence,
    Shift,
    Snipe(u8),
    Storm(u8),
    Study,
}

impl Rider {
    pub fn valid(self) -> bool {
        use Rider::*;
        match self {
            Fury(n) | Ambush(n) | Snipe(n) | Reap(n) | Remnants(n) | Attune(n) | Quarry(n)
            | Storm(n) => (1..=10).contains(&n),
            _ => true,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unlock {
    pub strength: u8,
    pub regrowth_hp: u8,
    pub level: u8,
    pub name: String,
    pub cost: u8,
    pub resource: String,
    pub aim: Aim,
    pub effect: Effect,
    pub rider: Option<Rider>,
}

/// Revision-scoped projection. Choice 6 batches earned levels after path selection.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Promotion(
    pub u8,
    pub u8,
    pub [i16; 2],
    pub [i16; 2],
    pub String,
    pub Vec<Unlock>,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Attacker,
    Defender,
    Controller,
    Support,
    Scout,
    Caster,
    Keeper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rank {
    Minion,
    Standard,
    Elite,
    Keeper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variant {
    Armored,
    Frenzied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verb {
    Talk,
    Help,
    Threaten,
    Persuade,
    Secure,
    Calm,
    Free,
    Present,
    Investigate,
    Consecrate,
    Silence,
    Vent,
    Interpret,
    Sneak,
    Brace,
    Examine,
    Read,
    Search,
    Open,
    Close,
    Pick,
    Unlock,
    Force,
    Disarm,
    Move,
    Pull,
    Pray,
    Take,
    Loot,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Service {
    Merchant,
    Board,
    Rest,
    Sheet,
    Recruit,
    Journal,
}

/// One ordered, uninterrupted part of a conversation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Utterance {
    Speech(String),
    Action(String),
    Narration(String),
    PlayerSpeech(String),
    PlayerAction(String),
}
impl Utterance {
    pub fn text(&self) -> &str {
        match self {
            Self::Speech(s)
            | Self::Action(s)
            | Self::Narration(s)
            | Self::PlayerSpeech(s)
            | Self::PlayerAction(s) => s,
        }
    }
    pub fn valid(lines: &[Self]) -> bool {
        (1..=12).contains(&lines.len())
            && lines.iter().map(|l| l.text().len()).sum::<usize>() <= 1200
            && lines.iter().all(|l| {
                let s = l.text();
                !s.is_empty() && s.len() <= 800 && s.trim() == s && !s.chars().any(char::is_control)
            })
    }
}
