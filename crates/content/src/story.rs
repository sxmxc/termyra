//! Stories may be divided by scene or by character. References are resolved
//! only after every source has been collected and sorted.
use super::*;
use engine::adventure::{Book, story::*};

pub(super) fn load_stories(root: &Path) -> Result<Stories, String> {
    let dir = root.join("stories");
    let mut all = Stories::default();
    if !dir.try_exists().map_err(|e| e.to_string())? {
        return Ok(all);
    }
    let files = entries(&dir)?;
    if files.len() > 128 {
        return Err("play/stories: at most 128 files".into());
    }
    for file in files {
        if file.extension().is_none_or(|s| s != "json") {
            return Err(format!("{}: expected JSON", file.display()));
        }
        let s: Stories = read(&file)?;
        all.adventures.extend(s.adventures);
        all.people.extend(s.people);
        all.nodes.extend(s.nodes);
        all.campaigns.extend(s.campaigns);
        all.quests.extend(s.quests);
        all.discoveries.extend(s.discoveries);
        all.decisions.extend(s.decisions);
    }
    macro_rules! order {
        ($rows:expr,$limit:expr) => {{
            $rows.sort_by_key(|r| r.id);
            unique($rows.iter().map(|r| r.id), $limit).map_err(|id| {
                format!(
                    "play/stories {}: duplicate, zero or excessive ID {id}",
                    stringify!($rows)
                )
            })?;
        }};
    }
    order!(all.adventures, 32);
    for a in &mut all.adventures {
        a.rooms.sort_by(|x, y| x.id.cmp(&y.id));
        for link in &mut a.connections {
            link.sort();
        }
        a.connections.sort();
    }
    order!(all.people, 32);
    order!(all.nodes, 2048);
    order!(all.campaigns, 16);
    order!(all.quests, 64);
    order!(all.discoveries, 64);
    all.decisions.sort_unstable();
    unique(all.decisions.iter().copied(), 512)
        .map_err(|id| format!("play/stories: invalid decision {id}"))?;
    Ok(all)
}
fn unique(ids: impl Iterator<Item = u32>, limit: usize) -> Result<(), u32> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if id == 0 || !seen.insert(id) || seen.len() > limit {
            return Err(id);
        }
    }
    Ok(())
}
fn text(t: &str, n: usize) -> bool {
    !t.is_empty() && t.len() <= n && t.trim() == t && !t.chars().any(char::is_control)
}
// Single-valued identities and mutually exclusive quest states cannot
// satisfy two conflicting mandatory facts at once.
fn conflicts(a: &Fact, b: &Fact) -> bool {
    use Fact::*;
    match (a, b) {
        (Tavern(x), Tavern(y)) => x != y,
        (Tavern(true), Adventure(_)) | (Adventure(_), Tavern(true)) => true,
        (Adventure(x), Adventure(y)) => x != y,
        (Class(x), Class(y))
        | (Race(x), Race(y))
        | (Background(x), Background(y))
        | (Path(x), Path(y)) => x != y,
        (Active(x), Outcome(y, _)) | (Outcome(y, _), Active(x)) => x == y,
        (Outcome(x, left), Outcome(y, right)) => x == y && left != right,
        _ => false,
    }
}

// Reject closed prerequisite cycles. Treat independent facts as possible,
// including the non-quest alternatives of an any clause.
fn quest_dependencies(s: &Stories) -> Result<(), String> {
    let mut reachable = BTreeSet::new();
    loop {
        let before = reachable.len();
        for q in &s.quests {
            let possible = |f: &Fact| match f {
                Fact::Active(id) | Fact::Outcome(id, _) => reachable.contains(id),
                _ => true,
            };
            let eligible = |w: &Requirements| {
                w.all.iter().all(possible) && (w.any.is_empty() || w.any.iter().any(possible))
            };
            if eligible(&q.when)
                && s.campaigns
                    .iter()
                    .any(|c| c.id == q.campaign && eligible(&c.when))
            {
                reachable.insert(q.id);
            }
        }
        if before == reachable.len() {
            break;
        }
    }
    if let Some(q) = s.quests.iter().find(|q| !reachable.contains(&q.id)) {
        return Err(format!("quest {} has cyclic prerequisites", q.id));
    }
    Ok(())
}

