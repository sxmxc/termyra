use super::*;
use Condition::*;

impl Encounter {
    // Commit before displaying the next choice. A support target is never
    // reselected during execution, even if the original target has died.
    fn plan(&mut self, i: usize, book: &Book) -> Result<(), Error> {
        let f = &self.foes[i];
        let e = enemy(book, &f.kind)?;
        // A delayed foe may act twice between decisions. Only consume a
        // queued order if the hero can see the new plan before it executes.
        if f.rally && self.hero_before(f.id) {
            self.foes[i].rally = false;
            self.foes[i].intent = Intent::Crush;
            self.foes[i].target = 0;
            return Ok(());
        }
        let mut intent = *e.pattern.get(f.step).ok_or(Error::InvalidDefinition)?;
        let allies = || self.living().filter(|a| a.id != f.id);
        if book.release.version >= 7 && intent == Intent::Attack && !f.reacted {
            if e.pattern.contains(&Intent::Mend)
                && allies()
                    .any(|a| enemy(book, &a.kind).is_ok_and(|e| a.hp * 2 <= self.maximum(a, e)))
            {
                intent = Intent::Mend;
            } else if e.pattern.contains(&Intent::Brace)
                && f.hp * 3 <= self.maximum(f, e)
                && f.effects.get(Armor) == 0
            {
                intent = Intent::Brace;
            } else if e.pattern.contains(&Intent::Alarm)
                && self.allies.len() + 1 > self.living().count()
                && self.serial < 4
            {
                intent = Intent::Alarm
            }
        }
        let target = match intent {
            Intent::Mend => {
                let mut best = None;
                for a in allies() {
                    let max = self.maximum(a, enemy(book, &a.kind)?);
                    let missing = max - a.hp;
                    let score = (missing.min(4), missing, max, std::cmp::Reverse(a.id));
                    if missing > 0 && best.is_none_or(|old| score > old) {
                        best = Some(score)
                    }
                }
                best.map_or(0, |(_, _, _, id)| id.0)
            }
            Intent::Rally | Intent::Banner => allies()
                .filter(|a| !a.rally)
                .min_by_key(|a| a.id)
                .map_or(0, |a| a.id),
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
        if e.pattern[f.step] == Intent::Attack && intent != Intent::Attack {
            self.foes[i].reacted = true;
        }
        self.foes[i].intent = intent;
        self.foes[i].target = target;
        Ok(())
    }
    fn hero_before(&self, id: u16) -> bool {
        self.pending
            .iter()
            .copied()
            .chain(self.order(self.round.saturating_add(1)))
            .find(|actor| self.is_ally(*actor) || *actor == id)
            .is_some_and(|actor| self.is_ally(actor))
    }
    pub(crate) fn advance(
        &mut self,
        founder: &mut Hero,
        book: &Book,
        rng: &mut Stream,
        mut team: Option<&mut crate::adventure::Household>,
    ) -> Result<(), Error> {
        self.sync_health(founder, team.as_deref());
        while !self.wiped() && self.living().next().is_some() {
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
            let player = self.is_ally(id);
            let recipient = if player { id } else { self.target(id) };
            self.select(recipient)?;
            let h = actor_mut(recipient, founder, team.as_deref_mut())?;
            if player {
                for c in [Guard, Ward, Counter] {
                    if self.effects.take(c) > 0 {
                        self.record(0, 0, Fact::Expired(c))
                    }
                }
                let n = self.effects.take(Regrowth);
                if n > 0 {
                    self.heal(h, 2);
                    self.effects.set(Regrowth, n - 1);
                    if n == 1 {
                        self.record(0, 0, Fact::Expired(Regrowth))
                    }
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
            if self.foes[i].effects.take(Armor) > 0 {
                self.record(id, id, Fact::Expired(Armor));
            }
            if self.foes[i].delayed.is_some_and(|r| r <= self.round) {
                self.foes[i].delayed = None;
                if self.foes[i].effects.take(Slow) > 0 {
                    self.record(id, id, Fact::Expired(Slow))
                }
            }
            let curse = self.foes[i].effects.take(Curse);
            if curse > 1 {
                self.foes[i].effects.set(Curse, curse - 1)
            } else if curse == 1 {
                self.record(id, id, Fact::Expired(Curse))
            }
            self.foes[i].step = (self.foes[i].step + 1) % e.pattern.len();
            self.foes[i].intent = Intent::Prepare;
            if intent.heavy() && self.foes[i].effects.take(Root) > 0 {
                self.record(id, id, Fact::Expired(Root));
                self.record(id, id, Fact::Interrupted);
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
                                let max =
                                    self.maximum(&self.foes[j], enemy(book, &self.foes[j].kind)?);
                                let n = (max - self.foes[j].hp).min(4);
                                self.foes[j].hp += n;
                                self.record(
                                    id,
                                    target,
                                    if n > 0 { Fact::Heal(n) } else { Fact::Fizzle },
                                );
                            } else {
                                if self.foes[j].rally {
                                    self.record(id, target, Fact::Fizzle)
                                } else {
                                    self.foes[j].rally = true;
                                    self.record(id, target, Fact::Empowered);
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
                    Interrupted => (),
                    Prepare => self.record(id, 0, Fact::Fizzle),
                }
            }
            if h.hp == 0 {
                self.mark_down(recipient, true)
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
        if weak {
            self.record(id, id, Fact::Expired(Weaken))
        }
        if veil {
            self.record(id, 0, Fact::Expired(Veil))
        }
        let attack = e.attack + self.attack_bonus;
        let roll = edge.check(rng, attack, h.ac);
        if guard && intent.heavy() {
            self.record(id, 0, Fact::Block);
            return Ok(());
        }
        if !roll.hits() {
            self.record(id, 0, Fact::Miss(roll.kept, attack, h.ac));
            return Ok(());
        }
        let critical = roll.kept == 20;
        let raw = e
            .damage
            .parse::<Dice>()
            .map_err(|_| Error::InvalidDefinition)?
            .roll(rng, critical)
            .max(1)
            * if intent.heavy() { 2 } else { 1 }
            + self.damage_bonus;
        let ward = self.effects.take(Ward);
        let absorbed = raw.min(i16::from(ward));
        if absorbed > 0 {
            self.effects.set(Ward, ward - absorbed as u8);
            self.record(id, 0, Fact::Absorb(absorbed));
            if absorbed == i16::from(ward) {
                self.record(id, 0, Fact::Expired(Ward))
            }
        }
        let damage = raw - absorbed;
        h.hp = (h.hp - damage).max(0);
        self.record(id, 0, Fact::Hit(roll.kept, attack, h.ac, critical, damage));
        if h.hp > 0 && self.effects.take(Counter) > 0 {
            self.record(0, 0, Fact::Expired(Counter));
            self.record(0, id, Fact::Damage(2));
            self.hurt(i, 2);
        }
        Ok(())
    }
}
