use super::*;
use State::*;
use Verb::*;

pub struct Observation {
    pub state: String,
    pub detail: Option<String>,
    pub actions: Vec<Verb>,
    pub unavailable: Vec<(Verb, String)>,
}
impl Expedition {
    fn contact(&self, slot: usize) -> Option<(&Room, &Object, State)> {
        let r = self.rooms.get(self.position)?;
        let o = r.objects.get(slot)?;
        Some((r, o, o.state?))
    }
    fn blocker<'a>(&self, b: &'a Book, r: &Room, holder: Option<u8>) -> Option<&'a str> {
        let h = r.objects.get(usize::from(holder?))?;
        match h.state {
            Some(Custodian {
                disposition: Disposition::Guarding,
            })
            | Some(Obstacle { cleared: false }) => Some(&b.entity(&h.id)?.name),
            None if !h.open => Some(
                &self
                    .spec
                    .definition(b)?
                    .objects
                    .iter()
                    .find(|d| d.id == h.id)?
                    .name,
            ),
            _ => None,
        }
    }
    fn changed(&self, r: &Room, s: State) -> bool {
        match s {
            Captive { barrier } => r.cleared_obstacle(barrier),
            Handler { subject } => {
                r.objects[usize::from(subject)].state == Some(Animal { frightened: false })
            }
            Animal { frightened } => !frightened,
            Custodian { disposition } => disposition != Disposition::Guarding,
            Party { accepted } => accepted,
            Danger { disabled } => disabled,
            Obstacle { cleared } => cleared,
            Evidence { proven } => proven,
            Witness | Document | Cargo { .. } => false,
        }
    }
    fn related_name<'a>(&self, b: &'a Book, r: &Room, s: State) -> Option<&'a str> {
        let n = match s {
            Handler { subject } => subject,
            Captive { barrier } => barrier,
            _ => return None,
        };
        Some(&b.entity(&r.objects.get(usize::from(n))?.id)?.name)
    }
    fn variant(seed: u64, room: usize, slot: usize, lines: &[String]) -> Option<&str> {
        if lines.is_empty() {
            return None;
        }
        let mut rng = Stream::new(seed ^ (room as u64) << 32 ^ slot as u64 ^ 0xfaaa);
        lines.get(rng.index(lines.len())).map(String::as_str)
    }
    fn line(&self, b: &Book, r: &Room, s: State, lines: &[String], slot: usize) -> Option<String> {
        let text = Self::variant(self.spec.seed, self.position, slot, lines)?;
        Some(if text.contains("{subject}") {
            text.replace("{subject}", self.related_name(b, r, s)?)
        } else {
            text.to_owned()
        })
    }
    /// The projection and execution use the same eligibility and retry rules.
    pub fn actions(&self, b: &Book, slot: usize) -> Option<Vec<Verb>> {
        let r = self.rooms.get(self.position)?;
        let o = r.objects.get(slot)?;
        let Some(s) = o.state else {
            let d = self
                .spec
                .definition(b)?
                .objects
                .iter()
                .find(|d| d.id == o.id)?;
            return Some(o.available(d, &self.keys));
        };
        let d = b.entity(&o.id)?;
        let changed = self.changed(r, s);
        let mut verbs = vec![];
        if !o.examined {
            verbs.push(Examine)
        }
        if d.reading.is_some() && !o.tried.contains(&Read) {
            verbs.push(Read)
        }
        if !d.dialogue.is_empty() && !o.tried.contains(&Talk) && (!changed || !d.reply.is_empty()) {
            verbs.push(Talk)
        }
        if !changed {
            match s {
                Cargo { holder } if !o.collected && self.blocker(b, r, holder).is_none() => {
                    verbs.push(Take)
                }
                Captive { barrier } if !r.objects[usize::from(barrier)].tried.contains(&Move) => {
                    verbs.push(Free)
                }
                Obstacle { .. } => {
                    if !o.tried.contains(&Move) {
                        verbs.push(Move)
                    }
                    verbs.push(Force)
                }
                Danger { .. } => {
                    if !o.tried.contains(&Disarm) {
                        verbs.extend([Disarm, Secure])
                    }
                    verbs.push(Force)
                }
                Animal { .. } if !o.tried.contains(&Calm) => verbs.extend([Calm, Help]),
                Custodian { .. } if o.tried.contains(&Talk) => {
                    if !o.tried.contains(&Persuade) {
                        verbs.push(Persuade)
                    }
                    verbs.push(Threaten)
                }
                Party { .. } if o.tried.contains(&Talk) => {
                    if !o.tried.contains(&Persuade) {
                        verbs.push(Persuade)
                    }
                    if self.read_terms() {
                        verbs.push(Present)
                    }
                }
                Evidence { .. } if !o.tried.contains(&Investigate) || self.heard() => {
                    verbs.push(Investigate)
                }
                _ => {}
            }
        }
        Some(verbs)
    }
    fn attempt<'a>(&self, b: &'a Book, slot: usize) -> Option<&'a Attempt> {
        let (r, o, s) = self.contact(slot)?;
        let target = if let Captive { barrier } = s {
            r.objects.get(usize::from(barrier))?
        } else {
            o
        };
        b.entity(&target.id)?.test.as_ref()
    }
    fn difficulty(&self, t: &Attempt) -> i16 {
        t.dc - i16::from(self.support() || self.spec.followup) * 2
    }
    pub fn observe_entity(&self, b: &Book, slot: usize) -> Option<Observation> {
        let (r, o, s) = self.contact(slot)?;
        let d = b.entity(&o.id)?;
        let changed = self.changed(r, s);
        let actions = self.actions(b, slot)?;
        let mut state = match s {
            Cargo { .. } if o.collected => format!("The {} is in company custody.", d.name),
            Cargo { holder: Some(n) } if let Some(block) = self.blocker(b, r, Some(n)) => {
                let owner = r.objects.get(usize::from(n))?;
                match owner.state {
                    Some(Custodian { .. }) => {
                        format!("The {} is in the custody of the {block}.", d.name)
                    }
                    None => format!(
                        "The {} is inside the {} {}.",
                        d.name,
                        if owner.locked { "locked" } else { "closed" },
                        block.to_lowercase()
                    ),
                    _ => format!("The {} is out of reach behind the {block}.", d.name),
                }
            }
            Evidence { proven: true } => self.spec.conclusion(b)?.to_owned(),
            _ => self.line(
                b,
                r,
                s,
                if changed { &d.after } else { &d.observation },
                slot,
            )?,
        };
        if !changed
            && o.tried
                .iter()
                .any(|v| matches!(v, Disarm | Move | Calm | Persuade | Investigate))
            && let Some(t) = d.test.as_ref()
        {
            state = format!("Last attempt on the {} · {}", d.name, t.failure);
        }
        let detail = if o.tried.contains(&Talk) {
            if changed && d.reply.is_empty() {
                None
            } else {
                self.line(b, r, s, if changed { &d.reply } else { &d.dialogue }, slot)
            }
        } else if o.tried.contains(&Read) {
            d.reading.clone()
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
        let exhausted = "That approach failed. The conditions haven’t changed.";
        let finished = "Already done.";
        match s {
            Document => explain(&[Read], d.reading.as_deref()?),
            Cargo { .. } => explain(&[Take], if o.collected { finished } else { &state }),
            Captive { .. } => explain(&[Free], if changed { finished } else { exhausted }),
            Animal { .. } => explain(&[Calm, Help], if changed { finished } else { exhausted }),
            Danger { .. } => explain(
                &[Secure, Disarm],
                if changed { finished } else { exhausted },
            ),
            Obstacle { .. } => explain(&[Move], if changed { finished } else { exhausted }),
            Evidence { .. } => explain(&[Investigate], if changed { finished } else { exhausted }),
            Party { .. } | Custodian { .. } => {
                let reason = if changed {
                    finished
                } else if !o.tried.contains(&Talk) {
                    "You haven’t heard their position."
                } else {
                    exhausted
                };
                explain(&[Persuade], reason);
                if changed {
                    explain(&[Talk], &state);
                }
                if matches!(s, Party { .. }) {
                    explain(
                        &[Present],
                        if !changed && o.tried.contains(&Talk) {
                            "You haven’t read the document."
                        } else {
                            reason
                        },
                    );
                } else {
                    explain(&[Threaten], reason)
                }
            }
            _ => {}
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
        let changed = self.changed(room, state);
        let lines = if changed && !d.reply.is_empty() {
            &d.reply
        } else {
            &d.dialogue
        };
        let speech = self.line(b, room, state, lines, slot);
        let test = self.attempt(b, slot);
        let heard = self.heard();
        let before = self.complete();
        let forfeited = self.forced_objective() || v == Force && self.relevant_force(room, slot);
        let assisted = self.support() || self.spec.followup;
        let check = matches!(v, Move | Free | Calm | Help | Persuade | Secure | Disarm)
            || v == Investigate && !heard;
        let target = match (state, v) {
            (Captive { barrier }, Free) => usize::from(barrier),
            _ => slot,
        };
        let mark = match v {
            Free => Move,
            Help => Calm,
            Secure => Disarm,
            _ => v,
        };
        let difficulty = test.map(|t| self.difficulty(t));
        if check {
            let t = test.ok_or(Error::InvalidDefinition)?;
            let index = *b
                .guide
                .attributes
                .get(&t.skill)
                .ok_or(Error::InvalidDefinition)?;
            self.roll_check(
                hero,
                origin,
                help,
                (&t.skill, index, self.difficulty(t)),
                out,
            );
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
                if let Some(t) = test
                    && let Some(dc) = difficulty
                    && let Some(a) = view
                        .actions
                        .iter()
                        .find(|a| matches!(a, Move | Free | Calm | Disarm | Persuade | Investigate))
                    && !(*a == Investigate && heard)
                {
                    out.followup
                        .push(format!("{a:?} · {} DC {dc}.", t.skill.replace('_', " ")));
                }
            }
            Talk => {
                text = format!("“{}”", speech.ok_or(Error::InvalidDefinition)?);
                if matches!(state, Party { .. }) {
                    out.followup.push(format!(
                        "Proposed terms · {}",
                        self.spec
                            .incident(b)
                            .and_then(|c| c.dispute.as_ref())
                            .ok_or(Error::InvalidDefinition)?
                            .proposal
                    ))
                }
            }
            Read => text = d.reading.clone().ok_or(Error::InvalidDefinition)?,
            Take => {
                obj.collected = true;
                obj.state = Some(Cargo { holder: None });
                text = format!("You take the {} into company custody.", d.name)
            }
            Investigate => {
                obj.state = Some(Evidence { proven: true });
                text = if heard {
                    "The traces match the witness’s account.".into()
                } else {
                    test.ok_or(Error::InvalidDefinition)?.success.clone()
                };
                out.followup.push(
                    self.spec
                        .conclusion(b)
                        .ok_or(Error::InvalidDefinition)?
                        .into(),
                );
            }
            Threaten => {
                obj.state = Some(Custodian {
                    disposition: Disposition::Intimidated,
                });
                text = format!(
                    "{} Someone calls for the guards.",
                    Self::variant(self.spec.seed, self.position, slot, &d.after)
                        .ok_or(Error::InvalidDefinition)?
                );
            }
            Persuade | Present => {
                obj.state = Some(match state {
                    Party { .. } => Party { accepted: true },
                    Custodian { .. } => Custodian {
                        disposition: Disposition::Friendly,
                    },
                    _ => return Err(Error::InvalidDefinition),
                });
                text = if v == Present {
                    format!("The {} checks the document and signs.", d.name)
                } else {
                    test.ok_or(Error::InvalidDefinition)?.success.clone()
                };
            }
            Help | Calm => {
                obj.state = Some(Animal { frightened: false });
                text = test.ok_or(Error::InvalidDefinition)?.success.clone();
                for a in &mut r.objects {
                    if a.state
                        == Some(Handler {
                            subject: slot as u8,
                        })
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
                if matches!(state, Danger { .. }) {
                    obj.state = Some(Danger { disabled: true });
                    if v != Force
                        && hero
                            .health
                            .condition
                            .is_some_and(|(id, _)| Some(id) == d.treats)
                    {
                        hero.health.condition = None;
                    }
                    out.followup.push("New foes lose 1 initiative.".into());
                } else {
                    obj.state = Some(Obstacle { cleared: true });
                    for (i, a) in r.objects.iter_mut().enumerate() {
                        if a.state
                            == Some(Captive {
                                barrier: target as u8,
                            })
                        {
                            a.tried.retain(|v| *v != Talk);
                            let actor = b.entity(&a.id).ok_or(Error::InvalidDefinition)?;
                            out.followup.push(
                                Self::variant(self.spec.seed, self.position, i, &actor.after)
                                    .ok_or(Error::InvalidDefinition)?
                                    .into(),
                            )
                        }
                    }
                }
            }
            _ => return Err(Error::Unavailable),
        }
        // Support changes the odds. Only failed, still-open approaches reopen.
        if !assisted && self.support() {
            for a in self.rooms.iter_mut().flat_map(|room| &mut room.objects) {
                if matches!(
                    a.state,
                    Some(
                        Obstacle { cleared: false }
                            | Danger { disabled: false }
                            | Party { accepted: false }
                            | Custodian {
                                disposition: Disposition::Guarding
                            }
                    )
                ) {
                    a.tried.retain(|v| !matches!(v, Move | Disarm | Persuade))
                }
            }
        }
        out.text = text;
        out.discovery = !matches!(v, Examine | Talk | Force | Threaten);
        if !before && self.complete() {
            if !forfeited {
                out.gold = if self.heard()
                    || matches!(self.spec.goal, Goal::Recover | Goal::Investigate)
                {
                    6
                } else {
                    2
                };
                self.gold = self.gold.checked_add(out.gold.into()).ok_or(Error::Limit)?;
                out.followup
                    .push("Bounty due on return. Extra loot remains here.".into());
            } else {
                out.followup.push("Bounty due on return.".into())
            }
        }
        Ok(())
    }
    pub fn note(&self, b: &Book) -> Vec<String> {
        let mut notes = vec![];
        for (i, r) in self.rooms.iter().enumerate() {
            for (n, o) in r.objects.iter().enumerate() {
                if o.collected
                    && matches!(o.state, Some(Cargo { .. }))
                    && let Some(item) = b.entity(&o.id)
                {
                    notes.push(format!("In company custody · {}", item.name));
                }
                if matches!(o.state,Some(Captive{barrier}) if r.cleared_obstacle(barrier))
                    && let Some(person) = b.entity(&o.id)
                {
                    notes.push(format!("Freed · {}", person.name));
                }
                if o.state == Some(Witness)
                    && o.tried.contains(&Talk)
                    && let Some(d) = b.entity(&o.id)
                    && let Some(line) = Self::variant(self.spec.seed, i, n, &d.dialogue)
                {
                    notes.push(format!("{} reported · {}", d.name, line));
                }
            }
        }
        if self.any(|s| s == Evidence { proven: true })
            && let Some(fact) = self.spec.conclusion(b)
        {
            notes.push(fact.into())
        }
        if self.support() {
            notes.push("Local help secured.".into())
        }
        if self.any(|s| s == Danger { disabled: true }) {
            notes.push("Danger stopped.".into())
        }
        notes
    }
    pub fn ending(&self, b: &Book) -> Option<String> {
        if !self.complete() {
            return None;
        }
        Some(match self.spec.goal {
            Goal::Negotiate => format!(
                "Both sides signed. {}",
                self.spec.incident(b)?.dispute.as_ref()?.proposal
            ),
            Goal::Investigate => self.spec.conclusion(b)?.into(),
            Goal::Explore => self.route()?.label().into(),
            _ => format!("{} · complete", self.spec.task(b)?),
        })
    }
    pub fn assignment(&self, b: &Book) -> Option<String> {
        let task = self.spec.task(b)?;
        if self.spec.goal == Goal::Explore {
            return None;
        }
        if self.complete() {
            return Some(format!("{task} · Complete · {} gold due", self.spec.bounty));
        }
        let progress = match self.spec.goal {
            Goal::Negotiate => format!(
                "{} of 2 signatures",
                self.instances()
                    .filter(|o| o.state == Some(Party { accepted: true }))
                    .count()
            ),
            Goal::Investigate if self.heard() => "Account heard, physical proof outstanding".into(),
            _ => return Some(task),
        };
        Some(format!("{task} · {progress}"))
    }
    pub fn terms(&self, b: &Book) -> Option<String> {
        if self.complete() {
            return match self.spec.goal {
                Goal::Negotiate | Goal::Investigate | Goal::Explore => self.ending(b),
                _ => None,
            };
        }
        if self.spec.goal == Goal::Negotiate
            && self
                .instances()
                .any(|o| matches!(o.state, Some(Party { .. })) && o.tried.contains(&Talk))
        {
            return Some(self.spec.incident(b)?.dispute.as_ref()?.proposal.clone());
        }
        self.spec
            .other_terms(b)
            .or_else(|| self.spec.request(b).map(str::to_owned))
    }
}
