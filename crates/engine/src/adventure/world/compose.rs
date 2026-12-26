//! Compose a population once, then attach optional rewards to its existing instances.
use super::*;

fn draw<'a, T>(rng: &mut Stream, pool: &'a [T]) -> Option<&'a T> {
    if pool.is_empty() {
        None
    } else {
        pool.get(rng.index(pool.len()))
    }
}

const MAX_SITES: usize = 4;

impl Site {
    /// Resolve dependencies in declaration order. A dependency shared by two
    /// groups contributes a single instance. Reject cycles before recursing.
    pub(super) fn include<'a>(
        &'a self,
        definitions: &'a [Site],
        sites: &mut Vec<&'a Site>,
        stack: &mut Vec<&'a str>,
    ) -> bool {
        if sites.iter().any(|site| site.id == self.id) {
            return true;
        }
        if sites.len() + stack.len() >= MAX_SITES || stack.contains(&self.id.as_str()) {
            return false;
        }
        stack.push(&self.id);
        for id in &self.requires {
            if !definitions
                .iter()
                .find(|s| &s.id == id)
                .is_some_and(|dep| dep.include(definitions, sites, stack))
            {
                return false;
            }
        }
        stack.pop();
        if sites
            .iter()
            .flat_map(|site| &site.members)
            .any(|m| self.members.iter().any(|p| p.key == m.key))
        {
            return false;
        }
        sites.push(self);
        true
    }

    pub(super) fn slots(&self) -> usize {
        self.members
            .iter()
            .map(|m| {
                1 + usize::from(
                    m.access
                        .iter()
                        .any(|a| matches!(a, Access::Through(_) | Access::Locked)),
                )
            })
            .sum()
    }
}

impl Book {
    pub fn postings(&self) -> impl Iterator<Item = (u32, &Request)> {
        self.requests.iter().filter_map(|r| Some((r.source?, r)))
    }
}

impl Request {
    pub(super) fn covers(&self, family: &str) -> bool {
        self.families.is_empty() || self.families.iter().any(|id| id == family)
    }
    pub(super) fn available(&self, offer: &Offer) -> bool {
        self.covers(&offer.family)
            && self.all.iter().chain(&self.any).all(|c| match c {
                super::Condition::Peace(id) | super::Condition::Defeated(id) => {
                    offer.inhabitants.contains(id)
                }
                super::Condition::DefeatedAll(ids) => {
                    offer.inhabitants.iter().any(|id| ids.contains(id))
                }
                _ => true,
            })
    }
    pub(super) fn matches_sites(&self, sites: &[&Site]) -> bool {
        let starts_true = |c: &super::Condition| {
            matches!(c,super::Condition::Accessible(key) if
            sites.iter().flat_map(|s|&s.members).any(|m|m.key==*key && m.access.iter().any(|a|matches!(a,Access::Open))))
        };
        (self.sites.is_empty() || sites.iter().any(|s| self.sites.contains(&s.id)))
            && !(self.all.iter().all(starts_true)
                && (self.any.is_empty() || self.any.iter().any(starts_true)))
    }
}

impl Offer {
    /// The entrance, farthest room and up to two optional branches are
    /// reserved by geography. Each other room has at least six free slots.
    fn draw_sites<'a>(&self, definitions: &'a [Site], pinned: Option<&'a Site>) -> Vec<&'a Site> {
        let mut rng = Stream::new(self.seed ^ 0x3a4c);
        let count = 1 + rng.index(MAX_SITES);
        let mut chosen = Vec::new();
        if let Some(site) = pinned
            && !site.include(definitions, &mut chosen, &mut Vec::new())
        {
            return Vec::new();
        }
        while chosen.len() < count {
            let mut choices = Vec::new();
            for site in definitions {
                if !site.families.contains(&self.family) || chosen.iter().any(|s| s.id == site.id) {
                    continue;
                }
                let mut next = chosen.clone();
                if site.include(definitions, &mut next, &mut Vec::new())
                    && (next.len() <= usize::from(self.size.saturating_sub(4))
                        || next.iter().map(|s| s.slots()).sum::<usize>() <= 6)
                {
                    choices.push((site.weight, next));
                }
            }
            let Some((_, next)) = rng.weighted(&choices, |(w, _)| usize::from(*w)) else {
                break;
            };
            chosen.clone_from(next);
        }
        chosen
    }

    pub fn populate_sites(&mut self, sites: &[Site]) {
        self.sites = self
            .draw_sites(sites, None)
            .into_iter()
            .map(|site| site.id.clone())
            .collect();
    }

