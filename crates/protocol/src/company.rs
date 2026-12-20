//! Private, revision-bound member details. No account identifiers.
use serde::{Deserialize, Serialize};
pub use tactics::CompanyAction;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Directory {
    pub founder: Growth,
    pub revision: String,
    pub fee: u16,
    pub back: bool,
    pub more: bool,
    pub rows: Vec<Member>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub growth: Growth,
    pub key: u64,
    pub name: String,
    pub race: String,
    pub class: String,
    pub personality: String,
    pub background: String,
    pub candidate: bool,
    pub position: Option<u8>,
    pub back: bool,
    pub scores: [u8; 6],
    pub hp: i16,
    pub max: i16,
    pub ac: i16,
    pub points: u8,
    pub resource: String,
    pub skills: Vec<(String, i16)>,
    pub kit: Vec<String>,
    pub xp: u64,
}
impl Directory {
    pub fn valid(&self) -> bool {
        let safe = |s: &String| !s.is_empty() && s.len() <= 80 && !s.chars().any(char::is_control);
        self.founder.valid()
            && self.rows.len() <= 17
            && (!self.more || !self.rows.is_empty())
            && self.rows.iter().enumerate().all(|(n, m)| {
                m.growth.valid()
                    && m.key > 0
                    && !self.rows[..n]
                        .iter()
                        .any(|v| v.key == m.key || m.position.is_some() && v.position == m.position)
                    && m.position.is_none_or(|i| i < 3 && !m.candidate)
                    && m.max > 0
                    && (0..=m.max).contains(&m.hp)
                    && [
                        &m.name,
                        &m.class,
                        &m.race,
                        &m.personality,
                        &m.background,
                        &m.resource,
                    ]
                    .into_iter()
                    .chain(&m.kit)
                    .chain(m.skills.iter().map(|(k, _)| k))
                    .all(safe)
            })
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    pub level: u8,
    pub next: Option<u32>,
    pub path: Option<String>,
    pub choices: Vec<tactics::Promotion>,
}
impl Growth {
    fn valid(&self) -> bool {
        let safe = |s: &str| !s.is_empty() && s.len() < 180 && !s.chars().any(char::is_control);
        (1..=20).contains(&self.level)
            && self.path.as_deref().is_none_or(safe)
            && self.choices.len() <= 7
            && self.choices.iter().all(|p| {
                p.0 <= 6
                    && p.1 > self.level
                    && p.1 <= 20
                    && p.2[0] > 0
                    && p.2[1] > p.2[0]
                    && p.3.iter().all(|x| (2..=6).contains(x))
                    && (p.4.is_empty() || safe(&p.4))
                    && p.5.len() <= 4
                    && p.5.iter().all(|s| {
                        matches!(s.level, 3 | 5 | 11 | 20)
                            && s.rider.is_none_or(|r| r.valid())
                            && s.strength <= 10
                            && (1..=10).contains(&s.regrowth_hp)
                            && safe(&s.name)
                            && safe(&s.resource)
                            && s.cost <= 10
                    })
            })
    }
}
