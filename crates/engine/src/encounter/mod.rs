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
    curse_source: u16,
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
    pub fn ac(&self) -> i16 {
        self.armor + i16::from(self.effects.get(Condition::Armor))
            - if self.effects.get(Condition::Expose) > 0 {
                2
            } else {
                0
            }
    }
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
    pub boss: bool,
    serial: u16,
    reclaim_for: Vec<u16>,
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
    const MAX_FOES: usize = 4;
    pub(crate) fn matches_challenge(&self, challenge: Challenge) -> bool {
        self.is_ally(self.focus)
            && self.reclaim_for.is_empty()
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
            && self.foes.iter().all(|f| {
                (1..=20).contains(&f.level)
                    && f.maximum > 0
                    && (0..=f.maximum).contains(&f.hp)
                    && (f.variant.is_none() || f.level >= 5)
                    && self.is_ally(f.curse_source)
                    && f.mends <= 5
            })
    }
    pub fn reclaimed(&self) -> bool {
        self.reclaimed.contains(&self.focus)
    }
    #[allow(clippy::too_many_arguments)] // Entry facts and independent mutable hero and RNG.
    pub fn begin(
        room: u8,
        exit: usize,
        lead: &Enemy,
        threat: u8,
        boss: bool,
        hero: &mut Hero,
        book: &Book,
        rng: &mut Stream,
    ) -> Result<Self, Error> {
        Self::begin_party(
            room,
            exit,
            lead,
            Challenge {
                level: hero.level,
                threat,
                company_percent: 100,
                seed: rng.seed(),
            },
            boss,
            hero,
            book,
            rng,
            None,
            &[],
            (0, 0),
        )
    }
    #[allow(clippy::too_many_arguments)] // Entry facts and independent mutable hero and RNG.
    pub(crate) fn begin_party(
        room: u8,
        exit: usize,
        lead: &Enemy,
        challenge: Challenge,
        boss: bool,
        hero: &mut Hero,
        book: &Book,
        rng: &mut Stream,
        team: Option<&mut crate::adventure::Household>,
        previous: &[Vec<String>],
        (pressure, alertness): (i16, i16),
    ) -> Result<Self, Error> {
        if !challenge.valid() {
            return Err(Error::InvalidDefinition);
        }
        let threat = challenge.threat;
        let reinforced =
            threat >= 2 && challenge.company_percent >= book.director.company_threshold;
        let initiative = rng.roll(Die::D20) + modifier(hero.dexterity) + alertness;
        let mut b = Self {
            pressure,
            reserves: boss && reinforced && threat >= 3,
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
            boss,
            retired: vec![],
            serial: 0,
            reclaim_for: vec![],
            reclaimed: vec![],
        };
        b.record(0, 0, Fact::Initiative(initiative));
        let director = crate::adventure::Director::new(book);
        let mut draw = challenge.formation_stream(room);
        for (enemy, level) in director.group(lead, challenge, boss, previous, &mut draw)? {
            let variant = director.variant(enemy, level, &mut draw);
            b.spawn(enemy, level, variant, book, rng, 1)?;
        }
        b.register(team.as_deref(), rng);
        b.pending = b.order(1);
        // Harden a single vanguard. Use the rally queue so the heavy strike
        // can only replace an uncommitted plan before a player decision.
        if reinforced && b.foes.len() > 1 {
            let i = usize::from(boss);
            b.foes[i].rally = true;
            b.apply(
                b.foes[i].id,
                b.foes[i].id,
                Condition::Armor,
                book.director.opening_armor,
            )?;
        }
        if !boss && pressure > 0 && threat >= 2 && b.foes.len() > 1 {
            for i in 0..crate::adventure::Director::new(book)
                .guards()
                .min(b.foes.len())
            {
                let id = b.foes[i].id;
                b.foes[i].rally = true;
                b.apply(id, id, Condition::Armor, book.director.alert_armor)?;
            }
        }
        b.advance(hero, book, rng, team)?;
        Ok(b)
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
        let level = level.clamp(e.levels[0], e.levels[1]);
        let steps = i16::from(level - 1);
        let d = &book.progression.difficulty;
        let profile = match e.rank {
            Rank::Minion => 0,
            Rank::Standard => 1,
            Rank::Elite => 2,
            Rank::Keeper => 3,
        };
        let mut maximum = e.hp + steps * i16::from(d.hp_tenths[profile]) / 10;
        if e.rank == Rank::Keeper {
            maximum += (i32::from(maximum)
                * i32::from(self.challenge.company_percent.saturating_sub(100))
                / i32::from(book.director.keeper_divisor)) as i16;
        }
        let f = Foe {
            curse_source: 0,
            maximum,
            level,
            variant,
            mends: 0,
            armor: e.ac
                + steps / i16::from(d.armor_levels)
                + i16::from(book.director.armored) * i16::from(variant == Some(Variant::Armored)),
            attack: e.attack + steps / i16::from(d.attack_levels),
            damage_bonus: steps / i16::from(d.damage_levels),
            id,
            kind: e.id.clone(),
            hp: maximum,
            initiative,
            dex: e.dexterity,
            intent: Intent::Prepare,
            target: 0,
            effects: Effects::default(),
            step: 0,
            rally: false,
            reacted: false,
            delayed: None,
            ready,
        };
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
            if c == Condition::Curse {
                self.foes[i].curse_source = self.focus;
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
    pub(crate) fn settle_curse(
        &mut self,
        h: &mut Hero,
        team: Option<&mut crate::adventure::Household>,
        book: &Book,
    ) -> Result<(), Error> {
        let mut team = team;
        for id in std::mem::take(&mut self.reclaim_for) {
            if self.reclaimed.contains(&id) {
                continue;
            }
            let source = actor_mut(id, h, team.as_deref_mut())?;
            let class = book
                .classes
                .iter()
                .find(|c| c.id == source.class)
                .ok_or(Error::InvalidDefinition)?;
            if class.resource == Resource::PactCharges {
                let old = source.points;
                source.recover(class, 1);
                if source.points > old {
                    self.reclaimed.push(id);
                    self.record_actors(id, id, Fact::Points(1));
                }
            }
        }
        Ok(())
    }
    fn hurt(&mut self, i: usize, n: i16) {
        let f = &mut self.foes[i];
        f.hp = (f.hp - n).max(0);
        if f.hp == 0 {
            let id = f.id;
            self.pending.retain(|v| *v != id);
            self.record(id, id, Fact::Defeated)
        }
    }
}
