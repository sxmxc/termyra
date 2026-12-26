//! A group has one roster. It is lent to the tactical encounter on contact.
//! Its home is unique within the expedition and remains its reward identity.
use super::*;
use crate::encounter::Foe;
use std::collections::VecDeque;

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

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Attention {
    pub room: usize,
    pub remaining: u8,
    pub pursuing: bool,
}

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
#[derive(Clone, Copy, Debug, Default)]
struct Response {
    travel: Option<usize>,
    attention: Option<Attention>,
    opponent: Option<usize>,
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
    pub fn visible(&self, from: usize, to: usize) -> bool {
        from == to
            || self
                .paths
                .iter()
                .any(|p| p.other(from) == Some(to) && p.visible && p.open())
    }
    fn distances_from(&self, start: usize, sound: bool) -> Vec<usize> {
        let mut distance = vec![usize::MAX; self.rooms.len()];
        distance[start] = 0;
        let mut q = VecDeque::from([start]);
        while let Some(i) = q.pop_front() {
            for j in self
                .paths
                .iter()
                .filter(|p| p.open() && (!sound || p.audible))
                .filter_map(|p| p.other(i))
            {
                if distance[j] == usize::MAX {
                    distance[j] = distance[i] + 1;
                    q.push_back(j)
                }
            }
        }
        distance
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
    fn travel_exits<'a>(
        &'a self,
        g: &Group,
        p: &'a Population,
    ) -> impl Iterator<Item = usize> + Clone + 'a {
        let territory = self.distances_from(g.home, false);
        self.neighbors(g.location).into_iter().filter(move |&room| {
            room != 0
                && territory[room] <= usize::from(p.radius)
                && self
                    .encounter
                    .as_ref()
                    .is_none_or(|b| room != self.position && room != b.exit)
        })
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
        let toward = self.distances_from(a.room, false);
        self.travel_exits(g, p)
            .any(|x| toward[x] < toward[g.location])
    }
    fn respond(&self, i: usize, book: &Book, noise: u8, heard: usize, previous: usize) -> Response {
        let g = &self.groups[i];
        let Some(p) = g.population(self.spec.definition(book)) else {
            return Response::default();
        };
        let here = g.location;
        let sees = g.attitude == Attitude::Hostile && self.visible(here, self.position);
        let mobile = p.pursuit > 0 && p.radius > 0;
        let following =
            mobile && g.attention.is_some_and(|a| a.pursuing) && self.visible(here, previous);
        let hears = heard <= usize::from(noise.min(p.hearing)) && noise > 0 && p.investigate;
        if heard > 2 && g.attention.is_none() && !following && here == g.home {
            return Response::default();
        }
        // Nearby opponents take precedence. A cautious group reacts to its
        // greatest threat, while an aggressive group pursues the weakest.
        let level = self.spec.level();
        let rival = self
            .occupants()
            .filter(|(j, r)| *j != i && self.visible(here, r.location) && self.rivals(book, i, *j))
            .min_by_key(|(j, r)| {
                let strength = r.strength(book, level);
                (
                    r.location != here,
                    if p.cautious {
                        u32::MAX - strength
                    } else {
                        strength
                    },
                    *j,
                )
            });
        let mut next = Response::default();
        let exits = self.travel_exits(g, p);
        let dest = if let Some((j, r)) = rival {
            if p.cautious && 2 * r.strength(book, level) >= 3 * g.strength(book, level) {
                let away = self.distances_from(r.location, false);
                next.travel = exits
                    .clone()
                    .filter(|&x| {
                        away[x] > away[here]
                            && (!self.visible(here, x)
                                || x != self.position && self.enemy(x).is_none())
                    })
                    .max_by_key(|&x| away[x]);
                if next.travel.is_some() {
                    return next;
                }
            }
            if here == r.location {
                next.opponent = Some(j);
                return next;
            }
            r.location
        } else if sees || following || hears {
            let room = if sees || hears {
                self.position
            } else {
                previous
            };
            next.attention = Some(Attention {
                room,
                remaining: p.pursuit,
                pursuing: mobile && (sees || following),
            });
            // Detection is visible for one decision before a mobile group closes.
            if g.attention.is_none() || p.pursuit == 0 {
                return next;
            }
            room
        } else if let Some(a) = g.attention.filter(|a| a.remaining > 0 && a.room != here) {
            next.attention = Some(Attention {
                remaining: a.remaining - 1,
                ..a
            });
            a.room
        } else {
            g.home
        };
        if here != dest {
            let toward = self.distances_from(dest, false);
            next.travel = exits
                .filter(|&x| toward[x] < toward[here])
                .min_by_key(|&x| toward[x]);
        }
        next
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
        let hearing = self.distances_from(self.position, true);
        let mut decisions: Vec<_> = self
            .groups
            .iter()
            .enumerate()
            .map(|(i, g)| {
                if !g.present() || self.engaged == Some(i) {
                    Response::default()
                } else {
                    self.respond(i, book, noise, hearing[g.location], previous)
                }
            })
            .collect();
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
            | Command::Drink
            | Command::Inventory(InventoryAction::Drink(..) | InventoryAction::Collect(..)) => 0,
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
