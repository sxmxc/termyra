use super::Condition;
use super::*;
use std::collections::BTreeSet;

fn text(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.trim() == s
        && s.len() <= max
        && !s.chars().any(char::is_control)
        && !s.contains(['{', '}'])
}

fn capable(b: &Book, sites: &[&Site], c: &Condition) -> bool {
    use super::Condition::*;
    sites
        .iter()
        .flat_map(|s| &s.members)
        .find(|m| Some(m.key.as_str()) == c.key())
        .is_some_and(|m| {
            m.choose.iter().all(|id| {
                b.entity(id).is_some_and(|d| match c {
                    Collected(_) => d.portable,
                    Accessible(_) => m.access.iter().any(|a| !matches!(a, Access::Open)),
                    Examined(_) => true,
                    Disabled(_) => d.disarm.is_some(),
                    Friendly(_) => d.persuade.is_some(),
                    Helped(_) => m.needs_help && d.calm.is_some(),
                    Learned(_) => d.investigate.is_some(),
                    Read(_) => d.reading.is_some(),
                    Contacted(_) => !d.dialogue.is_empty(),
                    Defeated(_) | Peace(_) | DefeatedAll(_) | Survey(_) => false,
                })
            })
        })
}

/// Check both authored and already-issued outcomes against the same capabilities.
fn supported(b: &Book, f: &Family, sites: &[&Site], all: &[Condition], any: &[Condition]) -> bool {
    use super::Condition::*;
    let friendly = |id: &str| {
        f.populations
            .iter()
            .any(|p| p.disposition == Attitude::Friendly && p.leads.iter().any(|l| l == id))
    };
    let mut terms = all.iter().chain(any);
    (1..=16).contains(&(all.len() + any.len()))
        && terms.all(|c| match c {
            Defeated(id) | Peace(id) => {
                !id.is_empty()
                    && (!matches!(c, Defeated(_)) || !friendly(id))
                    && f.inhabitants.contains(id)
                    && if matches!(c, Peace(_)) {
                        f.parley.as_ref().is_some_and(|p| p.lead == *id)
                            && !all.contains(&Defeated(id.clone()))
                    } else {
                        !all.contains(&Peace(id.clone()))
                    }
            }
            Survey(n) => *n < 4,
            DefeatedAll(ids) => {
                !ids.is_empty()
                    && ids.iter().all(|id| {
                        f.inhabitants.contains(id)
                            && !friendly(id)
                            && !all.contains(&Peace(id.clone()))
                    })
            }
            _ => capable(b, sites, c),
        })
}

impl Request {
    /// Every mandatory test needs a route that survives a failed roll. For
    /// alternatives it is enough for one branch to supply that route.
    fn has_fallback(&self, sites: &[&Site]) -> bool {
        let members = || sites.iter().flat_map(|s| &s.members);
        let reliable = |c: &Condition| match c {
            Condition::Friendly(k) | Condition::Helped(k) => {
                members().any(|m| m.key == *k && m.support.is_some())
            }
            Condition::Learned(k) => members()
                .any(|m| (m.key == *k && m.support.is_some()) || m.knows.as_ref() == Some(k)),
            _ => true,
        };
        self.all.iter().all(reliable) && (self.any.is_empty() || self.any.iter().any(reliable))
    }

