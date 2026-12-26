use super::*;

fn draw<'a, T>(rng: &mut Stream, pool: &'a [T]) -> Option<&'a T> {
    if pool.is_empty() {
        None
    } else {
        pool.get(rng.index(pool.len()))
    }
}
struct Selection<'a> {
    placement: &'a Placement,
    id: &'a str,
    access: Option<&'a Access>,
    obstruction: Option<&'a String>,
}
impl Selection<'_> {
    fn controller(&self) -> Option<&str> {
        self.obstruction.map(String::as_str).or(match self.access {
            Some(Access::Through(id)) => Some(id.as_str()),
            _ => None,
        })
    }
}
struct Group<'a> {
    site: &'a Site,
    members: Vec<Selection<'a>>,
}
impl<'a> Group<'a> {
    fn draw(population: &mut Stream, site: &'a Site) -> Option<Self> {
        let mut members = vec![];
        for placement in &site.members {
            members.push(Selection {
                placement,
                id: draw(population, &placement.choose)?,
                access: None,
                obstruction: None,
            });
        }
        Some(Group { site, members })
    }
}
struct Placements<'a> {
    groups: Vec<Group<'a>>,
    cause: Option<&'a Cause>,
    local: Option<&'a String>,
}
struct Plan<'a> {
    placements: Placements<'a>,
    employer: &'a Employer,
    objective: &'a Objective,
}
impl Setting {
    fn contains(&self, b: &Book, key: &str) -> bool {
        self.sites
            .iter()
            .filter_map(|id| b.site(id))
            .flat_map(|s| &s.members)
            .any(|m| m.key == key)
    }
    pub(super) fn allows(&self, b: &Book, event: &Incident, family: &str) -> bool {
        self.families.iter().any(|f| f == family)
            && event.families.iter().any(|f| f == family)
            && event
                .requires
                .as_ref()
                .is_none_or(|id| self.sites.contains(id))
            && self.contains(b, &event.affects)
    }
}
impl Incident {
    pub(super) fn satisfiable(&self, b: &Book, setting: &Setting) -> bool {
        self.plan(b, setting, 0, false, None, None).is_some()
            && self.plan(b, setting, 0, true, None, None).is_some()
    }
    fn plan<'a>(
        &'a self,
        b: &'a Book,
        setting: &'a Setting,
        seed: u64,
        followup: bool,
        source: Option<u32>,
        required: Option<&Objective>,
    ) -> Option<Plan<'a>> {
        // The population draw is independent of which compatible event occurs.
        let mut population = Stream::new(seed ^ 0x3a4c);
        let mut groups = Vec::new();
        for id in &setting.sites {
            let site = b.site(id)?;
            let included = match site.chance {
                None => true,
                Some(Frequency::Danger) => {
                    self.add.is_none()
                        && population.index(100) < usize::from(b.director.danger_percent)
                }
                Some(Frequency::Assistance) => {
                    population.index(100) < usize::from(b.director.assistance_percent)
                }
            };
            if included {
                groups.push(Group::draw(&mut population, site)?)
            }
        }
        let mut rng = Stream::new(seed ^ 0xf163);
        let mut n = rng.index(
            self.causes
                .iter()
                .map(|c| usize::from(c.weight))
                .sum::<usize>()
                .max(1),
        );
        let cause = self.causes.iter().find(|c| {
            if n < usize::from(c.weight) {
                true
            } else {
                n -= usize::from(c.weight);
                false
            }
        });
        // Apply the event to one existing instance. Displaced possessions
        // draw their own access, regardless of what caused the separation.
        let mut affected = vec![];
        for group in &mut groups {
            for m in &mut group.members {
                let direct = m.placement.key == self.affects;
                let displaced = m.placement.owner.as_ref() == Some(&self.affects);
                if direct {
                    m.obstruction = draw(&mut rng, &self.obstructions)
                }
                if direct || displaced {
                    affected.push(group.site);
                }
                if m.obstruction.is_none() && (m.placement.owner.is_none() || displaced || direct) {
                    m.access = draw(&mut rng, &m.placement.access);
                }
            }
        }
        if let Some(id) = &self.add {
            let site = b.site(id)?;
            affected.push(site);
            let mut addition = Group::draw(&mut population, site)?;
            for m in &mut addition.members {
                m.access = draw(&mut rng, &m.placement.access);
            }
            groups.push(addition);
        }
        let mut local = None;
        if let Some(c) = cause {
            groups.push(Group::draw(&mut population, b.site(&c.trace)?)?);
            let knows = |id: &str| b.entity(id).is_some_and(|d| d.accounts.contains_key(&c.id));
            if !groups
                .iter()
                .flat_map(|g| &g.members)
                .any(|m| knows(m.id) || m.controller().is_some_and(knows))
            {
                let observers: Vec<_> = setting.locals.iter().filter(|id| knows(id)).collect();
                local = Some(*draw(&mut rng, &observers)?);
            }
        }
        groups.sort_by_key(|g| matches!(g.site.chance, Some(Frequency::Assistance)));
        let applicable = |o: &&Objective| {
            if required.is_some_and(|goal| goal.change != o.change || goal.targets != o.targets) {
                return false;
            }
            if o.change == Goal::Explore {
                return !followup;
            }
            o.targets.iter().all(|key| {
                groups.iter().flat_map(|g| &g.members).any(|m| {
                    if &m.placement.key != key {
                        return false;
                    }
                    let Some(d) = b.entity(m.id) else {
                        return false;
                    };
                    match o.change {
                        Goal::Explore => false,
                        Goal::Rescue => m
                            .obstruction
                            .is_some_and(|id| b.entity(id).is_some_and(|v| v.shift.is_some())),
                        Goal::Investigate => {
                            cause.is_some_and(|c| {
                                b.site(&c.trace)
                                    .is_some_and(|v| v.members.iter().any(|a| a.key == *key))
                            }) && d.investigate.is_some()
                        }
                        Goal::Negotiate => d.persuade.is_some() && m.placement.reference.is_some(),
                        Goal::Recover => d.portable,
                        Goal::Prevent | Goal::Contain => d.disarm.is_some(),
                    }
                })
            })
        };
        let employers: Vec<_> = affected
            .into_iter()
            .flat_map(|s| &s.employers)
            .filter(|e| e.source == source && e.goals.iter().any(|o| applicable(&o)))
            .collect();
        let employer = *draw(&mut rng, &employers)?;
        let goals: Vec<_> = employer.goals.iter().filter(applicable).collect();
        Some(Plan {
            placements: Placements {
                groups,
                cause,
                local,
            },
            employer,
            objective: draw(&mut rng, &goals)?,
        })
    }
}
impl<'a> Plan<'a> {
    fn assignment(&self, setting: &'a Setting, event: &'a Incident) -> Assignment<'a> {
        let subject = match self.objective.change {
            Goal::Explore => None,
            Goal::Negotiate | Goal::Investigate => Some(event.id.as_str()),
            Goal::Rescue | Goal::Recover | Goal::Contain | Goal::Prevent => self.target(),
        };
        Assignment {
            setting: &setting.id,
            incident: &event.id,
            employer: self.employer,
            objective: self.objective,
            subject,
        }
    }
    fn target(&self) -> Option<&'a str> {
        let key = self.objective.targets.first()?;
        self.placements
            .groups
            .iter()
            .flat_map(|g| &g.members)
            .find(|m| &m.placement.key == key)
            .map(|m| m.id)
    }
}

