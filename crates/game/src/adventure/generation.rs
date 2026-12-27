//! Release 3. Grow connected coordinates, choose passages, then assign
//! gameplay roles from shortest paths. Only optional leaves can be gated.
use super::*;
use layout::DIRECTIONS;
use std::collections::VecDeque;

fn choose<T>(pool: &mut Vec<T>, rng: &mut Stream) -> Option<T> {
    (!pool.is_empty()).then(|| pool.swap_remove(rng.index(pool.len())))
}

pub(super) fn grow(n: usize, rng: &mut Stream) -> Result<Vec<Place>, Error> {
    if !(5..=22).contains(&n) {
        return Err(Error::InvalidDefinition);
    }
    let length = (n / 2 + 1 + rng.index(3)).min(n - 1);
    let mut places = vec![Place(0, 0)];
    for i in 1..=length {
        let mut next: Vec<_> = DIRECTIONS
            .map(|d| places[i - 1].step(d))
            .into_iter()
            .filter(|p| !places.contains(p) && p.0.abs() <= 4 && p.1.abs() <= 4)
            .collect();
        if let Some(p) = choose(&mut next, rng) {
            places.push(p)
        } else {
            // A walk can curl back on itself. A folded corridor fits every
            // supported size and still receives the usual branches and loops.
            places = (0..=length as i16)
                .map(|j| Place(if j / 5 % 2 == 0 { j % 5 } else { 4 - j % 5 }, j / 5))
                .collect();
            break;
        }
    }
    while places.len() < n {
        let frontier: Vec<_> = places
            .iter()
            .flat_map(|p| DIRECTIONS.map(|d| p.step(d)))
            .filter(|p| !places.contains(p) && p.0.abs() <= 4 && p.1.abs() <= 4)
            .collect();
        places.push(
            *frontier
                .get(rng.index(frontier.len()))
                .ok_or(Error::InvalidDefinition)?,
        );
    }
    Ok(places)
}

type Graph = Vec<Vec<usize>>;
fn distances(edges: &Graph, blocked: Option<usize>) -> Vec<usize> {
    let mut distance = vec![usize::MAX; edges.len()];
    distance[0] = 0;
    let mut queue = VecDeque::from([0]);
    while let Some(i) = queue.pop_front() {
        for &j in &edges[i] {
            if distance[j] == usize::MAX && Some(j) != blocked {
                distance[j] = distance[i] + 1;
                queue.push_back(j)
            }
        }
    }
    distance
}

fn connect(places: &[Place], rules: &Environment, rng: &mut Stream) -> Result<Graph, Error> {
    if places.first() != Some(&Place(0, 0))
        || places.iter().enumerate().any(|(i, p)| {
            p.0.unsigned_abs() > 4 || p.1.unsigned_abs() > 4 || places[..i].contains(p)
        })
    {
        return Err(Error::InvalidDefinition);
    }
    let mut graph = vec![vec![]; places.len()];
    let mut shortcuts = vec![];
    for (i, p) in places.iter().enumerate().skip(1) {
        let mut near: Vec<_> = (0..i)
            .filter(|&j| DIRECTIONS.iter().any(|&d| p.step(d) == places[j]))
            .collect();
        let parent = near.pop().ok_or(Error::InvalidDefinition)?;
        graph[i].push(parent);
        graph[parent].push(i);
        shortcuts.extend(near.into_iter().map(|j| (i, j)));
    }
    let minimum = (places.len() / 2).max(3);
    for (i, j) in shortcuts {
        if rng.index(100) >= usize::from(rules.loops) {
            continue;
        }
        graph[i].push(j);
        graph[j].push(i);
        if distances(&graph, None).into_iter().max().unwrap_or(0) < minimum {
            graph[i].pop();
            graph[j].pop();
        }
    }
    Ok(graph)
}

