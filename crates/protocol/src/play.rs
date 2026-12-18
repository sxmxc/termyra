//! V6 multiplexes social events and uses company-scoped opportunity identities, never presentation indices.
use super::*;
pub const PLAY_VERSION: u16 = 6;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    Depart(u32),
    North,
    South,
    East,
    West,
    Attack,
    Ability,
    Defend,
    Take,
    Drink,
    Extract,
    Rest,
    DeathSave,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Service {
    Board,
    Rest,
    Sheet,
    Inventory,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub id: u32,
    pub rooms: u8,
    pub threat: u8,
    pub bounty: u16,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DungeonBoard {
    pub theme: String,
    pub boss: String,
    pub inhabitants: Vec<String>,
    pub contracts: Vec<Contract>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tavern {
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
pub struct ChoiceView {
    pub action: Move,
    pub label: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Battle {
    pub enemy: String,
    pub hp: u16,
    pub maximum: u16,
    pub defense: u16,
    pub round: u32,
    pub charged: bool,
    pub enemy_first: bool,
    pub initiative: [i16; 2],
    pub ability: String,
    pub cost: u8,
    pub effect: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PlayState {
    Tavern(Tavern),
    Expedition {
        map: Vec<[i16; 2]>,
        battle: Option<Box<Battle>>,
        details: Vec<String>,
        choices: Vec<ChoiceView>,
    },
    Memorial,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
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
    pub tonics: u8,
    pub log: Vec<String>,
    pub state: PlayState,
}
impl Scene {
    pub fn valid(&self) -> bool {
        let number = |n: &String| n.parse::<u64>().is_ok_and(|i| i.to_string() == *n);
        let label = |s: &str| {
            !s.is_empty() && s.trim() == s && s.len() <= 200 && !s.chars().any(char::is_control)
        };
        number(&self.revision)
            && number(&self.gold)
            && number(&self.xp)
            && self.hp <= self.max_hp
            && self.max_hp > 0
            && self.points <= self.capacity
            && self.capacity > 0
            && [&self.location, &self.description, &self.resource]
                .into_iter()
                .chain(&self.log)
                .all(|s| label(s))
            && match &self.state {
                PlayState::Tavern(t) => {
                    let board = &t.board;
                    self.hp > 0
                        && label(&board.theme)
                        && label(&board.boss)
                        && board.inhabitants.iter().all(|s| label(s))
                        && t.rest_points <= self.capacity
                        && !t.services.is_empty()
                        && t.services
                            .iter()
                            .enumerate()
                            .all(|(i, s)| !t.services[..i].contains(s))
                        && board.contracts.iter().enumerate().all(|(i, c)| {
                            c.rooms > 0
                                && c.threat <= 3
                                && !board.contracts[..i].iter().any(|d| d.id == c.id)
                        })
                }
                PlayState::Expedition {
                    details,
                    choices,
                    map,
                    battle,
                } => {
                    !map.is_empty()
                        && map.len() <= 128
                        && map
                            .iter()
                            .all(|xy| xy.iter().all(|v| v.unsigned_abs() <= 128))
                        && battle.as_ref().is_none_or(|b| {
                            label(&b.enemy)
                                && label(&b.ability)
                                && label(&b.effect)
                                && b.hp > 0
                                && b.hp <= b.maximum
                                && b.round > 0
                        })
                        && details.iter().all(|s| label(s))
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn play_v6_uses_explicit_ids_and_rejects_legacy_or_ambiguous_data() {
        let input = include_str!("../../../tests/support/tavern.json");
        let scene: Scene = serde_json::from_str(input).unwrap();
        assert!(scene.valid());
        assert_eq!(PLAY_VERSION, 6);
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
        raw["state"]["board"]["contracts"][0]["id"] = 17.into();
        assert!(
            !serde_json::from_value::<Scene>(raw.clone())
                .unwrap()
                .valid()
        );
        raw["state"]["board"]["seed"] = 42.into();
        assert!(serde_json::from_value::<Scene>(raw).is_err());
    }
}
