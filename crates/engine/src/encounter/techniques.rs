//! Side effects shared by the signature and mastery of an authored path.
use super::*;
use Condition::*;

impl Encounter {
    /// Give a condition to each conscious combatant without changing initiative.
    /// The focus slot owns the current actor's effects, even during an ally turn.
    fn rally_party(&mut self, condition: Condition, amount: u8) -> Result<(), Error> {
        let source = self.focus;
        let ids = std::iter::once(0)
            .filter(|_| !self.founder_down)
            .chain(self.allies.iter().filter(|a| !a.down).map(|a| a.id))
            .collect::<Vec<_>>();
        for id in ids {
            self.select(id)?;
            if self.effects.get(condition) < amount {
                self.effects.set(condition, amount);
                self.record_actors(source, id, Fact::Applied(condition, amount));
            }
        }
        self.select(source)
    }

    pub(super) fn technique(&mut self, a: &Choice, hero: &mut Hero) -> Result<(), Error> {
        use Rider::*;
        match a.rider {
            Some(Bulwark) => {
                self.apply(0, 0, Guard, 1)?;
                self.rally_party(Ward, if a.dice.is_some() { 6 } else { 3 })?;
            }
            Some(Aegis) => self.rally_party(Ward, if hero.level == 20 { 6 } else { 3 })?,
            Some(Chorus) => self.rally_party(Regrowth, 2)?,
            Some(Parry) => self.apply(0, 0, Counter, 2)?,
            Some(Shift) if a.dice.is_none() => self.apply(0, 0, Guard, 1)?,
            Some(Shift) => self.apply(0, 0, Counter, 2)?,
            Some(Decoy) => self.rally_party(Veil, 1)?,
            Some(Feint) => self.apply(0, 0, Veil, 2)?,
            Some(Cadence) if a.dice.is_none() => self.apply(0, 0, Guard, 1)?,
            Some(Sacrifice) => {
                let cost = (hero.hp - 1).clamp(0, 3);
                hero.hp -= cost;
                if cost > 0 {
                    self.record(0, 0, Fact::Damage(cost))
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// A single late escort wave arrives next round. Resolve after the entire
    /// action so a recycled slot can never become a target of the same attack.
    pub(super) fn reinforce(&mut self, book: &Book, rng: &mut Stream) -> Result<(), Error> {
        if !self.reserves || self.living().count() == self.cap {
            return Ok(());
        }
        let Some(lead) = self.living().find(|f| f.id == 1) else {
            return Ok(());
        };
        let e = enemy(book, &lead.kind)?;
        if lead.hp > self.maximum(lead, e) / 2 {
            return Ok(());
        }
        self.reserves = false;
        for kind in e.allies.iter().take(2) {
            if self.living().count() == self.cap {
                break;
            }
            self.spawn(
                enemy(book, kind)?,
                rng,
                self.round.checked_add(1).ok_or(Error::Limit)?,
            )?;
            self.record(1, self.serial, Fact::Summon);
        }
        Ok(())
    }
}