    fn issue(&mut self, b: &Book, recent: &[String], source: Option<u32>, followup: bool) {
        self.quest = None;
        let mut rng = Stream::new(self.seed ^ 0xce83);
        let mut sites = self.draw_sites(&b.sites, None);
        let eligible = |r: &&Request| r.source == source && r.available(self);
        let mut requests: Vec<_> = b
            .requests
            .iter()
            .filter(eligible)
            .filter(|r| r.matches_sites(&sites))
            .collect();
        // Retry once with a compatible site if no request can bind to this
        // population. Reward selection never changes member or access draws.
        if requests.is_empty() {
            let pool: Vec<_> = b
                .sites
                .iter()
                .filter(|s| {
                    s.families.contains(&self.family)
                        && b.requests
                            .iter()
                            .filter(eligible)
                            .any(|r| r.sites.contains(&s.id))
                })
                .collect();
            if let Some(site) = rng.weighted(&pool, |s| usize::from(s.weight)) {
                sites = self.draw_sites(&b.sites, Some(site));
                requests.extend(
                    b.requests
                        .iter()
                        .filter(eligible)
                        .filter(|r| r.matches_sites(&sites)),
                );
            }
        }
        self.sites = sites.iter().map(|site| site.id.clone()).collect();
        if requests.iter().any(|r| !recent.contains(&r.id)) {
            requests.retain(|r| !recent.contains(&r.id));
        }
        if let Some(r) = draw(&mut rng, &requests) {
            let request = if let Some(npc) = r.npc.and_then(|id| b.npcs.iter().find(|p| p.id == id))
            {
                format!("{} · {}", npc.name, r.request)
            } else {
                r.request.clone()
            };
            self.quest = Some(Box::new(Reward {
                id: r.id.clone(),
                source,
                bounty: Self::base_bounty(self.threat) + r.bonus,
                followup,
                all: r.all.clone(),
                any: r.any.clone(),
                task: r.task.clone(),
                request,
                ending: r.ending.clone(),
                skill: r.skill.clone(),
                finish: r.finish,
            }));
        }
    }

    pub fn brief(&self) -> Option<String> {
        let q = self.quest.as_ref()?;
        Some(format!("{} {}", q.request, q.task))
    }
}

impl Game {
    /// An independent seed per source keeps existing postings stable when
    /// campaign progress reveals or removes other opportunities.
    pub fn postings(&self, b: &Book) -> Vec<Opportunity> {
        let Some(entries) = self.board().filter(|es| !es.is_empty()) else {
            return vec![];
        };
        let mut result = vec![];
        for (id, r) in b.postings().filter(|(_, r)| r.when.allows(self)) {
            let pool: Vec<_> = b
                .families
                .iter()
                .filter(|f| {
                    r.covers(&f.id)
                        && (r.sites.is_empty()
                            || r.sites.iter().any(|id| {
                                b.sites
                                    .iter()
                                    .find(|site| &site.id == id)
                                    .is_some_and(|s| s.families.contains(&f.id))
                            }))
                })
                .collect();
            let mut rng = Stream::new(entries[0].spec.seed ^ (u64::from(id) << 32));
            let mut spec = entries[rng.index(entries.len())].spec.clone();
            spec.seed = rng.fork().seed();
            let Some(family) = draw(&mut rng, &pool) else {
                continue;
            };
            spec.family.clone_from(&family.id);
            spec.name
                .clone_from(&family.names[rng.index(family.names.len())]);
            spec.select_group(b);
            spec.issue(b, &self.record.recent, Some(id), false);
            if spec.has_quest()
                && let Some(id) = self.board.next.checked_add(id - 1)
            {
                result.push(Opportunity { id, spec });
            }
        }
        result
    }
}

impl Board {
    pub(in crate::adventure) fn refer(
        &mut self,
        b: &Book,
        family: &str,
        previous: &str,
    ) -> Result<(), Error> {
        let index = self
            .entries
            .iter()
            .position(|e| e.spec.family == family)
            .unwrap_or(0);
        let entry = self
            .entries
            .get_mut(index)
            .ok_or(Error::InvalidDefinition)?;
        let mut s = entry.spec.clone();
        let f = b
            .families
            .iter()
            .find(|f| f.id == family)
            .ok_or(Error::InvalidDefinition)?;
        if s.family != family {
            s.family.clone_from(&f.id);
            s.name = f.names[Stream::new(s.seed ^ 0xa11).index(f.names.len())].clone();
        }
        s.select_group(b);
        s.issue(b, &[previous.into()], None, true);
        if s.has_quest() {
            if !s.valid_offer(b) {
                return Err(Error::InvalidDefinition);
            }
            entry.spec = s;
        }
        Ok(())
    }
}