pub(super) fn validate(b: &Book, d: &Definitions) -> Result<(), String> {
    let s = &b.stories;
    let quest = |id: u32| s.quests.iter().find(|q| q.id == id);
    let outcome = |id: u32, n: u32| quest(id).is_some_and(|q| q.outcomes.iter().any(|v| v.id == n));
    let discovery = |id: &u32| s.discoveries.iter().any(|x| x.id == *id);
    let person = |id: u32| s.people.iter().find(|p| p.id == id);
    let placed = |p: &Person| {
        p.entity.is_some()
            || s.adventures
                .iter()
                .flat_map(|a| &a.rooms)
                .any(|r| r.people.contains(&p.id))
    };
    let skill = |k: &String| d.skills.iter().any(|v| v.id == *k);
    let fact = |f: &Fact| match f {
        Fact::Tavern(_) => true,
        Fact::Possession(id) => s
            .adventures
            .iter()
            .flat_map(|a| &a.rooms)
            .any(|r| r.unique == Some(*id)),
        Fact::Visited(k) | Fact::Cleared(k) => s
            .adventures
            .iter()
            .flat_map(|a| &a.rooms)
            .any(|r| r.id == *k),
        Fact::Examined(k) => b.entity(k).is_some(),
        Fact::Read(k) => b.entity(k).is_some_and(|d| d.reading.is_some()),
        Fact::Disabled(k) => b.entity(k).is_some_and(|d| d.disarm.is_some()),
        Fact::Moved(k) => b.entity(k).is_some_and(|d| d.shift.is_some()),
        Fact::Adventure(id) | Fact::Completed(id) => s.adventures.iter().any(|v| v.id == *id),
        Fact::Met(id) => person(*id).is_some(),
        Fact::Discovered(id) => discovery(id),
        Fact::Decided(id) => s.decisions.contains(id),
        Fact::Active(id) => quest(*id).is_some(),
        Fact::Outcome(id, n) => outcome(*id, *n),
        Fact::Class(k) | Fact::CompanionClass(k) => d.classes.iter().any(|v| v.id == *k),
        Fact::Race(k) => d.races.iter().any(|v| v.id == *k),
        Fact::Trait(k) => d.traits.iter().any(|v| v.id == *k),
        Fact::Background(k) => d.backgrounds.iter().any(|v| v.id == *k),
        Fact::Path(k) => d.specializations.iter().any(|v| v.id == *k),
        Fact::Level(n) => (1..=20).contains(n),
        Fact::Item(k) => b.good(k).is_ok(),
        Fact::Trained(k) => skill(k),
    };
    let ok = |w: &Requirements| {
        w.all.len() + w.any.len() + w.none.len() <= 24
            && w.all.iter().chain(&w.any).chain(&w.none).all(fact)
            && w.all
                .iter()
                .all(|f| !w.none.contains(f) && !w.all.iter().any(|other| conflicts(f, other)))
            && (w.any.is_empty()
                || w.any
                    .iter()
                    .any(|f| !w.none.contains(f) && !w.all.iter().any(|other| conflicts(f, other))))
    };
    let mut possessions = BTreeSet::new();
    for a in &s.adventures {
        if !ok(&a.when)
            || !ok(&a.requires)
            || a.requires.all.contains(&Fact::Completed(a.id))
            || a.requires.all.contains(&Fact::Tavern(true))
            || a.requires
                .all
                .iter()
                .chain(&a.requires.any)
                .chain(&a.requires.none)
                .any(|f| match f {
                    Fact::Visited(k) | Fact::Cleared(k) => !a.rooms.iter().any(|r| r.id == *k),
                    Fact::Examined(k) | Fact::Read(k) | Fact::Disabled(k) | Fact::Moved(k) => {
                        !a.rooms.iter().any(|r| r.entities.contains(k))
                    }
                    Fact::Adventure(id) => *id != a.id,
                    _ => false,
                })
            || a.rooms.iter().any(|r| {
                r.unique.is_some_and(|id| {
                    id == 0
                        || !possessions.insert(id)
                        || r.item
                            .as_ref()
                            .is_none_or(|k| b.tonics.iter().any(|t| t.id == *k))
                })
            })
            || a.when.all.contains(&Fact::Completed(a.id))
            || !text(&a.name, 60)
            || !text(&a.description, 160)
            || !text(&a.objective, 120)
            || !(1..=20).contains(&a.level)
            || a.threat > 5
            || !a
                .completed
                .iter()
                .chain(&a.returned)
                .all(|id| s.decisions.contains(id))
            || !a.rooms.iter().all(|r| {
                r.recovered
                    .as_ref()
                    .is_none_or(|n| r.unique.is_some() && discovery(n))
                    && valid_key(&r.id)
                    && text(&r.name, 48)
                    && text(&r.description, 90)
                    && r.discovery
                        .as_ref()
                        .is_none_or(|n| r.at != engine::adventure::Place(0, 0) && discovery(n))
            })
            || a.rooms.iter().any(|r| {
                r.people.iter().any(|id| person(*id).is_none())
                    || unique(r.people.iter().copied(), 12).is_err()
            })
            || a.construct(b).is_err()
        {
            return Err(format!("invalid adventure {} or disconnected layout", a.id));
        }
    }
    for c in &s.campaigns {
        if !text(&c.title, 60)
            || !ok(&c.when)
            || c.chapters.is_empty()
            || unique(c.chapters.iter().map(|x| x.id), 32).is_err()
            || !c.chapters.iter().all(|x| text(&x.title, 60))
        {
            return Err(format!("invalid campaign {}", c.id));
        }
    }
    for q in &s.quests {
        if !text(&q.title, 80)
            || !ok(&q.when)
            || q.when
                .all
                .iter()
                .any(|f| matches!(f,Fact::Active(id)|Fact::Outcome(id,_) if *id==q.id))
            || !s
                .campaigns
                .iter()
                .any(|c| c.id == q.campaign && c.chapters.iter().any(|a| a.id == q.chapter))
            || q.outcomes.is_empty()
            || unique(q.outcomes.iter().map(|o| o.id), 16).is_err()
            || !q.outcomes.iter().all(|o| text(&o.text, 100))
        {
            return Err(format!("invalid quest {}", q.id));
        }
    }
    quest_dependencies(s)?;
    for x in &s.discoveries {
        if !text(&x.text, 100) {
            return Err(format!("invalid discovery {}", x.id));
        }
    }
    let destination = |id: u32, owner: u32| s.nodes.iter().any(|n| n.id == id && n.person == owner);
    let mut ids = BTreeSet::new();
    let mut choices = |p: &Person, rows: &[Response]| -> Result<(), String> {
        if rows.len() > 12 {
            return Err(format!("too many choices for {}", p.id));
        }
        for r in rows {
            let mut updates = BTreeSet::new();
            let home = p.tavern
                && (!placed(p) || r.when.all.contains(&Fact::Tavern(true)))
                && !r.when.all.contains(&Fact::Tavern(false))
                && !r.when.none.contains(&Fact::Tavern(true));
            if r.id == 0
                || !ids.insert(r.id)
                || !text(&r.label, 120)
                || !ok(&r.when)
                || match (r.service, r.next) {
                    (Some(_), None) => !home || r.check.is_some() || !r.effects.is_empty(),
                    (None, Some(id)) => !destination(id, p.id),
                    _ => true,
                }
                || r.check.as_ref().is_some_and(|c| {
                    !skill(&c.skill)
                        || !(1..=30).contains(&c.dc)
                        || Some(c.failure) == r.next
                        || !destination(c.failure, p.id)
                })
                || r.effects.len() > 8
                || !r.effects.iter().all(|e| match e {
                    Effect::Accept(id) => quest(*id).is_some() && updates.insert(*id),
                    Effect::Finish(id, n) => {
                        outcome(*id, *n)
                            && updates.insert(*id)
                            && !r.when.none.contains(&Fact::Active(*id))
                            && !r
                                .when
                                .all
                                .iter()
                                .any(|f| matches!(f,Fact::Outcome(q,_) if q==id))
                    }
                    Effect::Discover(id) => discovery(id),
                    Effect::Decide(id) => s.decisions.contains(id),
                    Effect::Deliver(id) => {
                        home && s.adventures.iter().any(|a| {
                            a.rooms.iter().any(|c| c.unique == Some(*id))
                                && r.when.all.contains(&Fact::Completed(a.id))
                        })
                    }
                    Effect::Take(k) | Effect::Give(k) => {
                        home && b.good(k).is_ok() && !b.tonics.iter().any(|t| t.id == *k)
                    }
                    Effect::Gold(n) | Effect::Xp(n) => home && *n > 0,
                })
            {
                return Err(format!("invalid response {} for person {}", r.id, p.id));
            }
        }
        Ok(())
    };
    let mut linked = BTreeSet::new();
    for p in &s.people {
        if !ok(&p.when)
            || p.entity.as_ref().is_some_and(|id| !linked.insert(id))
            || !text(&p.name, 48)
            || !text(&p.description, 160)
            || p.title.as_ref().is_some_and(|v| !text(v, 48))
            || p.introduction.as_ref().is_some_and(|v| !text(v, 48))
            || !p.tavern && !placed(p)
            || p.entity
                .as_ref()
                .is_some_and(|k| !b.entities.iter().any(|e| e.id == *k))
            || !(1..=16).contains(&p.greetings.len())
            || !p.greetings.iter().enumerate().all(|(i, g)| {
                ok(&g.when)
                    && destination(g.next, p.id)
                    && g.when.unconditional() == (i + 1 == p.greetings.len())
            })
        {
            return Err(format!("invalid person or greeting {}", p.id));
        }
        choices(p, &p.topics)?;
    }
    for n in &s.nodes {
        let p = person(n.person).ok_or_else(|| format!("unknown person at node {}", n.id))?;
        if !text(&n.text, 800)
            || n.narration.as_ref().is_some_and(|v| !text(v, 400))
            || n.variants.len() > 16
            || !n.variants.iter().all(|v| ok(&v.when) && text(&v.text, 800))
            || n.end && !n.responses.is_empty()
        {
            return Err(format!("invalid node {}", n.id));
        }
        choices(p, &n.responses)?;
    }
    Ok(())
}
