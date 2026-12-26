use super::*;
use std::collections::{BTreeSet, VecDeque};

/// Open approaches to bound targets. Minimize patrols among shortest paths.
pub fn measure(d: &Expedition, b: &Book) -> Value {
    let mut paths = vec![(usize::MAX, usize::MAX); d.rooms.len()];
    paths[0] = (0, 0);
    let mut queue = VecDeque::from([0]);
    while let Some(i) = queue.pop_front() {
        for p in d
            .passages(i)
            .into_iter()
            .filter(|p| p.barrier == Barrier::Open)
        {
            let at = d.rooms[i].at.step(p.dir);
            let j = d.rooms.iter().position(|r| r.at == at).unwrap();
            if d.groups.iter().any(|g| g.location == j && g.guardian) {
                continue;
            }
            let cost = (
                paths[i].0 + 1,
                paths[i].1 + usize::from(d.enemy(j).is_some()),
            );
            if cost < paths[j] {
                paths[j] = cost;
                queue.push_back(j)
            }
        }
    }
    let mut subjects = vec![];
    let mut patrols = vec![];
    let mut kinds = BTreeSet::new();
    let mut roles = BTreeSet::new();
    let budget = u16::from(b.director.budget[d.spec.threat() as usize]) * d.company_percent / 100;
    for (i, r) in d.rooms.iter().enumerate() {
        for s in r
            .objects
            .iter()
            .filter_map(|o| o.state.as_ref())
            .filter(|s| {
                d.spec
                    .generated()
                    .and_then(|c| c.quest.as_ref())
                    .is_none_or(|q| q.conditions().any(|c| c.key() == Some(&s.key)))
            })
        {
            assert_ne!(paths[i].0, usize::MAX);
            subjects.push(json!({"distance":paths[i].0,"exposure":paths[i].1,"restricted":s.source.is_some()||s.support.is_some()}));
        }
        let Some(group) = d.groups.iter().find(|g| g.location == i && !g.guardian) else {
            continue;
        };
        let mut ids = vec![];
        let mut spent = 0;
        let mut elite = false;
        for member in group.roster() {
            let enemy = b.enemies.iter().find(|e| e.id == member.kind).unwrap();
            kinds.insert(&enemy.id);
            roles.insert(format!("{:?}", enemy.role));
            ids.push(enemy.id.clone());
            elite |= enemy.rank == Rank::Elite;
            spent += enemy.cost(&b.director, member.level, d.spec.level());
        }
        ids.sort();
        // A lone lead with no affordable escort has no alternative at these rolled levels.
        patrols.push(
            json!({"ids":ids,"budget":budget,"spent":spent,"elite":elite,"fixed":ids.len()==1}),
        );
    }
    json!({"subjects":subjects,"patrols":patrols,"kinds":kinds.len(),"roles":roles.len()})
}
