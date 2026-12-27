use super::*;
use crate::adventure::{Inventory, Timing};
use Condition::*;
use rpg::combat::{Action, Attack, Rejection, Response, Targets};

pub struct Choice {
    bane_damage: u8,
    pub strength: u8,
    pub rider: Option<Rider>,
    pub skill: Skill,
    pub name: String,
    pub cost: u8,
    pub aim: Aim,
    pub quick: bool,
    pub effect: Effect,
    pub healing: u8,
    pub restore: u8,
    pub element: Option<Element>,
    pub dice: Option<Dice>,
    pub modifier: i16,
    pub stock: u8,
    pub remedy: bool,
}
fn dice(s: &str) -> Result<Dice, Error> {
    s.parse().map_err(|_| Error::InvalidDefinition)
}
fn ordinary(dice: &Dice, bonus: i16) -> [i16; 2] {
    dice.range().map(|n| Response::Normal.apply(n + bonus))
}
impl Hero {
    /// Normal weapon damage before target-specific effects and affinities.
    pub fn weapon_damage(&self) -> [i16; 2] {
        ordinary(&Dice::single(self.weapon), self.weapon_modifier)
    }
}
/// Flat power before conditional effects or target affinity.
pub fn damage_power(aim: Aim, power: i16) -> i16 {
    if aim == Aim::All && power > 0 {
        power / 2
    } else {
        power
    }
}
impl Choice {
    pub fn damage_modifier(&self) -> i16 {
        damage_power(self.aim, self.modifier)
    }
    pub fn ordinary_damage(&self) -> Option<[i16; 2]> {
        Some(ordinary(self.dice.as_ref()?, self.damage_modifier()))
    }

