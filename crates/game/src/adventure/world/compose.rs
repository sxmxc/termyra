//! Compose a population once, then attach optional rewards to its existing instances.
use super::*;
use dungeon_master::composition::Reachable;

fn draw<'a, T>(rng: &mut Stream, pool: &'a [T]) -> Option<&'a T> {
    if pool.is_empty() {
        None
    } else {
        pool.get(rng.index(pool.len()))
    }
}

const MAX_SITES: usize = 4;

impl dungeon_master::composition::Module for Site {
    type Key = String;
    fn key(&self) -> &String {
        &self.id
    }
    fn requires(&self) -> &[String] {
        &self.requires
    }
    fn compatible(&self, other: &Self) -> bool {
        !self
            .members
            .iter()
            .any(|m| other.members.iter().any(|n| m.key == n.key))
    }
    fn weight(&self) -> usize {
        usize::from(self.weight)
    }
}
impl Site {
    pub(super) fn dependencies<'a>(&'a self, definitions: &'a [Site]) -> Option<Vec<&'a Site>> {
        dungeon_master::composition::include(definitions, &[], self, MAX_SITES)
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
    // Two independent local needs can share one trip. Keep campaign work,
    // combat contracts and mutually exclusive choices out of this pool.
    pub(super) fn pairs_with(&self, other: &Self) -> bool {
        self.source.is_none()
            && other.source.is_none()
            && self.id != other.id
            && self.any.is_empty()
            && !self.same_work(other)
            && self.all.len() + other.all.len() + other.any.len() <= 4
            && self.all.iter().all(|c| c.key().is_some())
            && other
                .all
                .iter()
                .chain(&other.any)
                .all(|c| c.key().is_some() && !self.all.iter().any(|a| a.key() == c.key()))
    }
    pub(super) fn payment(&self, threat: u8, paired: bool) -> u16 {
        let base = Offer::base_bounty(threat);
        base + self.bonus + if paired { base / 2 } else { 0 }
    }

    fn same_work(&self, other: &Self) -> bool {
        let same = |a: &[super::Condition], b: &[super::Condition]| {
            a.iter()
                .map(std::mem::discriminant)
                .eq(b.iter().map(std::mem::discriminant))
        };
        same(&self.all, &other.all) && same(&self.any, &other.any)
    }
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
        dungeon_master::composition::compose(
            definitions,
            pinned,
            count,
            MAX_SITES,
            |next| {
                next.iter().all(|s| s.families.contains(&self.family))
                    && (next.len() <= usize::from(self.size.saturating_sub(4))
                        || next.iter().map(|s| s.slots()).sum::<usize>() <= 6)
            },
            &mut rng,
        )
        .unwrap_or_default()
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
        // A ubiquitous site can support several postings with the same play.
        // Rotate the actual predicates as well as the individual posting IDs.
        let repeated = |r: &&Request| {
            recent.iter().any(|id| {
                b.requests
                    .iter()
                    .find(|old| &old.id == id)
                    .is_some_and(|old| old.same_work(r))
            })
        };
        // A population with no new work gets one weighted redraw anchored
        // on a compatible site. Keep the first population if this cannot help.
        if requests.iter().all(repeated) {
            let pool: Vec<_> = b
                .sites
                .iter()
                .filter(|s| {
                    s.families.contains(&self.family)
                        && b.requests.iter().filter(eligible).any(|r| {
                            (requests.is_empty() || !repeated(&r)) && r.sites.contains(&s.id)
                        })
                })
                .collect();
            if let Some(site) = rng.weighted(&pool, |s| usize::from(s.weight)) {
                let next = self.draw_sites(&b.sites, Some(site));
                let choices: Vec<_> = b
                    .requests
                    .iter()
                    .filter(eligible)
                    .filter(|r| r.matches_sites(&next))
                    .collect();
                if requests.is_empty() || choices.iter().any(|r| !repeated(r)) {
                    sites = next;
                    requests = choices;
                }
            }
        }
        self.sites = sites.iter().map(|site| site.id.clone()).collect();
        if requests.iter().any(|r| !recent.contains(&r.id)) {
            requests.retain(|r| !recent.contains(&r.id));
        }
        if requests.iter().any(|r| !repeated(r)) {
            requests.retain(|r| !repeated(r));
        }
        // Multiple routes and several independent obligations compete against
        // simple jobs that bind even in the smallest populations.
        if let Some(r) = rng.weighted(&requests, |r| r.all.len() + r.any.len()) {
            let request = if let Some(npc) = r.npc.and_then(|id| b.npcs.iter().find(|p| p.id == id))
            {
                format!("{} · {}", npc.name, r.request)
            } else {
                r.request.clone()
            };
            let mut reward = Reward {
                additional: None,
                id: r.id.clone(),
                source,
                bounty: r.payment(self.threat, false),
                followup,
                all: r.all.clone(),
                any: r.any.clone(),
                task: r.task.clone(),
                request,
                ending: r.ending.clone(),
                skill: r.skill.clone(),
                finish: r.finish,
            };
            // Select complementary terms only from instances already placed.
            if source.is_none() && rng.index(2) == 0 {
                let partners: Vec<_> = b
                    .requests
                    .iter()
                    .filter(|other| {
                        r.pairs_with(other)
                            && other.available(self)
                            && other.matches_sites(&sites)
                            && !recent.contains(&other.id)
                    })
                    .collect();
                if let Some(other) = draw(&mut rng, &partners) {
                    reward.additional = Some(other.id.clone());
                    reward.bounty = r.payment(self.threat, true);
                    reward.all.extend_from_slice(&other.all);
                    reward.any.clone_from(&other.any);
                    reward.task.push(' ');
                    reward.task.push_str(&other.task);
                    reward.request.push(' ');
                    reward.request.push_str(&other.request);
                    reward.ending.push(' ');
                    reward.ending.push_str(&other.ending);
                }
            }
            self.quest = Some(Box::new(reward));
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
        let mut recent = vec![previous.to_owned()];
        for q in self
            .entries
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .filter_map(|(_, e)| e.spec.quest.as_ref())
        {
            recent.push(q.id.clone());
            recent.extend(q.additional.iter().cloned());
        }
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
        s.issue(b, &recent, None, true);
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
                seen.extend(reward.additional.iter().cloned());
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
        let path = Reachable::survey(
            rooms.len(),
            0,
            |i| {
                let rooms = &*rooms;
                rooms[i]
                    .links
                    .iter()
                    .flatten()
                    .filter(|e| e.barrier.passable())
                    .filter_map(move |edge| {
                        let at = rooms[i].at.step(edge.dir);
                        rooms.iter().position(|r| r.at == at).filter(|&j| j != far)
                    })
            },
            |i| usize::from(rooms[i].enemy.is_some()),
        )
        .ok_or(Error::InvalidDefinition)?;
        if path.rooms().nth(1).is_none() {
            return Err(Error::InvalidDefinition);
        }
        let window = b
            .forces
            .map_or(rooms.len(), |v| usize::from(v.settings.placement));
        let mut sites = Sites {
            rooms,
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
                sites.path.rooms().skip(1).find(|&i| {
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
    path: Reachable,
    rng: &'a mut Stream,
    window: usize,
}
impl Sites<'_> {
    fn supply_key(&mut self, f: &Family) -> Result<(), Error> {
        let key = &f.exploration.key;
        if !self.path.rooms().any(|j| {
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

        chest.requires = Some(key.clone());
        let slot = self.rooms[i].objects.len();
        if slot >= 8 {
            return Err(Error::Limit);
        }
        self.rooms[i].objects.push(chest);
        Ok(slot as u8)
    }
    fn room(&mut self, need: usize, entry: bool, threat: u8) -> Result<usize, Error> {
        self.path
            .place(
                self.window,
                threat,
                |i| {
                    let room = &self.rooms[i];
                    ((entry || i != 0) && room.objects.len() + need <= 8)
                        .then(|| room.objects.iter().filter(|o| o.state.is_some()).count())
                },
                self.rng,
            )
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