/// Split a shortest route at a seeded stair, then attach side branches to
/// their nearest route room. Cross-floor shortcuts cannot bypass the stair.
fn floors(graph: &mut Graph, dist: &[usize], far: usize, seed: u64) -> Result<Vec<bool>, Error> {
    let mut spine = vec![far];
    let mut at = far;
    while at != 0 {
        at = *graph[at]
            .iter()
            .find(|&&j| dist[j] + 1 == dist[at])
            .ok_or(Error::InvalidDefinition)?;
        spine.push(at);
    }
    let mut rng = Stream::new(seed);
    let stair = if spine.len() >= 4 {
        1 + rng.index(spine.len() - 3)
    } else {
        0
    };
    let mut queue = VecDeque::new();
    let mut lower = vec![false; graph.len()];
    let mut seen = vec![false; graph.len()];
    for (n, &i) in spine.iter().enumerate() {
        queue.push_back(i);
        lower[i] = n <= stair;
        seen[i] = true;
    }
    while let Some(i) = queue.pop_front() {
        for &j in &graph[i] {
            if !seen[j] && dist[j] == dist[i] + 1 {
                seen[j] = true;
                lower[j] = lower[i];
                queue.push_back(j);
            }
        }
    }
    let ends = [spine[stair], spine[stair + 1]];
    for (i, links) in graph.iter_mut().enumerate() {
        links.retain(|&j| lower[i] == lower[j] || ends.contains(&i) && ends.contains(&j));
    }
    Ok(lower)
}

pub(super) fn feature(
    f: &Family,
    eligible: impl Fn(&FeatureDefinition) -> bool,
    rng: &mut Stream,
) -> Result<Object, Error> {
    let mut candidates: Vec<_> = f.objects.iter().filter(|d| eligible(d)).collect();
    let def = choose(&mut candidates, rng).ok_or(Error::InvalidDefinition)?;
    Ok(Object {
        id: def.id.clone(),
        ..Default::default()
    })
}

pub(super) fn place_key(f: &Family, rng: &mut Stream) -> Result<Object, Error> {
    if f.exploration.key.is_empty() {
        return Err(Error::InvalidDefinition);
    }
    let mut source = feature(f, |d| d.key_source, rng)?;
    source.key = Some(f.exploration.key.clone());
    Ok(source)
}

