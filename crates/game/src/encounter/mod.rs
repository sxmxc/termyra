//! At a decision pending begins with the hero, followed by this round's unplayed suffix.
use crate::{adventure::Book, combat::*, modifier, resolution::*};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
mod actions;
mod enemies;
mod party;
mod techniques;
pub use actions::*;
pub use party::*;
pub type Knowledge = Vec<(String, Element, Affinity)>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effects(pub Vec<(Condition, u8)>);
impl Effects {
    pub fn get(&self, c: Condition) -> u8 {
        self.0.iter().find(|x| x.0 == c).map_or(0, |x| x.1)
    }
    /// Return damage intercepted and whether this hit spent the last point.
    fn absorb(&mut self, damage: i16) -> (i16, bool) {
        let ward = self.get(Condition::Ward);
        let absorbed = damage.clamp(0, i16::from(ward));
        if absorbed > 0 {
            self.set(Condition::Ward, ward - absorbed as u8)
        }
        (absorbed, ward > 0 && absorbed == i16::from(ward))
    }
    fn take(&mut self, c: Condition) -> u8 {
        let n = self.get(c);
        self.0.retain(|x| x.0 != c);
        n
    }
    fn set(&mut self, c: Condition, n: u8) {
        self.take(c);
        if n > 0 {
            self.0.push((c, n))
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Foe {
    /// At most one source per condition. Reading an attribution also checks
    /// that the corresponding effect is still present.
    sources: Vec<(Condition, u16)>,
    pub level: u8,
    pub variant: Option<Variant>,
    pub maximum: i16,
    armor: i16,
    attack: i16,
    damage_bonus: i16,
    #[serde(default)]
    mends: u8,
    pub id: u16,
    pub kind: String,
    pub hp: i16,
    pub initiative: i16,
    pub dex: u8,
    pub intent: Intent,
    pub target: u16,
    pub effects: Effects,
    step: usize,
    #[serde(default)]
    rally: bool,
    #[serde(default)]
    reacted: bool,
    pub delayed: Option<u32>,
    pub ready: u32,
}
impl Foe {
    pub(crate) fn matches_origin(&self, original: &Self) -> bool {
        self.id == original.id
            && self.kind == original.kind
            && self.level == original.level
            && self.variant == original.variant
            && self.maximum == original.maximum
            && self.armor == original.armor
            && self.attack == original.attack
            && self.damage_bonus == original.damage_bonus
            && self.dex == original.dex
    }

    fn build(
        e: &Enemy,
        level: u8,
        variant: Option<Variant>,
        forces: crate::adventure::Forces<'_>,
        challenge: Challenge,
        id: u16,
    ) -> Result<Self, Error> {
        if !e.valid_formation() || !forces.difficulty.valid() {
            return Err(Error::InvalidDefinition);
        }
        let level = level.clamp(e.levels[0], e.levels[1]);
        let steps = i16::from(level - 1);
        let d = forces.difficulty;
        let mut maximum = e.hp + steps * i16::from(e.hp_tenths) / 10;
        if let Some(divisor) = e.company_divisor {
            maximum += (i32::from(maximum)
                * i32::from(challenge.company_percent.saturating_sub(100))
                / i32::from(divisor)) as i16;
        }
        Ok(Self {
            sources: Vec::new(),
            maximum,
            level,
            variant,
            mends: 0,
            armor: e.ac
                + steps / i16::from(d.armor_levels)
                + i16::from(forces.settings.armored) * i16::from(variant == Some(Variant::Armored)),
            attack: e.attack + steps / i16::from(d.attack_levels),
            damage_bonus: steps / i16::from(d.damage_levels),
            id,
            kind: e.id.clone(),
            hp: maximum,
            initiative: 0,
            dex: e.dexterity,
            intent: Intent::Prepare,
            target: 0,
            effects: Effects::default(),
            step: 0,
            rally: false,
            reacted: false,
            delayed: None,
            ready: 1,
        })
    }

    pub fn ac(&self) -> i16 {
        self.armor + i16::from(self.effects.get(Condition::Armor))
            - if self.effects.get(Condition::Expose) > 0 {
                2
            } else {
                0
            }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Defeat {
    killer: u16,
    conditions: Vec<(Condition, Option<u16>)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Encounter {
    #[serde(default)]
    pressure: i16,
    /// Snapshotted on contact so an escape cannot reroll the opposition.
    #[serde(default)]
    reserves: bool,
    challenge: Challenge,
    #[serde(default)]
    pub allies: Vec<Ally>,
    #[serde(default)]
    focus: u16,
    #[serde(default)]
    founder_down: bool,
    #[serde(default)]
    founder_back: bool,
    pub room: u8,
    pub exit: usize,
    pub round: u32,
    pub quick_spent: bool,
    pub initiative: i16,
    pub dex: u8,
    pub foes: Vec<Foe>,
    pub pending: VecDeque<u16>,
    pub effects: Effects,
    // A grant may cross one recipient turn if no foe has acted yet.
    fresh: Vec<(u16, Condition)>,
    pub log: VecDeque<Record>,
    #[serde(default)]
    pub sequence: u64,
    #[serde(default)]
    pub retired: Vec<(u16, String)>,
    serial: u16,
    /// A party-wide gain is resolved after returning the acting hero's borrow.
    #[serde(skip)]
    defeats: Vec<Defeat>,
    reclaimed: Vec<u16>,
}
fn enemy<'a>(book: &'a Book, id: &str) -> Result<&'a Enemy, Error> {
    book.enemies
        .iter()
        .find(|e| e.id == id)
        .ok_or(Error::InvalidDefinition)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Challenge {
    pub level: u8,
    pub threat: u8,
    pub company_percent: u16,
    pub seed: u64,
}
impl Challenge {
    pub(crate) fn formation_stream(self, room: u8) -> Stream {
        Stream::new(self.seed ^ 0xd117 ^ u64::from(room))
    }
    pub(crate) fn valid(self) -> bool {
        (1..=20).contains(&self.level)
            && self.threat <= 5
            && (100..=280).contains(&self.company_percent)
    }
}
impl Encounter {
    pub(crate) const MAX_FOES: usize = 4;
    pub(crate) fn matches_challenge(&self, challenge: Challenge) -> bool {
        self.is_ally(self.focus)
            && self.defeats.is_empty()
            && self.reclaimed.len() <= 1 + self.allies.len()
            && self
                .reclaimed
                .iter()
                .enumerate()
                .all(|(i, &id)| self.is_ally(id) && !self.reclaimed[..i].contains(&id))
            && self.challenge == challenge
            && self.fresh.len() <= 3 * (1 + self.allies.len())
            && self.fresh.iter().enumerate().all(|(i, &(id, c))| {
                matches!(c, Condition::Guard | Condition::Ward | Condition::Counter)
                    && self
                        .effects_for(id)
                        .is_some_and(|effects| effects.get(c) > 0)
                    && !self.fresh[..i].contains(&(id, c))
            })
            && (1..=Self::MAX_FOES).contains(&self.foes.len())
            && self.serial < FIRST_ALLY
            && self.foes.iter().enumerate().all(|(i, f)| {
                (1..=self.serial).contains(&f.id)
                    && self.foes[..i].iter().all(|other| other.id != f.id)
                    && (1..=20).contains(&f.level)
                    && f.maximum > 0
                    && (0..=f.maximum).contains(&f.hp)
                    && (f.variant.is_none() || f.level >= 5)
                    && f.sources.iter().enumerate().all(|(i, (c, source))| {
                        self.is_ally(*source) && !f.sources[..i].iter().any(|(other, _)| other == c)
                    })
                    && f.mends <= 5
            })
    }
    pub fn reclaimed(&self) -> bool {
        self.reclaimed.contains(&self.focus)
    }
    pub fn begin(
        room: u8,
        exit: usize,
        lead: &Enemy,
        threat: u8,
        hero: &mut Hero,
        book: &Book,
        rng: &mut Stream,
    ) -> Result<Self, Error> {
        let challenge = Challenge {
            level: hero.level,
            threat,
            company_percent: 100,
            seed: rng.seed(),
        };
        let roster = Self::form(room, lead, challenge, book.forces(), &[])?;
        Self::begin_formed(room, exit, roster, challenge, hero, book, rng, None, (0, 0))
    }
    /// Formations and variants are fixed before contact. This consumes no initiative or attack rolls.
    pub(crate) fn form(
        group_id: u8,
        lead: &Enemy,
        challenge: Challenge,
        director: crate::adventure::Forces<'_>,
        previous: &[Vec<String>],
    ) -> Result<Vec<Foe>, Error> {
        if !challenge.valid() {
            return Err(Error::InvalidDefinition);
        }
        let mut draw = challenge.formation_stream(group_id);
        director
            .group(lead, challenge, previous, &mut draw)?
            .into_iter()
            .enumerate()
            .map(|(i, (e, level))| {
                Foe::build(
                    e,
                    level,
                    director.variant(e, level, &mut draw),
                    director,
                    challenge,
                    (i + 1) as u16,
                )
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)] // Entry facts and independent mutable hero and RNG.
    pub(crate) fn begin_formed(
        room: u8,
        exit: usize,
        mut roster: Vec<Foe>,
        challenge: Challenge,
        hero: &mut Hero,
        book: &Book,
        rng: &mut Stream,
        team: Option<&mut crate::adventure::Household>,
        (pressure, alertness): (i16, i16),
    ) -> Result<Self, Error> {
        if !challenge.valid()
            || !(1..=Self::MAX_FOES).contains(&roster.len())
            || !roster.iter().any(|f| f.hp > 0)
        {
            return Err(Error::InvalidDefinition);
        }
        let lead = enemy(book, &roster[0].kind)?;
        let threat = challenge.threat;
        let reinforced =
            threat >= 2 && challenge.company_percent >= book.director.company_threshold;
        let initiative = rng.roll(Die::D20) + modifier(hero.dexterity) + alertness;
        let mut b = Self {
            pressure,
            reserves: lead.reserve_wave && reinforced && threat >= 3,
            challenge,
            allies: vec![],
            focus: 0,
            founder_down: false,
            founder_back: false,
            room,
            exit,
            round: 1,
            quick_spent: false,
            initiative,
            dex: hero.dexterity,
            foes: vec![],
            pending: VecDeque::new(),
            effects: Effects::default(),
            fresh: vec![],
            log: VecDeque::new(),
            sequence: 0,
            retired: vec![],
            serial: 0,
            defeats: vec![],
            reclaimed: vec![],
        };
        b.record(0, 0, Fact::Initiative(initiative));
        b.serial = roster.len() as u16;
        for f in roster.iter_mut().filter(|f| f.hp > 0) {
            f.initiative = rng.roll(Die::D20) + modifier(f.dex) + pressure;
            b.record(f.id, 0, Fact::Initiative(f.initiative));
        }
        b.foes = roster;
        b.register(team.as_deref(), rng);
        b.pending = b.order(1);
        // Harden a single vanguard. Use the rally queue so the heavy strike
        // can only replace an uncommitted plan before a player decision.
        if reinforced && b.living().count() > 1 {
            let i = b
                .foes
                .iter()
                .enumerate()
                .find(|(i, f)| f.hp > 0 && (*i > 0 || lead.escort_cost.is_none()))
                .map(|(i, _)| i)
                .ok_or(Error::InvalidDefinition)?;
            b.foes[i].rally = true;
            b.apply(
                b.foes[i].id,
                b.foes[i].id,
                Condition::Armor,
                book.director.opening_armor,
            )?;
        }
        if lead.escort_cost.is_none() && pressure > 0 && threat >= 2 && b.living().count() > 1 {
            for i in 0..crate::adventure::Director::new(book)
                .guards()
                .min(b.foes.len())
            {
                if b.foes[i].hp == 0 {
                    continue;
                }
                let id = b.foes[i].id;
                b.foes[i].rally = true;
                b.apply(id, id, Condition::Armor, book.director.alert_armor)?;
            }
        }
        b.advance(hero, book, rng, team)?;
        Ok(b)
    }
    pub(crate) fn restore_log(&mut self, previous: VecDeque<Record>) {
        let skip = (previous.len() + self.log.len()).saturating_sub(48);
        self.log = previous
            .into_iter()
            .chain(self.log.drain(..))
            .skip(skip)
            .collect();
        self.prune_names();
    }

    pub fn living(&self) -> impl Iterator<Item = &Foe> {
        self.foes.iter().filter(|f| f.hp > 0)
    }
    fn index(&self, id: u16) -> Result<usize, Error> {
        self.foes
            .iter()
            .position(|f| f.id == id && f.hp > 0)
            .ok_or(Error::Unavailable)
    }
    pub(crate) fn record(&mut self, actor: u16, target: u16, fact: Fact) {
        let alias = |id| if id == 0 { self.focus } else { id };
        self.record_actors(alias(actor), alias(target), fact)
    }
    // Explicit party identities, including zero for the founder.
    fn record_actors(&mut self, actor: u16, target: u16, fact: Fact) {
        self.sequence = self.sequence.saturating_add(1);
        if self.log.len() >= 48 {
            self.log.pop_front();
        }
        self.log.push_back(Record(self.round, actor, target, fact))
    }
    pub fn order(&self, round: u32) -> VecDeque<u16> {
        let mut keys = vec![(false, -self.initiative, 255 - self.dex, 0)];
        if self.founder_down && !self.allies.is_empty() {
            keys.clear()
        }
        keys.extend(
            self.allies
                .iter()
                .filter(|a| !a.down)
                .map(|a| (false, -a.initiative, 255 - a.dex, a.id)),
        );
        keys.extend(
            self.living()
                .filter(|f| f.ready <= round)
                .map(|f| (f.delayed == Some(round), -f.initiative, 255 - f.dex, f.id)),
        );
        keys.sort_unstable();
        keys.into_iter().map(|k| k.3).collect()
    }
    /// Keep identities for the bounded record window, even when a summon
    /// reuses a defeated foe's display slot.
    pub(crate) fn prune_names(&mut self) {
        self.retired.retain(|(id, _)| {
            self.log.iter().any(|r| r.1 == *id || r.2 == *id)
                || self.foes.iter().any(|f| f.target == *id)
        });
    }
    fn spawn(
        &mut self,
        e: &Enemy,
        level: u8,
        variant: Option<Variant>,
        book: &Book,
        rng: &mut Stream,
        ready: u32,
    ) -> Result<(), Error> {
        let id = self.serial.checked_add(1).ok_or(Error::Limit)?;
        if id >= FIRST_ALLY {
            return Err(Error::Limit);
        }
        self.serial = id;
        let initiative = rng.roll(Die::D20) + modifier(e.dexterity) + self.pressure;
        let mut f = Foe::build(e, level, variant, book.forces(), self.challenge, id)?;
        f.initiative = initiative;
        f.ready = ready;
        if self.foes.len() < Self::MAX_FOES {
            self.foes.push(f)
        } else {
            let slot = self
                .foes
                .iter_mut()
                .find(|f| f.hp == 0)
                .ok_or(Error::Limit)?;
            self.retired.push((slot.id, std::mem::take(&mut slot.kind)));
            *slot = f;
        }
        self.record(id, 0, Fact::Initiative(initiative));
        Ok(())
    }
    fn grant(&mut self, source: u16, c: Condition, n: u8) {
        if self.current_effects().get(c) >= n {
            return;
        }
        self.current_effects_mut().set(c, n);
        if matches!(c, Condition::Guard | Condition::Ward | Condition::Counter)
            && !self.fresh.contains(&(self.focus, c))
        {
            self.fresh.push((self.focus, c));
        }
        self.record_actors(source, self.focus, Fact::Applied(c, n));
    }
    fn begin_turn_protection(&mut self) {
        for c in [Condition::Guard, Condition::Ward, Condition::Counter] {
            if !self.fresh.contains(&(self.focus, c)) && self.current_effects_mut().take(c) > 0 {
                self.record(0, 0, Fact::Expired(c));
            }
        }
        self.fresh.retain(|(id, _)| *id != self.focus);
    }
    fn apply(&mut self, actor: u16, target: u16, c: Condition, n: u8) -> Result<(), Error> {
        if target == 0 {
            if matches!(c, Condition::Guard | Condition::Ward | Condition::Counter) {
                self.grant(self.focus, c, n);
                return Ok(());
            }
            self.current_effects_mut().set(c, n)
        } else {
            let i = self.index(target)?;
            let sources = &mut self.foes[i].sources;
            sources.retain(|(condition, _)| *condition != c);
            if actor == 0 {
                sources.push((c, self.focus));
            }
            self.foes[i].effects.set(c, n)
        }
        self.record(actor, target, Fact::Applied(c, n));
        Ok(())
    }
    fn heal(&mut self, h: &mut Hero, n: u8) {
        let actual = h.heal(n);
        if actual > 0 {
            self.record(0, 0, Fact::Heal(actual))
        }
    }
    fn gain(&mut self, id: u16, hero: &mut Hero, class: &Discipline, rule: ResourceGain) {
        if rule.once_per_battle && self.reclaimed.contains(&id) {
            return;
        }
        let old = hero.points;
        hero.recover(class, rule.amount);
        if hero.points > old {
            if rule.once_per_battle {
                self.reclaimed.push(id);
            }
            self.record_actors(id, id, Fact::Points(i16::from(hero.points - old)));
        }
    }

    pub(crate) fn settle_defeats(
        &mut self,
        h: &mut Hero,
        mut team: Option<&mut crate::adventure::Household>,
        book: &Book,
    ) -> Result<(), Error> {
        for Defeat { killer, conditions } in std::mem::take(&mut self.defeats) {
            let mut recipients = vec![killer];
            for source in conditions.iter().filter_map(|(_, source)| *source) {
                if !recipients.contains(&source) {
                    recipients.push(source);
                }
            }
            for id in recipients {
                let hero = actor_mut(id, h, team.as_deref_mut())?;
                let class = book
                    .classes
                    .iter()
                    .find(|c| c.id == hero.class)
                    .ok_or(Error::InvalidDefinition)?;
                if let Some(rule) = class.gain
                    && let GainOn::Defeat {
                        required_condition,
                        applied_by_recipient,
                    } = rule.on
                    && (applied_by_recipient || id == killer)
                    && required_condition.is_none_or(|c| {
                        conditions.iter().any(|&(active, source)| {
                            active == c && (!applied_by_recipient || source == Some(id))
                        })
                    })
                {
                    self.gain(id, hero, class, rule);
                }
            }
        }
        Ok(())
    }

    /// Casualties sustained while this encounter was suspended cannot act.
    /// Leave precommitted support targets intact so that they visibly fizzle.
    pub(crate) fn after_clash(&mut self) {
        self.pending
            .retain(|id| !self.foes.iter().any(|f| f.id == *id && f.hp == 0));
    }
    fn hurt(&mut self, i: usize, n: i16, consumed: impl IntoIterator<Item = Condition>) {
        let f = &mut self.foes[i];
        f.hp = (f.hp - n).max(0);
        if f.hp == 0 {
            // Snapshot the conditions at impact, including those consumed by the blow.
            // An enemy can expose itself without a party member earning that attribution.
            let conditions = f
                .effects
                .0
                .iter()
                .map(|&(c, _)| c)
                .chain(consumed)
                .map(|c| {
                    (
                        c,
                        f.sources
                            .iter()
                            .find(|(effect, _)| *effect == c)
                            .map(|v| v.1),
                    )
                })
                .collect();
            self.defeats.push(Defeat {
                killer: self.focus,
                conditions,
            });
            let id = f.id;
            self.pending.retain(|v| *v != id);
            self.record(id, id, Fact::Defeated)
        }
    }
}
