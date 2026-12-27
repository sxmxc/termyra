//! Shared combat vocabulary. Actor zero denotes the hero. Foes receive
//! monotonically allocated IDs within a group, never recycled on defeat.
use serde::{Deserialize, Serialize};

/// Independent menu bounds for unlocked techniques and distinct usable items.
pub const MAX_TECHNIQUES: usize = 13;
pub const MAX_COMBAT_ITEMS: usize = 8;
/// Keep company pagination and indexed promotion choices within wire bounds.
pub const ROSTER: usize = 12;
pub const MAX_CANDIDATES: usize = 20;
pub const MAX_COMPANY_ROWS: usize = ROSTER + MAX_CANDIDATES;
pub const MAX_OPTIONS: usize = 64;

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
    Use(u32),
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
    /// Stack key and deployed companion key, or None for the acting character.
    Use(u32, Option<u64>),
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
    Advance(u64, u8, Development),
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
    Aegis(u8),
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
    MarkOnHit,
    Parry,
    Pilfer,
    Quarry(u8),
    Reap(u8),
    Remnants(u8),
    Sacrifice,
    Shift,
    Snipe(u8),
    Storm(u8),
    Study,
}

impl Rider {
    pub fn valid(self) -> bool {
        use Rider::*;
        match self {
            Aegis(n) | Fury(n) | Ambush(n) | Snipe(n) | Reap(n) | Remnants(n) | Attune(n)
            | Quarry(n) | Storm(n) => (1..=10).contains(&n),
            _ => true,
        }
    }
}
/// A discipline can grant points at one of the fixed combat resolution points.
/// A defeat may credit the actor who applied the condition instead of the killer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GainOn {
    MainAction {
        free_only: bool,
        exclude_flee: bool,
    },
    Interrupt,
    Defeat {
        required_condition: Option<Condition>,
        applied_by_recipient: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceGain {
    pub on: GainOn,
    pub amount: u8,
    #[serde(default)]
    pub once_per_battle: bool,
}

/// Choice indices correspond to the ordered alternatives in a revision-bound preview.
/// Zero selects the recommendation. Index zero is the promotion to level two.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Development {
    pub retrain: bool,
    pub picks: [u8; 19],
}
impl Development {
    pub fn at(level: u8, choice: u8) -> Self {
        let mut plan = Self::default();
        if let Some(slot) = plan.picks.get_mut(usize::from(level.saturating_sub(2))) {
            *slot = choice
        }
        plan
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Advancement {
    pub plan: Development,
    pub fee: u64,
    pub steps: Vec<Promotion>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechniquePreview {
    pub damage_modifier: i16,
    pub name: String,
    pub level: u8,
    pub resource: String,
    pub cost: u8,
    pub quick: bool,
    pub aim: Aim,
    pub damage: Option<(String, Element)>,
    pub healing: u8,
    pub effect: Effect,
    pub strength: u8,
    pub regrowth_hp: u8,
    pub rider: Option<Rider>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Promotion {
    pub level: u8,
    pub hp: [i16; 2],
    pub proficiency: [i16; 2],
    pub capacity: [u8; 2],
    pub mastery: bool,
    pub techniques: Vec<TechniquePreview>,
    pub gains: Vec<String>,
    pub options: Vec<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Attacker,
    Defender,
    Controller,
    Support,
    Scout,
    Caster,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rank {
    Minion,
    Standard,
    Elite,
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
    Sound,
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
    Retrain,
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
    /// Another named speaker participating in this exchange.
    Guest {
        speaker: String,
        text: String,
    },
    Speech(String),
    Action(String),
    Narration(String),
    PlayerSpeech(String),
    PlayerAction(String),
}
/// Plain narrative paragraphs. Only line feeds may interrupt printable text.
pub fn prose(s: &str, bytes: usize) -> bool {
    !s.is_empty()
        && s.len() <= bytes
        && s.trim() == s
        && s.split("\n\n").all(|paragraph| {
            !paragraph.trim().is_empty() && !paragraph.chars().any(char::is_control)
        })
}
impl Utterance {
    pub fn text(&self) -> &str {
        match self {
            Self::Guest { text: s, .. }
            | Self::Speech(s)
            | Self::Action(s)
            | Self::Narration(s)
            | Self::PlayerSpeech(s)
            | Self::PlayerAction(s) => s,
        }
    }
    pub fn valid(lines: &[Self]) -> bool {
        (1..=12).contains(&lines.len())
            && lines.iter().map(|l| l.text().len()).sum::<usize>() <= 8192
            && lines.iter().all(|l| {
                if let Self::Guest { speaker, .. } = l
                    && (!prose(speaker, 48) || speaker.contains('\n'))
                {
                    return false;
                }
                let s = l.text();
                prose(s, 4096)
            })
    }
}
