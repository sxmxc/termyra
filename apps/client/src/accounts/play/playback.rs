//! Keep one immutable destination and one visible scene. Only live, contiguous
//! replies enter playback. A fresh admission always starts at the saved scene.
use super::*;
use battle::{BattleUi, Popup};
use protocol::play::*;

use settings::Speed;
#[derive(Clone)]
pub struct Playback {
    scene: Box<Scene>,
    battle: BattleUi,
    cursor: usize,
    fast: bool,
}
impl Playback {
    fn combat(&self) -> Option<&Combat> {
        match &self.scene.state {
            PlayState::Combat(b) => Some(b),
            _ => self.battle.previous.as_deref(),
        }
    }
}
impl Play {
    /// The refreshed menus and their revision have already been validated.
    /// Describe the accepted choice using the matching pre-action projection.
    pub fn present_menu(&mut self, old: &Self) {
        if self.scene.revision == old.scene.revision {
            return;
        }
        let mut drink = None;
        if let Some(ui) = &old.company
            && let Some((id, index)) = ui.promotion
            && let Some((name, growth)) = ui.growth(id)
            && let Some(step) = growth.choices.get(index)
            && let Some((_, after)) = self.company.as_ref().and_then(|c| c.growth(id))
            && after.level == step.1
        {
            let who = if id == 0 { &self.player } else { name };
            self.scene.log = vec![
                format!("{who} reached level {}.", after.level),
                format!(
                    "Max HP {} → {} · Proficiency +{} → +{}",
                    step.2[0], step.2[1], step.3[0], step.3[1]
                ),
            ];
            if !step.4.is_empty() {
                self.scene.log.push(step.4.clone())
            }
            self.scene.log.extend(
                step.5
                    .iter()
                    .filter(|a| a.level <= after.level)
                    .map(|a| format!("{who} learned {}.", a.name)),
            );
        } else if let Some(pack) = &old.pack
            && pack.dialog == Some(pack::Dialog::Drink)
            && let Some(item) = pack.selected()
            && let Some(target) = item.treatments.get(pack.choice)
        {
            drink = Some(&item.name);
            let name = if target.id.is_none() {
                &self.player
            } else {
                &target.name
            };
            self.scene
                .log
                .insert(0, format!("{name} drinks {}.", item.name));
            if target.points > 0
                && let Some(last) = self
                    .scene
                    .log
                    .get_mut(1 + usize::from(target.after > target.hp))
            {
                *last = format!("{name} recovers {} {}.", target.points, target.resource);
            }
            if target.after > target.hp
                && let Some(line) = self.scene.log.get_mut(1)
            {
                *line = format!("{name} · HP {} → {}", target.hp, target.after);
            }
        }
        if let Some(ui) = &mut self.company
            && ui.message.is_empty()
            && !self.scene.log.is_empty()
        {
            ui.message = self.scene.log[0].clone();
        }
        if let Some(pack) = &mut self.pack
            && self.scene.log.len() > 1
        {
            // The backpack has one status line. Keep the actor on the outcome
            // and leave the full drinking narration in playback.
            pack.message = match drink {
                Some(item) => format!("{item} · {}", self.scene.log[1..].join(" ")),
                None => self.scene.log.join(" "),
            };
        }
        self.present(old);
    }
    pub fn present(&mut self, old: &Self) {
        self.battle.feedback = 0;
        if self.settings.event_speed == Speed::Instant || self.scene.revision == old.scene.revision
        {
            return;
        }
        if self.combat().is_none()
            && self.scene.log.len() < 2
            && !matches!(&self.scene.state, PlayState::Expedition{exploration,..} if exploration.outcome.as_ref().is_some_and(|out|out.check.is_some()))
        {
            return;
        }
        let mut visible = old.scene.clone();
        let mut show_check = false;
        let cursor = if let Some(end) = self.combat() {
            let added = match &self.scene.result {
                Some(Ending::Battle { records, .. }) => records.len(),
                Some(Ending::Save { .. }) => 1,
                None => end
                    .serial
                    .saturating_sub(old.combat().map_or(0, |b| b.serial))
                    as usize,
            };
            if added == 0 || added > end.records.len() {
                return;
            }
            let mut b = if let Some(prior) = old.combat() {
                if prior.encounter != end.encounter {
                    return;
                }
                prior.clone()
            } else {
                // Re-entering after flight can supply an entire earlier log.
                if end
                    .records
                    .iter()
                    .any(|r| matches!(r.3, Fact::Used(_) | Fact::Escape(..)))
                {
                    return;
                }
                // Opening initiative can include enemy attacks before control.
                let mut b = end.clone();
                if let PlayState::Expedition { exploration, .. } = &old.scene.state {
                    b.party.clone_from(&exploration.party);
                }
                b.foes.retain(|f| {
                    !end.records
                        .iter()
                        .any(|r| r.3 == Fact::Summon && r.2 == f.id)
                });
                for f in &mut b.foes {
                    f.hp = f.max;
                    f.effects.clear();
                }
                b.effects.clear();
                b.conditions.clear();
                b.order.clear();
                b.next.clear();
                b.saves = None;
                visible.location.clone_from(&self.scene.location);
                b
            };
            b.casts.clone_from(&end.casts);
            b.consumed.clone_from(&end.consumed);
            let start = end.records.len() - added;
            b.records = end.records[..start].to_vec();
            visible.state = PlayState::Combat(Box::new(b));
            start
        } else {
            if self.scene.log.len() > 48 || old.combat().is_some() {
                return;
            }
            let checked = if self.pack.is_none()
                && self.company.is_none()
                && let PlayState::Expedition { exploration, .. } = &self.scene.state
            {
                exploration.outcome.as_ref().filter(|o| o.check.is_some())
            } else {
                None
            };
            show_check = checked.is_some();
            if self.scene.log.len() + usize::from(show_check) < 2 {
                return;
            }
            if let PlayState::Expedition { exploration, .. } = &mut visible.state {
                // Keep the check structured so Settings can change mid-playback.
                exploration.outcome = checked.cloned().map(|mut o| {
                    o.damage = 0;
                    o.gold = 0;
                    o.discovery = false;
                    o
                });
                exploration.recent.clear();
            }
            visible.log.clear();
            0
        };
        self.playback = Some(Box::new(Playback {
            scene: std::mem::replace(&mut self.scene, visible),
            battle: std::mem::take(&mut self.battle),
            cursor,
            fast: false,
        }));
        if !show_check {
            self.advance_frame()
        }
    }
    pub fn delay(&self) -> u32 {
        let Some(p) = &self.playback else { return 0 };
        if self.battle.popup == Some(Popup::History) || self.social.focus != social::Focus::Game {
            return 0;
        }
        if p.fast {
            return 85;
        }
        let ms = self.settings.event_speed.delay();
        if self.combat().is_none() && self.scene.log.last().is_some_and(|s| s.len() > 55) {
            ms * 2
        } else {
            ms
        }
    }
    pub fn finish(&mut self) {
        if let Some(p) = self.playback.take() {
            self.scene = p.scene;
            self.battle = p.battle;
        }
    }
    pub fn playback_input(&mut self, key: KeyCode) {
        use KeyCode::*;
        if self.battle.popup == Some(Popup::History) {
            self.battle_input(key);
            return;
        }
        match key {
            Char('x' | 'X') => self.finish(),
            Char(' ') => {
                if let Some(p) = &mut self.playback {
                    p.fast = true
                }
                self.advance_frame()
            }
            Char('l' | 'L') if self.combat().is_some() => self.battle.popup = Some(Popup::History),
            _ => {}
        }
    }
    pub fn advance_frame(&mut self) {
        let Some(p) = &mut self.playback else { return };
        let mut i = p.cursor;
        if let (PlayState::Combat(b), Some(end)) = (&mut self.scene.state, p.combat()) {
            self.battle.feedback = 0;
            while let Some(&r) = end.records.get(i) {
                i += 1;
                let previous = b.records.last().copied();
                b.records.push(r);
                if matches!(
                    r.3,
                    Fact::Initiative(_) | Fact::Points(0) | Fact::Heal(0) | Fact::Damage(0)
                ) {
                    continue;
                }
                if r.3 == Fact::Ready && i == end.records.len() {
                    break;
                }
                apply_record(b, end, r, &mut self.scene.hp, &mut self.scene.points);
                self.battle.foe = b
                    .foes
                    .iter()
                    .position(|f| f.id == r.2)
                    .or_else(|| b.foes.iter().position(|f| f.id == r.1))
                    .unwrap_or(0);
                if previous == Some(r) && matches!(r.3, Fact::Applied(..)) {
                    continue;
                }
                self.battle.feedback += 1;
                if matches!(r.3,Fact::Points(n) if n<0)
                    && end
                        .records
                        .get(i)
                        .is_some_and(|v| matches!(v.3, Fact::Used(_)) && v.1 == r.1)
                {
                    continue;
                }
                if matches!(r.3, Fact::Used(_))
                    && let Some(&cost) = end.records.get(i)
                    && cost.1 == r.1
                    && matches!(cost.3,Fact::Points(n) if n<0)
                {
                    b.records.push(cost);
                    apply_record(b, end, cost, &mut self.scene.hp, &mut self.scene.points);
                    i += 1;
                    self.battle.feedback += 1;
                }
                p.cursor = i;
                return;
            }
        } else if i < p.scene.log.len()
            && (self.company.is_some() || self.pack.is_some() || i + 1 < p.scene.log.len())
        {
            reveal_vitals(&mut self.scene, &p.scene, i, self.pack.is_some());
            self.scene.log.push(p.scene.log[i].clone());
            p.cursor += 1;
            return;
        }
        self.finish()
    }
}