struct Assignment<'a> {
    setting: &'a str,
    incident: &'a str,
    employer: &'a Employer,
    objective: &'a Objective,
    subject: Option<&'a str>,
}

impl Book {
    pub fn postings(&self) -> impl Iterator<Item = (u32, &Employer)> {
        self.sites
            .iter()
            .flat_map(|site| &site.employers)
            .filter_map(|e| Some((e.source?, e)))
    }
    pub(super) fn possible(&self, source: u32, goal: &Objective) -> bool {
        self.settings.iter().any(|setting| {
            self.incidents.iter().any(|event| {
                setting
                    .families
                    .iter()
                    .any(|f| setting.allows(self, event, f))
                    && event
                        .plan(self, setting, 0, false, Some(source), Some(goal))
                        .is_some()
            })
        })
    }
}

impl Game {
    /// Derive extra postings from the current board without advancing its stream.
    /// A change of eligibility cannot reassign another posting's command ID.
    pub fn postings(&self, b: &Book) -> Vec<Opportunity> {
        let Some(entries) = self.board().filter(|es| !es.is_empty()) else {
            return vec![];
        };
        let director = Director::new(b);
        let mut result = vec![];
        // Compare against the ordinary offers only. Another posting opening
        // or closing must not change the contract behind an existing ID.
        let mut advertised = Vec::new();
        for (id, e) in b.postings() {
            if !e.when.allows(self) {
                continue;
            }
            if advertised.is_empty() {
                advertised.extend(entries.iter().filter_map(|entry| {
                    let s = &entry.spec;
                    let plan = s.plan(b)?;
                    Some(plan.assignment(b.setting(&s.quest.as_ref()?.setting)?, s.incident(b)?))
                }));
            }
            let mut rng = Stream::new(entries[0].spec.seed ^ (u64::from(id) << 32));
            let mut spec = entries[rng.index(entries.len())].spec.clone();
            spec.seed = rng.fork().seed();
            let offset = rng.index(b.families.len());
            // A second population draw can give an employer a different
            // objective for the same incident. Never displace a sole posting.
            let mut fallback = None;
            for i in 0..b.families.len() * 2 {
                if i == b.families.len() {
                    spec.seed = rng.fork().seed();
                }
                let f = &b.families[(i + offset) % b.families.len()];
                spec.family.clone_from(&f.id);
                if director
                    .choose_quest(&mut spec, &self.record.recent, &advertised, Some(id), false)
                    .is_some()
                {
                    spec.name.clone_from(&f.names[rng.index(f.names.len())]);
                    if entries.iter().any(|entry| {
                        entry
                            .spec
                            .quest
                            .as_ref()
                            .zip(spec.quest.as_ref())
                            .is_some_and(|(a, b)| {
                                a.setting == b.setting
                                    && a.incident == b.incident
                                    && a.goal == b.goal
                                    && a.targets == b.targets
                            })
                    }) {
                        fallback.get_or_insert_with(|| spec.clone());
                        continue;
                    }
                    fallback = Some(spec);
                    break;
                }
            }
            if let (Some(spec), Some(id)) = (fallback, self.board.next.checked_add(id - 1)) {
                result.push(Opportunity { id, spec });
            }
        }
        result
    }
}

