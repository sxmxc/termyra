use super::*;
use Property::*;

fn text(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.trim() == s
        && s.len() <= max
        && !s.chars().any(char::is_control)
        && !s.contains(['{', '}'])
}
impl Book {
    pub fn validate_world(&self) -> Result<(), String> {
        let skill = |s: &str| self.guide.attributes.contains_key(s);
        for d in &self.entities {
            let speak = matches!(d.property, Speaker | Restrained | Participant | Custodian);
            let check = matches!(
                d.property,
                Obstruction | Hazard | Evidence | Frightened | Participant | Custodian
            );
            let changed = matches!(
                d.property,
                Obstruction | Hazard | Frightened | Restrained | Participant | Custodian
            );
            let dangerous = matches!(d.property, Obstruction | Hazard);
            if !text(&d.name, 24)
                || self
                    .families
                    .iter()
                    .any(|f| f.objects.iter().any(|o| o.id == d.id))
                || d.aliases.len() > 5
                || !d.aliases.iter().all(|a| text(a, 24))
                || d.observation.is_empty()
                || (changed && d.after.is_empty())
                || (d.property == Restrained && d.reply.is_empty())
                || speak == d.dialogue.is_empty()
                || check != d.test.is_some()
                || dangerous != d.force.is_some()
                || dangerous != d.forced.is_some()
                || d.forced.as_ref().is_some_and(|s| !text(s, 96))
                || d.force.as_ref().is_some_and(|e| {
                    e.damage > 6
                        || e.drain > 8
                        || e.condition
                            .is_some_and(|id| self.guide.condition(id).is_none())
                })
                || d.treats
                    .is_some_and(|id| d.property != Hazard || self.guide.condition(id).is_none())
                || d.test.as_ref().is_some_and(|t| {
                    !skill(&t.skill)
                        || !(5..=18).contains(&t.dc)
                        || !text(&t.success, 96)
                        || !text(&t.failure, 96)
                })
                || d.reading.as_ref().is_some_and(|r| !text(r, 100))
                || (d.property == Readable) != d.reading.is_some()
                || [&d.observation, &d.after, &d.dialogue, &d.reply]
                    .iter()
                    .any(|v| {
                        v.len() > 12
                            || v.iter().any(|s| {
                                let expanded = if matches!(d.property, Restrained | Speaker) {
                                    s.replace("{subject}", "abcdefghijklmnopqrstuvwx")
                                } else {
                                    s.clone()
                                };
                                !text(&expanded, 100)
                            })
                    })
            {
                return Err(format!(
                    "play/entities: invalid capability, response or check on {}",
                    d.id
                ));
            }
        }
        let is = |id: &str, p| self.entity(id).is_some_and(|d| d.property == p);
        for c in &self.incidents {
            let error = || format!("play/incidents: incompatible components in {}", c.id);
            let compatible = |g: &Goal| match g {
                Goal::Recover => !c.cargo.is_empty(),
                Goal::Rescue => !c.captives.is_empty(),
                Goal::Investigate => !c.causes.is_empty(),
                Goal::Negotiate => c.dispute.is_some(),
                Goal::Prevent | Goal::Contain => !c.dangers.is_empty(),
                Goal::Explore => true,
            };
            if !text(&c.title, 28)
                || !skill(&c.skill)
                || c.families.is_empty()
                || !c
                    .families
                    .iter()
                    .all(|id| self.families.iter().any(|f| f.id == *id))
                || c.employers.is_empty()
                || c.employers.iter().any(|e| {
                    !text(&e.request, 96)
                        || !e.goals.iter().any(|g| *g != Goal::Explore)
                        || !e.goals.iter().all(compatible)
                })
                || c.cargo.is_empty() != c.custody.is_empty()
                || c.barriers.is_empty() != c.captives.is_empty()
                || !c.cargo.iter().all(|id| is(id, Portable))
                || !c.barriers.iter().all(|id| is(id, Obstruction))
                || !c.captives.iter().all(|id| is(id, Restrained))
                || !c.dangers.iter().all(|id| is(id, Hazard))
                || c.custody.iter().any(|k| match k {
                    Custody::Loose | Custody::Locked => false,
                    Custody::Held(id) => !is(id, Custodian),
                    Custody::Blocked(id) => !is(id, Obstruction),
                })
                || c.dispute.as_ref().is_some_and(|d| {
                    !is(&d.document, Readable)
                        || d.parties[0] == d.parties[1]
                        || !d.parties.iter().all(|id| is(id, Participant))
                        || !text(&d.proposal, 96)
                })
                || c.causes.iter().any(|a| {
                    !is(&a.evidence, Evidence)
                        || !is(&a.witness, Speaker)
                        || a.weight == 0
                        || !text(&a.conclusion, 96)
                        || self.entity(&a.witness).is_some_and(|d| {
                            d.observation
                                .iter()
                                .chain(&d.dialogue)
                                .any(|s| s.contains("{subject}"))
                        })
                })
                || c.assistance.iter().any(|a| {
                    !is(&a.speaker, Speaker)
                        || a.frightened.is_empty()
                        || !a.frightened.iter().all(|id| is(id, Frightened))
                        || self
                            .entity(&a.speaker)
                            .is_none_or(|d| d.after.is_empty() || d.reply.is_empty())
                })
                || [&c.cargo, &c.barriers, &c.captives, &c.dangers]
                    .iter()
                    .any(|v| v.len() > 32)
                || [
                    c.causes.len(),
                    c.custody.len(),
                    c.assistance.len(),
                    c.employers.len(),
                ]
                .iter()
                .any(|&n| n > 32)
            {
                return Err(error());
            }
        }
        for f in &self.families {
            if !self.incidents.iter().any(|c| c.families.contains(&f.id))
                || f.objects.iter().any(|o| {
                    o.inscription
                        .as_ref()
                        .is_some_and(|s| !text(s, 100) || o.kind == Kind::BookPage)
                })
            {
                return Err(format!(
                    "play/families: missing incident or invalid inscription for {}",
                    f.id
                ));
            }
        }
        Ok(())
    }
}
impl Game {
    /// Check immutable placement and relationship identity against the pinned
    /// seed. A changed state must have the corresponding accepted action.
    pub fn valid_world(&self, b: &Book) -> bool {
        if !self.board.entries.iter().all(|e| e.spec.valid_offer(b)) {
            return false;
        }
        let Context::Dungeon(r) = &self.context else {
            return true;
        };
        if !r.spec.valid_offer(b) || r.position >= r.rooms.len() {
            return false;
        }
        let Ok(initial) = layout::generate(b, &r.spec) else {
            return false;
        };
        initial.len() == r.rooms.len()
            && initial.iter().zip(&r.rooms).all(|(a, z)| {
                a.at == z.at
                    && a.archetype == z.archetype
                    && a.objects.len() == z.objects.len()
                    && a.objects
                        .iter()
                        .zip(&z.objects)
                        .all(|(base, o)| base.id == o.id && o.valid_transition(base, z))
            })
    }
}
impl Object {
    fn valid_transition(&self, base: &Object, r: &Room) -> bool {
        use State::*;
        use Verb::*;
        let tried = |v| self.tried.contains(&v);
        if self.tried.len() > 16
            || self
                .tried
                .iter()
                .enumerate()
                .any(|(i, v)| self.tried[..i].contains(v))
        {
            return false;
        }
        if self.requires != base.requires
            || self.reward != base.reward
            || (self.locked && !base.locked)
            || (base.locked && !self.locked && ![Unlock, Pick, Force].into_iter().any(tried))
            || (self.locked && self.open)
            || (self.key.is_some() && self.key != base.key)
            || (self.hazard.is_some() && self.hazard != base.hazard)
        {
            return false;
        }
        if self.state.is_some()
            && (self.examined != tried(Examine)
                || self.locked
                || self.open
                || self.key.is_some()
                || self.hazard.is_some()
                || self.collected != tried(Take))
        {
            return false;
        }
        if let Some(state) = self.state {
            let permitted = |v: &Verb| match v {
                Examine => true,
                Take => matches!(state, Cargo { .. }),
                Talk => matches!(
                    state,
                    Witness | Handler { .. } | Captive { .. } | Custodian { .. } | Party { .. }
                ),
                Move => matches!(state, Obstacle { .. }),
                Force => matches!(
                    state,
                    Obstacle { cleared: true } | Danger { disabled: true }
                ),
                Disarm => matches!(state, Danger { .. }),
                Read => state == Document,
                Investigate => matches!(state, Evidence { .. }),
                Calm => matches!(state, Animal { .. }),
                Persuade => tried(Talk) && matches!(state, Party { .. } | Custodian { .. }),
                Present => {
                    matches!(state, Party { accepted: true })
                        && r.objects
                            .iter()
                            .any(|o| o.state == Some(Document) && o.tried.contains(&Read))
                }
                Threaten => matches!(
                    state,
                    Custodian {
                        disposition: Disposition::Intimidated
                    }
                ),
                _ => false,
            };
            if !self.tried.iter().all(permitted) {
                return false;
            }
        }
        match (base.state, self.state) {
            (Some(Cargo { holder }), Some(Cargo { holder: now })) => {
                if !self.collected {
                    return holder == now;
                }
                now.is_none()
                    && holder.is_none_or(|n| {
                        let h = &r.objects[usize::from(n)];
                        match h.state {
                            Some(Obstacle { cleared }) => cleared,
                            Some(Custodian { disposition }) => disposition != Disposition::Guarding,
                            None => !h.locked,
                            _ => false,
                        }
                    })
            }
            (Some(Obstacle { .. }), Some(Obstacle { cleared: true })) => {
                tried(Move) || tried(Force)
            }
            (Some(Danger { .. }), Some(Danger { disabled: true })) => tried(Disarm) || tried(Force),
            (Some(Party { .. }), Some(Party { accepted: true })) => {
                tried(Talk) && (tried(Present) || tried(Persuade))
            }
            (
                Some(Custodian { .. }),
                Some(Custodian {
                    disposition: Disposition::Friendly,
                }),
            ) => tried(Talk) && tried(Persuade),
            (
                Some(Custodian { .. }),
                Some(Custodian {
                    disposition: Disposition::Intimidated,
                }),
            ) => tried(Talk) && tried(Threaten),
            (Some(Animal { .. }), Some(Animal { frightened: false })) => tried(Calm),
            (Some(Evidence { .. }), Some(Evidence { proven: true })) => tried(Investigate),
            (a, z) => a == z,
        }
    }
}