// Apply only recorded changes. No attack, mitigation or healing rules run here.
fn apply_record(
    b: &mut Combat,
    end: &Combat,
    Record(round, actor, to, fact): Record,
    hp: &mut u16,
    points: &mut u8,
) {
    use Fact::*;
    b.round = round;
    let focus = b.order.first().copied().unwrap_or(0);
    let delta = match fact {
        Hit(_, _, _, _, n) | Damage(n) => n.saturating_neg(),
        Heal(n) => n,
        _ => 0,
    };
    if let Some(f) = b.foes.iter_mut().find(|f| f.id == to) {
        f.hp = f.hp.saturating_add(delta).clamp(0, f.max);
        effect(&mut f.effects, fact);
    } else {
        if to == focus {
            *hp = hp.saturating_add_signed(delta);
            effect(&mut b.effects, fact);
        } else if let Some((_, effects)) = b.conditions.iter_mut().find(|v| v.0 == to) {
            effect(effects, fact)
        } else if let Applied(c, n) = fact {
            b.conditions.push((to, vec![(c, n)]))
        }
        if let Some(m) = b.party.iter_mut().find(|m| m.0 == to) {
            m.4 = m.4.saturating_add(delta).clamp(0, m.5)
        }
    }
    if let Points(n) = fact {
        let update = |v: u8| i16::from(v).saturating_add(n).clamp(0, 255) as u8;
        if actor == focus {
            *points = update(*points)
        }
        if let Some(m) = b.party.iter_mut().find(|m| m.0 == actor) {
            m.6 = update(m.6)
        }
    }
    if fact == Summon
        && let Some(f) = end.foes.iter().find(|f| f.id == to)
    {
        b.foes
            .retain(|v| end.foes.iter().any(|e| e.id == v.id) || v.hp > 0);
        let mut arrival = f.clone();
        arrival.hp = arrival.max;
        arrival.effects.clear();
        b.foes.push(arrival);
    }
}
fn effect(list: &mut Vec<(Condition, u8)>, fact: Fact) {
    if let Fact::Applied(c, _) | Fact::Expired(c) = fact {
        list.retain(|v| v.0 != c);
        if let Fact::Applied(_, n) = fact {
            list.push((c, n))
        }
    }
}