impl Director<'_> {
    pub(in crate::adventure) fn offer_quests(&self, board: &mut Board, recent: &[String]) {
        let mut advertised = vec![];
        for entry in &mut board.entries {
            if let Some(job) = self.choose_quest(&mut entry.spec, recent, &advertised, None, false)
            {
                advertised.push(job);
            }
        }
    }

    fn choose_quest<'a>(
        &'a self,
        s: &mut Offer,
        recent: &[String],
        advertised: &[Assignment<'a>],
        source: Option<u32>,
        followup: bool,
    ) -> Option<Assignment<'a>> {
        let mut rng = Stream::new(s.seed ^ 0xce83);
        let mut settings: Vec<_> = self
            .0
            .settings
            .iter()
            .filter(|v| v.families.contains(&s.family))
            .collect();
        let n = rng.index(settings.len().max(1));
        settings.rotate_left(n);
        let mut choices = vec![];
        let mut availability = Stream::new(s.seed ^ 0xf3a2);
        for setting in settings {
            let deferred = setting
                .availability_percent
                .is_some_and(|p| availability.index(100) >= usize::from(p));
            let mut pool: Vec<_> = self
                .0
                .incidents
                .iter()
                .filter(|c| setting.allows(self.0, c, &s.family))
                .collect();
            let n = rng.index(pool.len().max(1));
            pool.rotate_left(n);
            for event in pool {
                let Some(plan) = event.plan(self.0, setting, s.seed, followup, source, None) else {
                    continue;
                };
                if plan.objective.change == Goal::Explore && s.boss(self.0).is_none() {
                    continue;
                }
                if plan
                    .placements
                    .groups
                    .iter()
                    .flat_map(|g| &g.members)
                    .any(|m| matches!(m.access, Some(Access::Locked)))
                    && ![Kind::Chest, Kind::BookPage].into_iter().all(|kind| {
                        s.definition(self.0)
                            .is_some_and(|f| f.objects.iter().any(|d| d.kind == kind))
                    })
                {
                    continue;
                }
                choices.push((deferred, plan.assignment(setting, event)));
            }
        }
        // Stable ties retain the seeded rotation. A repeated approach
        // costs more than a new assignment involving familiar people.
        let (_, best) = choices.into_iter().min_by_key(|(deferred, c)| {
            let mut penalty = 12 * u16::from(recent.iter().any(|id| id == c.incident));
            for old in advertised.iter() {
                if c.objective.change == old.objective.change {
                    penalty += 6;
                    if c.subject == old.subject {
                        penalty += 8;
                    }
                }
                penalty += 5 * u16::from(std::ptr::eq(c.employer, old.employer))
                    + 4 * u16::from(c.incident == old.incident)
                    + 2 * u16::from(c.objective.targets == old.objective.targets)
                    + u16::from(c.setting == old.setting);
            }
            (*deferred, penalty)
        })?;
        s.quest = Some(QuestTerms {
            source,
            followup,
            bounty: Offer::base_bounty(s.threat) + best.employer.bonus,
            setting: best.setting.to_owned(),
            incident: best.incident.to_owned(),
            goal: best.objective.change,
            targets: best.objective.targets.clone(),
        });
        Some(best)
    }
    pub(in crate::adventure) fn place_sites(
        &self,
        s: &Offer,
        rooms: &mut [RoomPlan],
        boss: usize,
    ) -> Result<(), Error> {
        let b = self.0;
        let f = s.definition(b).ok_or(Error::InvalidDefinition)?;
        let plan = s.placements(b).ok_or(Error::InvalidDefinition)?;
        if plan.groups.is_empty() && plan.local.is_none() {
            return Ok(());
        }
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
                    && j != boss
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
        if path.len() < 3 {
            return Err(Error::InvalidDefinition);
        }
        let mut sites = Sites {
            rooms,
            pressure: distance
                .iter()
                .zip(exposure)
                .map(|(d, e)| d.saturating_add(e))
                .collect(),
            path,
            rng: &mut rng,
            window: usize::from(b.director.placement),
        };
        let initial = |id: &str| -> Result<State, Error> {
            let d = b.entity(id).ok_or(Error::InvalidDefinition)?;
            let mut state = State::new(d);
            state.knows = plan.cause.is_some_and(|c| d.accounts.contains_key(&c.id));
            Ok(state)
        };
        let followup = s.quest.as_ref().is_some_and(|q| q.followup);
        for group in plan.groups {
            let need = group
                .members
                .iter()
                .map(|m| {
                    1 + usize::from(
                        m.obstruction.is_some()
                            || matches!(m.access, Some(Access::Through(_) | Access::Locked)),
                    )
                })
                .sum::<usize>();
            let assigned = group.members.iter().any(|m| {
                s.quest
                    .as_ref()
                    .is_some_and(|q| q.targets.contains(&m.placement.key))
            });
            let approach = if followup && matches!(group.site.location, LocationRule::Approach) {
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
                    matches!(group.site.location, LocationRule::Anywhere),
                    if assigned && !followup { s.threat } else { 0 },
                )?,
            };
            let mut slots = Vec::new();
            for m in &group.members {
                let source = if let Some(id) = m.controller() {
                    Some(add(&mut sites.rooms[i], id, initial(id)?)?)
                } else if matches!(m.access, Some(Access::Locked)) {
                    Some(sites.locked_container(i, f)?)
                } else {
                    None
                };
                let mut state = initial(m.id)?;
                if plan.cause.is_some_and(|c| c.trace == group.site.id)
                    && b.entity(m.id).is_some_and(|d| d.investigate.is_some())
                {
                    state.proven = Some(false);
                }
                state.key.clone_from(&m.placement.key);
                state.source = source;
                state.owner.clone_from(&m.placement.owner);
                state.helped = m.placement.needs_help.then_some(false);
                slots.push(add(&mut sites.rooms[i], m.id, state)?);
            }
            let local = |key: &String| {
                group
                    .members
                    .iter()
                    .position(|m| &m.placement.key == key)
                    .map(|j| slots[j])
                    .ok_or(Error::InvalidDefinition)
            };
            for (m, &n) in group.members.iter().zip(&slots) {
                let state = sites.rooms[i].objects[usize::from(n)]
                    .state
                    .as_mut()
                    .ok_or(Error::InvalidDefinition)?;
                state.subject = m.placement.subject.as_ref().map(local).transpose()?;
                state.reference = m.placement.reference.as_ref().map(local).transpose()?;
                if let Some(Access::Local(key)) = m.access {
                    state.source = Some(local(key)?)
                }
            }
        }
        if let Some(id) = plan.local {
            let i = sites.room(1, true, 0)?;
            add(&mut sites.rooms[i], id, initial(id)?)?;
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
    fn locked_container(&mut self, i: usize, f: &Family) -> Result<u8, Error> {
        // Use the family's actual container and key mechanics.
        let key = &f.exploration.key;
        if !self.path.iter().any(|&j| {
            self.rooms[j]
                .objects
                .iter()
                .any(|o| o.key.as_ref() == Some(key))
        }) {
            let j = self.room(3, true, 0)?;
            let mut page = super::super::generation::feature(f, Kind::BookPage, self.rng, None)?;
            page.key = Some(key.clone());
            self.rooms[j].objects.push(page);
        }
        let existing = self.rooms[i].objects.iter().find(|o| {
            f.objects
                .iter()
                .any(|d| d.id == o.id && d.kind == Kind::Chest)
        });
        let avoid = existing
            .filter(|o| {
                f.objects
                    .iter()
                    .any(|d| d.kind == Kind::Chest && d.id != o.id)
            })
            .map(|o| o.id.as_str());
        let mut chest = super::super::generation::feature(f, Kind::Chest, self.rng, avoid)?;
        chest.locked = true;
        chest.requires = Some(key.clone());
        let slot = self.rooms[i].objects.len();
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
        let advertised: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .filter_map(|(_, entry)| {
                let spec = &entry.spec;
                Some(
                    spec.plan(b)?
                        .assignment(b.setting(&spec.quest.as_ref()?.setting)?, spec.incident(b)?),
                )
            })
            .collect();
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
        // Compare the replacement with the three offers that remain.
        if Director::new(b)
            .choose_quest(&mut s, &[previous.into()], &advertised, None, true)
            .is_some()
        {
            if !s.valid_offer(b) {
                return Err(Error::InvalidDefinition);
            }
            entry.spec = s;
        }
        Ok(())
    }
}
impl Offer {
    fn plan<'a>(&self, b: &'a Book) -> Option<Plan<'a>> {
        let terms = self.quest.as_ref()?;
        let setting = b.setting(&terms.setting)?;
        let event = self.incident(b)?;
        if !setting.allows(b, event, &self.family) {
            return None;
        }
        event.plan(b, setting, self.seed, terms.followup, terms.source, None)
    }
    pub(super) fn cause<'a>(&self, b: &'a Book) -> Option<&'a Cause> {
        self.plan(b)?.placements.cause
    }
    pub(super) fn proposal<'a>(&self, b: &'a Book) -> Option<&'a str> {
        b.setting(&self.quest.as_ref()?.setting)?
            .sites
            .iter()
            .filter_map(|id| b.site(id))
            .find_map(|s| s.proposal.as_deref())
    }
    pub fn task(&self, b: &Book) -> Option<String> {
        let c = self.incident(b)?;
        let plan = self.plan(b)?;
        let name = || Some(b.entity(plan.target()?)?.name.as_str());
        Some(match self.quest.as_ref()?.goal {
            Goal::Recover => format!("Recover the {}", name()?),
            Goal::Rescue => format!("Free the {}", name()?),
            Goal::Investigate => format!("Investigate {}", c.title),
            Goal::Contain => format!("Contain the {}", name()?),
            Goal::Prevent => format!("Disable the {}", name()?),
            Goal::Negotiate => format!("Settle {}", c.title),
            Goal::Explore => format!(
                "Defeat {}",
                b.enemies
                    .iter()
                    .find(|e| Some(e.id.as_str()) == self.boss(b))?
                    .name
            ),
        })
    }
    pub fn request(&self, b: &Book) -> Option<String> {
        let e = self.plan(b)?.employer;
        let report = &self.incident(b)?.report;
        Some(if let Some(id) = e.npc {
            let name = &b.npcs.iter().find(|p| p.id == id)?.name;
            format!("{name} · {} {report}", e.request)
        } else {
            format!("{report} {}", e.request)
        })
    }
    pub fn brief(&self, b: &Book) -> Option<String> {
        let request = self.request(b)?;
        Some(match self.other_terms(b) {
            Some(terms) => format!("{request} {terms}"),
            None => request,
        })
    }
    pub fn other_terms(&self, b: &Book) -> Option<String> {
        if self.quest.as_ref()?.goal != Goal::Explore {
            return None;
        }
        let f = self.definition(b)?;
        let alternative = match f.alternative {
            Some(Alternative::Survey) => " or map all but one room and reach the entrance",
            Some(Alternative::Patrol) => " or clear the patrols",
            None if f.accord.is_some() => " or gather evidence upstairs for an accord",
            None => "",
        };
        Some(format!("{}{alternative}.", self.task(b)?))
    }
    pub fn employer<'a>(&self, b: &'a Book) -> Option<&'a Employer> {
        Some(self.plan(b)?.employer)
    }
    pub(super) fn conclusion<'a>(&self, b: &'a Book) -> Option<&'a str> {
        Some(&self.cause(b)?.conclusion)
    }
    pub(super) fn valid_offer(&self, b: &Book) -> bool {
        (5..=22).contains(&self.size)
            && self
                .definition(b)
                .is_some_and(|f| f.names.contains(&self.name))
            && self.quest.as_ref().is_none_or(|q| {
                self.plan(b).is_some_and(|p| {
                    (q.source.is_none() || !q.followup)
                        && (q.goal != Goal::Explore || self.boss(b).is_some())
                        && q.bounty == Self::base_bounty(self.threat) + p.employer.bonus
                        && p.objective.change == q.goal
                        && p.objective.targets == q.targets
                })
            })
    }
}

