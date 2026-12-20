//! Side effects shared by the signature and mastery of an authored path.
use super::*;
use Condition::*;

impl Choice {
    fn party_grant(&self, level: u8) -> Option<(Condition, u8)> {
        match self.rider? {
            Rider::Bulwark => Some((Ward, if self.dice.is_some() { 6 } else { 3 })),
            Rider::Aegis => Some((Ward, if level == 20 { 6 } else { 3 })),
            Rider::Chorus => Some((Regrowth, 2)),
            Rider::Decoy => Some((Veil, 1)),
            _ => None,
        }
    }
    pub(super) fn improves_party(&self, battle: &Encounter, level: u8) -> bool {
        self.party_grant(level).is_some_and(|(condition, amount)| {
            battle.conscious().any(|id| {
                battle
                    .effects_for(id)
                    .is_some_and(|e| e.get(condition) < amount)
            })
        })
    }
}

impl Encounter {
    fn conscious(&self) -> impl Iterator<Item = u16> + '_ {
        std::iter::once(0)
            .filter(|_| !self.founder_down)
            .chain(self.allies.iter().filter(|a| !a.down).map(|a| a.id))
    }
    /// Give a condition to each conscious combatant without changing initiative.
    /// The focus slot owns the current actor's effects, even during an ally turn.
    fn rally_party(&mut self, condition: Condition, amount: u8) -> Result<(), Error> {
        let source = self.focus;
        let ids = self.conscious().collect::<Vec<_>>();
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
            }
            Some(Parry) => self.apply(0, 0, Counter, 2)?,
            Some(Shift) if a.dice.is_none() => self.apply(0, 0, Guard, 1)?,
            Some(Shift) => self.apply(0, 0, Counter, 2)?,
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
        if let Some((condition, amount)) = a.party_grant(hero.level) {
            self.rally_party(condition, amount)?;
        }
        Ok(())
    }

    /// A single late escort wave arrives next round. Resolve after the entire
    /// action so a recycled slot can never become a target of the same attack.
    pub(super) fn reinforce(&mut self, book: &Book, rng: &mut Stream) -> Result<(), Error> {
        if !self.reserves || self.living().count() == Self::MAX_FOES {
            return Ok(());
        }
        let Some(lead) = self.living().find(|f| f.id == 1) else {
            return Ok(());
        };
        let e = enemy(book, &lead.kind)?;
        if i32::from(lead.hp) * 100
            > i32::from(lead.maximum) * i32::from(book.director.wave_health_percent)
        {
            return Ok(());
        }
        self.reserves = false;
        let mut wave = 0;
        for kind in &e.allies {
            let escort = enemy(book, kind)?;
            if !escort.eligible(self.challenge.level) {
                continue;
            }
            if wave == book.director.wave_size || self.living().count() == Self::MAX_FOES {
                break;
            }
            self.spawn(
                escort,
                self.challenge.level,
                None,
                book,
                rng,
                self.round.checked_add(1).ok_or(Error::Limit)?,
            )?;
            self.record(1, self.serial, Fact::Summon);
            wave += 1;
        }
        Ok(())
    }
}
