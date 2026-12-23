use super::*;
use std::collections::BTreeSet;

fn text(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.trim() == s
        && s.len() <= max
        && !s.chars().any(char::is_control)
        && !s.contains(['{', '}'])
}
impl Objective {
    fn supported(&self, b: &Book, site: &Site) -> bool {
        let local = |k: &String| site.members.iter().find(|m| &m.key == k);
        if self.change == Goal::Explore {
            return self.targets.is_empty();
        }
        if self.change == Goal::Negotiate {
            return self.targets.len() == 2
                && self.targets[0] != self.targets[1]
                && site.proposal.is_some()
                && self
                    .targets
                    .iter()
                    .all(|k| local(k).is_some_and(|m| m.reference.is_some()));
        }
        let [key] = self.targets.as_slice() else {
            return false;
        };
        let eligible = |m: &Placement| {
            m.choose.iter().all(|id| {
                b.entity(id).is_some_and(|d| match self.change {
                    Goal::Recover => d.portable,
                    Goal::Rescue => !d.blocked.is_empty(),
                    Goal::Prevent | Goal::Contain => d.disarm.is_some(),
                    Goal::Investigate => d.investigate.is_some(),
                    Goal::Explore | Goal::Negotiate => false,
                })
            })
        };
        if self.change == Goal::Investigate {
            b.sites
                .iter()
                .flat_map(|s| &s.members)
                .any(|m| &m.key == key && eligible(m))
        } else {
            local(key).is_some_and(eligible)
        }
    }
}
impl Book {
    pub fn validate_world(&self) -> Result<(), String> {
        let skill = |s: &str| self.guide.attributes.contains_key(s);
        for d in &self.entities {
            let danger = d.shift.is_some() || d.disarm.is_some();
            let mut lines = vec![
                &d.observation,
                &d.after,
                &d.dialogue,
                &d.reply,
                &d.blocked,
                &d.trapped_dialogue,
            ];
            lines.extend(d.accounts.values());
            if !text(&d.name, 24)
                || self
                    .families
                    .iter()
                    .any(|f| f.objects.iter().any(|o| o.id == d.id))
                || d.aliases.len() > 5
                || !d.aliases.iter().all(|a| text(a, 24))
                || d.observation.is_empty()
                || d.reading.as_ref().is_some_and(|r| !text(r, 100))
                || (danger || d.persuade.is_some() || d.calm.is_some() || !d.blocked.is_empty())
                    && d.after.is_empty()
                || d.persuade
                    .as_ref()
                    .is_some_and(|p| p.skill != "persuasion" || d.dialogue.is_empty())
                || d.shift.is_some() && d.disarm.is_some()
                || danger != d.force.is_some()
                || danger != d.forced.is_some()
                || d.forced.as_ref().is_some_and(|s| !text(s, 96))
                || d.force.as_ref().is_some_and(|e| {
                    e.damage > 6
                        || e.drain > 8
                        || e.condition
                            .is_some_and(|id| self.guide.condition(id).is_none())
                })
                || d.treats
                    .is_some_and(|id| d.disarm.is_none() || self.guide.condition(id).is_none())
                || [&d.shift, &d.disarm, &d.calm, &d.investigate, &d.persuade]
                    .into_iter()
                    .flatten()
                    .any(|t| {
                        !skill(&t.skill)
                            || !(5..=18).contains(&t.dc)
                            || !text(&t.success, 96)
                            || !text(&t.failure, 96)
                    })
                || d.accounts.iter().any(|(key, v)| {
                    v.is_empty()
                        || !self
                            .incidents
                            .iter()
                            .flat_map(|c| &c.causes)
                            .any(|c| &c.id == key)
                        || v.iter().any(|s| !text(s, 100))
                })
                || lines.iter().any(|v| {
                    v.len() > 12
                        || v.iter().any(|s| {
                            !text(&s.replace("{subject}", "abcdefghijklmnopqrstuvwx"), 100)
                        })
                })
            {
                return Err(format!(
                    "play/entities: invalid capability or response on {}",
                    d.id
                ));
            }
        }
        let controller = |id: &str| {
            self.entity(id)
                .is_some_and(|d| d.shift.is_some() || d.persuade.is_some())
        };
        for site in &self.sites {
            let local = |k: &str| site.members.iter().find(|m| m.key == k);
            let mut keys = BTreeSet::new();
            let invalid = || {
                format!(
                    "play/sites: invalid member, relationship or interest on {}",
                    site.id
                )
            };
            if !(1..=4).contains(&site.members.len())
                || site.proposal.as_ref().is_some_and(|v| !text(v, 96))
                || site.employers.len() > 16
                || site.employers.iter().any(|e| {
                    !text(&e.request, 64)
                        || e.source.is_none()
                            && (!e.when.unconditional()
                                || e.bonus != 0
                                || e.npc.is_some()
                                || e.finish.is_some())
                        || e.goals.is_empty()
                        || e.goals.len() > 12
                        || e.goals.iter().any(|g| !g.supported(self, site))
                })
            {
                return Err(invalid());
            }
            for m in &site.members {
                if !text(&m.key, 32)
                    || !keys.insert(&m.key)
                    || !(1..=32).contains(&m.choose.len())
                    || m.access.len() > 16
                    || m.reference.is_some() && site.proposal.is_none()
                    || m.subject
                        .as_ref()
                        .is_some_and(|k| local(k).is_none_or(|t| !t.needs_help || k == &m.key))
                    || m.reference.as_ref().is_some_and(|k| {
                        local(k).is_none_or(|t| {
                            k == &m.key
                                || !t.access.is_empty()
                                || t.choose
                                    .iter()
                                    .any(|id| self.entity(id).is_none_or(|d| d.reading.is_none()))
                        })
                    })
                    || m.access.iter().any(|a| match a {
                        Access::Local(k) => {
                            k == &m.key
                                || local(k).is_none_or(|t| {
                                    !t.access.is_empty()
                                        || t.choose.iter().any(|id| !controller(id))
                                })
                        }
                        Access::Through(id) => !controller(id),
                        Access::Locked | Access::Open => false,
                    })
                    || m.choose.iter().any(|id| {
                        self.entity(id).is_none_or(|d| {
                            m.needs_help && d.calm.is_none()
                                || m.reference.is_some() && d.persuade.is_none()
                                || m.subject.is_some()
                                    && (d.reply.is_empty()
                                        || d.after.is_empty()
                                        || d.dialogue.is_empty())
                                || m.subject.is_none()
                                    && [&d.observation, &d.after, &d.dialogue, &d.reply]
                                        .iter()
                                        .any(|lines| lines.iter().any(|s| s.contains("{subject}")))
                        })
                    })
                {
                    return Err(invalid());
                }
            }
        }
        for c in &self.incidents {
            if !text(&c.title, 28)
                || !text(&c.report, 64)
                || !skill(&c.skill)
                || c.families.is_empty()
                || c.families
                    .iter()
                    .any(|id| !self.families.iter().any(|f| &f.id == id))
                || c.requires
                    .as_ref()
                    .is_some_and(|id| self.site(id).is_none())
                || c.add.as_ref().is_some_and(|id| self.site(id).is_none())
                || c.obstructions.len() > 16
                || c.obstructions.iter().any(|id| !controller(id))
                || c.causes.len() > 16
                || c.causes.iter().any(|a| {
                    a.weight == 0
                        || !text(&a.conclusion, 96)
                        || self.site(&a.trace).is_none_or(|s| {
                            !s.members.iter().any(|m| {
                                m.choose.iter().all(|id| {
                                    self.entity(id).is_some_and(|d| d.investigate.is_some())
                                })
                            })
                        })
                })
                || !self
                    .settings
                    .iter()
                    .any(|v| c.families.iter().any(|f| v.allows(self, c, f)))
            {
                return Err(format!("play/incidents: incompatible event {}", c.id));
            }
        }
        for setting in &self.settings {
            let invalid = || {
                format!(
                    "play/settings: invalid population or consequences for {}",
                    setting.id
                )
            };
            let groups = setting
                .sites
                .iter()
                .map(|id| self.site(id))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(invalid)?;
            let members = || groups.iter().flat_map(|s| &s.members);
            let keys = members().map(|m| &m.key).collect::<BTreeSet<_>>();
            if setting
                .availability_percent
                .is_some_and(|p| !(1..=100).contains(&p))
                || !(1..=6).contains(&groups.len())
                || setting.locals.len() > 32
                || setting
                    .locals
                    .iter()
                    .any(|id| self.entity(id).is_none_or(|d| d.accounts.is_empty()))
                || groups.iter().filter(|s| s.proposal.is_some()).count() > 1
                || keys.len() != members().count()
                || members().any(|m| {
                    m.owner.as_ref().is_some_and(|k| {
                        !groups
                            .iter()
                            .filter(|s| s.chance.is_none())
                            .flat_map(|s| &s.members)
                            .any(|a| &a.key == k && a.owner.is_none())
                            || k == &m.key
                    })
                })
                || setting.families.is_empty()
                || setting.families.iter().any(|f| {
                    !self.families.iter().any(|x| &x.id == f)
                        || !self.incidents.iter().any(|c| setting.allows(self, c, f))
                })
            {
                return Err(invalid());
            }
            for c in self
                .incidents
                .iter()
                .filter(|c| setting.families.iter().any(|f| setting.allows(self, c, f)))
            {
                let Some(target) = members().find(|m| m.key == c.affects) else {
                    return Err(invalid());
                };
                if groups
                    .iter()
                    .any(|s| s.chance.is_some() && s.members.iter().any(|m| m.key == c.affects))
                    || target.choose.iter().any(|id| {
                        self.entity(id).is_none_or(|d| {
                            !d.blocked.is_empty()
                                && c.obstructions
                                    .iter()
                                    .any(|v| self.entity(v).is_none_or(|h| h.shift.is_none()))
                        })
                    })
                {
                    return Err(invalid());
                }
                let mut combined = keys.clone();
                if let Some(site) = c.add.as_deref().and_then(|id| self.site(id)) {
                    for m in &site.members {
                        if !combined.insert(&m.key)
                            && !groups.iter().any(|s| {
                                matches!(s.chance, Some(Frequency::Danger))
                                    && s.members.iter().any(|a| a.key == m.key)
                            })
                        {
                            return Err(invalid());
                        }
                    }
                }
                for a in &c.causes {
                    let knows = |id: &String| {
                        self.entity(id)
                            .is_some_and(|d| d.accounts.contains_key(&a.id))
                    };
                    if !setting.locals.iter().any(knows)
                        && !groups
                            .iter()
                            .filter(|s| s.chance.is_none())
                            .flat_map(|s| &s.members)
                            .any(|m| m.choose.iter().all(knows))
                        || self
                            .site(&a.trace)
                            .is_none_or(|s| s.members.iter().any(|m| combined.contains(&m.key)))
                    {
                        return Err(invalid());
                    }
                }
                if !c.satisfiable(self, setting) {
                    return Err(invalid());
                }
            }
        }
        let mut ids = BTreeSet::new();
        for (id, e) in self.postings() {
            if !(1..=Release::SOURCE_IDS).contains(&id)
                || !ids.insert(id)
                || e.bonus > 80
                || e.goals.iter().any(|goal| !self.possible(id, goal))
            {
                return Err(format!("play/sites: invalid or impossible posting {id}"));
            }
        }
        if ids.len() + self.release.board_tiers.len() > Release::MAX_OFFERS as usize {
            return Err("play/sites: too many board postings".into());
        }
        for f in &self.families {
            if !self.settings.iter().any(|v| v.families.contains(&f.id))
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
        if !self.valid_story(b)
            || !b.progression.valid_build(&self.hero, b)
            || self
                .company
                .iter()
                .flat_map(|t| t.members.iter().chain(&t.candidates))
                .any(|m| !b.progression.valid_build(&m.hero, b))
        {
            return false;
        }
        if !self
            .board
            .entries
            .iter()
            .all(|e| e.spec.source.is_none() && e.spec.valid_offer(b))
        {
            return false;
        }
        let Context::Dungeon(r) = &self.context else {
            return true;
        };
        if r.spec.contract().is_some_and(|c| {
            !c.valid_offer(b)
                || c.source.is_some()
                    && c.employer(b)
                        .and_then(|e| e.finish)
                        .is_some_and(|(id, _)| self.story.quests.get(&id) != Some(&None))
        }) || r.position >= r.rooms.len()
        {
            return false;
        }
        let Ok(initial) = r.spec.construct(b) else {
            return false;
        };
        initial.len() == r.rooms.len()
            && initial.iter().zip(&r.rooms).all(|(a, z)| {
                a.at == z.at
                    && r.spec
                        .adventure(b)
                        .and_then(|site| site.rooms.iter().find(|room| room.at == z.at))
                        .and_then(|room| room.victory.as_ref())
                        .is_none_or(|key| self.story.decisions.contains(key) == z.cleared.is_some())
                    && (r.spec.contract().is_some()
                        || (a.links == z.links
                            && (a.enemy == z.enemy || z.enemy.is_none() && z.cleared == a.enemy)))
                    && a.archetype == z.archetype
                    && a.objects.len() == z.objects.len()
                    && a.objects.iter().zip(&z.objects).all(|(base, o)| {
                        base.id == o.id
                            && o.valid_transition(base, z, b)
                            && (o.state.is_some()
                                || !o.tried.contains(&Verb::Read)
                                || r.spec.definition(b).is_some_and(|f| {
                                    f.objects.iter().any(|d| {
                                        d.id == o.id
                                            && (d.inscription.is_some()
                                                || d.kind == Kind::BookPage && o.open)
                                    })
                                }))
                    })
            })
    }
}
impl Object {
    fn valid_transition(&self, base: &Object, r: &Room, b: &Book) -> bool {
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
        let (Some(s), Some(initial)) = (&self.state, &base.state) else {
            return self.state == base.state;
        };
        let Some(d) = b.entity(&self.id) else {
            return false;
        };
        let advanced =
            |start: Option<bool>, end: Option<bool>, roll: Verb, force: bool| match (start, end) {
                (None, None) => true,
                (Some(false), Some(x)) => !x || tried(roll) || force && tried(Force),
                _ => false,
            };
        if s.key != initial.key
            || s.source != initial.source
            || s.subject != initial.subject
            || s.reference != initial.reference
            || s.owner != initial.owner
            || s.knows != initial.knows
            || !advanced(initial.proven, s.proven, Investigate, false)
            || !advanced(initial.disabled, s.disabled, Disarm, true)
            || !advanced(initial.cleared, s.cleared, Move, true)
            || !advanced(initial.helped, s.helped, Calm, false)
            || s.disposition != initial.disposition
                && !(initial.disposition == Some(Disposition::Unwilling)
                    && tried(Talk)
                    && match s.disposition {
                        Some(Disposition::Friendly) => tried(Persuade) || tried(Present),
                        Some(Disposition::Intimidated) => tried(Threaten),
                        _ => false,
                    })
        {
            return false;
        }
        let accessible = s.source.is_none_or(|n| {
            !r.obstructed(n)
                || r.objects[usize::from(n)].state.is_none()
                    && r.objects[usize::from(n)]
                        .tried
                        .iter()
                        .any(|v| matches!(v, Unlock | Pick | Force))
                    && !r.objects[usize::from(n)].locked
        });
        self.tried.iter().all(|v| match v {
            Examine => true,
            Take => d.portable && accessible,
            Talk => !d.dialogue.is_empty() || s.knows || !d.trapped_dialogue.is_empty(),
            Move => s.cleared.is_some(),
            Force => s.cleared == Some(true) || s.disabled == Some(true),
            Disarm => s.disabled.is_some(),
            Calm => s.helped.is_some(),
            Read => d.reading.is_some() && accessible,
            Investigate => s.proven.is_some() && accessible,
            Persuade => s.disposition.is_some() && tried(Talk),
            Present => {
                s.disposition == Some(Disposition::Friendly)
                    && s.reference
                        .is_some_and(|n| r.objects[usize::from(n)].tried.contains(&Read))
            }
            Threaten => s.disposition == Some(Disposition::Intimidated),
            _ => false,
        })
    }
}