impl Offer {
    /// Chance sites can stand on their own, including when the setting has
    /// no incidents or employers. Only draw from one compatible setting.
    fn placements<'a>(&self, b: &'a Book) -> Option<Placements<'a>> {
        if self.has_quest() {
            return Some(self.plan(b)?.placements);
        }
        let mut rng = Stream::new(self.seed ^ 0x3a4c);
        let eligible: Vec<_> = b
            .settings
            .iter()
            .filter(|s| s.families.contains(&self.family))
            .collect();
        let mut groups = vec![];
        if let Some(setting) = draw(&mut rng, &eligible) {
            for id in &setting.sites {
                let site = b.site(id)?;
                let chance = match site.chance {
                    Some(Frequency::Danger) => b.director.danger_percent,
                    Some(Frequency::Assistance) => b.director.assistance_percent,
                    None => continue,
                };
                if rng.index(100) < usize::from(chance) {
                    groups.push(Group::draw(&mut rng, site)?);
                }
            }
        }
        Some(Placements {
            groups,
            cause: None,
            local: None,
        })
    }

    /// Verify the immutable identities and links selected at departure. Coordinates
    /// may belong to an older map, so this deliberately never rebuilds a layout.
    pub(super) fn bindings_match(&self, b: &Book, rooms: &[Room]) -> bool {
        let Some(plan) = self.placements(b) else {
            return false;
        };
        let mut matched = 0;
        let mut extra = Vec::new();
        if let Some(id) = plan.local {
            extra.push(id.as_str())
        }
        for group in &plan.groups {
            let mut at = None;
            for m in &group.members {
                let key = &m.placement.key;
                let Some((i, r, o, state)) = rooms.iter().enumerate().find_map(|(i, r)| {
                    r.objects.iter().find_map(|o| {
                        let state = o.state.as_ref()?;
                        (state.key == *key).then_some((i, r, o, state))
                    })
                }) else {
                    return false;
                };
                if at.replace(i).is_some_and(|prev| prev != i)
                    || o.id != m.id
                    || state.owner != m.placement.owner
                    || state.helped.is_some() != m.placement.needs_help
                    || state.proven.is_some()
                        != (plan.cause.is_some_and(|c| c.trace == group.site.id)
                            && b.entity(m.id).is_some_and(|d| d.investigate.is_some()))
                {
                    return false;
                }
                let link = |slot: Option<u8>| {
                    r.objects
                        .get(usize::from(slot?))?
                        .state
                        .as_ref()
                        .map(|s| &s.key)
                };
                if link(state.subject) != m.placement.subject.as_ref()
                    || link(state.reference) != m.placement.reference.as_ref()
                {
                    return false;
                }
                let source = state.source.and_then(|n| r.objects.get(n as usize));
                if let Some(id) = m.controller() {
                    if source.is_none_or(|v| v.id != id) {
                        return false;
                    }
                    extra.push(id);
                } else if let Some(Access::Local(k)) = m.access {
                    if link(state.source) != Some(k) {
                        return false;
                    }
                } else if matches!(m.access, Some(Access::Locked)) {
                    if source.is_none_or(|z| z.requires.is_none() || z.state.is_some()) {
                        return false;
                    }
                } else if state.source.is_some() {
                    return false;
                }
                matched += 1;
            }
        }
        for o in rooms.iter().flat_map(|r| &r.objects) {
            let Some(s) = &o.state else { continue };
            if s.knows
                != plan.cause.is_some_and(|c| {
                    b.entity(&o.id)
                        .is_some_and(|d| d.accounts.contains_key(&c.id))
                })
            {
                return false;
            }
            if s.key.is_empty() {
                let Some(i) = extra.iter().position(|&id| id == o.id) else {
                    return false;
                };
                extra.swap_remove(i);
            } else if matched == 0 {
                return false;
            } else {
                matched -= 1
            }
        }
        matched == 0 && extra.is_empty()
    }
}