    pub fn list(
        h: &Hero,
        c: &Discipline,
        book: &Book,
        inventory: &Inventory,
    ) -> Result<Vec<Self>, Error> {
        let basic = |skill, name: &str| Self {
            bane_damage: book.forge.bane_damage,
            skill,
            name: name.into(),
            cost: 0,
            aim: Aim::SelfOnly,
            quick: false,
            strength: 0,
            effect: Effect::None,
            restore: 0,
            healing: 0,
            element: None,
            dice: None,
            modifier: 0,
            stock: 0,
            remedy: false,
            rider: None,
        };
        let mut list = vec![Self {
            aim: Aim::One,
            dice: Some(Dice::single(h.weapon)),
            element: Some(h.element.unwrap_or(Element::Bludgeoning)),
            modifier: h.weapon_modifier,
            ..basic(Skill::Weapon, "Attack")
        }];
        for a in &c.skills {
            if h.level < a.unlock.unwrap_or(1) || a.path.is_some() && a.path != h.path {
                continue;
            }
            let a = a.effective(h)?;
            list.push(Self {
                skill: Skill::Ability(a.id),
                name: a.name.clone(),
                cost: a.cost,
                aim: a.aim,
                quick: a.quick,
                bane_damage: 0,
                strength: a.strength,
                effect: a.effect,
                restore: 0,
                healing: a.healing,
                element: a.element,
                dice: a.damage.as_deref().map(dice).transpose()?,
                modifier: h.technique_modifier(a.element),
                stock: 0,
                remedy: false,
                rider: book.progression.rider(&a, h.level),
            })
        }
        for (stack, good, usage) in inventory.usable(book) {
            if let Some(timing) = usage.combat {
                let result = usage.outcome(h, c);
                list.push(Self {
                    restore: result.points,
                    remedy: result.cure,
                    healing: result.hp,
                    quick: matches!(timing, Timing::Quick),
                    stock: stack.count,
                    ..basic(Skill::Use(stack.key), &good.name)
                })
            }
        }
        list.push(basic(Skill::Defend, "Defend"));
        list.push(basic(Skill::Flee, "Flee"));
        Ok(list)
    }
    pub(super) fn benefits(&self, effects: Option<&Effects>) -> bool {
        let value = |c| effects.map_or(0, |e| e.get(c));
        match self.effect {
            Effect::Iron => value(Ward) < self.strength || value(Counter) == 0,
            Effect::Veil => value(Veil) == 0,
            Effect::Cleanse => value(Burn) > 0,
            Effect::Ward | Effect::Sanctuary => value(Ward) < self.strength,
            Effect::Regrowth => value(Regrowth) < self.strength,
            _ => false,
        }
    }
    pub fn reason(&self, b: &Encounter, h: &Hero) -> Option<Reason> {
        self.availability(Some(b), h)
    }
    fn action(&self) -> Action {
        Action {
            cost: self.cost,
            quick: self.quick,
            targets: match self.aim {
                Aim::SelfOnly => Targets::Select(0),
                Aim::One => Targets::Select(1),
                Aim::Pair => Targets::Select(2),
                Aim::All => Targets::All,
            },
        }
    }
    pub fn availability(&self, b: Option<&Encounter>, h: &Hero) -> Option<Reason> {
        if let Err(reason) = self
            .action()
            .available(h.points, b.is_some_and(|v| v.quick_spent))
        {
            Some(match reason {
                Rejection::Spent => Reason::Spent,
                Rejection::Depleted => Reason::Depleted,
                Rejection::Targets => Reason::NeedPair,
            })
        } else if self.aim == Aim::Pair && b.is_some_and(|b| b.living().count() < 2) {
            Some(Reason::NeedPair)
        } else if self.aim == Aim::SelfOnly
            && self.restore == 0
            && !self.remedy
            && matches!(self.skill, Skill::Ability(_) | Skill::Use(_))
            && (self.healing == 0 || h.hp == h.max_hp)
            && !self.benefits(b.map(|b| b.current_effects()))
            && !b.is_some_and(|battle| {
                self.improves_party(battle)
                    || matches!(
                        self.rider,
                        Some(Rider::Bulwark | Rider::Shift | Rider::Cadence)
                    ) && battle.current_effects().get(Guard) == 0
            })
        {
            Some(Reason::Full)
        } else if self.skill == Skill::Flee && b.is_some_and(|b| b.exit == usize::from(b.room)) {
            Some(Reason::Trapped)
        } else {
            None
        }
    }
    fn flat(&self, f: &Foe, h: &Hero, b: &Encounter, affinity: Option<Affinity>) -> i16 {
        use Rider::*;
        let wounded = f.hp <= f.maximum / 2;
        let bonus = match self.rider {
            Some(Fury(n)) if h.hp <= h.max_hp / 2 => i16::from(n),
            Some(Ambush(n)) if b.round == 1 || wounded => i16::from(n),
            Some(Snipe(n)) if b.rear_melee() => i16::from(n),
            Some(Reap(n)) if wounded => i16::from(n),
            Some(Remnants(n)) if b.has_fallen_foe() => i16::from(n),
            Some(Attune(n)) if affinity == Some(Affinity::Weak) => i16::from(n),
            Some(Quarry(n)) if f.effects.get(Mark) > 0 => i16::from(n),
            Some(Cadence) => h.weapon_modifier.max(0),
            Some(Storm(n)) if f.effects.get(Slow) > 0 => i16::from(n),
            _ => 0,
        };
        let bane = if self.skill == Skill::Weapon && h.bane.contains(&f.kind) {
            i16::from(self.bane_damage)
        } else {
            0
        };
        // A committed heavy blow or channel leaves a precise opening.
        // Use the same flat modifier in previews and resolution.
        let opening = self.aim == Aim::One && (f.intent.channel() || f.intent.heavy());
        bonus
            + 2 * i16::from(opening)
            + bane
            + self.damage_modifier()
            + i16::from(self.mark_bonus(f, h))
            + 2 * i16::from(f.effects.get(Mark) > 0)
            + i16::from(f.effects.get(Curse) > 0)
    }
    fn mark_bonus(&self, f: &Foe, h: &Hero) -> u8 {
        if self.aim == Aim::One && f.effects.get(Mark) > 0 {
            h.trigger(Trigger::BreakMark)
        } else {
            0
        }
    }
    pub fn preview(
        &self,
        b: &Encounter,
        h: &Hero,
        f: &Foe,
        known: &Knowledge,
    ) -> Option<(u16, [i16; 2])> {
        let affinity = known
            .iter()
            .find(|(id, el, _)| id == &f.kind && Some(*el) == self.element)
            .map(|v| v.2);
        Some(self.attack(b, h, f, affinity)?.preview(f.ac()))
    }
    fn attack(
        &self,
        b: &Encounter,
        h: &Hero,
        f: &Foe,
        affinity: Option<Affinity>,
    ) -> Option<Attack<'_>> {
        Some(Attack {
            edge: b.edge(),
            accuracy: h.accuracy() + self.modifier,
            dice: self.dice.as_ref()?,
            power: self.flat(f, h, b, affinity),
            response: response(affinity),
        })
    }
}
fn response(affinity: Option<Affinity>) -> Response {
    match affinity {
        Some(Affinity::Weak) => Response::IncreaseHalf,
        Some(Affinity::Resist) => Response::Half,
        Some(Affinity::Immune) => Response::Negate,
        None => Response::Normal,
    }
}
pub struct TurnContext<'a> {
    pub hero: &'a mut Hero,
    pub class: &'a Discipline,
    pub book: &'a Book,
    pub rng: &'a mut Stream,
    pub knowledge: &'a mut Knowledge,
    pub inventory: &'a mut Inventory,
}
impl Encounter {
    pub fn formation_modifier(&self, h: &Hero) -> i16 {
        -2 * i16::from(self.rear_melee() && !h.ranged)
    }

