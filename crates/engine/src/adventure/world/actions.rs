use super::*;

use Verb::*;

pub struct Observation {
    pub state: String,
    pub detail: Option<String>,
    pub actions: Vec<Verb>,
    pub unavailable: Vec<(Verb, String)>,
}
impl Expedition {
    fn contact(&self, slot: usize) -> Option<(&Room, &Object, &State)> {
        let r = self.rooms.get(self.position)?;
        let o = r.objects.get(slot)?;
        Some((r, o, o.state.as_ref()?))
    }
    fn changed(r: &Room, s: &State) -> bool {
        s.cleared == Some(true)
            || s.disabled == Some(true)
            || s.helped == Some(true)
            || matches!(
                s.disposition,
                Some(Disposition::Friendly | Disposition::Intimidated)
            )
            || s.source.is_some_and(|i| r.cleared_obstacle(i))
            || s.subject
                .and_then(|i| r.objects.get(usize::from(i)))
                .and_then(|o| o.state.as_ref())
                .is_some_and(|t| t.helped == Some(true))
    }
    fn related_name<'a>(&self, b: &'a Book, r: &Room, s: &State) -> Option<&'a str> {
        let n = s.subject.or(s.source)?;
        let id = &r.objects.get(usize::from(n))?.id;
        b.entity(id).map(|d| d.name.as_str()).or_else(|| {
            self.spec
                .definition(b)?
                .objects
                .iter()
                .find(|d| &d.id == id)
                .map(|d| d.name.as_str())
        })
    }
    fn dialogue(&self, b: &Book, r: &Room, s: &State, d: &Entity, slot: usize) -> Option<String> {
        let lines = if s.source.is_some_and(|n| r.obstructed(n)) && !d.trapped_dialogue.is_empty() {
            &d.trapped_dialogue
        } else if Self::changed(r, s) && !(s.source.is_some() && d.reply.is_empty()) {
            &d.reply
        } else {
            &d.dialogue
        };
        let mut speech = self.line(b, r, s, lines, slot).unwrap_or_default();
        if let Some(key) = &s.knows {
            let target = self
                .instances()
                .find(|o| o.state.as_ref().is_some_and(|v| &v.key == key))?;
            let report = d.accounts.get(&target.id)?;
            if !speech.is_empty() {
                speech.push(' ')
            }
            speech.push_str(self.line(b, r, s, report, slot)?.as_str());
        }
        (!speech.is_empty()).then_some(speech)
    }
    fn variant(seed: u64, room: usize, slot: usize, lines: &[String]) -> Option<&str> {
        if lines.is_empty() {
            return None;
        }
        let mut rng = Stream::new(seed ^ (room as u64) << 32 ^ slot as u64 ^ 0xfaaa);
        lines.get(rng.index(lines.len())).map(String::as_str)
    }
    fn line(&self, b: &Book, r: &Room, s: &State, lines: &[String], slot: usize) -> Option<String> {
        let text = Self::variant(self.spec.seed(), self.position, slot, lines)?;
        Some(if text.contains("{subject}") {
            text.replace("{subject}", self.related_name(b, r, s)?)
        } else {
            text.to_owned()
        })
    }
    /// A linked result can replace a roll or make another attempt possible.
    /// This reads the same live state on independent and paid visits.
    fn supported(&self, s: &State) -> bool {
        s.support.as_ref().is_some_and(|c| c.holds(self)) || self.heard(&s.key)
    }
    /// The projection and execution use the same eligibility and retry rules.
    pub fn actions(&self, b: &Book, slot: usize) -> Option<Vec<Verb>> {
        let r = self.rooms.get(self.position)?;
        let o = r.objects.get(slot)?;
        let Some(s) = o.state.as_ref() else {
            let d = self
                .spec
                .definition(b)?
                .objects
                .iter()
                .find(|d| d.id == o.id)?;
            return Some(o.available(d, &self.keys));
        };
        let d = b.entity(&o.id)?;
        let supported = self.supported(s);
        let untried = |v| !o.tried.contains(&v);
        let mut verbs = vec![];
        if !o.examined {
            verbs.push(Examine)
        }
        if untried(Talk) && self.dialogue(b, r, s, d, slot).is_some() {
            verbs.push(Talk)
        }
        if let Some(n) = s.source
            && r.obstructed(n)
        {
            if !d.blocked.is_empty()
                && let Some(controller) = r.objects.get(usize::from(n))
                && let Some(obstacle) = &controller.state
                && obstacle.cleared == Some(false)
                && (!controller.tried.contains(&Move) || self.supported(obstacle))
            {
                verbs.push(Free)
            }
            return Some(verbs);
        }
        if d.portable && !o.collected {
            verbs.push(Take)
        }
        if d.reading.is_some() && untried(Read) {
            verbs.push(Read)
        }
        if s.proven == Some(false) && (untried(Investigate) || supported) {
            verbs.push(Investigate)
        }
        if s.cleared == Some(false) {
            if untried(Move) || supported {
                verbs.push(Move)
            }
            verbs.push(Force)
        }
        if s.disabled == Some(false) {
            if untried(Disarm) || supported {
                verbs.extend([Disarm, Secure])
            }
            verbs.push(Force)
        }
        if s.helped == Some(false) && (untried(Calm) || supported) {
            verbs.extend([Calm, Help])
        }
        if s.disposition == Some(Disposition::Unwilling) && !untried(Talk) {
            if untried(Persuade) {
                verbs.push(Persuade)
            }
            if supported {
                verbs.push(Present)
            }
            if r.objects.iter().any(|v| {
                v.state
                    .as_ref()
                    .is_some_and(|a| a.source == Some(slot as u8))
            }) {
                verbs.push(Threaten)
            }
        }
        Some(verbs)
    }
    fn attempt<'a>(&self, b: &'a Book, slot: usize, v: Verb) -> Option<&'a Attempt> {
        let (r, o, s) = self.contact(slot)?;
        let d = b.entity(&o.id)?;
        match v {
            Free => b
                .entity(&r.objects.get(usize::from(s.source?))?.id)?
                .shift
                .as_ref(),
            Move => d.shift.as_ref(),
            Disarm | Secure => d.disarm.as_ref(),
            Calm | Help => d.calm.as_ref(),
            Persuade => d.persuade.as_ref(),
            Investigate => d.investigate.as_ref(),
            _ => None,
        }
    }
    pub fn observe_entity(&self, b: &Book, slot: usize) -> Option<Observation> {
        let (r, o, s) = self.contact(slot)?;
        let d = b.entity(&o.id)?;
        let actions = self.actions(b, slot)?;
        let obstruction = s.source.filter(|&n| !o.collected && r.obstructed(n));
        let state = if o.collected {
            format!("You have the {}.", d.name)
        } else if let Some(n) = obstruction {
            let h = &r.objects[usize::from(n)];
            if !d.blocked.is_empty() {
                self.line(b, r, s, &d.blocked, slot)?
            } else if let Some(t) = &h.state {
                let other = &b.entity(&h.id)?.name;
                if t.disposition.is_some() {
                    format!("You see the {other} guarding the {}.", d.name)
                } else {
                    format!("You see the {} beyond the {other}.", d.name)
                }
            } else {
                let name = &self
                    .spec
                    .definition(b)?
                    .objects
                    .iter()
                    .find(|v| v.id == h.id)?
                    .name;
                format!(
                    "You see the {} inside the {} {}.",
                    d.name,
                    if h.locked { "locked" } else { "closed" },
                    name.to_lowercase()
                )
            }
        } else if s.proven == Some(true) {
            d.investigate.as_ref()?.success.clone()
        } else {
            self.line(
                b,
                r,
                s,
                if Self::changed(r, s) && !d.after.is_empty() {
                    &d.after
                } else {
                    &d.observation
                },
                slot,
            )?
        };
        let detail = if o.tried.contains(&Read) {
            d.reading.clone()
        } else if o.tried.contains(&Talk) && !Self::changed(r, s) {
            self.dialogue(b, r, s, d, slot)
        } else {
            None
        };
        let mut unavailable = vec![];
        let mut explain = |verbs: &[Verb], why: &str| {
            for &v in verbs {
                if !actions.contains(&v) {
                    unavailable.push((v, why.to_owned()))
                }
            }
        };
        let exhausted = "Failed. No further attempt here.";
        let finished = "Already done.";
        // Eligibility returns early for an obstructed subject, before any
        // contact can spend an attempt. Report the same prerequisite here.
        let reason = |done, attempt| {
            if done {
                finished
            } else if obstruction.is_some() || !o.tried.contains(&attempt) {
                state.as_str()
            } else if s.support.is_some() && attempt != Persuade {
                "Failed. More help could change the odds."
            } else {
                exhausted
            }
        };
        let move_failure = |slot: usize| {
            if r.objects[slot]
                .state
                .as_ref()
                .is_some_and(|s| s.support.is_some())
            {
                "Failed. More help could change the odds."
            } else {
                exhausted
            }
        };
        if let Some(text) = &d.reading {
            explain(&[Read], if obstruction.is_some() { &state } else { text })
        }
        if d.portable {
            explain(&[Take], if o.collected { finished } else { &state })
        }
        if !d.blocked.is_empty() && s.source.is_some() {
            explain(
                &[Free],
                match obstruction {
                    None => finished,
                    Some(n) if r.objects[usize::from(n)].tried.contains(&Move) => {
                        move_failure(usize::from(n))
                    }
                    Some(_) => &state,
                },
            )
        }
        if let Some(done) = s.helped {
            explain(&[Calm, Help], reason(done, Calm))
        }
        if let Some(done) = s.disabled {
            explain(&[Secure, Disarm], reason(done, Disarm))
        }
        if let Some(done) = s.cleared {
            explain(&[Move], reason(done, Move))
        }
        if let Some(done) = s.proven {
            explain(
                &[Investigate],
                if !done && obstruction.is_none() && o.tried.contains(&Investigate) {
                    "Failed. More information could help."
                } else {
                    reason(done, Investigate)
                },
            )
        }
        if let Some(value) = s.disposition {
            let done = value != Disposition::Unwilling;
            let why = if !done && obstruction.is_none() && !o.tried.contains(&Talk) {
                "Hear their side first."
            } else {
                reason(done, Persuade)
            };
            explain(&[Persuade], why);
            if done {
                explain(&[Talk], &state)
            }
            if s.support.is_some() {
                explain(
                    &[Present],
                    if !done && obstruction.is_none() && o.tried.contains(&Talk) {
                        "You need more support first."
                    } else {
                        why
                    },
                )
            } else {
                explain(&[Threaten], why)
            }
        }
        Some(Observation {
            state,
            detail,
            actions,
            unavailable,
        })
    }
    pub(in crate::adventure) fn act_on_entity(
        &mut self,
        b: &Book,
        hero: &mut Hero,
        slot: usize,
        help: &std::collections::BTreeMap<String, String>,
        origin: &Background,
        out: &mut Outcome,
    ) -> Result<(), Error> {
        let v = out.verb;
        let view = self
            .observe_entity(b, slot)
            .ok_or(Error::InvalidDefinition)?;
        let (room, o, state) = self.contact(slot).ok_or(Error::Unavailable)?;
        let d = b.entity(&o.id).ok_or(Error::InvalidDefinition)?;
        let speech = self.dialogue(b, room, state, d, slot);
        let exam = view
            .actions
            .iter()
            .copied()
            .find(|&a| self.attempt(b, slot, a).is_some());
        let test = self.attempt(b, slot, if v == Examine { exam.unwrap_or(v) } else { v });
        let owner = state
            .owner
            .as_ref()
            .and_then(|key| {
                self.rooms
                    .iter()
                    .filter(|r| r.visited)
                    .flat_map(|r| &r.objects)
                    .find(|o| o.state.as_ref().is_some_and(|a| &a.key == key))
            })
            .and_then(|o| b.entity(&o.id));
        let pressure = self.pressure(b);
        let hazard = state.disabled.is_some();
        let supported = if v == Free {
            self.supported(
                room.objects
                    .get(usize::from(state.source.ok_or(Error::InvalidDefinition)?))
                    .ok_or(Error::InvalidDefinition)?
                    .state
                    .as_ref()
                    .ok_or(Error::InvalidDefinition)?,
            )
        } else {
            self.supported(state)
        };
        let before = self.quest_complete();
        let forfeited = self.forced_objective() || v == Force && self.relevant_force(room, slot);
        let check = matches!(v, Move | Free | Calm | Help | Secure | Disarm | Investigate)
            && !supported
            || v == Persuade;
        let target = if v == Free {
            usize::from(state.source.ok_or(Error::InvalidDefinition)?)
        } else {
            slot
        };
        let mark = match v {
            Free => Move,
            Help => Calm,
            Secure => Disarm,
            _ => v,
        };
        let difficulty = test.map(|t| t.dc);
        if check {
            let t = test.ok_or(Error::InvalidDefinition)?;
            let index = *b
                .guide
                .attributes
                .get(&t.skill)
                .ok_or(Error::InvalidDefinition)?;
            self.roll_check(hero, origin, help, (&t.skill, index, t.dc), out);
        }
        let r = &mut self.rooms[self.position];
        let obj = &mut r.objects[target];
        if !obj.tried.contains(&mark) {
            obj.tried.push(mark);
        }
        if out
            .check
            .as_ref()
            .is_some_and(|(_, _, roll)| roll.kept + roll.bonus < roll.target)
        {
            out.text = test.ok_or(Error::InvalidDefinition)?.failure.clone();
            return Ok(());
        }
        let text;
        match v {
            Examine => {
                obj.examined = true;
                text = view.state;
                if view.actions.contains(&Force)
                    && d.force.as_ref().is_some_and(|cost| cost.damage > 0)
                {
                    out.followup.push("Forcing it will hurt.".into());
                }
                if let Some(owner) = owner {
                    out.followup
                        .push(format!("The {} belongs to the {}.", d.name, owner.name));
                }
                if let Some(t) = test
                    && let Some(dc) = difficulty
                    && let Some(a) = exam
                    && !supported
                {
                    out.followup
                        .push(format!("{a:?} · {} DC {dc}.", t.skill.replace('_', " ")));
                }
            }
            Talk => {
                obj.state
                    .as_mut()
                    .ok_or(Error::InvalidDefinition)?
                    .contacted = true;
                text = format!("“{}”", speech.ok_or(Error::InvalidDefinition)?);
            }
            Read => text = d.reading.clone().ok_or(Error::InvalidDefinition)?,
            Take => {
                obj.collected = true;

                text = format!("You secure the {}.", d.name)
            }
            Investigate => {
                obj.state.as_mut().ok_or(Error::InvalidDefinition)?.proven = Some(true);
                text = test.ok_or(Error::InvalidDefinition)?.success.clone();
            }
            Threaten => {
                obj.state
                    .as_mut()
                    .ok_or(Error::InvalidDefinition)?
                    .disposition = Some(Disposition::Intimidated);
                text = Self::variant(self.spec.seed(), self.position, slot, &d.after)
                    .ok_or(Error::InvalidDefinition)?
                    .to_owned();
            }
            Persuade | Present => {
                obj.state
                    .as_mut()
                    .ok_or(Error::InvalidDefinition)?
                    .disposition = Some(Disposition::Friendly);
                text = d
                    .persuade
                    .as_ref()
                    .ok_or(Error::InvalidDefinition)?
                    .success
                    .clone();
            }
            Help | Calm => {
                obj.state.as_mut().ok_or(Error::InvalidDefinition)?.helped = Some(true);
                text = test.ok_or(Error::InvalidDefinition)?.success.clone();
                for a in &mut r.objects {
                    if a.state
                        .as_ref()
                        .is_some_and(|s| s.subject == Some(slot as u8) && s.knows.is_none())
                    {
                        a.tried.retain(|v| *v != Talk)
                    }
                }
            }
            Move | Free | Force | Disarm | Secure => {
                let subject = b.entity(&obj.id).ok_or(Error::InvalidDefinition)?;
                if v == Force {
                    subject
                        .force
                        .as_ref()
                        .ok_or(Error::InvalidDefinition)?
                        .apply(hero, b, out)?;
                    text = subject.forced.clone().ok_or(Error::InvalidDefinition)?;
                } else {
                    text = test.ok_or(Error::InvalidDefinition)?.success.clone()
                }
                if hazard {
                    obj.state.as_mut().ok_or(Error::InvalidDefinition)?.disabled = Some(true);
                    if v != Force
                        && hero
                            .health
                            .condition
                            .is_some_and(|(id, _)| Some(id) == d.treats)
                    {
                        hero.health.condition = None;
                    }
                } else {
                    obj.state.as_mut().ok_or(Error::InvalidDefinition)?.cleared = Some(true);
                    for (i, a) in r.objects.iter_mut().enumerate() {
                        if a.state
                            .as_ref()
                            .is_some_and(|s| s.source == Some(target as u8))
                        {
                            let actor = b.entity(&a.id).ok_or(Error::InvalidDefinition)?;
                            if actor.blocked.is_empty() {
                                out.followup
                                    .push(format!("The {} is within reach.", actor.name));
                                continue;
                            }
                            if !a.state.as_ref().is_some_and(|s| s.knows.is_some()) {
                                a.tried.retain(|v| *v != Talk);
                            }
                            out.followup.push(
                                Self::variant(self.spec.seed(), self.position, i, &actor.after)
                                    .ok_or(Error::InvalidDefinition)?
                                    .into(),
                            )
                        }
                    }
                }
            }
            _ => return Err(Error::Unavailable),
        }
        let now = self.pressure(b);
        if pressure != now {
            out.followup.push(
                match now {
                    1 => "Noise alerts nearby foes (+1 initiative).",
                    -1 => "Nearby foes lose 1 initiative.",
                    _ => "Nearby foes have normal initiative.",
                }
                .into(),
            )
        }
        out.text = text;
        out.discovery = !matches!(v, Examine | Talk | Force | Threaten);
        if !before && !self.prize_claimed && self.quest_complete() {
            if !forfeited {
                out.gold = if supported { 6 } else { 2 };
                self.gold = self.gold.checked_add(out.gold.into()).ok_or(Error::Limit)?;
                if hero.hp > 0 {
                    out.followup
                        .push("Bounty due on return. Check the room for loot.".into());
                }
            } else if hero.hp > 0 {
                out.followup.push("Bounty due on return.".into())
            }
        }
        Ok(())
    }
    pub fn note(&self, b: &Book) -> Vec<String> {
        let mut notes = vec![];
        for (i, r) in self.rooms.iter().enumerate() {
            for (n, o) in r.objects.iter().enumerate() {
                let Some(s) = &o.state else { continue };
                let Some(d) = b.entity(&o.id) else { continue };
                if s.helped == Some(true) {
                    notes.push(format!("Helped · {}", d.name));
                }
                if o.collected {
                    notes.push(format!("Secured · {}", d.name));
                }
                if !d.blocked.is_empty() && s.source.is_some_and(|n| r.cleared_obstacle(n)) {
                    notes.push(format!("Freed · {}", d.name))
                }
                if let Some(key) = &s.knows
                    && o.tried.contains(&Talk)
                    && let Some(target) = self
                        .instances()
                        .find(|o| o.state.as_ref().is_some_and(|v| &v.key == key))
                    && let Some(lines) = d.accounts.get(&target.id)
                    && let Some(line) = Self::variant(self.spec.seed(), i, n, lines)
                {
                    notes.push(format!("{} reported · {}", d.name, line));
                }
            }
        }
        for obj in self
            .instances()
            .filter(|o| o.state.as_ref().is_some_and(|s| s.proven == Some(true)))
        {
            if let Some(check) = b.entity(&obj.id).and_then(|d| d.investigate.as_ref()) {
                notes.push(check.success.clone());
            }
        }
        if self.any(|s| s.disabled == Some(true)) {
            notes.push("Danger stopped.".into())
        }
        notes
    }
    pub fn assignment(&self, b: &Book, complete: bool) -> Option<String> {
        if let Some(a) = self.spec.adventure(b) {
            return Some(if complete {
                format!("{} · Complete · return for settlement", a.name)
            } else {
                a.objective.clone()
            });
        }
        let q = self.reward()?;
        let (done, total) = self.progress();
        Some(if complete {
            format!("Complete · {} gold due · return for settlement", q.bounty)
        } else if total > 1 {
            format!("{} · {done}/{total}", q.task)
        } else {
            q.task.clone()
        })
    }
    pub fn terms(&self, b: &Book) -> Option<String> {
        let q = self.reward()?;
        if self.quest_complete() {
            return Some(q.ending.clone());
        }
        if let Some(hint) = self.parley_hint(b) {
            return Some(hint);
        }
        for condition in q.conditions() {
            match condition {
                Condition::Survey(n) => {
                    return Some(format!(
                        "{} · Mapped {}/{} · return to the entrance",
                        q.request,
                        self.trail.len(),
                        self.rooms.len().saturating_sub(usize::from(*n))
                    ));
                }
                Condition::Cleared
                    if self
                        .groups
                        .iter()
                        .any(|g| !g.guardian && g.resolution == GroupResolution::Defeated) =>
                {
                    return Some(format!(
                        "{} · A rival defeated one group. Choose another approach.",
                        q.request
                    ));
                }
                _ => {}
            }
        }
        Some(q.request.clone())
    }
}