impl Director<'_> {
    pub(in crate::adventure) fn offer_quests(&self, board: &mut Board, recent: &[String]) {
        let mut seen = recent.to_vec();
        for entry in &mut board.entries {
            entry.spec.issue(self.0, &seen, None, false);
            if let Some(reward) = &entry.spec.quest {
                seen.push(reward.id.clone());
            }
        }
    }
}
impl Region<'_> {
    pub(in crate::adventure) fn place_sites(
        &self,
        s: &Offer,
        rooms: &mut [RoomPlan],
        far: usize,
    ) -> Result<(), Error> {
        let b = self;
        let f = self.family;
        let groups = if s.sites.is_empty() && !s.has_quest() {
            s.draw_sites(b.sites, None)
        } else {
            s.sites
                .iter()
                .map(|id| b.sites.iter().find(|site| &site.id == id))
                .collect::<Option<Vec<_>>>()
                .ok_or(Error::InvalidDefinition)?
        };
        let mut rng = Stream::new(s.seed ^ 0x34ab);
        let mut path = vec![0];
        let mut distance = vec![usize::MAX; rooms.len()];
        let mut exposure = vec![usize::MAX; rooms.len()];
        distance[0] = 0;
        exposure[0] = 0;
        let mut cursor = 0;
        while let Some(&i) = path.get(cursor) {
            cursor += 1;
            for edge in rooms[i]
                .links
                .iter()
                .flatten()
                .filter(|e| e.barrier == Barrier::Open)
            {
                let at = rooms[i].at.step(edge.dir);
                if let Some(j) = rooms.iter().position(|r| r.at == at)
                    && j != far
                    && distance[j] > distance[i]
                {
                    if distance[j] == usize::MAX {
                        path.push(j)
                    }
                    distance[j] = distance[i] + 1;
                    exposure[j] =
                        exposure[j].min(exposure[i] + usize::from(rooms[j].enemy.is_some()));
                }
            }
        }
        if path.len() < 2 {
            return Err(Error::InvalidDefinition);
        }
        let window = b
            .forces
            .map_or(rooms.len(), |v| usize::from(v.settings.placement));
        let mut sites = Sites {
            rooms,
            pressure: distance
                .iter()
                .zip(exposure)
                .map(|(d, e)| d.saturating_add(e))
                .collect(),
            path,
            rng: &mut rng,
            window,
        };

        let mut population = Stream::new(s.seed ^ 0xf163);
        for group in groups {
            if group.members.is_empty() {
                continue;
            }
            let members = group
                .members
                .iter()
                .map(|m| {
                    let id = draw(&mut population, &m.choose).ok_or(Error::InvalidDefinition)?;
                    let access = draw(&mut population, &m.access);
                    Ok((id, access))
                })
                .collect::<Result<Vec<_>, Error>>()?;
            if members
                .iter()
                .any(|(_, access)| matches!(access, Some(Access::Locked)))
            {
                sites.supply_key(f)?;
            }
            let need = members
                .iter()
                .map(|(_, access)| {
                    1 + usize::from(matches!(access, Some(Access::Through(_) | Access::Locked)))
                })
                .sum();
            let approach = if matches!(group.location, LocationRule::Approach) {
                sites.path.iter().copied().skip(1).find(|&i| {
                    sites.rooms[i].enemy.is_none() && sites.rooms[i].objects.len() + need <= 8
                })
            } else {
                None
            };
            let i = match approach {
                Some(i) => i,
                None => sites.room(
                    need,
                    matches!(group.location, LocationRule::Anywhere),
                    s.threat,
                )?,
            };
            let mut slots = Vec::new();
            for (m, (id, access)) in group.members.iter().zip(&members) {
                let source = match access {
                    Some(Access::Through(id)) => {
                        let d = b.entity(id).ok_or(Error::InvalidDefinition)?;
                        Some(add(&mut sites.rooms[i], id, State::new(d))?)
                    }
                    Some(Access::Locked) => Some(sites.locked_container(i, f)?),
                    _ => None,
                };
                let d = b.entity(id).ok_or(Error::InvalidDefinition)?;
                let state = State {
                    key: m.key.clone(),
                    source,
                    owner: m.owner.clone(),
                    knows: m.knows.clone(),
                    helped: m.needs_help.then_some(false),
                    proven: d.investigate.as_ref().map(|_| false),
                    ..State::new(d)
                };
                slots.push(add(&mut sites.rooms[i], id, state)?);
            }
            let local = |key: &String| {
                group
                    .members
                    .iter()
                    .position(|m| &m.key == key)
                    .map(|j| slots[j])
                    .ok_or(Error::InvalidDefinition)
            };
            for ((m, (_, access)), &slot) in group.members.iter().zip(members).zip(&slots) {
                let state = sites.rooms[i].objects[usize::from(slot)]
                    .state
                    .as_mut()
                    .ok_or(Error::InvalidDefinition)?;
                state.subject = m.subject.as_ref().map(local).transpose()?;
                state.support.clone_from(&m.support);
                if let Some(Access::Local(key)) = access {
                    state.source = Some(local(key)?);
                }
            }
        }
        // Pin knowledge to an actual instance, even when two objects have
        // the same definition. Prefer a nearby source over a distant one.
        let subjects: Vec<_> = rooms
            .iter()
            .enumerate()
            .flat_map(|(i, r)| {
                r.objects.iter().filter_map(move |o| {
                    let state = o.state.as_ref()?;
                    state
                        .proven
                        .is_some()
                        .then(|| (i, o.id.clone(), state.key.clone()))
                })
            })
            .collect();
        for (i, r) in rooms.iter_mut().enumerate() {
            for o in &mut r.objects {
                if let Some(state) = &mut o.state
                    && state.knows.is_none()
                {
                    let d = b.entity(&o.id).ok_or(Error::InvalidDefinition)?;
                    state.knows = subjects
                        .iter()
                        .filter(|(_, id, k)| d.accounts.contains_key(id) && &state.key != k)
                        .min_by_key(|(j, _, _)| i != *j)
                        .map(|(_, _, k)| k.clone());
                }
            }
        }
        Ok(())
    }
}

