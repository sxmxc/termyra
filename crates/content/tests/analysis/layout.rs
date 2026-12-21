use super::*;
use std::collections::{BTreeSet, VecDeque};

/// Open approaches without crossing the Keeper. Minimize patrols among shortest paths.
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
            let r = &d.rooms[j];
            if r.enemy.as_deref() == d.spec.boss(b) {
                continue;
            }
            let cost = (paths[i].0 + 1, paths[i].1 + usize::from(r.enemy.is_some()));
            if cost < paths[j] {
                paths[j] = cost;
                queue.push_back(j)
            }
        }
    }
    let mut subjects = vec![];
    let mut patrols = vec![];
    let mut history = vec![];
    let mut kinds = BTreeSet::new();
    let mut roles = BTreeSet::new();
    let budget = u16::from(b.director.budget[d.spec.threat() as usize]) * d.company_percent / 100;
    for (i, r) in d.rooms.iter().enumerate() {
        for s in r
            .objects
            .iter()
            .filter_map(|o| o.state.as_ref())
            .filter(|s| d.spec.contract().unwrap().targets.contains(&s.key))
        {
            assert_ne!(paths[i].0, usize::MAX);
            subjects.push(json!({"distance":paths[i].0,"exposure":paths[i].1,"restricted":s.source.is_some()||s.reference.is_some()}));
        }
        let Some(id) = &r.enemy else { continue };
        if Some(id.as_str()) == d.spec.boss(b) {
            continue;
        }
        let group = d.patrol(b, i, &history).unwrap();
        let mut ids = vec![];
        let mut spent = 0;
        let mut elite = false;
        for (enemy, level) in &group {
            kinds.insert(&enemy.id);
            roles.insert(format!("{:?}", enemy.role));
            ids.push(enemy.id.clone());
            elite |= enemy.rank == Rank::Elite;
            spent += enemy.cost(&b.director, *level, d.spec.level());
        }
        ids.sort();
        // A lone lead with no affordable escort has no alternative at these rolled levels.
        patrols.push(
            json!({"ids":ids,"budget":budget,"spent":spent,"elite":elite,"fixed":ids.len()==1}),
        );
        history.push(ids);
    }
    json!({"subjects":subjects,"patrols":patrols,"kinds":kinds.len(),"roles":roles.len()})
}
