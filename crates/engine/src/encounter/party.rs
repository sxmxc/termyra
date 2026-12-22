//! Combat aliases are stable for the locked deployment. Persistent ownership
//! stays on the company, including while a group of enemies is evaded.
use super::*;
use crate::adventure::Household;

pub const FIRST_ALLY: u16 = u16::MAX - 2;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ally {
    pub id: u16,
    pub initiative: i16,
    pub dex: u8,
    pub back: bool,
    pub down: bool,
    effects: Effects,
}

pub(crate) fn actor_mut<'a>(
    id: u16,
    founder: &'a mut Hero,
    team: Option<&'a mut Household>,
) -> Result<&'a mut Hero, Error> {
    if id == 0 {
        return Ok(founder);
    }
    let team = team.ok_or(Error::Unavailable)?;
    let slot = id.checked_sub(FIRST_ALLY).ok_or(Error::Unavailable)?;
    let key = *team
        .company
        .active()
        .get(usize::from(slot))
        .ok_or(Error::Unavailable)?;
    team.members
        .iter_mut()
        .find(|m| m.id == key)
        .map(|m| &mut m.hero)
        .ok_or(Error::Unavailable)
}
impl Encounter {
    /// Inspect the founder while an ally owns the current turn. Never mutate
    /// the saved focus or consume a decision when reading the roster.
    pub fn founder_view(&self) -> Result<Self, Error> {
        let mut view = self.clone();
        view.select(0)?;
        Ok(view)
    }
    pub fn actor(&self) -> u16 {
        self.focus
    }
    pub fn is_ally(&self, id: u16) -> bool {
        id == 0 || self.allies.iter().any(|a| a.id == id)
    }
    pub(super) fn register(&mut self, team: Option<&Household>, rng: &mut Stream) {
        if let Some(t) = team {
            self.founder_back = t.founder_back;
            for (n, m) in t.active().enumerate() {
                let dex = m.hero.dexterity;
                let initiative = rng.roll(Die::D20) + modifier(dex) + m.hero.origin.initiative();
                let id = FIRST_ALLY + n as u16;
                self.allies.push(Ally {
                    id,
                    dex,
                    initiative,
                    back: m.back,
                    down: m.hero.hp == 0,
                    effects: Effects::default(),
                });
                self.record(id, id, Fact::Initiative(initiative))
            }
        }
    }
    pub(super) fn select(&mut self, id: u16) -> Result<(), Error> {
        if self.focus == id {
            return Ok(());
        }
        if !self.is_ally(id) {
            return Err(Error::Unavailable);
        }
        self.focus = id;
        Ok(())
    }
    pub(super) fn target(&self, enemy: u16, reach: crate::combat::Reach) -> u16 {
        let mut choices = Vec::with_capacity(4);
        if !self.founder_down {
            choices.push((self.founder_back, 0))
        }
        choices.extend(
            self.allies
                .iter()
                .filter(|a| !a.down)
                .map(|a| (a.back, a.id)),
        );
        if reach == crate::combat::Reach::Front && choices.iter().any(|v| !v.0) {
            choices.retain(|v| !v.0)
        }
        if choices.is_empty() {
            return 0;
        }
        choices[((self.round as usize).wrapping_add(usize::from(enemy))) % choices.len()].1
    }
    pub(super) fn mark_down(&mut self, id: u16, down: bool) {
        if id == 0 {
            self.founder_down = down
        } else if let Some(ally) = self.allies.iter_mut().find(|a| a.id == id) {
            ally.down = down
        }
        if down {
            self.pending.retain(|v| *v != id)
        }
    }
    pub(crate) fn sync_health(&mut self, h: &Hero, team: Option<&Household>) {
        self.mark_down(0, h.hp <= 0);
        if let Some(t) = team {
            self.founder_back = t.founder_back;
            for (n, m) in t.active().enumerate() {
                if let Some(a) = self.allies.get_mut(n) {
                    a.back = m.back;
                }
                self.mark_down(FIRST_ALLY + n as u16, m.hero.hp <= 0)
            }
        }
    }
    pub fn wiped(&self) -> bool {
        self.founder_down && self.allies.iter().all(|a| a.down)
    }
    pub fn rear_melee(&self) -> bool {
        let back = if self.focus == 0 {
            self.founder_back
        } else {
            self.allies.iter().any(|a| a.id == self.focus && a.back)
        };
        back && ((!self.founder_down && !self.founder_back)
            || self.allies.iter().any(|a| !a.down && !a.back))
    }
}