    pub fn choices(
        &self,
        h: &Hero,
        c: &Discipline,
        b: &Book,
        inventory: &Inventory,
    ) -> Result<Vec<Choice>, Error> {
        // Keep the menu bounded by definitions. Prefer spending unsecured units.
        // A direct inventory request may still select any eligible stack.
        let mut actions = self.all_choices(h, c, b, inventory)?;
        let mut preferred = std::collections::BTreeMap::new();
        for (s, good, usage) in inventory.usable(b) {
            if usage.combat.is_some() {
                let entry = preferred.entry(&good.id).or_insert(s);
                if s.found && !entry.found {
                    *entry = s;
                }
            }
        }
        actions.retain(|a| match a.skill {
            Skill::Use(key) => preferred.values().any(|s| s.key == key),
            _ => true,
        });
        Ok(actions)
    }
    fn all_choices(
        &self,
        h: &Hero,
        c: &Discipline,
        b: &Book,
        inventory: &Inventory,
    ) -> Result<Vec<Choice>, Error> {
        let mut actions = Choice::list(h, c, b, inventory)?;
        actions[0].modifier += self.formation_modifier(h);
        if !self.allies.is_empty() && (self.founder_down || self.allies.iter().any(|a| a.down)) {
            actions.push(Choice {
                bane_damage: 0,
                skill: Skill::Aid,
                name: "Rescue".into(),
                cost: 0,
                aim: Aim::SelfOnly,
                quick: false,
                strength: 0,
                effect: Effect::None,
                restore: 0,
                healing: 1,
                element: None,
                dice: None,
                modifier: 0,
                stock: 0,
                remedy: false,
                rider: None,
            });
        }
        Ok(actions)
    }
    fn edge(&self) -> Edge {
        Edge {
            advantage: false,
            disadvantage: self.current_effects().get(Weaken) > 0,
        }
    }
    pub fn escape(&self) -> (i16, i16, u16) {
        let bonus = modifier(
            self.allies
                .iter()
                .find(|a| a.id == self.focus)
                .map_or(self.dex, |a| a.dex),
        );
        let dc = 10 + self.living().map(|f| modifier(f.dex)).max().unwrap_or(0);
        (bonus, dc, (21 + bonus - dc).clamp(0, 20) as u16 * 5)
    }
    pub(crate) fn act(
        &mut self,
        d: Decision,
        mut ctx: TurnContext<'_>,
    ) -> Result<Option<BattleResult>, Error> {
        if d.encounter != self.room || self.pending.front() != Some(&self.focus) {
            return Err(Error::Unavailable);
        }
        let c = ctx.class;
        let a = self
            .all_choices(ctx.hero, c, ctx.book, ctx.inventory)?
            .into_iter()
            .find(|a| a.skill == d.skill)
            .ok_or(Error::Unavailable)?;
        if a.reason(self, ctx.hero).is_some() {
            return Err(Error::Unavailable);
        }
        let old = ctx.hero.points;
        let eligible = self
            .foes
            .iter()
            .enumerate()
            .filter_map(|(i, f)| (f.hp > 0).then_some((i, f.id)));
        let count = d
            .targets
            .iter()
            .rposition(|id| *id != 0)
            .map_or(0, |i| i + 1);
        let payment = a
            .action()
            .authorize(old, self.quick_spent, eligible, &d.targets[..count])
            .map_err(|_| Error::Unavailable)?;
        ctx.hero.points = payment.remaining;
        self.record(0, d.targets[0], Fact::Used(d.skill));
        self.points(old, ctx.hero.points);
        self.heal(ctx.hero, a.healing);
        let mut escaped = false;
        match d.skill {
            Skill::Aid => return Err(Error::Unavailable),
            Skill::Use(key) => {
                let item = ctx.inventory.expend(ctx.book, key)?;
                self.consumed.insert(key, item);
                if a.remedy {
                    ctx.hero.health.condition = None;
                }
                self.recover(&mut ctx, a.restore);
            }
            Skill::Flee => {
                let (bonus, dc, _) = self.escape();
                let roll = ctx.rng.roll(Die::D20);
                escaped = roll + bonus >= dc;
                self.record(0, 0, Fact::Escape(roll, bonus, dc, escaped))
            }
            Skill::Defend => {
                self.apply(0, 0, Guard, 1)?;
                self.gear_ward(self.focus, Trigger::Brace, ctx.hero.trigger(Trigger::Brace))?;
            }
            Skill::Ability(_) | Skill::Weapon => {
                // Feint grants the stronger Veil in technique below.
                if a.aim == Aim::SelfOnly
                    && !(a.effect == Effect::Veil && a.rider == Some(Rider::Feint))
                {
                    self.support(a.effect, a.strength, self.focus)?
                }
                self.technique(&a, ctx.hero)?;
                // One attack can roll against several foes. Keep the same
                // disadvantage for each roll, as in the per-foe previews.
                for i in payment.targets {
                    self.attack(i, &a, &mut ctx)?
                }
                self.reinforce(ctx.book, ctx.rng)?;
                if a.dice.is_some() && self.current_effects_mut().take(Weaken) > 0 {
                    self.record(0, 0, Fact::Expired(Weaken))
                }
            }
        }
        self.quick_spent = payment.quick_spent;
        if !payment.quick_spent {
            self.pending.pop_front();
            self.end_turn(ctx.hero, ctx.book);
            self.main_recovery(ctx.hero, c, &a);
        }
        let result = if ctx.hero.hp == 0 {
            Some(BattleResult::Downed)
        } else if self.living().next().is_none() {
            Some(BattleResult::Victory)
        } else if escaped {
            Some(BattleResult::Escaped)
        } else {
            None
        };
        if c.reset_after_battle && result.is_some() {
            self.points(ctx.hero.points, 0);
            ctx.hero.points = 0
        }
        Ok(result)
    }
    pub(super) fn points(&mut self, before: u8, after: u8) {
        if before != after {
            self.record(0, 0, Fact::Points(i16::from(after) - i16::from(before)))
        }
    }
    fn recover(&mut self, ctx: &mut TurnContext<'_>, amount: u8) {
        let before = ctx.hero.points;
        ctx.hero.recover(ctx.class, amount);
        self.points(before, ctx.hero.points);
    }
    pub(super) fn gear_ward(&mut self, from: u16, t: Trigger, n: u8) -> Result<(), Error> {
        if self.current_effects().get(Ward) < n {
            self.record_actors(from, self.focus, Fact::Gear(t, n));
            self.support(Effect::Ward, n, from)?;
        }
        Ok(())
    }
    pub(super) fn support(&mut self, e: Effect, strength: u8, source: u16) -> Result<(), Error> {
        let mut grant = |c, n| self.grant(source, c, n);
        match e {
            Effect::Iron => {
                grant(Counter, 2);
                grant(Ward, strength);
            }
            Effect::Ward => grant(Ward, strength),
            Effect::Sanctuary => grant(Ward, strength),
            Effect::Cleanse => {
                if self.current_effects_mut().take(Burn) > 0 {
                    self.record_actors(source, self.focus, Fact::Expired(Burn))
                }
            }
            Effect::Regrowth => grant(Regrowth, strength),
            Effect::Veil => grant(Veil, 1),
            _ => return Err(Error::InvalidDefinition),
        }
        Ok(())
    }
    fn attack(&mut self, i: usize, a: &Choice, ctx: &mut TurnContext<'_>) -> Result<(), Error> {
        let id = self.foes[i].id;
        if a.rider == Some(Rider::Study) {
            let e = enemy(ctx.book, &self.foes[i].kind)?;
            if let Some(el) = e.weak {
                let fact = (e.id.clone(), el, Affinity::Weak);
                if !ctx.knowledge.contains(&fact) {
                    ctx.knowledge.push(fact);
                    self.record(0, id, Fact::Trait(el, Affinity::Weak));
                }
            }
        }
        if a.effect == Effect::Curse {
            for index in 0..self.foes.len() {
                let previous = self.foes[index].id;
                if self.foes[index].effects.take(Curse) > 0 && previous != id {
                    self.record(0, previous, Fact::Expired(Curse));
                }
            }
            return self.apply(0, id, Curse, 2);
        }
        if a.effect == Effect::Mark {
            return self.apply(0, id, Mark, 2);
        }
        let e = enemy(ctx.book, &self.foes[i].kind)?;
        let ac = self.foes[i].ac();
        let el = a.element.ok_or(Error::InvalidDefinition)?;
        let affinity = [
            (e.weak, Affinity::Weak),
            (e.resist, Affinity::Resist),
            (e.immune, Affinity::Immune),
        ]
        .into_iter()
        .find(|x| x.0 == Some(el))
        .map(|x| x.1);
        let impact = a
            .attack(self, ctx.hero, &self.foes[i], affinity)
            .ok_or(Error::InvalidDefinition)?
            .resolve(ac, ctx.rng);
        let roll = impact.roll;
        let bonus = roll.bonus;
        let exposed_by = self.foes[i].effects.source(Expose);
        let exposed = self.foes[i].effects.take(Expose) > 0;
        if exposed {
            self.record(0, id, Fact::Expired(Expose))
        }
        let Some(n) = impact.damage else {
            self.record(0, id, Fact::Miss(roll.kept, bonus, ac));
            return Ok(());
        };
        if let Some(v) = affinity {
            let key = (e.id.clone(), el, v);
            if !ctx.knowledge.contains(&key) {
                ctx.knowledge.push(key)
            }
            self.record(0, id, Fact::Trait(el, v))
        }
        let crit = roll.kept == 20;
        let extra = a.mark_bonus(&self.foes[i], ctx.hero);
        if extra > 0 && n > 0 {
            self.record(0, id, Fact::Gear(Trigger::BreakMark, extra));
        }
        let marked_by = self.foes[i].effects.source(Mark);
        let marked = self.foes[i].effects.take(Mark) > 0;
        if marked {
            self.record(0, id, Fact::Expired(Mark));
        }
        self.record(0, id, Fact::Hit(roll.kept, bonus, ac, crit, n));
        let cursed = self.foes[i].effects.get(Curse) > 0;
        if a.effect == Effect::Leech {
            self.heal(ctx.hero, if cursed { 5 } else { 3 })
        }
        if a.effect == Effect::Interrupt && self.foes[i].intent.channel() {
            self.foes[i].intent = Intent::Interrupted;
            self.record(0, id, Fact::Interrupted);
            let gain = ctx.hero.trigger(Trigger::Disrupt);
            if a.aim == Aim::One && gain > 0 && ctx.hero.points < ctx.hero.capacity(ctx.class) {
                self.record(0, 0, Fact::Gear(Trigger::Disrupt, gain));
                self.recover(ctx, gain);
            }
            if let Some(rule) = ctx.class.gain
                && rule.on == GainOn::Interrupt
            {
                self.gain(self.focus, ctx.hero, ctx.class, rule);
            }
        }
        let spent = [
            marked.then_some((Mark, marked_by)),
            exposed.then_some((Expose, exposed_by)),
        ];
        self.hurt(i, n, spent.into_iter().flatten());
        if self.foes[i].hp == 0 {
            return Ok(());
        }
        match a.rider {
            Some(Rider::MarkOnHit | Rider::Quarry(_)) => self.apply(0, id, Mark, 2)?,
            Some(Rider::Bind) => self.apply(0, id, Curse, 2)?,
            Some(Rider::Dread) => self.delay(i)?,
            Some(Rider::Pilfer) if self.foes[i].intent == Intent::Interrupted => {
                self.recover(ctx, 1)
            }
            _ => {}
        }
        match a.effect {
            Effect::Expose => self.apply(0, id, Expose, 2)?,
            Effect::Root => self.apply(0, id, Root, 2)?,
            Effect::Weaken => self.apply(0, id, Weaken, 2)?,
            Effect::Entangle => {
                self.apply(0, id, Root, 2)?;
                self.apply(0, id, Weaken, 2)?
            }
            Effect::Slow => self.delay(i)?,
            _ => {}
        }
        Ok(())
    }
    fn delay(&mut self, i: usize) -> Result<(), Error> {
        self.foes[i].delayed = Some(self.round.checked_add(1).ok_or(Error::Limit)?);
        self.apply(0, self.foes[i].id, Slow, 2)
    }
    pub(super) fn end_turn(&mut self, h: &mut Hero, book: &Book) {
        // Only periodic damage ticks on a main action. Other effects
        // belong to a particular attack, hit, enemy turn or round.
        let (n, expired) = self.current_effects_mut().spend(Burn, 1);
        if n > 0 {
            let loss = h.hp.min(i16::from(book.progression.burn_hp));
            h.hp -= loss;
            self.record(0, 0, Fact::Damage(loss));
            if expired {
                self.record(0, 0, Fact::Expired(Burn))
            }
        }
    }
}

