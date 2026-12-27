//! Gameplay v37 addresses usable items by revision-bound inventory stack key.
fn initial_level() -> u8 {
    1
}
use super::*;
pub use tactics::Utterance;
fn valid_reply(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 48
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn reply_key<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let key = String::deserialize(d)?;
    if valid_reply(&key) {
        Ok(key)
    } else {
        Err(serde::de::Error::custom("invalid reply key"))
    }
}

pub const PLAY_VERSION: u16 = 37;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    Wait,
    Engage(u8),
    Retreat(Heading),
    Arrive,
    Talk(u32),
    Reply(#[serde(deserialize_with = "reply_key")] String),
    Leave,
    Parley,
    Lead(u16),
    Company(tactics::CompanyAction),
    Inventory(tactics::InventoryAction),
    Decide(Decision),
    Depart(u32),
    Story(u32),
    Interact(u8, Verb),
    North,
    South,
    East,
    West,

    Take,
    TakeGold,
    Extract,
    Abandon,
    Rest,
    DeathSave,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Heading {
    North,
    South,
    East,
    West,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journey {
    #[serde(default)]
    pub explore: bool,
    #[serde(default)]
    pub story: bool,
    pub level: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub referral: bool,
    pub destination: u8,
    pub name: String,
    pub id: u32,
    pub rooms: u8,
    pub threat: u8,
    pub bounty: u16,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DungeonBoard {
    pub destinations: Vec<Destination>,
    pub journeys: Vec<Journey>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tavern {
    #[serde(default)]
    pub pending: Vec<Pending>,
    #[serde(default)]
    pub load: [u16; 2],
    #[serde(default)]
    pub suggested_tier: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub party: Vec<PartyMember>,
    pub services: Vec<Service>,
    pub board: DungeonBoard,
    pub hardcore: bool,
    pub rest_seconds: u32,
    pub rest_gold: u32,
    pub rest_points: u8,
    pub rested: bool,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pending {
    pub member: u64,
    pub name: String,
    pub class: String,
    pub from: u8,
    pub earned: u8,
    pub opportunities: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceView {
    pub action: Move,
    pub label: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PlayState {
    Combat(Box<Combat>),
    Tavern(Tavern),
    Expedition {
        map: Vec<[i16; 2]>,
        exploration: Box<Exploration>,

        details: Vec<String>,
        choices: Vec<ChoiceView>,
    },
    Memorial,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Ending {
    /// Only fields that can change during the final decision. The preceding
    /// encounter supplies the stable roster and action definitions.
    Battle {
        result: BattleResult,
        round: u32,
        foes: Vec<FinalFoe>,
        effects: Vec<(Condition, u8)>,
        records: Vec<Record>,
    },
    Save {
        roll: i16,
        saves: [u8; 2],
    },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct FinalFoe(pub u16, pub i16, pub i16, pub Vec<(Condition, u8)>);
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub thresholds: [u32; 20],
    #[serde(default)]
    pub story: StoryView,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ailments: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fatal: Option<u8>,
    #[serde(default = "initial_level")]
    pub level: u8,
    pub next: Option<u32>,
    #[serde(default)]
    pub earned: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Ending>,
    pub revision: String,
    pub location: String,
    pub description: String,
    pub hp: u16,
    pub max_hp: u16,
    pub armor: u16,
    pub resource: String,
    pub points: u8,
    pub capacity: u8,
    pub gold: String,
    pub xp: String,
    pub supplies: u16,
    pub log: Vec<String>,
    pub state: PlayState,
}
impl Scene {
    pub fn valid(&self) -> bool {
        let number = |n: &String| n.parse::<u64>().is_ok_and(|i| i.to_string() == *n);
        let label = |s: &str| {
            !s.is_empty() && s.trim() == s && s.len() <= 200 && !s.chars().any(char::is_control)
        };
        let valid_end = match &self.result {
            None => true,
            Some(Ending::Battle {
                round,
                foes,
                records,
                result,
                effects,
                ..
            }) => {
                *round > 0
                    && valid_effects(effects)
                    && (1..=4).contains(&foes.len())
                    && records.len() <= 48
                    && *result != BattleResult::Downed
                    && foes.iter().all(|f| {
                        f.0 > 0
                            && f.1 >= 0
                            && (1..=32).contains(&f.2)
                            && (*result != BattleResult::Victory || f.1 == 0)
                    })
            }
            Some(Ending::Save { roll, saves }) => {
                (1..=20).contains(roll) && saves.contains(&3) && saves.iter().all(|&n| n <= 3)
            }
        };
        valid_end
            && self.story.valid()
            && (1..=20).contains(&self.level)
            && self.story.service.is_none_or(|s| {
                matches!(&self.state, PlayState::Tavern(t) if s==Service::Retrain || t.services.contains(&s))
                    && self.story.dialogue.is_none()
            })
            && (!self.story.opening||matches!(self.state,PlayState::Tavern(_))&&self.story.dialogue.is_none()) && number(&self.revision)
            && self.ailments.len() <= 4
            && self.ailments.iter().all(|a| label(a))
            && self.fatal.is_none_or(|n| (2..=9).contains(&n))
            && number(&self.gold)
            && self.thresholds[0] == 0
            && self.thresholds.windows(2).all(|w| w[0] < w[1])
            && number(&self.xp)
            && self.hp <= self.max_hp
            && self.max_hp > 0
            && self.points <= self.capacity
            && self.capacity > 0
            && label(&self.location)&&label(&self.resource)&&prose(&self.description, 12288)&&self.log.iter().all(|s|prose(s,12288))
            && match &self.state {
                PlayState::Combat(b) => b.valid() && (self.hp > 0 || b.saves.is_some()),
                PlayState::Tavern(t) => {
                    let board = &t.board;
                    self.hp > 0
                        && t.pending.len() <= 13
                        && t.pending.iter().enumerate().all(|(i,m)| {
                            m.from > 0 && m.from < m.earned && m.earned <= 20
                                && label(&m.name) && label(&m.class) && label(&m.opportunities)
                                && !t.pending[..i].iter().any(|p|p.member == m.member)
                        })
                        && t.suggested_tier <= 5
                        && party_valid(&t.party)
                        && !board.journeys.is_empty()
                        && t.rest_points <= self.capacity
                        && !t.services.is_empty()
                        && t.services
                            .iter()
                            .enumerate()
                            .all(|(i, s)| !t.services[..i].contains(s))
                        && board.destinations.iter().all(|d| {
                            d.family_id.as_ref().is_none_or(|s| label(s)) && d.boss.as_ref().is_none_or(|s| label(s))
                                && prose(&d.objective,4096)&& [&d.family, &d.warning]
                                    .into_iter()
                                    .all(|s| label(s))
                        })
                        && board.journeys.iter().enumerate().all(|(i, c)| {
                            label(&c.name)
                                && usize::from(c.destination) < board.destinations.len()
                                && (if c.story { 2 } else { 5 }..=22).contains(&c.rooms)
                                && (1..=20).contains(&c.level)
                                && c.threat <= 5
                                && !board.journeys[..i]
                                    .iter()
                                    .any(|d| d.story == c.story && d.id == c.id)
                        })
                }
                PlayState::Expedition {
                    details,
                    choices,
                    map,
                    exploration,
                } => {
                    party_valid(&exploration.party)
                        && exploration.scouts.len() == exploration.party.len()
                        && (exploration.members.is_empty()
                            || exploration.members.len() + 1 == exploration.party.len()
                                && exploration.members.iter().all(|k| *k > 0))
                        && (exploration.lead == 0
                            || exploration.party.iter().any(|m| m.0 == exploration.lead))
                        && exploration.valid()
                        && exploration.objects.iter().enumerate().all(|(slot, o)| {
                            o.person.is_none_or(|id| {
                                self.story.people.iter().any(|p| p.0 == id && p.1 == o.name)
                                    && o.actions.contains(&Verb::Talk)
                                    && !exploration.objects[..slot]
                                        .iter()
                                        .any(|v| v.person == Some(id))
                            })
                        })
                        && self
                            .story
                            .people
                            .iter()
                            .all(|p| exploration.objects.iter().any(|o| o.person == Some(p.0)))
                        && exploration.rooms.len() == map.len()
                        && !map.is_empty()
                        && map.len() <= 128
                        && map
                            .iter()
                            .all(|xy| xy.iter().all(|v| v.unsigned_abs() <= 128))
                        && details.iter().all(|s|prose(s,12288))
                        && choices.iter().enumerate().all(|(i, c)| {
                            !matches!(c.action, Move::Depart(_) | Move::Rest)
                                && label(&c.label)
                                && !choices[..i].iter().any(|b| b.action == c.action)
                        })
                }
                PlayState::Memorial => self.hp == 0,
            }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Destination {
    pub family_id: Option<String>,
    pub objective: String,
    pub family: String,
    pub boss: Option<String>,
    pub warning: String,
}
pub use tactics::Verb;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Visible {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<u32>,
    pub document: Option<u8>,
    pub read: bool,
    pub key: Option<String>,
    pub name: String,
    pub aliases: Vec<String>,
    pub state: String,
    pub detail: Option<String>,
    pub actions: Vec<Verb>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unavailable: Vec<(Verb, String)>,
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Link {
    Open,
    Closed,
    Locked,
    Secret,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultView {
    pub verb: Verb,
    pub discovery: bool,
    pub gold: u8,
    pub damage: u8,
    pub check: Option<Check>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub skill: String,
    pub die: i16,
    pub modifier: i16,
    /// Combined training, equipment and path contribution, included in modifier.
    pub skill_bonus: i16,
    pub target: i16,
    pub success: bool,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForcePreview {
    pub slot: u8,
    pub hp: i16,
    pub effect: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exploration {
    #[serde(default)]
    pub explore: bool,
    #[serde(default)]
    pub engage: Vec<(u8, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recent: Vec<String>,
    #[serde(default)]
    pub withdrawal: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<String>,
    pub risks: Vec<ForcePreview>,
    pub completion_xp: u32,
    pub bonus_xp: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scouts: Vec<[i16; 4]>,
    /// Owned companion keys in deployed order, excluding the player.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<u64>,
    #[serde(default)]
    pub lead: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub party: Vec<PartyMember>,
    /// Visited room name and known unfinished business in map order.
    pub rooms: Vec<(String, Option<String>)>,
    pub dungeon: String,
    pub objective: String,
    pub carried: u32,
    pub keys: Vec<String>,
    pub objects: Vec<Visible>,
    pub links: Vec<([i16; 2], [i16; 2], Link)>,
    pub markers: Vec<([i16; 2], char)>,
    pub outcome: Option<ResultView>,
}
impl Exploration {
    fn valid(&self) -> bool {
        let safe = |s: &String| !s.is_empty() && s.len() <= 160 && !s.chars().any(char::is_control);
        let point = |p: &[i16; 2]| p.iter().all(|v| v.unsigned_abs() <= 22);
        self.engage.len() <= 22
            && self.engage.iter().enumerate().all(|(i, (id, name))| {
                *id < 22 && safe(name) && self.engage[..i].iter().all(|(j, _)| j != id)
            })
            && self.risks.len() <= self.objects.len()
            && self.risks.iter().enumerate().all(|(i, p)| {
                p.hp >= 0
                    && safe(&p.effect)
                    && !self.risks[..i].iter().any(|q| q.slot == p.slot)
                    && self
                        .objects
                        .get(usize::from(p.slot))
                        .is_some_and(|o| o.actions.contains(&Verb::Force))
            })
            && self.recent.len() <= 4
            && self.recent.iter().all(|s| prose(s, 4096))
            && self.terms.as_ref().is_none_or(safe)
            && safe(&self.dungeon)
            && prose(&self.objective, 2048)
            && self
                .rooms
                .iter()
                .all(|(name, hint)| safe(name) && hint.as_ref().is_none_or(|s| prose(s, 2048)))
            && self.keys.iter().all(safe)
            && self.objects.len() <= 20
            && self.objects.iter().filter(|o| o.person.is_none()).count() <= 8
            && self.objects.iter().all(|o| {
                safe(&o.name)
                    && o.document
                        .is_none_or(|n| usize::from(n) < self.objects.len())
                    && o.key.as_ref().is_none_or(safe)
                    && prose(&o.state, 2048)
                    && o.detail.as_ref().is_none_or(|s| prose(s, 4096))
                    && o.aliases.iter().all(safe)
                    && o.unavailable.len() <= 8
                    && o.unavailable.iter().enumerate().all(|(i, (v, why))| {
                        prose(why, 2048)
                            && !o.actions.contains(v)
                            && !o.unavailable[..i].iter().any(|(a, _)| a == v)
                    })
            })
            && self.links.len() <= 44
            && self.links.iter().all(|(a, b, _)| {
                point(a) && point(b) && a[0].abs_diff(b[0]) + a[1].abs_diff(b[1]) == 1
            })
            && self
                .markers
                .iter()
                .all(|(p, c)| point(p) && matches!(c, 'E' | '!' | 'B' | '$'))
            && self
                .outcome
                .as_ref()
                .and_then(|o| o.check.as_ref())
                .is_none_or(|c| {
                    safe(&c.skill)
                        && (1..=20).contains(&c.die)
                        && (-10..=30).contains(&c.modifier)
                        && (0..=18).contains(&c.skill_bonus)
                        && c.success == (c.die + c.modifier >= c.target)
                        && (5..=30).contains(&c.target)
                })
    }
}

pub use tactics::*;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combat {
    #[serde(default)]
    pub retreats: Vec<(Heading, String)>,
    /// Other members' use of discipline-local ability numbers in the log.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub casts: Vec<(u16, u8, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<(u16, Vec<(Condition, u8)>)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assists: Vec<(Skill, Vec<(u16, u8)>)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub party: Vec<PartyMember>,
    pub encounter: u8,
    pub round: u32,
    pub boss: bool,
    pub menu: String,
    pub quick: bool,
    pub order: Vec<u16>,
    pub next: Vec<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delayed: Vec<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired: Vec<(u16, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consumed: Vec<(u32, String)>,
    pub serial: u64,
    pub hardcore: bool,
    pub foes: Vec<Opponent>,
    pub effects: Vec<(Condition, u8)>,
    pub actions: Vec<OptionView>,
    pub records: Vec<Record>,
    pub escape: (String, i16, i16, u16),
    pub saves: Option<[u8; 2]>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opponent {
    pub species: String,
    pub ranged: bool,
    pub mend: u8,
    pub cover: u8,
    pub brace: u8,
    pub armored: u8,
    pub frenzy: u8,
    pub frenzy_percent: u8,
    pub burn_hp: u8,
    pub burn_turns: u8,
    pub level: u8,
    pub rank: Rank,
    pub role: Role,
    pub variant: Option<Variant>,
    pub id: u16,
    pub name: String,
    pub hp: i16,
    pub max: i16,
    pub ac: i16,
    pub intent: Intent,
    pub target: u16,
    pub effects: Vec<(Condition, u8)>,
    pub known: Vec<(Element, Affinity)>,
    pub initiative: i16,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionView {
    pub strength: u8,
    pub regrowth_hp: u8,
    /// General item effects, independent of the current actor's projected benefit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_effect: Option<String>,
    #[serde(rename = "x", default, skip_serializing_if = "Option::is_none")]
    pub rider: Option<Rider>,
    #[serde(rename = "s")]
    pub skill: Skill,
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "a")]
    pub aim: Aim,
    #[serde(rename = "q")]
    pub quick: bool,
    #[serde(rename = "e")]
    pub effect: Effect,
    #[serde(rename = "c")]
    pub cost: u8,
    #[serde(rename = "h")]
    pub heal: u8,
    #[serde(rename = "t", default, skip_serializing_if = "Option::is_none")]
    pub element: Option<Element>,
    #[serde(rename = "r", default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    #[serde(rename = "i")]
    pub stock: u8,
    /// Actor, basis points, ordinary damage bounds.
    #[serde(rename = "p", default, skip_serializing_if = "Vec::is_empty")]
    pub previews: Vec<(u16, u16, [i16; 2])>,
}
/// Formation alias, name, class, rank (true for back), HP, maximum, points, resource name.
#[derive(Clone, Serialize, Deserialize)]
pub struct PartyMember(
    pub u16,
    pub String,
    pub String,
    pub bool,
    pub i16,
    pub i16,
    pub u8,
    pub String,
);
fn party_valid(p: &[PartyMember]) -> bool {
    p.is_empty()
        || (2..=4).contains(&p.len())
            && p[0].0 == 0
            && p.iter().enumerate().all(|(i, m)| {
                m.5 > 0
                    && (0..=m.5).contains(&m.4)
                    && !p[..i].iter().any(|v| v.0 == m.0)
                    && [&m.1, &m.2, &m.7]
                        .iter()
                        .all(|s| !s.is_empty() && s.len() <= 64 && !s.chars().any(char::is_control))
            })
}
fn valid_effects(effects: &[(Condition, u8)]) -> bool {
    effects.len() <= 16 && effects.iter().all(|(_, n)| *n > 0)
}
impl Combat {
    pub fn recipients(&self, skill: Skill) -> &[(u16, u8)] {
        self.assists
            .iter()
            .find(|a| a.0 == skill)
            .map_or(&[], |a| a.1.as_slice())
    }
    pub fn valid(&self) -> bool {
        let safe =
            |s: &str| !s.trim().is_empty() && s.len() <= 80 && !s.chars().any(char::is_control);
        let living = |id| self.foes.iter().any(|f| f.id == id && f.hp > 0);
        let player = |id| {
            if self.party.is_empty() {
                id == 0
            } else {
                self.party.iter().any(|m| m.0 == id && m.4 > 0)
            }
        };
        let count = if self.party.is_empty() {
            1
        } else {
            self.party.iter().filter(|m| m.4 > 0).count()
        };
        self.round > 0
            && self.retreats.len() <= 4
            && self.retreats.iter().all(|(_, name)| safe(name))
            && self.casts.len() <= 48
            && self
                .casts
                .iter()
                .all(|(id, _, name)| safe(name) && self.party.iter().any(|m| m.0 == *id))
            && valid_effects(&self.effects)
            && self.conditions.len() <= 4
            && self
                .conditions
                .iter()
                .all(|(id, e)| self.party.iter().any(|m| m.0 == *id) && valid_effects(e))
            && party_valid(&self.party)
            && self
                .party
                .iter()
                .all(|m| !self.foes.iter().any(|f| f.id == m.0))
            && self.assists.iter().all(|(s, targets)| {
                self.actions.iter().any(|a| a.skill == *s)
                    && targets.len() <= 4
                    && targets
                        .iter()
                        .all(|(id, _)| self.party.iter().any(|m| m.0 == *id))
            })
            && self.next.len() == count + self.foes.iter().filter(|f| f.hp > 0).count()
            && self.consumed.len() <= 48
            && self.consumed.iter().enumerate().all(|(i, (key, name))| {
                *key != 0 && safe(name) && !self.consumed[..i].iter().any(|(k, _)| k == key)
            })
            && self
                .next
                .iter()
                .enumerate()
                .all(|(i, &id)| (player(id) || living(id)) && !self.next[..i].contains(&id))
            && self.delayed.iter().all(|id| living(*id))
            && self.retired.iter().all(|(id, name)| *id != 0 && safe(name))
            && safe(&self.menu)
            && safe(&self.escape.0)
            && self.escape.3 <= 100
            && self.records.len() <= 48
            && (1..=4).contains(&self.foes.len())
            && self.foes.iter().enumerate().all(|(i, f)| {
                f.id != 0
                    && [
                        f.mend,
                        f.cover,
                        f.brace,
                        f.armored,
                        f.frenzy,
                        f.burn_hp,
                        f.burn_turns,
                    ]
                    .iter()
                    .all(|n| (1..=10).contains(n))
                    && (1..=100).contains(&f.frenzy_percent)
                    && safe(&f.species)
                    && safe(&f.name)
                    && (1..=20).contains(&f.level)
                    && (f.variant.is_none() || f.level >= 5)
                    && valid_effects(&f.effects)
                    && f.max > 0
                    && (0..=f.max).contains(&f.hp)
                    && (1..=44).contains(&f.ac)
                    && !self.foes[..i].iter().any(|x| x.id == f.id)
            })
            && self
                .order
                .iter()
                .enumerate()
                .all(|(i, &id)| (player(id) || living(id)) && !self.order[..i].contains(&id))
            && (self.saves.is_some() || self.order.first().is_some_and(|id| player(*id)))
            && (4..=4 + tactics::MAX_TECHNIQUES + tactics::MAX_COMBAT_ITEMS)
                .contains(&self.actions.len())
            && self
                .actions
                .iter()
                .filter(|a| matches!(a.skill, Skill::Use(_)))
                .count()
                <= tactics::MAX_COMBAT_ITEMS
            && self
                .actions
                .iter()
                .filter(|a| matches!(a.skill, Skill::Ability(_)))
                .count()
                <= tactics::MAX_TECHNIQUES
            && self.actions.iter().enumerate().all(|(i, a)| {
                a.rider.is_none_or(|r| r.valid())
                    && a.strength <= 10
                    && (1..=10).contains(&a.regrowth_hp)
                    && safe(&a.name)
                    && match (&a.item_effect, a.skill) {
                        (Some(text), Skill::Use(key)) => {
                            key > 0
                                && a.stock > 0
                                && !text.trim().is_empty()
                                && text.len() <= 320
                                && !text.chars().any(char::is_control)
                        }
                        (None, Skill::Use(_)) => false,
                        (text, _) => text.is_none(),
                    }
                    && !self.actions[..i].iter().any(|x| x.skill == a.skill)
                    && a.previews.len() <= 4
                    && a.previews
                        .iter()
                        .all(|&(id, ch, [lo, hi])| living(id) && ch <= 10000 && lo >= 0 && hi >= lo)
            })
    }
}

/// Only learned facts. An unlinked discovery must not reveal an unaccepted quest.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum JournalEntry {
    Person {
        id: u32,
        name: String,
        description: String,
        notes: Vec<String>,
    },
    Creature {
        species: String,
        name: String,
        role: Role,
        ranged: bool,
        known: Vec<(Element, Affinity)>,
    },
    Quest {
        title: String,
        chapter: Option<(String, String)>,
        purpose: Option<String>,
        resolution: Option<String>,
        discoveries: Vec<String>,
    },
    Discovery(String),
    Memorial(String),
    Expedition(String),
}
/// Only the current character's visible contacts, knowledge and replies.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoryView {
    pub opening: bool,
    pub prologue: Option<[String; 3]>,
    pub service: Option<Service>,
    pub people: Vec<(u32, String, String)>,
    /// Present contacts whose availability depends on story state.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub visitors: Vec<u32>,
    pub dialogue: Option<Dialogue>,
    pub journal: Vec<JournalEntry>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dialogue {
    pub person: u32,
    pub speaker: String,
    pub lines: Vec<Utterance>,
    pub roll: Option<(i16, i16, i16, bool)>,
    pub responses: Vec<(String, String, Option<String>)>,
}
impl StoryView {
    fn valid(&self) -> bool {
        let text = |v: &str, n: usize| {
            !v.is_empty() && v.len() <= n && v.trim() == v && !v.chars().any(char::is_control)
        };
        (!self.opening || self.prologue.is_some())
            && self
                .prologue
                .as_ref()
                .is_none_or(|lines| lines.iter().all(|s| prose(s, 4096)))
            && self.visitors.len() <= self.people.len()
            && self.visitors.iter().enumerate().all(|(i, id)| {
                self.people.iter().any(|p| p.0 == *id) && !self.visitors[..i].contains(id)
            })
            && self.people.len() <= 32
            && self
                .people
                .iter()
                .enumerate()
                .all(|(i, (id, name, description))| {
                    *id > 0
                        && text(name, 110)
                        && prose(description, 2048)
                        && !self.people[..i].iter().any(|p| p.0 == *id)
                })
            && self
                .journal
                .iter()
                .map(|entry| match entry {
                    JournalEntry::Quest { discoveries, .. } => 1 + discoveries.len(),
                    _ => 1,
                })
                .sum::<usize>()
                <= 313
            && self.journal.iter().all(|entry| match entry {
                JournalEntry::Person {
                    id,
                    name,
                    description,
                    notes,
                } => {
                    *id > 0
                        && text(name, 110)
                        && prose(description, 2048)
                        && notes.len() <= 12
                        && notes.iter().all(|s| prose(s, 2048))
                }
                JournalEntry::Creature {
                    species,
                    name,
                    known,
                    ..
                } => text(species, 64) && text(name, 80) && known.len() <= 3,
                JournalEntry::Quest {
                    title,
                    chapter,
                    purpose,
                    resolution,
                    discoveries,
                } => {
                    text(title, 330)
                        && chapter
                            .as_ref()
                            .is_none_or(|(c, ch)| text(c, 160) && text(ch, 160))
                        && purpose.as_ref().is_none_or(|s| prose(s, 4096))
                        && resolution.as_ref().is_none_or(|s| prose(s, 2048))
                        && discoveries.iter().all(|s| prose(s, 2048))
                }
                JournalEntry::Discovery(s) => prose(s, 2048),
                JournalEntry::Memorial(s) | JournalEntry::Expedition(s) => text(s, 330),
            })
            && self.dialogue.as_ref().is_none_or(|d| {
                d.person > 0
                    && text(&d.speaker, 110)
                    && Utterance::valid(&d.lines)
                    && d.roll.is_none_or(|(n, b, dc, _)| {
                        (1..=20).contains(&n) && (-100..=100).contains(&b) && (1..=30).contains(&dc)
                    })
                    && d.responses.len() <= 12
                    && d.responses
                        .iter()
                        .enumerate()
                        .all(|(i, (id, label, skill))| {
                            valid_reply(id)
                                && text(label, 120)
                                && skill.as_ref().is_none_or(|s| text(s, 48))
                                && !d.responses[..i].iter().any(|r| r.0 == *id)
                        })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn additional_speakers_are_explicit_and_bounded() {
        let line: Utterance =
            serde_json::from_str(r#"{"guest":{"speaker":"Guest","text":"Good morning."}}"#)
                .unwrap();
        assert!(Utterance::valid(&[line]));
        for speaker in ["", "bad\nname", "bad\u{1b}"] {
            assert!(!Utterance::valid(&[Utterance::Guest {
                speaker: speaker.into(),
                text: "Hello".into()
            }]));
        }
    }
    #[test]
    fn item_use_selects_a_stack_and_rejects_retired_shortcuts() {
        let request = Move::Inventory(tactics::InventoryAction::Use(70000, Some(2)));
        let encoded = serde_json::to_string(&request).unwrap();
        assert_eq!(encoded, r#"{"inventory":{"Use":[70000,2]}}"#);
        assert_eq!(serde_json::from_str::<Move>(&encoded).unwrap(), request);
        for invalid in [
            r#""drink""#,
            r#"{"inventory":{"Drink":[1,2]}}"#,
            r#"{"inventory":{"Use":[4294967296,2]}}"#,
        ] {
            assert!(serde_json::from_str::<Move>(invalid).is_err());
        }
        assert!(serde_json::from_str::<Skill>(r#"{"Drink":1}"#).is_err());
    }
    #[test]
    fn explicit_ids_reject_ambiguous_data() {
        let input = include_str!("../../../tests/support/tavern.json");
        let scene: Scene = serde_json::from_str(input).unwrap();
        assert!(scene.valid());
        assert_eq!(PLAY_VERSION, 37);
        let reply = Move::Reply("join_supper".into());
        assert_eq!(
            serde_json::to_string(&reply).unwrap(),
            r#"{"reply":"join_supper"}"#
        );
        for key in [
            serde_json::json!(1102),
            serde_json::json!(""),
            serde_json::json!("bad\n"),
            serde_json::json!("a".repeat(49)),
        ] {
            assert!(serde_json::from_value::<Move>(serde_json::json!({"reply":key})).is_err());
        }
        assert_eq!(
            serde_json::to_string(&Move::Depart(31)).unwrap(),
            r#"{"depart":31}"#
        );
        for invalid in [
            r#""depart0""#,
            r#"{"depart":-1}"#,
            r#"{"depart":0,"rest":null}"#,
        ] {
            assert!(serde_json::from_str::<Move>(invalid).is_err())
        }
        let mut raw = serde_json::to_value(&scene).unwrap();
        let battles: serde_json::Value =
            serde_json::from_str(include_str!("../../../tests/support/combat.json")).unwrap();
        let mut elite = battles["fight-elite"].clone();
        assert!(
            serde_json::from_value::<Scene>(elite.clone())
                .unwrap()
                .valid()
        );
        for level in [0, 21] {
            let mut board = raw.clone();
            board["state"]["board"]["journeys"][0]["level"] = level.into();
            elite["state"]["foes"][0]["level"] = level.into();
            for invalid in [board, elite.clone()] {
                assert!(!serde_json::from_value::<Scene>(invalid).unwrap().valid());
            }
        }
        raw["state"]["board"]["journeys"][0]["id"] = 17.into();
        assert!(
            !serde_json::from_value::<Scene>(raw.clone())
                .unwrap()
                .valid()
        );
        raw["state"]["board"]["seed"] = 42.into();
        assert!(serde_json::from_value::<Scene>(raw).is_err());
    }
}
