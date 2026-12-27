//! A group has one roster. It is lent to the tactical encounter on contact.
//! Its home is unique within the expedition and remains its reward identity.
use super::*;
use crate::encounter::Foe;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Attitude {
    Friendly,
    Neutral,
    Hostile,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Population {
    pub id: String,
    pub leads: Vec<String>,
    pub hostile_to: Vec<String>,
    pub disposition: Attitude,
    pub hearing: u8,
    pub investigate: bool,
    pub pursuit: u8,
    pub radius: u8,
    pub cautious: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum GroupResolution {
    Present,
    Victory,
    Defeated,
    Peace,
}

pub use dungeon_master::population::Attention;
use dungeon_master::population::{Behavior, Occupant, Snapshot};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Group {
    pub home: usize,
    pub location: usize,
    pub lead: String,
    pub population: Option<String>,
    pub attitude: Attitude,
    pub attention: Option<Attention>,
    pub members: Vec<Foe>,
    pub suspended: Option<Box<Encounter>>,
    pub resolution: GroupResolution,
}
impl Group {
    pub fn present(&self) -> bool {
        self.resolution == GroupResolution::Present
    }
    pub fn roster(&self) -> &[Foe] {
        self.suspended.as_ref().map_or(&self.members, |b| &b.foes)
    }
    fn roster_mut(&mut self) -> &mut [Foe] {
        self.suspended
            .as_mut()
            .map_or(&mut self.members, |b| &mut b.foes)
    }
    fn strength(&self, book: &Book, level: u8) -> u32 {
        self.roster()
            .iter()
            .filter(|f| f.hp > 0)
            .filter_map(|f| {
                let e = book.enemies.iter().find(|e| e.id == f.kind)?;
                Some(
                    u32::from(e.cost(&book.director, f.level, level)) * 100 * f.hp as u32
                        / f.maximum.max(1) as u32,
                )
            })
            .sum()
    }
    fn population<'a>(&self, family: Option<&'a Family>) -> Option<&'a Population> {
        let id = self.population.as_deref()?;
        family?.populations.iter().find(|p| p.id == id)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Activity {
    Heard(Direction),
    Escaped(usize),
    Moved {
        group: usize,
        from: usize,
        to: usize,
    },
    Fighting(usize, usize),
    Spotted(usize),
    NoMovement,
    Alert(usize),
}
impl Expedition {
    pub fn enemy(&self, room: usize) -> Option<&str> {
        self.groups
            .iter()
            .enumerate()
            .filter(|(_, g)| g.location == room)
            .find_map(|(i, _)| self.survivor(i))
    }
    /// The living representative can change. The original lead still
    /// identifies the group's population, challenge and treasure.
    pub fn survivor(&self, index: usize) -> Option<&str> {
        self.groups.get(index).filter(|g| g.present())?;
        self.group_roster(index)
            .iter()
            .find(|foe| foe.hp > 0)
            .map(|foe| foe.kind.as_str())
    }
    pub(super) fn group_roster(&self, index: usize) -> &[Foe] {
        if self.engaged == Some(index) {
            self.encounter.as_ref().map_or(&[], |b| &b.foes)
        } else {
            self.groups[index].roster()
        }
    }
    pub fn secured(&self, index: usize) -> bool {
        self.groups.iter().filter(|g| g.home == index).all(|g| {
            matches!(
                g.resolution,
                GroupResolution::Victory | GroupResolution::Peace
            )
        })
    }
    pub fn place_group(&mut self, book: &Book, index: usize, lead: &str) -> Result<(), Error> {
        self.form_group(book.forces(), self.spec.definition(book), index, lead)
    }

    pub(super) fn form_group(
        &mut self,
        forces: Forces<'_>,
        family: Option<&Family>,
        index: usize,
        lead: &str,
    ) -> Result<(), Error> {
        if index >= self.rooms.len() || self.encounter.is_some() {
            return Err(Error::Unavailable);
        }
        let e = forces
            .enemies
            .iter()
            .find(|e| e.id == lead)
            .ok_or(Error::InvalidDefinition)?;
        // Formations are chosen once. Earlier groups already contain the
        // draw history needed to discourage matching escorts.
        let previous: Vec<_> = self
            .groups
            .iter()
            .map(|g| {
                let mut ids: Vec<_> = g.roster().iter().map(|f| f.kind.clone()).collect();
                ids.sort();
                ids
            })
            .collect();
        let roster = Encounter::form(
            index.try_into().map_err(|_| Error::Limit)?,
            e,
            self.challenge(),
            forces,
            &previous,
        )?;
        let pop = family
            .filter(|_| self.spec.generated().is_some())
            .and_then(|f| {
                f.populations
                    .iter()
                    .find(|p| p.leads.iter().any(|l| l == lead))
            });
        self.groups
            .retain(|g| g.location != index && g.home != index);
        self.groups.push(Group {
            home: index,
            location: index,
            lead: lead.into(),
            population: pop.map(|p| p.id.clone()),
            attitude: pop.map_or(Attitude::Hostile, |p| p.disposition),
            attention: None,
            members: roster,
            suspended: None,
            resolution: GroupResolution::Present,
        });
        Ok(())
    }
    fn surroundings(&self) -> Snapshot<'_> {
        Snapshot {
            rooms: self.rooms.len(),
            paths: &self.paths,
            position: self.position,
            groups: &[],
            excluded: &[],
            range: 2,
        }
    }
    pub fn visible(&self, from: usize, to: usize) -> bool {
        self.surroundings().visible(from, to)
    }
    fn rivals(&self, book: &Book, a: usize, z: usize) -> bool {
        let family = self.spec.definition(book);
        let hostile = |i: usize, j: usize| {
            self.groups[i].population(family).is_some_and(|p| {
                self.groups[j]
                    .population
                    .as_ref()
                    .is_some_and(|k| p.hostile_to.contains(k))
            })
        };
        hostile(a, z) || hostile(z, a)
    }
    fn occupants(&self) -> impl Iterator<Item = (usize, &Group)> {
        self.groups
            .iter()
            .enumerate()
            .filter(|(i, g)| g.present() && self.engaged != Some(*i))
    }
    pub fn distracted(&self, book: &Book, i: usize) -> bool {
        self.occupants().any(|(j, g)| {
            i != j && self.groups[i].location == g.location && self.rivals(book, i, j)
        })
    }
    pub fn opponent(&self, book: &Book) -> Option<usize> {
        self.occupants()
            .find(|(i, g)| {
                g.location == self.position
                    && g.attitude == Attitude::Hostile
                    && !self.distracted(book, *i)
            })
            .map(|(i, _)| i)
    }
    fn protected_rooms(&self) -> Vec<usize> {
        let mut rooms = vec![0];
        if let Some(b) = &self.encounter {
            rooms.extend([self.position, b.exit]);
        }
        rooms
    }
    /// Saved attention records what a group detected. Even a pursuing
    /// group can be held at the edge of its territory or a protected room.
    pub fn can_close(&self, book: &Book, g: &Group) -> bool {
        let (Some(a), Some(p)) = (g.attention, g.population(self.spec.definition(book))) else {
            return false;
        };
        if p.pursuit == 0 || p.radius == 0 || a.room == g.location {
            return false;
        }
        let snapshot = Snapshot {
            excluded: &self.protected_rooms(),
            ..self.surroundings()
        };
        let toward = snapshot.distances_from(a.room, false);
        snapshot
            .travel_exits(g.home, g.location, p.radius)
            .any(|x| toward[x] < toward[g.location])
    }
    /// Decisions read one snapshot. A movement cannot trigger another movement.
    pub(super) fn react(
        &mut self,
        book: &Book,
        noise: u8,
        previous: usize,
        reveal: bool,
    ) -> Result<(), Error> {
        if self.spec.generated().is_none() {
            return Ok(());
        }
        let family = self.spec.definition(book);
        let groups: Vec<_> = self
            .groups
            .iter()
            .enumerate()
            .map(|(i, g)| Occupant {
                home: g.home,
                location: g.location,
                hostile: g.attitude == Attitude::Hostile,
                active: g.present() && self.engaged != Some(i),
                attention: g.attention,
                strength: g.strength(book, self.spec.level()),
                behavior: g.population(family).map(|p| Behavior {
                    hearing: p.hearing,
                    investigate: p.investigate,
                    pursuit: p.pursuit,
                    radius: p.radius,
                    cautious: p.cautious,
                }),
            })
            .collect();
        let snapshot = Snapshot {
            groups: &groups,
            excluded: &self.protected_rooms(),
            ..self.surroundings()
        };
        let hearing = snapshot.distances_from(self.position, true);
        let mut decisions = snapshot
            .responses(previous, noise, |i, j| self.rivals(book, i, j))
            .ok_or(Error::InvalidDefinition)?;
        let mut used = vec![false; decisions.len()];
        for i in 0..decisions.len() {
            if used[i] {
                continue;
            }
            let Some(j) = decisions[i].opponent else {
                continue;
            };
            if used[j] || decisions[j].travel.is_some() || hearing[self.groups[i].location] > 2 {
                continue;
            }
            used[i] = true;
            used[j] = true;
            let (left, right) = self.groups.split_at_mut(i.max(j));
            let (a, z) = (&mut left[i.min(j)], &mut right[0]);
            Encounter::exchange(a.roster_mut(), z.roster_mut(), book, &mut self.reactions)?;
            for g in [a, z] {
                if let Some(b) = &mut g.suspended {
                    b.after_clash()
                }
                if !g.roster().iter().any(|f| f.hp > 0) {
                    g.resolution = GroupResolution::Defeated;
                    g.suspended = None;
                    g.members.clear()
                }
            }
            let room = self.groups[i].location;
            if self.visible(self.position, room) {
                self.activity.push(Activity::Fighting(i, j))
            } else {
                self.hear_from(room, &hearing)
            }
        }
        for i in 0..decisions.len() {
            if used[i] || !self.groups[i].present() || self.engaged == Some(i) {
                continue;
            }
            let from = self.groups[i].location;
            let prev = self.groups[i].attention;
            self.groups[i].attention = decisions[i].attention;
            if let Some(to) = decisions[i].travel {
                // Hold the defended end when hostile groups approach head on.
                if let Some((j, _)) = self.occupants().find(|(j, g)| {
                    g.location == to
                        && decisions[*j].travel == Some(from)
                        && self.rivals(book, i, *j)
                }) {
                    decisions[j].travel = None;
                }
                if self
                    .occupants()
                    .any(|(j, g)| g.location == to && !self.rivals(book, i, j))
                {
                    continue;
                }
                self.groups[i].location = to;
                if self.visible(self.position, from) || self.visible(self.position, to) {
                    self.activity.push(Activity::Moved { group: i, from, to })
                } else if hearing[to] <= 1 {
                    self.hear_from(to, &hearing)
                }
            } else if prev.is_none()
                && decisions[i].attention.is_some()
                && self.visible(self.position, from)
            {
                self.activity.push(Activity::Alert(i));
            }
        }
        if reveal {
            let before = self.activity.len();
            for (i, g) in self.groups.iter().enumerate() {
                if g.present() && self.neighbors(self.position).contains(&g.location) {
                    self.activity.push(Activity::Spotted(i))
                }
            }
            if self.activity.len() == before {
                self.activity.push(Activity::NoMovement);
            }
        }
        Ok(())
    }
    fn hear_from(&mut self, room: usize, distance: &[usize]) {
        if let Some(p) = self.passages(self.position).into_iter().find(|p| {
            self.rooms
                .iter()
                .position(|r| r.at == self.rooms[self.position].at.step(p.dir))
                .is_some_and(|j| {
                    distance[j] == 1 && (room == j || self.neighbors(j).contains(&room))
                })
        }) {
            self.activity.push(Activity::Heard(p.dir))
        }
    }
}

impl Game {
    /// Sight follows open passages and the current authored approach.
    pub fn can_observe(&self, book: &Book, target: usize) -> bool {
        let Context::Dungeon(run) = &self.context else {
            return false;
        };
        run.rooms.get(target).is_some_and(|room| {
            run.position == target
                || run.visible(run.position, target) && self.accessible(book, room.at)
        })
    }

    pub(super) fn field_response(
        &mut self,
        old: &Game,
        book: &Book,
        command: &Command,
        event: &Event,
        events: &mut Vec<Event>,
    ) -> Result<(), Error> {
        let (Context::Dungeon(before), Context::Dungeon(run)) = (&old.context, &mut self.context)
        else {
            return Ok(());
        };
        if self.hero.hp <= 0 && run.encounter.is_none() {
            return Ok(());
        }
        if let Some(b) = &before.encounter {
            if run
                .encounter
                .as_ref()
                .is_some_and(|now| now.round > b.round)
            {
                run.react(book, 2, before.position, false)?;
            } else if run.encounter.is_none()
                && let Some(i) = before.engaged
                && run.groups[i].suspended.is_some()
            {
                run.activity.push(Activity::Escaped(i));
            }
            return Ok(());
        }
        let mut reveal = false;
        let mut signal = false;
        let noise = match command {
            Command::Walk(_) => 1,
            Command::Engage(_) => 0,
            Command::Interact(slot, v) => {
                let obj = run.rooms[run.position].objects.get(usize::from(*slot));
                if matches!(v, Verb::Help | Verb::Calm)
                    && let Some(obj) = obj
                {
                    reveal = obj.state.as_ref().is_some_and(|s| s.helped == Some(true))
                        && book.entity(&obj.id).is_some_and(|d| d.reveals_on_help);
                }
                let def = obj.and_then(|o| {
                    run.spec
                        .definition(book)?
                        .objects
                        .iter()
                        .find(|d| d.id == o.id)
                });
                if let Some(d) = def.filter(|d| {
                    d.technique.as_ref().is_some_and(|t| t.verb == *v)
                        && matches!(event,Event::Interaction(out) if out.discovery)
                }) {
                    reveal |= d.reveal;
                    signal = d.noise > 0;
                    d.noise
                } else if matches!(v, Verb::Force | Verb::Threaten)
                    || matches!(event,Event::Interaction(o) if o.trap_save.is_some())
                {
                    2
                } else {
                    0
                }
            }
            Command::Wait
            | Command::Parley
            | Command::Take
            | Command::TakeGold
            | Command::Inventory(InventoryAction::Use(..) | InventoryAction::Collect(..)) => 0,
            _ => return Ok(()),
        };
        let target = if let Command::Engage(i) = command {
            Some(*i)
        } else {
            run.opponent(book)
        };
        if let Some(i) = target {
            let exit = if before.position != run.position {
                before.position
            } else {
                run.neighbors(run.position)
                    .into_iter()
                    .filter(|&n| run.rooms[n].visited)
                    .min_by_key(|&n| run.enemy(n).is_some())
                    .unwrap_or(run.position)
            };
            let challenge = run.challenge();
            let pressure = run.pressure(Director::new(book).alert_room());
            let group = &mut run.groups[i];
            let room = run.position as u8;
            let b = if let Some(mut b) = group.suspended.take() {
                b.room = room;
                b.exit = exit;
                let previous = std::mem::take(&mut b.log);
                b.advance(&mut self.hero, book, &mut run.combat, self.company.as_mut())?;
                if b.living().next().is_some() {
                    b.restore_log(previous);
                }
                b
            } else {
                let initiative = self.hero.origin.initiative();
                Box::new(Encounter::begin_formed(
                    room,
                    exit,
                    std::mem::take(&mut group.members),
                    challenge,
                    &mut self.hero,
                    book,
                    &mut run.combat,
                    self.company.as_mut(),
                    (pressure, initiative),
                )?)
            };
            run.engaged = Some(i);
            self.story.conversation = None;
            // Enemy turns can consume a counter before the next decision.
            if b.living().next().is_none() && !b.wiped() {
                run.react(book, noise, before.position, reveal)?;
                events.insert(0, self.victory(book, b)?);
                return Ok(());
            }
            run.encounter = Some(b);
        }
        run.react(book, noise, before.position, reveal)?;
        // A signal can be heard beyond the company's sight. Report only
        // what the company perceived, even when someone reacted farther away.
        if signal && run.activity.is_empty() {
            run.activity.push(Activity::NoMovement);
        }
        Ok(())
    }
}