pub(super) fn populate(
    book: Region<'_>,
    spec: &Offer,
    places: &[Place],
    map_seed: u64,
) -> Result<Vec<RoomPlan>, Error> {
    let n = places.len();
    let f = book.family;
    let rules = &f.exploration;
    if n != usize::from(spec.size)
        || !(5..=22).contains(&n)
        || !(1..=20).contains(&spec.level)
        || spec.threat > 5
        || !f.names.contains(&spec.name)
        || rules.cache_gold[0] > rules.cache_gold[1]
    {
        return Err(Error::InvalidDefinition);
    }
    let mut root = Stream::new(map_seed);
    let (mut topology, mut flavor, mut encounters, mut loot) =
        (root.fork(), root.fork(), root.fork(), root.fork());
    let mut graph = connect(places, rules, &mut topology)?;
    let dist = distances(&graph, None);
    let far = (1..n)
        .max_by_key(|&i| dist[i])
        .ok_or(Error::InvalidDefinition)?;
    let lower = if f.lower_floor {
        floors(&mut graph, &dist, far, map_seed)?
    } else {
        vec![false; n]
    };
    let dist = distances(&graph, None);
    let mut rooms: Vec<RoomPlan> = Vec::with_capacity(n);
    let templates: Vec<_> = f.rooms.iter().filter(|t| t.id != f.entry).collect();
    let mut pool = templates.clone();
    for (i, &at) in places.iter().enumerate() {
        let links = graph[i]
            .iter()
            .map(|&j| {
                let dir = DIRECTIONS
                    .into_iter()
                    .find(|&d| at.step(d) == places[j])
                    .ok_or(Error::InvalidDefinition)?;
                Ok(Passage {
                    dir,
                    barrier: Barrier::Open,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let archetype = if i == 0 {
            f.entry.clone()
        } else {
            if pool.is_empty() {
                pool.clone_from(&templates)
            }
            // At a bag boundary prefer a template unlike any already placed neighbour.
            {
                let fresh = |id: &str| {
                    graph[i]
                        .iter()
                        .all(|&j| rooms.get(j).is_none_or(|r| r.archetype != id))
                };
                if !pool.iter().any(|t| fresh(&t.id)) {
                    pool.clone_from(&templates);
                }
                if pool.iter().any(|t| fresh(&t.id)) {
                    pool.retain(|t| fresh(&t.id));
                }
            }
            choose(&mut pool, &mut flavor)
                .ok_or(Error::InvalidDefinition)?
                .id
                .clone()
        };
        rooms.push(RoomPlan {
            enemy: None,
            links: Some(links),
            room: Room {
                lower: lower[i],
                at,

                archetype,
                clue: false,
                objects: vec![],

                gold: 0,
                tonic: None,
                visited: i == 0,
            },
        });
    }
    // Place linked features on open routes. No particular floor, feature kind
    // or reason for entry is required to use them.
    let parley = f
        .parley
        .as_ref()
        .filter(|rule| spec.inhabitants.contains(&rule.lead));
    if let Some(rule) = parley {
        let mut available: Vec<_> = (0..n).filter(|&i| i != far).collect();
        available.sort_by_key(|&i| dist[i]);
        let place = available.pop().ok_or(Error::InvalidDefinition)?;
        rooms[place].objects.push(Object {
            id: rule.place.clone(),
            ..Default::default()
        });
        for (id, _) in &rule.accepts {
            let def = f
                .objects
                .iter()
                .find(|d| &d.id == id)
                .ok_or(Error::InvalidDefinition)?;
            let room = choose(&mut available, &mut topology).ok_or(Error::InvalidDefinition)?;
            rooms[room].objects.push(Object {
                id: def.id.clone(),
                ..Default::default()
            });
        }
    }
    if let Some(side) = &f.relief
        && !rooms
            .iter()
            .flat_map(|r| &r.objects)
            .any(|o| o.id == side.feature)
    {
        let available: Vec<_> = (0..n)
            .filter(|&i| i != far && rooms[i].objects.is_empty())
            .collect();
        let i = topology.weighted(&available, |_| 1).copied().unwrap_or(0);
        rooms[i].objects.push(Object {
            id: side.feature.clone(),
            ..Default::default()
        });
    }
    let mut leaves: Vec<_> = (1..n)
        .filter(|&i| i != far && rooms[i].objects.is_empty() && graph[i].len() == 1 && dist[i] >= 2)
        .collect();

    let mut optional = vec![];
    for (chance, barrier) in [
        (rules.gate, Barrier::Locked),
        (rules.secret, Barrier::Hidden),
    ] {
        if topology.index(100) >= usize::from(chance) {
            continue;
        }
        let Some(leaf) = choose(&mut leaves, &mut topology) else {
            continue;
        };
        let parent = graph[leaf][0];
        if rooms[parent].objects.len() >= 2 {
            continue;
        }
        for (a, b) in [(leaf, parent), (parent, leaf)] {
            let at = places[a];
            let edge = rooms[a]
                .links
                .as_mut()
                .and_then(|ls| ls.iter_mut().find(|l| at.step(l.dir) == places[b]))
                .ok_or(Error::InvalidDefinition)?;
            edge.barrier = barrier;
        }
        let mut door = feature(f, |d| d.passage == Some(barrier), &mut flavor)?;
        door.passage_to = Some(leaf);
        door.locked = barrier == Barrier::Locked;
        door.requires = door.locked.then_some(rules.key.clone());
        rooms[parent].objects.push(door);
        optional.push(leaf);
    }
    let locks = !rules.key.is_empty() && f.objects.iter().any(|d| d.key_source);
    let mut guards: Vec<_> = (1..n).filter(|i| !optional.contains(i)).collect();
    // Place a potential negotiating party first. Its presence must not cut
    // off the meeting place or the evidence needed to reach an agreement.
    let mut leads: Vec<_> = spec.inhabitants.iter().collect();
    leads.sort_by_key(|id| !parley.is_some_and(|rule| rule.lead == **id));
    for id in leads {
        // Avoid converging on the entrance. Shelter and junctions attract occupants.
        let indices: Vec<_> = (0..guards.len()).collect();
        let Some(&slot) = encounters.weighted(&indices, |&slot| {
            let i = guards[slot];
            if let Some(rule) = parley.filter(|p| &p.lead == id) {
                let distances = distances(&graph, Some(i));
                if rooms.iter().enumerate().any(|(j, r)| {
                    distances[j] == usize::MAX
                        && r.objects
                            .iter()
                            .any(|o| rule.place == o.id || rule.action(&o.id).is_some())
                }) {
                    return 0;
                }
            }
            let adjacent = graph[i].iter().any(|&j| rooms[j].enemy.is_some());
            let shelter = f
                .rooms
                .iter()
                .any(|r| r.id == rooms[i].archetype && r.shelter);
            if adjacent || dist[i] == 1 {
                1
            } else {
                3 + usize::from(shelter) * 3 + usize::from(graph[i].len() > 2)
            }
        }) else {
            return Err(Error::InvalidDefinition);
        };
        let i = guards.swap_remove(slot);
        rooms[i].enemy = Some(id.clone());
    }
    let mut used = std::collections::BTreeSet::new();
    for (i, room) in rooms.iter_mut().enumerate().skip(1) {
        if optional.contains(&i) || room.objects.len() >= 2 || flavor.index(5) == 0 {
            continue;
        }
        let template = f
            .rooms
            .iter()
            .find(|r| r.id == room.archetype)
            .ok_or(Error::InvalidDefinition)?;
        let choices: Vec<_> = f
            .objects
            .iter()
            .filter(|d| {
                d.freestanding()
                    && !parley
                        .is_some_and(|rule| rule.place == d.id || rule.action(&d.id).is_some())
                    && f.relief.as_ref().is_none_or(|side| d.id != side.feature)
                    && !room.objects.iter().any(|o| o.id == d.id)
                    && (d.cache == Some(Verb::Open) || !used.contains(&d.id))
            })
            .collect();
        let Some(&d) = flavor.weighted(&choices, |d| {
            if used.contains(&d.id) {
                1
            } else if template.features.contains(&d.id) {
                12
            } else {
                3
            }
        }) else {
            continue;
        };
        used.insert(&d.id);
        let locked = d.cache == Some(Verb::Open) && locks && loot.index(4) == 0;
        room.objects.push(Object {
            id: d.id.clone(),
            locked,
            requires: locked.then_some(rules.key.clone()),
            ..Default::default()
        });
    }
    // Add exactly one matching source on a reachable route when a lock exists.
    if rooms.iter().any(|r| r.objects.iter().any(|o| o.locked)) {
        let source = place_key(f, &mut flavor)?;
        let mut open: Vec<_> = (1..n)
            .filter(|i| {
                *i != far
                    && !optional.contains(i)
                    && !rooms[*i].objects.iter().any(|o| o.id == source.id)
            })
            .collect();
        let i = choose(&mut open, &mut loot).unwrap_or(0);
        rooms[i].objects.push(source);
    }
    for &i in &optional {
        let mut caches: Vec<_> = f.objects.iter().filter(|d| d.cache.is_some()).collect();
        let count = if loot.index(3) == 0 { 2 } else { 1 };
        for _ in 0..count {
            if let Some(d) = choose(&mut caches, &mut flavor) {
                rooms[i].objects.push(Object {
                    id: d.id.clone(),
                    ..Default::default()
                });
            }
        }
    }
    // Stock all caches together, including those introduced by site access rules.
    book.place_sites(spec, &mut rooms, far)?;
    for (i, room) in rooms.iter_mut().enumerate() {
        if rules.stock_inhabited && room.enemy.is_some() && dist[i] > 1 {
            room.gold = 1 + loot.index(5) as u16;
            if !book.tonics.is_empty() && loot.index(2) == 0 {
                room.tonic = Some(book.tonics[loot.index(book.tonics.len())].id.clone())
            }
        }
        let guarded = room.enemy.is_some();
        for obj in &mut room.objects {
            if obj.state.is_some() {
                continue;
            }
            let def = f
                .objects
                .iter()
                .find(|d| d.id == obj.id)
                .ok_or(Error::InvalidDefinition)?;
            if def.gold {
                let [low, high] = rules.cache_gold;
                if low == 0 || low > high {
                    return Err(Error::InvalidDefinition);
                }
                obj.reward = low + loot.index(usize::from(high - low) + 1) as u8;
            }
            if def.cache.is_some() {
                // Short unguarded routes always involve a hazard or a check.
                if !rules.traps.is_empty()
                    && ((dist[i] <= 2 && !guarded)
                        || loot.index(100) < 40 + usize::from(spec.threat) * 10)
                {
                    obj.hazard = Some(rules.traps[loot.index(rules.traps.len())].id.clone())
                }
            }
        }
    }
    Ok(rooms)
}
