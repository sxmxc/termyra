//! Transient battle effects end with the encounter. Untreated wounds follow
//! their owner home. Only trusted realm rules determine mortality at settlement.
use super::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub wounds: u8,
    pub exhausted: bool,
    pub sick: bool,
}
impl Health {
    pub fn effects(self, hp: i16) -> impl Iterator<Item = (Condition, u8)> {
        [
            (Condition::Fever, u8::from(self.sick)),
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
    pub fn description(&self) -> String {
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
        if self.sick {
            v.push("Fever".into())
        }
        v.join(" / ")
    }
}
fn recover(h: &mut Hero, book: &Book, fled: bool) -> Result<(), Error> {
    if h.hp == 0 {
        h.hp = 1;
        if book.progression.is_some() {
            h.health.wounds = h.health.wounds.saturating_add(1)
        }
    }
    if fled && book.progression.is_some() {
        h.health.exhausted = true
    }
    let c = book
        .classes
        .iter()
        .find(|c| c.id == h.class)
        .ok_or(Error::InvalidDefinition)?;
    if c.resource == Resource::Rage {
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

impl Game {
    pub(super) fn settle_health(
        &mut self,
        book: &Book,
        hard: bool,
        events: &mut Vec<Event>,
    ) -> Result<(), Error> {
        let Some(policy) = &book.progression else {
            return Ok(());
        };
        let Some(t) = &mut self.company else {
            return Ok(());
        };
        if !hard || self.context == Context::Fallen {
            return Ok(());
        }
        for m in t
            .members
            .extract_if(.., |m| m.hero.health.wounds >= policy.fatal_wounds)
        {
            t.company.dismiss(m.id).map_err(|_| Error::Unavailable)?;
            let inventory = self.inventory.as_mut().ok_or(Error::Unavailable)?;
            inventory.reclaim(m.kit);
            let text = format!(
                "In memory of {} / Lv {} {} / {} XP",
                m.name, m.hero.level, m.hero.class, m.xp
            );
            inventory.journal.insert(0, text);
            inventory.journal.truncate(8);
            events.push(Event::LostMember(m.name))
        }
        Ok(())
    }
}
impl Inventory {
    pub(super) fn reclaim(&mut self, kit: Inventory) {
        for mut item in kit.stacks.into_iter().filter(|s| s.key < TONIC_KEY) {
            item.worn = None;
            self.stacks.push(item);
        }
    }
}