impl Encounter {
    pub fn ally_choices(
        &self,
        a: &Choice,
        founder: &Hero,
        team: Option<&Household>,
    ) -> Vec<(u16, u8)> {
        let Some(t) = team else { return vec![] };
        if self.allies.is_empty()
            || !(a.skill == Skill::Aid
                || matches!(a.skill, Skill::Ability(_))
                    && a.aim == Aim::SelfOnly
                    && matches!(
                        a.effect,
                        Effect::Cleanse | Effect::Sanctuary | Effect::Regrowth | Effect::Ward
                    ))
        {
            return vec![];
        }
        let caster = if self.focus == 0 {
            founder
        } else {
            let Some(member) = self
                .focus
                .checked_sub(FIRST_ALLY)
                .and_then(|n| t.active().nth(usize::from(n)))
            else {
                return vec![];
            };
            &member.hero
        };
        let group_benefit = a.improves_party(self, caster.level);
        std::iter::once((0, founder))
            .chain(
                t.active()
                    .enumerate()
                    .map(|(n, m)| (FIRST_ALLY + n as u16, &m.hero)),
            )
            .filter_map(|(id, h)| {
                let amount = i16::from(a.healing).min(h.max_hp - h.hp).max(0) as u8;
                let eligible = match a.skill {
                    Skill::Aid => h.hp == 0,
                    _ => {
                        h.hp > 0
                            && (amount > 0 || a.benefits(self.effects_for(id)) || group_benefit)
                    }
                };
                eligible.then_some((id, amount))
            })
            .collect()
    }
    pub fn effects_for(&self, id: u16) -> Option<&Effects> {
        if id == 0 {
            return Some(&self.effects);
        }
        self.allies.iter().find(|a| a.id == id).map(|a| &a.effects)
    }
    // Focus is checked by select and validated on snapshot recovery.
    pub fn current_effects(&self) -> &Effects {
        self.effects_for(self.focus)
            .expect("validated combat focus")
    }
    pub(super) fn current_effects_mut(&mut self) -> &mut Effects {
        if self.focus == 0 {
            &mut self.effects
        } else {
            &mut self
                .allies
                .iter_mut()
                .find(|a| a.id == self.focus)
                .expect("validated combat focus")
                .effects
        }
    }
    pub(crate) fn assist(
        &mut self,
        d: Decision,
        founder: &mut Hero,
        team: &mut Household,
        b: &Book,
    ) -> Result<(), Error> {
        let [to, marker] = d.targets;
        if marker != 1 || self.room != d.encounter || self.pending.front() != Some(&self.focus) {
            return Err(Error::Unavailable);
        }
        let from = self.focus;
        let caster = actor_mut(from, founder, Some(team))?;
        let class = b
            .classes
            .iter()
            .find(|c| c.id == caster.class)
            .ok_or(Error::InvalidDefinition)?;
        let a = self
            .choices(caster, class, b, &[])?
            .into_iter()
            .find(|a| a.skill == d.skill)
            .ok_or(Error::Unavailable)?;
        if a.quick && self.quick_spent
            || !self
                .ally_choices(&a, founder, Some(team))
                .iter()
                .any(|v| v.0 == to)
        {
            return Err(Error::Unavailable);
        }
        let caster = actor_mut(from, founder, Some(team))?;
        let old = caster.points;
        caster.points = old.checked_sub(a.cost).ok_or(Error::Exhausted)?;
        self.record(0, 0, Fact::Used(a.skill));
        self.points(old, caster.points);
        let ward = caster.trigger(Trigger::Rescue);
        self.select(to)?;
        let recipient = actor_mut(to, founder, Some(team))?;
        let actual = recipient.heal(a.healing);
        if actual > 0 {
            self.record_actors(from, to, Fact::Heal(actual));
            if from != to {
                self.gear_ward(from, Trigger::Rescue, ward)?;
            }
        }
        if a.skill != Skill::Aid {
            self.support(a.effect, a.strength, from)?
        }
        self.mark_down(to, recipient.hp == 0);
        self.select(from)?;
        self.technique(&a, actor_mut(from, founder, Some(team))?)?;
        self.quick_spent = a.quick;
        if !a.quick {
            self.pending.pop_front();
            let caster = actor_mut(from, founder, Some(team))?;
            self.end_turn(caster, b);
            let old = caster.points;
            caster.recover(class, recovery(class, &a));
            self.points(old, caster.points)
        }
        Ok(())
    }
}
