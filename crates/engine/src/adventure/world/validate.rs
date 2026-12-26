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
                || d.persuade.is_some() && d.dialogue.is_empty()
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
                        || !groups.iter().any(|s| s.chance.is_some())
                            && !self.incidents.iter().any(|c| setting.allows(self, c, f))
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
            if f.objects.iter().any(|o| {
                o.inscription
                    .as_ref()
                    .is_some_and(|s| !text(s, 100) || o.kind == Kind::BookPage)
            }) {
                return Err(format!("play/families: invalid inscription for {}", f.id));
            }
        }
        Ok(())
    }
}
impl Game {
    /// Check pinned definitions, actual map integrity and the provenance of mutable relationships.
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
        if !self.board.entries.iter().all(|e| {
            e.spec.quest.as_ref().is_none_or(|q| q.source.is_none()) && e.spec.valid_offer(b)
        }) {
            return false;
        }
        let Context::Dungeon(r) = &self.context else {
            return true;
        };
        if r.spec.generated().is_some_and(|c| {
            !c.valid_offer(b)
                || c.quest.as_ref().is_some_and(|q| q.source.is_some())
                    && c.employer(b)
                        .and_then(|e| e.finish)
                        .is_some_and(|(id, _)| self.story.quests.get(&id) != Some(&None))
        }) || r.position >= r.rooms.len()
        {
            return false;
        }
        if !r.valid_population(b) {
            return false;
        }
        if r.spec.generated().is_some() {
            return r.valid_placements(b)
                && r.spec
                    .generated()
                    .is_some_and(|s| s.bindings_match(b, &r.rooms));
        }
        let Ok(initial) = r.spec.construct(b) else {
            return false;
        };
        initial.len() == r.rooms.len()
            && connections(&initial, r.spec.definition(b)).is_ok_and(|paths| paths == r.paths)
            && initial.iter().zip(&r.rooms).enumerate().all(|(i, (a, z))| {
                a.at == z.at
                    && a.enemy.as_deref()
                        == r.groups
                            .iter()
                            .find(|g| g.home == i)
                            .map(|g| g.lead.as_str())
                    && r.spec
                        .adventure(b)
                        .and_then(|site| site.rooms.iter().find(|room| room.at == z.at))
                        .and_then(|room| room.victory.as_ref())
                        .is_none_or(|k| self.story.decisions.contains(k) == r.secured(i))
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

impl Expedition {
    fn matches_roster(&self, initial: &Self, index: usize) -> bool {
        let group = &self.groups[index];
        if !group.present() {
            return true;
        }
        let current = self.group_roster(index);
        let original = initial.group_roster(index);
        // Combat can summon additional foes. A summon reuses a fallen
        // combatant's slot only when full and always has a fresh ID.
        let combat = self.engaged == Some(index) || group.suspended.is_some();
        !original.is_empty()
            && current.len() >= original.len()
            && (combat || current.len() == original.len())
            && current.iter().zip(original).all(|(a, z)| {
                if a.id != z.id {
                    combat
                        && current.len() == Encounter::MAX_FOES
                        && original.iter().all(|f| f.id < a.id)
                } else {
                    a.matches_origin(z)
                }
            })
    }

    /// Compare against the accepted history checkpoint, including encounters
    /// whose original members have since moved, fallen or entered combat.
    /// Immutable placements cannot be inferred from a seed after generation.
    pub fn matches_checkpoint(&self, initial: &Self) -> bool {
        self.spec == initial.spec
            && self.company_percent == initial.company_percent
            && self.alternative == initial.alternative
            && self.groups.len() == initial.groups.len()
            && self
                .groups
                .iter()
                .zip(&initial.groups)
                .enumerate()
                .all(|(index, (now, old))| {
                    now.home == old.home
                        && now.lead == old.lead
                        && now.population == old.population
                        && now.guardian == old.guardian
                        && (old.present() || old.resolution == now.resolution)
                        && self.matches_roster(initial, index)
                })
            && self.paths.len() == initial.paths.len()
            && self
                .paths
                .iter()
                .zip(&initial.paths)
                .all(|(a, z)| a.ends == z.ends && a.visible == z.visible && a.audible == z.audible)
            && self.rooms.len() == initial.rooms.len()
            && self.rooms.iter().zip(&initial.rooms).all(|(a, z)| {
                a.at == z.at
                    && a.lower == z.lower
                    && a.archetype == z.archetype
                    && a.objects.len() == z.objects.len()
                    && a.objects.iter().zip(&z.objects).all(|(o, base)| {
                        o.id == base.id
                            && o.passage_to == base.passage_to
                            && o.reward == base.reward
                            && o.requires == base.requires
                            && (o.key == base.key || o.collected && o.key.is_none())
                            && (o.hazard.is_none() || o.hazard == base.hazard)
                            && match (&o.state, &base.state) {
                                (Some(s), Some(t)) => {
                                    s.key == t.key
                                        && s.source == t.source
                                        && s.owner == t.owner
                                        && s.subject == t.subject
                                        && s.reference == t.reference
                                        && s.knows == t.knows
                                }
                                (None, None) => true,
                                _ => false,
                            }
                    })
            })
    }

    pub(crate) fn valid_population(&self, b: &Book) -> bool {
        let n = self.rooms.len();
        if !(1..=22).contains(&n)
            || self
                .spec
                .generated()
                .is_some_and(|s| usize::from(s.size) != n)
            || self.rooms.iter().enumerate().any(|(i, r)| {
                r.at.0.unsigned_abs() > 21
                    || r.at.1.unsigned_abs() > 21
                    || self.rooms[..i].iter().any(|q| q.at == r.at)
            })
            || self.trail.iter().any(|&i| i >= n)
            || self.groups.len() > n
            || self.engaged.is_some() != self.encounter.is_some()
            || self.engaged.is_some_and(|i| i >= self.groups.len())
            || self.activity.len() > 3 * n
            || self.activity.iter().any(|event| match *event {
                Activity::Escaped(i) | Activity::Alert(i) | Activity::Spotted(i) => {
                    i >= self.groups.len()
                }
                Activity::Moved { group, from, to } => {
                    group >= self.groups.len() || from >= n || to >= n
                }
                Activity::Fighting(a, z) => a >= self.groups.len() || z >= self.groups.len(),
                Activity::Heard(_) | Activity::NoMovement => false,
            })
            || self.paths.len() > 44
        {
            return false;
        }
        if self.paths.iter().enumerate().any(|(i, p)| {
            let [a, z] = p.ends;
            a >= z
                || z >= n
                || self.paths[..i].iter().any(|q| q.ends == p.ends)
                || !layout::DIRECTIONS
                    .into_iter()
                    .any(|d| self.rooms[a].at.step(d) == self.rooms[z].at)
        }) {
            return false;
        }
        if let Some(battle) = &self.encounter
            && (usize::from(battle.room) != self.position
                || self.rooms.get(battle.exit).is_none_or(|r| !r.visited)
                || (battle.exit != self.position
                    && !self.neighbors(self.position).contains(&battle.exit)))
        {
            return false;
        }
        self.groups.iter().enumerate().all(|(i, g)| {
            let engaged = self.engaged == Some(i);
            g.home < n
                && g.location < n
                && g.guardian == (self.spec.boss(b) == Some(g.lead.as_str()))
                && (g.resolution != GroupResolution::Peace || g.guardian)
                && g.suspended
                    .as_ref()
                    .is_none_or(|s| s.exit < n && usize::from(s.room) < n)
                && !self.groups[..i].iter().any(|a| a.home == g.home)
                && g.attention.is_none_or(|a| a.room < n)
                && b.enemies.iter().any(|e| e.id == g.lead)
                && g.population.as_ref().is_none_or(|id| {
                    self.spec.definition(b).is_some_and(|f| {
                        f.populations
                            .iter()
                            .any(|p| &p.id == id && p.leads.contains(&g.lead))
                    })
                })
                && if engaged {
                    g.present()
                        && g.location == self.position
                        && g.members.is_empty()
                        && g.suspended.is_none()
                } else if !g.present() {
                    g.members.is_empty() && g.suspended.is_none()
                } else {
                    (g.members.is_empty() == g.suspended.is_some())
                        && (1..=4).contains(&g.roster().len())
                        && g.roster().iter().any(|f| f.hp > 0)
                        && g.roster().iter().all(|f| {
                            (0..=f.maximum).contains(&f.hp)
                                && b.enemies.iter().any(|e| e.id == f.kind)
                        })
                }
        })
    }

    fn valid_placements(&self, b: &Book) -> bool {
        let Some(f) = self.spec.definition(b) else {
            return false;
        };
        if self.rooms[0].at != Place(0, 0)
            || self.rooms[0].archetype != f.entry
            || self
                .spec
                .generated()
                .and_then(|s| s.quest.as_ref())
                .is_some_and(|q| q.goal == Goal::Explore)
                && !self.groups.iter().any(|g| g.guardian)
            || self.paths.iter().any(|p| {
                let [a, z] = p.ends;
                let controllers = [(a, z), (z, a)]
                    .into_iter()
                    .map(|(i, j)| {
                        self.rooms[i]
                            .objects
                            .iter()
                            .filter(|o| o.passage_to == Some(j))
                            .count()
                    })
                    .sum::<usize>();
                !p.audible
                    || p.visible
                        == p.ends.iter().any(|&i| {
                            f.rooms
                                .iter()
                                .any(|d| d.id == self.rooms[i].archetype && d.obscured)
                        })
                    || controllers > 1
                    || controllers == 0 && p.barrier != Barrier::Open
            })
        {
            return false;
        }
        let mut reachable = BTreeSet::from([0]);
        for _ in 0..self.rooms.len() {
            for p in &self.paths {
                if p.ends.iter().any(|i| reachable.contains(i)) {
                    reachable.extend(p.ends)
                }
            }
        }
        // A referral can lead to an empty lair. Its accepted room and
        // population are still fixed by the expedition checkpoint.
        let referral = self
            .spec
            .generated()
            .and_then(|s| s.quest.as_ref())
            .is_some_and(|q| q.followup);
        reachable.len() == self.rooms.len()
            && self.rooms.iter().enumerate().all(|(i, r)| {
                f.rooms.iter().any(|t| t.id == r.archetype)
                    && (r.archetype == f.entry) == (i == 0)
                    && (f.lair.is_empty()
                        || referral && r.archetype == f.lair
                        || (r.archetype == f.lair)
                            == self.groups.iter().any(|g| g.home == i && g.guardian))
                    && r.objects.len() <= 8
                    && r.objects.iter().enumerate().all(|(slot, o)| {
                        if let Some(state) = &o.state {
                            if o.passage_to.is_some()
                                || [state.source, state.subject, state.reference]
                                    .into_iter()
                                    .flatten()
                                    .any(|k| k as usize >= r.objects.len() || k as usize == slot)
                            {
                                return false;
                            }
                            let Some(d) = b.entity(&o.id) else {
                                return false;
                            };
                            let mut initial = State::new(d);
                            initial.source = state.source;
                            initial.subject = state.subject;
                            initial.reference = state.reference;
                            initial.owner.clone_from(&state.owner);
                            initial.key.clone_from(&state.key);
                            initial.helped = state.helped.map(|_| false);
                            initial.proven = state.proven.map(|_| false);
                            initial.knows = state.knows;
                            o.valid_transition(
                                &Object {
                                    id: o.id.clone(),
                                    state: Some(initial),
                                    ..Default::default()
                                },
                                r,
                                b,
                            )
                        } else {
                            let Some(def) = f.objects.iter().find(|d| d.id == o.id) else {
                                return false;
                            };
                            let [low, high] = f.exploration.cache_gold;
                            (o.reward == 0
                                || matches!(def.kind, Kind::Chest | Kind::Rubble)
                                    && (low..=high).contains(&o.reward))
                                && o.key.as_ref().is_none_or(|k| k == &f.exploration.key)
                                && o.requires.as_ref().is_none_or(|k| k == &f.exploration.key)
                                && o.hazard
                                    .as_ref()
                                    .is_none_or(|h| f.exploration.traps.iter().any(|t| &t.id == h))
                                && match o.passage_to {
                                    Some(z) => self.paths.iter().any(|p| {
                                        p.other(i) == Some(z)
                                            && self
                                                .paths
                                                .iter()
                                                .filter(|p| p.ends.contains(&z))
                                                .count()
                                                == 1
                                            && z != 0
                                            && match def.kind {
                                                Kind::Gate => {
                                                    p.barrier
                                                        == if o.locked {
                                                            Barrier::Locked
                                                        } else if o.open {
                                                            Barrier::Open
                                                        } else {
                                                            Barrier::Closed
                                                        }
                                                }
                                                Kind::Lever => {
                                                    p.barrier
                                                        == if o.open {
                                                            Barrier::Secret
                                                        } else {
                                                            Barrier::Hidden
                                                        }
                                                }
                                                _ => false,
                                            }
                                    }),
                                    None => {
                                        // Save 14 could lose an already-open gate's edge.
                                        !(def.kind == Kind::Gate && (o.locked || !o.open)
                                            || def.kind == Kind::Lever)
                                    }
                                }
                                && !(o.locked && o.open)
                                && o.tried.len() <= 16
                        }
                    })
            })
    }
}