struct Sites<'a> {
    rooms: &'a mut [RoomPlan],
    path: Vec<usize>,
    pressure: Vec<usize>,
    rng: &'a mut Stream,
    window: usize,
}
impl Sites<'_> {
    fn supply_key(&mut self, f: &Family) -> Result<(), Error> {
        let key = &f.exploration.key;
        if !self.path.iter().any(|&j| {
            self.rooms[j]
                .objects
                .iter()
                .any(|o| o.key.as_ref() == Some(key))
        }) {
            let carrier = super::super::generation::place_key(f, self.rng)?;
            if self.rooms[0].objects.len() >= 8 {
                return Err(Error::Limit);
            }
            self.rooms[0].objects.push(carrier);
        }
        Ok(())
    }
    fn locked_container(&mut self, i: usize, f: &Family) -> Result<u8, Error> {
        // Use the family's actual container and key mechanics.
        let key = &f.exploration.key;
        let existing = self.rooms[i].objects.iter().find(|o| {
            f.objects
                .iter()
                .any(|d| d.id == o.id && d.cache == Some(Verb::Open))
        });
        let avoid = existing
            .filter(|o| {
                f.objects
                    .iter()
                    .any(|d| d.cache == Some(Verb::Open) && d.id != o.id)
            })
            .map(|o| o.id.as_str());
        let mut chest = super::super::generation::feature(
            f,
            |d| d.cache == Some(Verb::Open) && Some(d.id.as_str()) != avoid,
            self.rng,
        )?;
        chest.locked = true;
        chest.requires = Some(key.clone());
        let slot = self.rooms[i].objects.len();
        if slot >= 8 {
            return Err(Error::Limit);
        }
        self.rooms[i].objects.push(chest);
        Ok(slot as u8)
    }
    fn room(&mut self, need: usize, entry: bool, threat: u8) -> Result<usize, Error> {
        let mut eligible: Vec<_> = self
            .path
            .iter()
            .copied()
            .skip(usize::from(!entry))
            .filter(|&i| self.rooms[i].objects.len() + need <= 8)
            .take(self.window)
            .collect();
        if eligible.is_empty() {
            return Err(Error::InvalidDefinition);
        }
        let shift = self.rng.index(eligible.len());
        eligible.rotate_left(shift);
        // Sample several reachable sites at higher threat. Cap the benefit
        // of distance so bypasses and side branches still compete.
        if threat > 0 {
            let sample = usize::from(threat) + 1;
            let score = |i: usize| self.pressure[i].min(sample);
            let best = eligible
                .iter()
                .take(sample)
                .map(|&i| score(i))
                .max()
                .unwrap_or_default();
            eligible.retain(|&i| score(i) >= best);
        }
        eligible
            .into_iter()
            .min_by_key(|&i| {
                self.rooms[i]
                    .objects
                    .iter()
                    .filter(|o| o.state.is_some())
                    .count()
            })
            .ok_or(Error::InvalidDefinition)
    }
}
fn add(r: &mut Room, id: &str, state: State) -> Result<u8, Error> {
    let slot = u8::try_from(r.objects.len()).map_err(|_| Error::Limit)?;
    if slot >= 8 {
        return Err(Error::InvalidDefinition);
    }
    r.objects.push(Object {
        id: id.into(),
        state: Some(state),
        ..Object::default()
    });
    Ok(slot)
}
