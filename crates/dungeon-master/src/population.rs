//! Sight, sound, pursuit, withdrawal and contact from a single snapshot.
//! Indices in decisions refer to the input slice. The host applies movement
//! and resolves simultaneous clashes with its own encounter rules.
use crate::space::Connection;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Attention {
    pub room: usize,
    pub remaining: u8,
    pub pursuing: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Response {
    pub travel: Option<usize>,
    pub attention: Option<Attention>,
    pub opponent: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
pub struct Behavior {
    pub hearing: u8,
    pub investigate: bool,
    pub pursuit: u8,
    pub radius: u8,
    pub cautious: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Occupant {
    pub home: usize,
    pub location: usize,
    pub hostile: bool,
    pub attention: Option<Attention>,
    pub strength: u32,
    pub active: bool,
    pub behavior: Option<Behavior>,
}

pub struct Snapshot<'a> {
    pub rooms: usize,
    pub paths: &'a [Connection],
    pub groups: &'a [Occupant],
    pub position: usize,
    pub excluded: &'a [usize],
    pub range: usize,
}
impl Snapshot<'_> {
    fn occupants(&self) -> impl Iterator<Item = (usize, &Occupant)> {
        self.groups.iter().enumerate().filter(|(_, o)| o.active)
    }
    pub fn responses(
        &self,
        previous: usize,
        noise: u8,
        rivals: impl Fn(usize, usize) -> bool,
    ) -> Option<Vec<Response>> {
        if self.position >= self.rooms
            || previous >= self.rooms
            || self
                .paths
                .iter()
                .any(|p| p.ends.iter().any(|&i| i >= self.rooms))
            || self.groups.iter().any(|g| {
                g.location >= self.rooms
                    || g.home >= self.rooms
                    || g.attention.is_some_and(|a| a.room >= self.rooms)
            })
        {
            return None;
        }
        let hearing = self.distances_from(self.position, true);
        Some(
            self.groups
                .iter()
                .enumerate()
                .map(|(i, g)| {
                    if g.active {
                        self.respond(i, &rivals, noise, hearing[g.location], previous)
                    } else {
                        Response::default()
                    }
                })
                .collect(),
        )
    }
    pub fn visible(&self, from: usize, to: usize) -> bool {
        from == to
            || self
                .paths
                .iter()
                .any(|p| p.other(from) == Some(to) && p.visible && p.open())
    }
    pub fn distances_from(&self, start: usize, sound: bool) -> Vec<usize> {
        let mut distance = vec![usize::MAX; self.rooms];
        if start >= self.rooms {
            return distance;
        }
        distance[start] = 0;
        let mut q = VecDeque::from([start]);
        while let Some(i) = q.pop_front() {
            for j in self
                .paths
                .iter()
                .filter(|p| p.open() && (!sound || p.audible))
                .filter_map(|p| p.other(i))
            {
                if j < self.rooms && distance[j] == usize::MAX {
                    distance[j] = distance[i] + 1;
                    q.push_back(j)
                }
            }
        }
        distance
    }
    /// One open step within the home radius, excluding protected locations.
    /// Shared by pursuit decisions and host previews.
    pub fn travel_exits(
        &self,
        home: usize,
        location: usize,
        radius: u8,
    ) -> impl Iterator<Item = usize> + Clone + '_ {
        let territory = self.distances_from(home, false);
        self.paths
            .iter()
            .filter(|p| p.open())
            .filter_map(move |p| p.other(location))
            .filter(move |room| {
                !self.excluded.contains(room)
                    && territory
                        .get(*room)
                        .is_some_and(|&d| d <= usize::from(radius))
            })
    }
    fn respond(
        &self,
        i: usize,
        rivals: &impl Fn(usize, usize) -> bool,
        noise: u8,
        heard: usize,
        previous: usize,
    ) -> Response {
        let g = &self.groups[i];
        let Some(p) = g.behavior.as_ref() else {
            return Response::default();
        };
        let here = g.location;
        let sees = g.hostile && self.visible(here, self.position);
        let mobile = p.pursuit > 0 && p.radius > 0;
        let following =
            mobile && g.attention.is_some_and(|a| a.pursuing) && self.visible(here, previous);
        let hears = heard <= usize::from(noise.min(p.hearing)) && noise > 0 && p.investigate;
        if heard > self.range
            && !sees
            && !hears
            && g.attention.is_none()
            && !following
            && here == g.home
        {
            return Response::default();
        }
        // Nearby opponents take precedence. A cautious group reacts to its
        // greatest threat, while an aggressive group pursues the weakest.

        let rival = self
            .occupants()
            .filter(|(j, r)| *j != i && self.visible(here, r.location) && rivals(i, *j))
            .min_by_key(|(j, r)| {
                let strength = r.strength;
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
        let exits = self.travel_exits(g.home, g.location, p.radius);
        let dest = if let Some((j, r)) = rival {
            if p.cautious && 2 * u64::from(r.strength) >= 3 * u64::from(g.strength) {
                let away = self.distances_from(r.location, false);
                next.travel = exits
                    .clone()
                    .filter(|&x| {
                        away[x] > away[here]
                            && (!self.visible(here, x)
                                || x != self.position
                                    && !self.occupants().any(|(_, o)| o.location == x))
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
}