    fn valid_scope(&self, b: &Book) -> bool {
        if self.sites.iter().collect::<BTreeSet<_>>().len() != self.sites.len()
            || self.families.iter().collect::<BTreeSet<_>>().len() != self.families.len()
            || self
                .families
                .iter()
                .any(|id| !b.families.iter().any(|f| &f.id == id))
        {
            return false;
        }
        let check = |f: &Family, groups: &[&Site]| {
            supported(b, f, groups, &self.all, &self.any) && self.has_fallback(groups)
        };
        let families = || b.families.iter().filter(|f| self.covers(&f.id));
        if self.sites.is_empty() {
            return families().all(|f| check(f, &[]));
        }
        self.sites.iter().all(|id| {
            let Some(site) = b.site(id) else { return false };
            let Some(groups) = site.dependencies(&b.sites) else {
                return false;
            };
            let mut eligible = families()
                .filter(|f| site.families.contains(&f.id))
                .peekable();
            eligible.peek().is_some() && eligible.all(|f| check(f, &groups))
        })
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
                || (danger || d.persuade.is_some() || d.calm.is_some() || d.can_free)
                    && d.after.is_empty()
                || d.persuade.is_some() && d.dialogue.is_empty()
                || d.reveals_on_help && d.calm.is_none()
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
                        || self
                            .entity(key)
                            .is_none_or(|target| target.investigate.is_none())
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
        let mut requests = BTreeSet::new();
        for site in &self.sites {
            let local = |k: &str| site.members.iter().find(|m| m.key == k);
            let mut keys = BTreeSet::new();
            let invalid = || {
                format!(
                    "play/sites: invalid member, relationship or interest on {}",
                    site.id
                )
            };

            let groups = site.dependencies(&self.sites).ok_or_else(invalid)?;
            if site.weight == 0
                || site.families.is_empty()
                || site.members.len() > 6
                || site.members.is_empty()
                || groups.iter().map(|s| s.slots()).sum::<usize>() > 6
                || site.requires.iter().collect::<BTreeSet<_>>().len() != site.requires.len()
                || site.families.iter().collect::<BTreeSet<_>>().len() != site.families.len()
                || site.families.iter().any(|id| {
                    groups.iter().any(|g| !g.families.contains(id))
                        || !self.families.iter().any(|f| &f.id == id)
                })
            {
                return Err(invalid());
            }
            for m in &site.members {
                if !text(&m.key, 32)
                    || !keys.insert(&m.key)
                    || !(1..=32).contains(&m.choose.len())
                    || m.access.len() > 16
                    || m.owner.as_ref().is_some_and(|k| {
                        k == &m.key
                            || !groups
                                .iter()
                                .flat_map(|s| &s.members)
                                .any(|other| &other.key == k && other.owner.is_none())
                    })
                    || m.subject
                        .as_ref()
                        .is_some_and(|k| local(k).is_none_or(|t| !t.needs_help || k == &m.key))
                    || m.knows.as_ref().is_some_and(|k| {
                        k == &m.key
                            || !groups.iter().flat_map(|g| &g.members).any(|target| {
                                &target.key == k
                                    && m.choose.iter().all(|id| {
                                        self.entity(id).is_some_and(|d| {
                                            target.choose.iter().all(|t| d.accounts.contains_key(t))
                                        })
                                    })
                            })
                    })
                    || m.support.as_ref().is_some_and(|c| {
                        !matches!(
                            c,
                            Condition::Read(_)
                                | Condition::Examined(_)
                                | Condition::Collected(_)
                                | Condition::Contacted(_)
                                | Condition::Disabled(_)
                        ) || c.key() == Some(&m.key)
                            || !capable(self, &groups, c)
                    })
                    || m.access.iter().any(|a| match a {
                        Access::Local(k) => {
                            k == &m.key
                                || local(k).is_none_or(|t| {
                                    !t.access.is_empty()
                                        || t.support.as_ref().and_then(Condition::key)
                                            == Some(m.key.as_str())
                                        || t.choose.iter().any(|id| !controller(id))
                                })
                        }
                        Access::Through(id) => !controller(id),
                        Access::Open => false,
                        Access::Locked => self
                            .families
                            .iter()
                            .filter(|f| site.families.contains(&f.id))
                            .any(|f| {
                                f.exploration.key.is_empty()
                                    || !f.objects.iter().any(|d| d.key_source)
                                    || !f.objects.iter().any(|d| d.cache == Some(Verb::Open))
                            }),
                    })
                    || m.choose.iter().any(|id| {
                        self.entity(id).is_none_or(|d| {
                            m.needs_help && d.calm.is_none()
                                || m.support.is_some()
                                    && d.persuade.is_none()
                                    && d.investigate.is_none()
                                    && d.disarm.is_none()
                                    && d.shift.is_none()
                                    && !m.needs_help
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
        for r in &self.requests {
            if !text(&r.id, 64)
                || !requests.insert(&r.id)
                || !text(&r.request, 160)
                || !text(&r.task, 120)
                || !text(&r.ending, 160)
                || !skill(&r.skill)
                || r.bonus > 80
                || !r.valid_scope(self)
                || r.source.is_none()
                    && (!r.when.unconditional()
                        || r.bonus != 0
                        || r.npc.is_some()
                        || r.finish.is_some())
            {
                return Err(format!(
                    "play/requests: invalid or unsupported request {}",
                    r.id
                ));
            }
        }
        let mut ids = BTreeSet::new();
        for (id, _) in self.postings() {
            if !(1..=Release::SOURCE_IDS).contains(&id) || !ids.insert(id) {
                return Err(format!("play/sites: invalid or impossible posting {id}"));
            }
        }
        if ids.len() + self.release.board_tiers.len() > Release::MAX_OFFERS as usize {
            return Err("play/sites: too many board postings".into());
        }
        for f in &self.families {
            if f.objects
                .iter()
                .any(|o| o.inscription.as_ref().is_some_and(|s| !text(s, 100)))
            {
                return Err(format!("play/families: invalid inscription for {}", f.id));
            }
        }
        Ok(())
    }
}

impl Offer {
    pub(in crate::adventure) fn valid_offer(&self, b: &Book) -> bool {
        let Some(f) = self.definition(b) else {
            return false;
        };
        let mut keys = BTreeSet::new();
        let mut groups = Vec::new();
        if !(5..=22).contains(&self.size)
            || !(1..=20).contains(&self.level)
            || self.threat > 5
            || !f.names.contains(&self.name)
            || self.sites.len() > b.sites.len()
            || self.inhabitants.len() > usize::from(self.size.saturating_sub(3))
            || self.inhabitants.iter().any(|id| {
                !f.inhabitants.contains(id)
                    || !b
                        .enemies
                        .iter()
                        .any(|d| d.id == *id && d.eligible(self.level))
            })
        {
            return false;
        }
        for (i, id) in self.sites.iter().enumerate() {
            let Some(site) = b.site(id) else { return false };
            if self.sites[..i].contains(id)
                || !site.families.contains(&self.family)
                || site.requires.iter().any(|req| !self.sites.contains(req))
                || site.members.iter().any(|m| !keys.insert(&m.key))
            {
                return false;
            }
            groups.push(site);
        }
        self.quest.as_ref().is_none_or(|q| {
            // Keep issued prose even after copy edits, but never accept a
            // different mechanical agreement under the same request ID.
            let Some(r) = b
                .requests
                .iter()
                .find(|r| r.id == q.id && r.source == q.source)
            else {
                return false;
            };
            let (extra, alternatives, scale) = if let Some(id) = &q.additional {
                let Some(other) = b.requests.iter().find(|other| &other.id == id) else {
                    return false;
                };
                if !r.pairs_with(other) || !other.available(self) || !other.matches_sites(&groups) {
                    return false;
                }
                (other.all.as_slice(), &other.any, 2)
            } else {
                (&[][..], &r.any, 1)
            };
            r.available(self)
                && r.matches_sites(&groups)
                && (q.source.is_none() || !q.followup)
                && q.bounty == r.payment(self.threat, q.additional.is_some())
                && q.finish == r.finish
                && q.skill == r.skill
                && q.all.iter().eq(r.all.iter().chain(extra))
                && &q.any == alternatives
                && text(&q.task, 121 * scale)
                && text(&q.request, 256 * scale)
                && text(&q.ending, 181 * scale)
        })
    }

    /// Verify immutable instance links against the saved population. Never
    /// regenerate placements or infer identities from the current seed.
    fn bindings_match(&self, b: &Book, rooms: &[Room]) -> bool {
        let mut keyed = std::collections::BTreeMap::new();
        for (i, r) in rooms.iter().enumerate() {
            for (slot, o) in r.objects.iter().enumerate() {
                let Some(s) = &o.state else { continue };
                if s.key.is_empty() {
                    if s.source.is_some()
                        || s.owner.is_some()
                        || s.support.is_some()
                        || s.subject.is_some()
                        || s.helped.is_some()
                        || s.proven.is_some()
                        || s.knows.is_none()
                            && !r
                                .objects
                                .iter()
                                .filter_map(|a| a.state.as_ref())
                                .any(|m| m.source == Some(slot as u8))
                    {
                        return false;
                    }
                } else if keyed.insert(&s.key, (i, o, s)).is_some() {
                    return false;
                }
            }
        }
        for o in rooms.iter().flat_map(|r| &r.objects) {
            if let Some(s) = &o.state
                && let Some(k) = &s.knows
                && (k == &s.key
                    || keyed.get(k).is_none_or(|(_, target, state)| {
                        state.proven.is_none()
                            || b.entity(&o.id)
                                .is_none_or(|d| !d.accounts.contains_key(&target.id))
                    }))
            {
                return false;
            }
        }
        for id in &self.sites {
            let Some(site) = b.site(id) else { return false };
            let mut room = None;
            for m in &site.members {
                let Some((i, o, s)) = keyed.remove(&m.key) else {
                    return false;
                };
                let r = &rooms[i];
                let linked = |slot: Option<u8>, target: Option<&String>| match (slot, target) {
                    (None, None) => true,
                    (Some(n), Some(k)) => r
                        .objects
                        .get(usize::from(n))
                        .and_then(|v| v.state.as_ref())
                        .is_some_and(|v| &v.key == k),
                    _ => false,
                };
                let source = s.source.and_then(|n| r.objects.get(usize::from(n)));
                let access = |a: &Access| match a {
                    Access::Open => s.source.is_none(),
                    Access::Through(id) => source.is_some_and(|ctl| {
                        &ctl.id == id
                            && ctl.state.as_ref().is_some_and(|state| state.key.is_empty())
                    }),
                    Access::Local(key) => linked(s.source, Some(key)),
                    Access::Locked => source.is_some_and(|ctl| {
                        ctl.requires.is_some()
                            && ctl.state.is_none()
                            && self.definition(b).is_some_and(|f| {
                                f.objects
                                    .iter()
                                    .any(|d| d.id == ctl.id && d.cache == Some(Verb::Open))
                            })
                    }),
                };
                if room.replace(i).is_some_and(|old| old != i)
                    || !m.choose.contains(&o.id)
                    || m.owner != s.owner
                    || m.knows.is_some() && m.knows != s.knows
                    || m.needs_help != s.helped.is_some()
                    || b.entity(&o.id)
                        .is_none_or(|d| d.investigate.is_some() != s.proven.is_some())
                    || !linked(s.subject, m.subject.as_ref())
                    || s.support != m.support
                    || !(m.access.is_empty() && s.source.is_none() || m.access.iter().any(access))
                {
                    return false;
                }
            }
        }
        keyed.is_empty()
    }
}

impl Game {
    /// Check pinned definitions, actual map integrity and the provenance of mutable relationships.
    pub fn valid_world(&self, b: &Book) -> bool {
        if self.version != Self::SAVE_VERSION
            || self.release != b.release.version
            || !self.valid_inventory(b)
            || !self.valid_story(b)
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
                    && c.quest
                        .as_ref()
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
                                || r.spec.definition(b).is_some_and(|f| {
                                    f.objects.iter().any(|d| d.id == o.id && o.valid_feature(d))
                                }))
                    })
            })
    }
}
impl Object {
    fn valid_feature(&self, d: &FeatureDefinition) -> bool {
        use Verb::*;
        let tried = |v| self.tried.contains(&v);
        let hidden = d.passage == Some(Barrier::Hidden);
        let used = d.technique.as_ref().is_some_and(|t| tried(t.verb));
        self.examined == tried(Examine)
            && match self.lock {
                Gate::Pending => !tried(Unlock),
                Gate::Resolved(v) => {
                    self.requires.is_some()
                        && matches!(v, Unlock | Pick | Force)
                        && self
                            .tried
                            .iter()
                            .rev()
                            .find(|a| matches!(a, Unlock | Pick | Force))
                            == Some(&v)
                }
            }
            && (d.cache.is_some() || !d.key_source || self.key.is_some() || tried(Take))
            && (!self.locked() || self.requires.is_some() && !tried(Unlock))
            && (self.requires.is_none()
                || self.locked()
                || [Unlock, Pick, Force].into_iter().any(tried))
            && (!self.open
                || used
                || d.cache == Some(Open)
                || d.cache == Some(Move) && tried(Move)
                || d.passage == Some(Barrier::Locked)
                || hidden && [Pull, Investigate, Search].into_iter().any(tried))
            && self.tried.iter().enumerate().all(|(i, v)| {
                !self.tried[..i].contains(v)
                    && match v {
                        Examine => true,
                        Take => d.key_source && d.cache.is_none(),
                        Loot => d.cache.is_some() && !self.locked(),
                        Read => d.inscription.is_some(),
                        Move => d.cache == Some(Move),
                        Search | Investigate => d.cache.is_some() || hidden,
                        Pull => hidden && self.open,
                        Unlock | Pick | Force => self.requires.is_some(),
                        Disarm => d.cache.is_some() && self.hazard.is_none(),
                        _ => d.technique.as_ref().is_some_and(|t| t.verb == *v),
                    }
            })
    }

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
            || (self.locked() && !base.locked())
            || (base.locked() && !self.locked() && ![Unlock, Pick, Force].into_iter().any(tried))
            || (self.locked() && self.open)
            || (self.key.is_some() && self.key != base.key)
            || (self.hazard.is_some() && self.hazard != base.hazard)
        {
            return false;
        }
        if self.state.is_some()
            && (self.examined != tried(Examine)
                || self.lock.resolved()
                || self.open
                || self.key.is_some()
                || self.hazard.is_some()
                || self.collected() != tried(Take))
        {
            return false;
        }
        let (Some(s), Some(initial)) = (&self.state, &base.state) else {
            return self.state == base.state;
        };
        let Some(d) = b.entity(&self.id) else {
            return false;
        };
        let advanced = |start: Option<bool>, end: Option<bool>, roll: Verb| match (start, end) {
            (None, None) => true,
            (Some(false), Some(x)) => !x || tried(roll),
            _ => false,
        };
        let valid_gate =
            |base: Option<Gate<Verb>>, current: Option<Gate<Verb>>, action| match (base, current) {
                (None, None) => true,
                (Some(Gate::Pending), Some(Gate::Pending)) => true,
                (Some(Gate::Pending), Some(Gate::Resolved(v))) => {
                    (v == action || v == Force) && tried(v)
                }
                _ => false,
            };
        if s.key != initial.key
            || s.source != initial.source
            || s.subject != initial.subject
            || s.assisted.iter().enumerate().any(|(i, &v)| {
                s.support.is_none()
                    || !tried(v)
                    || s.assisted[..i].contains(&v)
                    || !match v {
                        Present => s.disposition == Some(Disposition::Friendly),
                        Move => s.cleared == Some(Gate::Resolved(Move)),
                        Disarm => s.disabled == Some(Gate::Resolved(Disarm)),
                        Calm => s.helped == Some(true),
                        Investigate => s.proven == Some(true),
                        _ => false,
                    }
            })
            || s.assisted.contains(&Present) != tried(Present)
            || s.support != initial.support
            || s.contacted && !tried(Talk) && s.subject.is_none() && s.source.is_none()
            || s.owner != initial.owner
            || s.knows != initial.knows
            || !advanced(initial.proven, s.proven, Investigate)
            || !valid_gate(initial.disabled, s.disabled, Disarm)
            || !valid_gate(initial.cleared, s.cleared, Move)
            || !advanced(initial.helped, s.helped, Calm)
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
                || r.objects.get(usize::from(n)).is_some_and(|o| {
                    o.state.is_none()
                        && !o.locked()
                        && o.tried.iter().any(|v| matches!(v, Unlock | Pick | Force))
                })
        });
        self.tried.iter().all(|v| match v {
            Examine => true,
            Take => d.portable && accessible,
            Talk => !d.dialogue.is_empty() || s.knows.is_some() || !d.trapped_dialogue.is_empty(),
            Move => s.cleared.is_some(),
            Force => [s.cleared, s.disabled].contains(&Some(Gate::Resolved(Force))),
            Disarm => s.disabled.is_some(),
            Calm => s.helped.is_some(),
            Read => d.reading.is_some() && accessible,
            Investigate => s.proven.is_some() && accessible,
            Persuade => s.disposition.is_some() && tried(Talk),
            Present => s.disposition == Some(Disposition::Friendly) && s.support.is_some(),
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

    // Reusable keys move from their sources into the party's possession in any order.
    fn matches_keys(&self, initial: &Self) -> bool {
        let mut earned: Vec<_> = self
            .rooms
            .iter()
            .zip(&initial.rooms)
            .flat_map(|(now, old)| now.objects.iter().zip(&old.objects))
            .filter(|(object, _)| object.collected())
            .filter_map(|(_, source)| source.key.as_ref())
            .collect();
        if !initial.keys.is_empty() || self.keys.len() != earned.len() {
            return false;
        }
        let mut held: Vec<_> = self.keys.iter().collect();
        held.sort_unstable();
        earned.sort_unstable();
        held == earned
    }

    /// Compare against the accepted history checkpoint, including encounters
    /// whose original members have since moved, fallen or entered combat.
    /// Immutable placements cannot be inferred from a seed after generation.
    pub fn matches_checkpoint(&self, initial: &Self) -> bool {
        self.spec == initial.spec
            && self.environment == initial.environment
            && self.company_percent == initial.company_percent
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
                    && (a.gold == 0 || a.gold == z.gold)
                    && a.lower == z.lower
                    && a.archetype == z.archetype
                    && a.objects.len() == z.objects.len()
                    && a.objects.iter().zip(&z.objects).all(|(o, base)| {
                        o.id == base.id
                            && o.passage_to == base.passage_to
                            && o.reward == base.reward
                            && o.requires == base.requires
                            && (if o.collected() {
                                o.key.is_none()
                            } else {
                                o.key == base.key
                            })
                            && (o.hazard.is_none() || o.hazard == base.hazard)
                            && match (&o.state, &base.state) {
                                (Some(s), Some(t)) => {
                                    s.key == t.key
                                        && s.source == t.source
                                        && s.owner == t.owner
                                        && s.subject == t.subject
                                        && s.support == t.support
                                        && (!t.contacted || s.contacted)
                                        && s.knows == t.knows
                                }
                                (None, None) => true,
                                _ => false,
                            }
                    })
            })
            && self.matches_keys(initial)
    }

    pub(crate) fn valid_population(&self, b: &Book) -> bool {
        let n = self.rooms.len();
        if self.environment.as_deref() != self.spec.definition(b).map(|f| f.id.as_str())
            || !(1..=22).contains(&n)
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
                && (g.resolution != GroupResolution::Peace
                    || self
                        .spec
                        .definition(b)
                        .and_then(|f| f.parley.as_ref())
                        .is_some_and(|p| p.lead == g.lead))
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
                .is_some_and(|q| {
                    q.conditions().any(|c| match c {
                        Condition::Defeated(id) | Condition::Peace(id) => {
                            !self.groups.iter().any(|g| &g.lead == id)
                        }
                        Condition::DefeatedAll(ids) => {
                            !self.groups.iter().any(|g| ids.contains(&g.lead))
                        }
                        _ => false,
                    })
                })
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
        reachable.len() == self.rooms.len()
            && self.rooms.iter().enumerate().all(|(i, r)| {
                f.rooms.iter().any(|t| t.id == r.archetype)
                    && (r.archetype == f.entry) == (i == 0)
                    && r.objects.len() <= 8
                    && r.objects.iter().enumerate().all(|(slot, o)| {
                        if let Some(state) = &o.state {
                            if o.passage_to.is_some()
                                || (!state.assisted.is_empty()
                                    && !state.support.as_ref().is_some_and(|c| c.holds(self)))
                                || [state.source, state.subject]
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
                            initial.support.clone_from(&state.support);
                            initial.owner.clone_from(&state.owner);
                            initial.key.clone_from(&state.key);
                            initial.helped = state.helped.map(|_| false);
                            initial.proven = state.proven.map(|_| false);
                            initial.knows.clone_from(&state.knows);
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
                            (o.reward == 0 || def.gold && (low..=high).contains(&o.reward))
                                && o.key.as_ref().is_none_or(|k| {
                                    def.key_source
                                        && !o.collected()
                                        && o.requires.is_none()
                                        && k == &f.exploration.key
                                })
                                && o.requires.as_ref().is_none_or(|k| {
                                    (def.cache == Some(Verb::Open)
                                        || def.passage == Some(Barrier::Locked))
                                        && k == &f.exploration.key
                                })
                                && o.hazard.as_ref().is_none_or(|h| {
                                    def.cache.is_some()
                                        && f.exploration.traps.iter().any(|t| &t.id == h)
                                })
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
                                            && match def.passage {
                                                Some(Barrier::Locked) => {
                                                    p.barrier
                                                        == if o.locked() {
                                                            Barrier::Locked
                                                        } else if o.open {
                                                            Barrier::Open
                                                        } else {
                                                            Barrier::Closed
                                                        }
                                                }
                                                Some(Barrier::Hidden) => {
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
                                    None => def.passage.is_none(),
                                }
                                && o.valid_feature(def)
                                && !(o.locked() && o.open)
                                && o.tried.len() <= 16
                        }
                    })
            })
    }
}