impl Encounter {
    pub(super) fn main_recovery(&mut self, hero: &mut Hero, class: &Discipline, a: &Choice) {
        if let Some(rule) = class.gain
            && let GainOn::MainAction {
                free_only,
                exclude_flee,
            } = rule.on
            && (!free_only || a.cost == 0)
            && (!exclude_flee || a.skill != Skill::Flee)
        {
            self.gain(self.focus, hero, class, rule);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ward_absorption_is_bounded_and_consumed_once() {
        let mut effects = Effects::default();
        effects.set(Ward, 4);
        effects.set(Guard, 1);
        assert_eq!(effects.absorb(Ward, 1), (1, false));
        assert_eq!(effects.get(Ward), 3);
        assert_eq!(effects.absorb(Ward, 6), (3, true));
        assert_eq!(effects.get(Ward), 0);
        assert_eq!(effects.absorb(Ward, 3), (0, false));
        assert_eq!(effects.get(Guard), 1);
    }
    #[test]
    fn raw_floor_precedes_affinity() {
        assert_eq!(response(None).apply(-3), 1);
        assert_eq!(response(Some(Affinity::Resist)).apply(-3), 1);
        assert_eq!(response(Some(Affinity::Weak)).apply(3), 4);
        assert_eq!(response(Some(Affinity::Resist)).apply(5), 2);
        assert_eq!(response(Some(Affinity::Immune)).apply(7), 0);
    }
}
