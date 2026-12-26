//! Transient battle effects end with the encounter. Untreated wounds follow
//! their owner home. Only trusted realm rules determine mortality at settlement.
use super::*;
use tactics::Condition;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Health {
    pub wounds: u8,
    pub exhausted: bool,
    /// One active illness, stored as its stable content ID and resolved attack modifier.
    pub condition: Option<(u8, i8)>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Affliction {
    pub id: u8,
    pub name: String,
    pub description: String,
    pub attack: i8,
}
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Exposure {
    pub damage: u8,
    pub drain: u8,
    pub condition: Option<u8>,
}
impl Guide {
    pub fn condition(&self, id: u8) -> Option<&Affliction> {
        self.conditions.iter().find(|c| c.id == id)
    }
}
impl Exposure {
    pub fn apply(&self, h: &mut Hero, b: &Book, out: &mut Outcome) -> Result<(), Error> {
        out.damage = self
            .damage
            .min(u8::try_from(h.hp.max(0)).unwrap_or(u8::MAX));
        h.hp -= i16::from(out.damage);
        let drain = h.points.min(self.drain);
        h.points -= drain;
        if drain > 0 {
            out.followup.push(format!(
                "Lost {drain} resource point{}.",
                if drain == 1 { "" } else { "s" }
            ));
        }
        if let Some(id) = self.condition {
            h.health.contract(b, id)?;
        }
        Ok(())
    }
}
impl Health {
    pub fn active(self, b: &Book) -> Option<&Affliction> {
        b.guide.condition(self.condition?.0)
    }
    pub fn contract(&mut self, b: &Book, id: u8) -> Result<(), Error> {
        let c = b.guide.condition(id).ok_or(Error::InvalidDefinition)?;
        self.condition = Some((id, c.attack));
        Ok(())
    }
    pub fn effects(self, hp: i16) -> impl Iterator<Item = (Condition, u8)> {
        [
            (Condition::Wounds, self.wounds),
            (Condition::Exhaustion, u8::from(self.exhausted)),
            (Condition::Downed, u8::from(hp == 0)),
        ]
        .into_iter()
        .filter(|(_, n)| *n > 0)
    }
    pub fn clear(&self) -> bool {
        *self == Self::default()
    }
    pub fn description(&self, book: &Book) -> String {
        let mut v = vec![];
        if self.wounds > 0 {
            v.push(if self.wounds == 1 {
                "1 wound".into()
            } else {
                format!("{} wounds", self.wounds)
            })
        }
        if self.exhausted {
            v.push("Exhausted".into())
        }
        if let Some(c) = self.active(book) {
            v.push(format!("{} / Attacks {:+}", c.name, c.attack))
        }
        v.join(" / ")
    }
}
fn recover(h: &mut Hero, book: &Book, fled: bool) -> Result<(), Error> {
    if h.hp == 0 {
        h.hp = 1;
        h.health.wounds = h.health.wounds.saturating_add(1);
    }
    if fled {
        h.health.exhausted = true
    }
    let c = book
        .classes
        .iter()
        .find(|c| c.id == h.class)
        .ok_or(Error::InvalidDefinition)?;
    if c.reset_after_battle {
        h.points = 0
    }
    Ok(())
}
pub(super) fn rally(
    h: &mut Hero,
    team: Option<&mut Household>,
    book: &Book,
    fled: bool,
) -> Result<(), Error> {
    recover(h, book, fled)?;
    if let Some(t) = team {
        for m in &mut t.members {
            if t.company.active().contains(&m.id) {
                recover(&mut m.hero, book, fled)?
            }
        }
    }
    Ok(())
}