// The realm sends an interaction, its ordered follow-ups, then condition
// changes. Copy resolved values only. The last line installs the whole scene.
fn reveal_vitals(visible: &mut Scene, end: &Scene, i: usize, treatment: bool) {
    let (
        PlayState::Expedition {
            exploration: before,
            ..
        },
        PlayState::Expedition {
            exploration: after, ..
        },
    ) = (&mut visible.state, &end.state)
    else {
        return;
    };
    let (hp, points) = match after.outcome.as_ref() {
        Some(out) if out.damage > 0 => {
            // Damage ends an interaction. Only Downed and HealthChanged
            // can follow it (including a new case of Fever).
            let trailing = usize::from(end.hp == 0) + usize::from(visible.ailments != end.ailments);
            let loss = end.log.len().saturating_sub(1 + trailing);
            (i == loss, out.verb == Verb::Force && loss == 1 && i == 0)
        }
        // Other interaction effects end the narration, including trap
        // saves, prayer, exhaustion and recovery.
        Some(_) => (false, false),
        None => {
            // A treatment menu adds a drinking line before HP, points and cure.
            let first = usize::from(treatment);
            let healing = visible.hp < end.hp
                || before
                    .party
                    .iter()
                    .any(|m| after.party.iter().any(|n| n.0 == m.0 && n.4 > m.4));
            (i == first, i >= first && !healing)
        }
    };
    if hp {
        visible.hp = end.hp;
    }
    if i + 1 == end.log.len() {
        visible.ailments.clone_from(&end.ailments);
    }
    if points {
        visible.points = end.points;
    }
    for member in &mut before.party {
        if let Some(final_member) = after.party.iter().find(|m| m.0 == member.0) {
            if hp {
                member.4 = final_member.4;
            }
            if points {
                member.6 = final_member.6;
            }
        }
    }
}
