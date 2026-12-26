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
fn distances(edges: &Graph) -> Vec<usize> {
    let mut distance = vec![usize::MAX; edges.len()];
    distance[0] = 0;
    let mut queue = VecDeque::from([0]);
    while let Some(i) = queue.pop_front() {
        for &j in &edges[i] {
            if distance[j] == usize::MAX {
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
        if distances(&graph).into_iter().max().unwrap_or(0) < minimum {
            graph[i].pop();
            graph[j].pop();
        }
    }
    Ok(graph)
}

/// Split a shortest route at a seeded stair, then attach side branches to
/// their nearest route room. Cross-floor shortcuts cannot bypass the stair.
fn floors(graph: &mut Graph, dist: &[usize], boss: usize, seed: u64) -> Result<Vec<bool>, Error> {
    let mut spine = vec![boss];
    let mut at = boss;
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
    kind: Kind,
    rng: &mut Stream,
    avoid: Option<&str>,
) -> Result<Object, Error> {
    let mut candidates: Vec<_> = f
        .objects
        .iter()
        .filter(|d| d.kind == kind && Some(d.id.as_str()) != avoid)
        .collect();
    let def = choose(&mut candidates, rng).ok_or(Error::InvalidDefinition)?;
    Ok(Object {
        id: def.id.clone(),
        ..Default::default()
    })
}
pub(super) fn populate(
    book: &Book,
    spec: &Offer,
    places: &[Place],
    map_seed: u64,
) -> Result<Vec<RoomPlan>, Error> {
    let n = places.len();
    let f = spec.definition(book).ok_or(Error::InvalidDefinition)?;
    let rules = &f.exploration;
    if n != usize::from(spec.size)
        || !(5..=22).contains(&n)
        || !(1..=20).contains(&spec.level)
        || spec.threat > 5
        || !f.names.contains(&spec.name)
        || book.tonics.is_empty()
        || !f.boss.is_empty() && !book.enemies.iter().any(|e| e.id == f.boss)
    {
        return Err(Error::InvalidDefinition);
    }
    let mut root = Stream::new(map_seed);
    let (mut topology, mut flavor, mut encounters, mut loot) =
        (root.fork(), root.fork(), root.fork(), root.fork());
    let followup = spec.quest.as_ref().is_some_and(|q| q.followup);
    let required = spec.quest.as_ref().is_some_and(|q| q.goal == Goal::Explore);
    let guardian = !f.boss.is_empty() && !followup && (required || encounters.index(3) == 0);
    let mut graph = connect(places, rules, &mut topology)?;
    let dist = distances(&graph);
    let boss = (1..n)
        .max_by_key(|&i| dist[i])
        .ok_or(Error::InvalidDefinition)?;
    let lower = if f.lower_floor {
        floors(&mut graph, &dist, boss, map_seed)?
    } else {
        vec![false; n]
    };
    let dist = distances(&graph);
    let mut rooms: Vec<RoomPlan> = Vec::with_capacity(n);
    let templates: Vec<_> = f
        .rooms
        .iter()
        .filter(|t| t.id != f.entry && t.id != f.lair)
        .collect();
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
        } else if i == boss && guardian && !f.lair.is_empty() {
            f.lair.clone()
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
            enemy: (i == boss && guardian).then(|| f.boss.clone()),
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
    // Reserve evidence sites before assigning optional barriers.
    let mut witness = None;
    if guardian && f.accord.is_some() {
        // Each floor is connected to the stair. The guardian is a furthest
        // vertex, so no shortest route to another site passes through it.
        let mut upper: Vec<_> = (1..n).filter(|&i| !lower[i]).collect();
        let mut below: Vec<_> = (1..n).filter(|&i| lower[i] && i != boss).collect();
        let writ = choose(&mut upper, &mut topology).unwrap_or(0);
        let altar = choose(&mut below, &mut topology).ok_or(Error::InvalidDefinition)?;
        rooms[writ].objects.push(Object {
            key: Some(rules.key.clone()),
            ..feature(f, Kind::BookPage, &mut flavor, None)?
        });
        rooms[altar]
            .objects
            .push(feature(f, Kind::Shrine, &mut flavor, None)?);
        witness = Some(altar);
    }
    if guardian && let Some(side) = &f.relief {
        let site = {
            let mut sites: Vec<_> = (0..n)
                .filter(|&i| !lower[i] && rooms[i].objects.is_empty())
                .collect();
            choose(&mut sites, &mut topology).unwrap_or(0)
        };
        let help = f
            .objects
            .iter()
            .find(|d| d.id == side.feature)
            .ok_or(Error::InvalidDefinition)?;
        rooms[site].objects.push(Object {
            id: help.id.clone(),
            ..Default::default()
        });
    }
    let mut leaves: Vec<_> = (1..n)
        .filter(|&i| {
            i != boss && rooms[i].objects.is_empty() && graph[i].len() == 1 && dist[i] >= 2
        })
        .collect();

    let mut optional = vec![];
    for (chance, barrier, kind) in [
        (rules.gate, Barrier::Locked, Kind::Gate),
        (rules.secret, Barrier::Hidden, Kind::Lever),
    ] {
        if followup || topology.index(100) >= usize::from(chance) {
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
        let mut door = feature(f, kind, &mut flavor, None)?;
        door.passage_to = Some(leaf);
        door.locked = kind == Kind::Gate;
        door.requires = door.locked.then_some(rules.key.clone());
        rooms[parent].objects.push(door);
        optional.push(leaf);
    }
    // Keep a reachable key on the open graph. A locked cache may share it.
    let mut open: Vec<_> = (1..n)
        .filter(|i| *i != boss && !optional.contains(i) && rooms[*i].objects.len() < 2)
        .collect();
    let locked = rooms.iter().any(|r| r.objects.iter().any(|o| o.locked));
    let mut key = witness.is_some();
    if !key
        && (locked || loot.index(2) == 0)
        && f.objects.iter().any(|d| d.kind == Kind::BookPage)
        && let Some(i) = choose(&mut open, &mut loot)
    {
        let mut book = feature(f, Kind::BookPage, &mut flavor, None)?;
        book.key = Some(rules.key.clone());
        rooms[i].objects.push(book);
        key = true;
    }
    if locked && !key {
        return Err(Error::InvalidDefinition);
    }
    let mut guards: Vec<_> = (1..n)
        .filter(|i| *i != boss && !optional.contains(i))
        .collect();
    if followup && guards.iter().any(|&i| dist[i] > 1) {
        guards.retain(|&i| dist[i] > 1);
    }
    // A quiet visit must not shift the draw used to locate a patrol
    // when applying a quest to an otherwise identical occupied map.
    let quiet = root.fork().index(6) == 0;
    // A contract offering patrol clearance needs a patrol to clear.
    let patrol = required && f.alternative == Some(Alternative::Patrol);
    let count = if quiet && !patrol {
        0
    } else {
        1 + usize::from(spec.threat) + (n - 5) / 8
    };
    for _ in 0..count {
        // Avoid converging on the entrance. Shelter and junctions attract occupants.
        let sites: Vec<_> = guards
            .iter()
            .enumerate()
            .flat_map(|(k, &i)| {
                let adjacent = graph[i].iter().any(|&j| rooms[j].enemy.is_some());
                let shelter = f
                    .rooms
                    .iter()
                    .any(|r| r.id == rooms[i].archetype && r.shelter);
                let weight = if adjacent || dist[i] == 1 {
                    1
                } else {
                    3 + usize::from(shelter) * 3 + usize::from(graph[i].len() > 2)
                };
                std::iter::repeat_n(k, weight)
            })
            .collect();
        if sites.is_empty() {
            break;
        }
        let i = guards.swap_remove(sites[encounters.index(sites.len())]);
        let id = Director::new(book).inhabitant(
            spec,
            f,
            &mut encounters,
            |id| {
                rooms
                    .iter()
                    .filter(|r| r.enemy.as_deref() == Some(id))
                    .count()
            },
            |id| {
                graph[i]
                    .iter()
                    .any(|&j| rooms[j].enemy.as_deref() == Some(id))
            },
        )?;
        rooms[i].enemy = Some(id);
    }
    let mut used = std::collections::BTreeSet::new();
    for (i, room) in rooms.iter_mut().enumerate().skip(1) {
        if (i == boss && guardian)
            || optional.contains(&i)
            || room.objects.len() >= 2
            || flavor.index(5) == 0
        {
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
                matches!(
                    d.kind,
                    Kind::Clue | Kind::Rubble | Kind::Chest | Kind::Shrine
                ) && !(witness.is_some() && d.kind == Kind::Shrine)
                    && f.relief.as_ref().is_none_or(|side| d.id != side.feature)
                    && !room.objects.iter().any(|o| o.id == d.id)
            })
            .flat_map(|d| {
                let weight = if used.contains(&d.id) {
                    1
                } else if template.features.contains(&d.id) {
                    12
                } else {
                    3
                };
                std::iter::repeat_n(d, weight)
            })
            .collect();
        if choices.is_empty() {
            continue;
        }
        let d = choices[flavor.index(choices.len())];
        used.insert(&d.id);
        let locked = d.kind == Kind::Chest && key && loot.index(2) == 0;
        room.objects.push(Object {
            id: d.id.clone(),
            locked,
            requires: locked.then_some(rules.key.clone()),
            ..Default::default()
        });
    }
    for &i in &optional {
        let chest = feature(
            f,
            if f.objects.iter().any(|d| d.kind == Kind::Chest) {
                Kind::Chest
            } else {
                Kind::Rubble
            },
            &mut flavor,
            None,
        )?;
        if loot.index(3) == 0 && f.objects.iter().filter(|d| d.kind == Kind::Chest).count() > 1 {
            rooms[i]
                .objects
                .push(feature(f, Kind::Chest, &mut flavor, Some(&chest.id))?)
        }
        rooms[i].objects.push(chest)
    }
    for (i, room) in rooms.iter_mut().enumerate() {
        if room.enemy.is_some() && dist[i] > 1 {
            room.gold = 1 + loot.index(5) as u16;
            if i == boss || loot.index(2) == 0 {
                room.tonic = Some(book.tonics[loot.index(book.tonics.len())].id.clone())
            }
        }
        let guarded = room.enemy.is_some();
        for obj in &mut room.objects {
            let def = f
                .objects
                .iter()
                .find(|d| d.id == obj.id)
                .ok_or(Error::InvalidDefinition)?;
            if matches!(def.kind, Kind::Chest | Kind::Rubble) {
                let [low, high] = rules.cache_gold;
                obj.reward = low + loot.index(usize::from(high - low + 1)) as u8;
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
    Director::new(book).place_sites(spec, &mut rooms, boss)?;
    Ok(rooms)
}
