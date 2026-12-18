use super::*;
use Condition::*;

impl Encounter {
    // Commit before displaying the next choice. A support target is never
    // reselected during execution, even if the original target has died.
    fn plan(&mut self, i: usize, book: &Book) -> Result<(), Error> {
        let f = &self.foes[i];
        let e = enemy(book, &f.kind)?;
        if f.rally {
            self.foes[i].rally = false;
            self.foes[i].intent = Intent::Crush;
            self.foes[i].target = 0;
            return Ok(());
        }
        let mut intent = *e.pattern.get(f.step).ok_or(Error::InvalidDefinition)?;
        let other = self
            .living()
            .filter(|a| a.id != f.id)
            .min_by_key(|a| a.hp)
            .map(|a| a.id);
        let target = match intent {
            Intent::Mend | Intent::Rally | Intent::Banner => other.unwrap_or(0),
            _ => 0,
        };
        if target == 0 && matches!(intent, Intent::Mend | Intent::Rally) {
            intent = Intent::Attack
        }
        if intent == Intent::Alarm
            && (self.cap == 3 && (self.foes.len() == 1 || self.serial >= 3)
                || self.living().count() >= self.cap)
        {
            intent = Intent::Attack
        }
        self.foes[i].intent = intent;
        self.foes[i].target = target;
        Ok(())
    }
    pub(crate) fn advance(
        &mut self,
        h: &mut Hero,
        book: &Book,
        rng: &mut Stream,
    ) -> Result<(), Error> {
        while h.hp > 0 && self.living().next().is_some() {
            if self.pending.is_empty() {
                self.round = self.round.checked_add(1).ok_or(Error::Limit)?;
                self.pending = self.order(self.round);
            }
            for i in 0..self.foes.len() {
                if self.foes[i].hp > 0
                    && self.foes[i].intent == Intent::Prepare
                    && self.foes[i].ready <= self.round
                {
                    self.plan(i, book)?;
                }
            }
            let id = *self.pending.front().ok_or(Error::InvalidDefinition)?;
            if id == 0 {
                for c in [Guard, Ward, Counter] {
                    if self.effects.take(c) > 0 {
                        self.record(0, 0, Fact::Expired(c))
                    }
                }
                let n = self.effects.take(Regrowth);
                if n > 0 {
                    self.heal(h, 2);
                    self.effects.set(Regrowth, n - 1)
                }
                self.quick_spent = false;
                self.record(0, 0, Fact::Ready);
                break;
            }
            self.pending.pop_front();
            let i = self.index(id)?;
            let e = enemy(book, &self.foes[i].kind)?;
            let intent = self.foes[i].intent;
            let target = self.foes[i].target;
            self.record(id, target, Fact::Intent(intent));
            self.foes[i].effects.take(Armor);
            self.foes[i].step = (self.foes[i].step + 1) % e.pattern.len();
            self.foes[i].intent = Intent::Prepare;
            if intent.heavy() && self.foes[i].effects.take(Root) > 0 {
                self.record(id, 0, Fact::Interrupted);
            } else {
                use Intent::*;
                match intent {
                    Attack | Crush | Surface => self.strike(i, e, intent, h, rng)?,
                    Distract => self.apply(id, 0, Weaken, 1)?,
                    Sing => self.apply(id, 0, Burn, 2)?,
                    Brace | Burrow => self.apply(id, id, Armor, 2)?,
                    Banner if target == 0 => self.apply(id, id, Expose, 1)?,
                    Banner | Rally | Mend => {
                        if let Ok(j) = self.index(target) {
                            if intent == Mend {
                                let max = enemy(book, &self.foes[j].kind)?.hp;
                                let n = (max - self.foes[j].hp).min(4);
                                self.foes[j].hp += n;
                                self.record(id, target, Fact::Heal(n));
                            } else {
                                // Respect any intent already shown to the hero.
                                if self.pending.contains(&target) {
                                    self.foes[j].rally = true
                                } else {
                                    self.foes[j].intent = Crush;
                                    self.foes[j].target = 0;
                                    self.record(target, 0, Fact::Intent(Crush));
                                }
                            }
                        } else {
                            self.record(id, target, Fact::Fizzle)
                        }
                    }
                    Alarm | Toll => {
                        if self.living().count() < self.cap {
                            let summon =
                                enemy(book, e.summon.as_deref().ok_or(Error::InvalidDefinition)?)?;
                            self.spawn(
                                summon,
                                rng,
                                self.round.checked_add(1).ok_or(Error::Limit)?,
                            )?;
                            self.record(id, self.serial, Fact::Summon)
                        } else {
                            self.record(id, 0, Fact::Fizzle)
                        }
                    }
                    Interrupted | Prepare => self.record(id, 0, Fact::Fizzle),
                }
            }
            if intent == Intent::Surface && self.foes[i].hp > 0 {
                self.apply(id, id, Expose, 1)?
            }
        }
        Ok(())
    }
    fn strike(
        &mut self,
        i: usize,
        e: &Enemy,
        intent: Intent,
        h: &mut Hero,
        rng: &mut Stream,
    ) -> Result<(), Error> {
        let id = self.foes[i].id;
        let guard = self.effects.get(Guard) > 0;
        let veil = self.effects.take(Veil) > 0;
        let weak = self.foes[i].effects.take(Weaken) > 0;
        let edge = Edge {
            advantage: false,
            disadvantage: guard || veil || weak,
        };
        let roll = edge.check(rng, e.attack, h.ac);
        if guard && intent.heavy() {
            self.record(id, 0, Fact::Block);
            return Ok(());
        }
        if !roll.hits() {
            self.record(id, 0, Fact::Miss(roll.kept, e.attack, h.ac));
            return Ok(());
        }
        let critical = roll.kept == 20;
        let raw = e
            .damage
            .parse::<Dice>()
            .map_err(|_| Error::InvalidDefinition)?
            .roll(rng, critical)
            .max(1)
            * if intent.heavy() { 2 } else { 1 };
        let ward = self.effects.take(Ward);
        let absorbed = raw.min(i16::from(ward));
        if absorbed > 0 {
            self.effects.set(Ward, ward - absorbed as u8);
            self.record(id, 0, Fact::Absorb(absorbed))
        }
        let damage = raw - absorbed;
        h.hp = (h.hp - damage).max(0);
        self.record(
            id,
            0,
            Fact::Hit(roll.kept, e.attack, h.ac, critical, damage),
        );
        if h.hp > 0 && self.effects.take(Counter) > 0 {
            self.record(0, id, Fact::Damage(2));
            self.hurt(i, 2);
        }
        Ok(())
    }
}
