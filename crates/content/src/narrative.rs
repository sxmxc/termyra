//! Load independent definitions, then validate links against the whole book.
use super::*;
use game_rules::adventure::{Book, dialogue::*, quest::*};

fn files(root: &Path, category: &str) -> Result<Vec<PathBuf>, String> {
    let ext = if category == "dialogue" {
        "yaml"
    } else {
        "json"
    };
    let dir = root.join(category);
    if !dir.try_exists().map_err(|e| e.to_string())? {
        return Ok(vec![]);
    }
    let paths = entries(&dir)?;
    if paths.len() > 128 || paths.iter().any(|p| p.extension().is_none_or(|s| s != ext)) {
        return Err(format!("{}: expected up to 128 {ext} files", dir.display()));
    }
    Ok(paths)
}
pub(super) fn definitions<T: DeserializeOwned>(
    root: &Path,
    category: &str,
    limit: usize,
    key: impl Fn(&T) -> u32,
) -> Result<Vec<T>, String> {
    let mut rows = Vec::new();
    for file in files(root, category)? {
        let values: Vec<T> = read(&file)?;
        if values.is_empty() || rows.len() + values.len() > limit {
            return Err(format!(
                "{}: expected 1–{limit} definitions across {category}",
                file.display()
            ));
        }
        rows.extend(values);
    }
    rows.sort_by_key(&key);
    unique(rows.iter().map(key), limit)
        .map_err(|id| format!("play/{category}: duplicate or invalid ID {id}"))?;
    Ok(rows)
}
pub(super) fn conversations(root: &Path) -> Result<Vec<Script>, String> {
    let mut scripts = BTreeMap::new();
    let mut count = 0;
    for file in files(root, "dialogue")? {
        let load = || {
            let meta = fs::symlink_metadata(&file).map_err(|e| e.to_string())?;
            if !meta.is_file() || meta.len() > 1024 * 1024 {
                return Err("expected regular file up to 1 MiB".to_owned());
            }
            load_dialogue(&fs::read_to_string(&file).map_err(|e| e.to_string())?)
        };
        let s = load().map_err(|e| format!("{}: {e}", file.display()))?;
        count += s.graph.nodes.len();
        if count > 2048 || scripts.insert(s.id.clone(), s).is_some() {
            return Err(format!(
                "{}: duplicate conversation or too many nodes",
                file.display()
            ));
        }
    }
    Ok(scripts.into_values().collect())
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
        (Home(x), Home(y)) => x != y,
        (Home(true), Adventure(_)) | (Adventure(_), Home(true)) => true,
        (Adventure(x), Adventure(y)) => x != y,
        (Discovered(x), Undiscovered(y)) | (Undiscovered(x), Discovered(y)) => x == y,
        (Class(x), Class(y))
        | (Race(x), Race(y))
        | (Background(x), Background(y))
        | (Path(x), Path(y)) => x != y,
        (Active(x), Resolved(y))
        | (Resolved(y), Active(x))
        | (Active(x), Outcome(y, _))
        | (Outcome(y, _), Active(x)) => x == y,
        (Outcome(x, left), Outcome(y, right)) => x == y && left != right,
        _ => false,
    }
}

// Reject closed prerequisite cycles. Treat independent facts as possible,
// including the non-quest alternatives of an any clause.
fn quest_dependencies(b: &Book) -> Result<(), String> {
    let mut reachable = BTreeSet::new();
    loop {
        let before = reachable.len();
        for q in &b.quests {
            let possible = |f: &Fact| match f {
                Fact::Resolved(id) | Fact::Active(id) | Fact::Outcome(id, _) => {
                    reachable.contains(id)
                }
                _ => true,
            };
            let eligible = |w: &Requirements| {
                w.all.iter().all(possible) && (w.any.is_empty() || w.any.iter().any(possible))
            };
            if eligible(&q.when) && b.chapter(q.id).is_none_or(|(c, _)| eligible(&c.when)) {
                reachable.insert(q.id);
            }
        }
        if before == reachable.len() {
            break;
        }
    }
    if let Some(q) = b.quests.iter().find(|q| !reachable.contains(&q.id)) {
        return Err(format!("quest {} has cyclic prerequisites", q.id));
    }
    Ok(())
}

pub(super) fn validate(b: &Book, d: &Definitions) -> Result<(), String> {
    let quest = |id: u32| b.quests.iter().find(|q| q.id == id);
    let outcome = |id: u32, n: u32| quest(id).is_some_and(|q| q.outcomes.iter().any(|v| v.id == n));
    let mut keys = BTreeMap::new();
    for key in b.decision_keys() {
        *keys.entry(key).or_insert(0usize) += 1;
    }
    if keys.len() > 512 || keys.keys().any(|k| !valid_key(k)) {
        return Err("invalid decision key or too many decisions".into());
    }
    unique(b.discoveries().map(|d| d.id), 64)
        .map_err(|id| format!("duplicate or invalid discovery {id}"))?;
    let discovery = |id: &u32| b.discoveries().any(|x| x.id == *id);
    let person = |id: u32| b.npcs.iter().find(|p| p.id == id);
    let placed = |p: &Person| {
        p.entity.is_some()
            || b.adventures
                .iter()
                .flat_map(|a| &a.rooms)
                .any(|r| r.people.contains(&p.id))
    };
    let skill = |k: &String| d.skills.iter().any(|v| v.id == *k);
    let fact = |f: &Fact| match f {
        Fact::Home(_) => true,
        Fact::Possession(id) => b
            .adventures
            .iter()
            .flat_map(|a| &a.rooms)
            .any(|r| r.unique == Some(*id)),
        Fact::Visited(k) | Fact::Cleared(k) => b
            .adventures
            .iter()
            .flat_map(|a| &a.rooms)
            .any(|r| r.id == *k),
        Fact::Examined(k) => {
            b.entity(k).is_some()
                || b.families
                    .iter()
                    .flat_map(|f| &f.objects)
                    .any(|o| o.id == *k)
        }
        Fact::Read(k) => {
            b.entity(k).is_some_and(|d| d.reading.is_some())
                || b.families
                    .iter()
                    .flat_map(|f| &f.objects)
                    .any(|o| o.id == *k && o.inscription.is_some())
        }
        Fact::Disabled(k) => b.entity(k).is_some_and(|d| d.disarm.is_some()),
        Fact::Moved(k) => b.entity(k).is_some_and(|d| d.shift.is_some()),
        Fact::Adventure(id) | Fact::Completed(id) => b.adventures.iter().any(|v| v.id == *id),
        Fact::Met(id) => person(*id).is_some(),
        Fact::Discovered(id) | Fact::Undiscovered(id) => discovery(id),
        Fact::Decided(id) => keys.contains_key(id.as_str()),
        Fact::Resolved(id) | Fact::Active(id) => quest(*id).is_some(),
        Fact::Outcome(id, n) => outcome(*id, *n),
        Fact::Class(k) | Fact::MemberClass(k) | Fact::CompanionClass(k) => {
            d.classes.iter().any(|v| v.id == *k)
        }
        Fact::Race(k) => d.races.iter().any(|v| v.id == *k),
        Fact::Trait(k) => d.traits.iter().any(|v| v.id == *k),
        Fact::Background(k) => d.backgrounds.iter().any(|v| v.id == *k),
        Fact::Path(k) => d.specializations.iter().any(|v| v.id == *k),
        Fact::Level(n) => (1..=20).contains(n),
        Fact::Item(k) => b.good(k).is_ok(),
        Fact::Trained(k) => skill(k),
    };
    let ok = |w: &Requirements| {
        let excluded = |f: &Fact| {
            w.none.contains(f)
                || matches!(f,Fact::Outcome(id,_) if w.none.contains(&Fact::Resolved(*id)))
                || w.all.iter().any(|other| conflicts(f, other))
        };
        w.all.len() + w.any.len() + w.none.len() <= 24
            && w.all.iter().chain(&w.any).chain(&w.none).all(fact)
            && w.all.iter().all(|f| !excluded(f))
            && (w.any.is_empty() || w.any.iter().any(|f| !excluded(f)))
    };
    let passages = |lines: &[game_rules::adventure::ConditionalText],
                    limit,
                    valid: &dyn Fn(&Requirements) -> bool| {
        lines.len() <= 12
            && lines
                .iter()
                .all(|l| valid(&l.when) && game_rules::combat::prose(&l.text, limit))
    };
    if !passages(&b.home.descriptions, 120, &ok) {
        return Err("invalid home descriptions".into());
    }
    for (id, e) in b.postings() {
        if !ok(&e.when)
            || e.npc.is_some_and(|n| person(n).is_none())
            || e.finish
                .is_some_and(|(q, n)| !outcome(q, n) || !e.when.all.contains(&Fact::Active(q)))
            || e.when.all.iter().chain(&e.when.any).any(|f| {
                matches!(
                    f,
                    Fact::Adventure(_)
                        | Fact::Visited(_)
                        | Fact::Cleared(_)
                        | Fact::Examined(_)
                        | Fact::Read(_)
                        | Fact::Disabled(_)
                        | Fact::Moved(_)
                        | Fact::Home(false)
                )
            })
            || e.when.none.contains(&Fact::Home(true))
        {
            return Err(format!(
                "play/requests: invalid posting requirements for {id}"
            ));
        }
    }
    let mut possessions = BTreeSet::new();
    let shared = |key: &String| keys.get(key.as_str()) != Some(&1);
    for a in &b.adventures {
        let local = |req: &Requirements| {
            ok(req)
                && !req
                    .all
                    .iter()
                    .chain(&req.any)
                    .chain(&req.none)
                    .any(|f| match f {
                        Fact::Visited(k) | Fact::Cleared(k) => !a.rooms.iter().any(|r| r.id == *k),
                        Fact::Examined(k) | Fact::Read(k) | Fact::Disabled(k) | Fact::Moved(k) => {
                            !a.rooms.iter().any(|r| {
                                r.entities.contains(k)
                                    || r.objects.iter().any(|o| {
                                        &o.feature == k
                                            && a.features
                                                .as_ref()
                                                .and_then(|id| {
                                                    b.families.iter().find(|f| &f.id == id)
                                                })
                                                .is_some_and(|family| {
                                                    family.objects.iter().any(|d| {
                                                        &d.id == k
                                                            && (matches!(f, Fact::Examined(_))
                                                                || matches!(f, Fact::Read(_))
                                                                    && d.inscription.is_some())
                                                    })
                                                })
                                    })
                            })
                        }
                        Fact::Adventure(id) => *id != a.id,
                        _ => false,
                    })
        };
        if a.assignment.is_some_and(|id| {
            quest(id).is_none() || a.endings.is_empty() || a.endings.iter().any(|e| e.quest != id)
        }) || a
            .return_lines
            .iter()
            .any(|l| !ok(&l.when) || !game_rules::combat::prose(&l.text, 2048))
            || !a.return_lines.is_empty()
                && (a.endings.is_empty()
                    || a.return_lines.len() < 2
                    || !a
                        .return_lines
                        .last()
                        .is_some_and(|l| l.when.unconditional())
                    || a.return_lines
                        .iter()
                        .map(|l| l.text.len() + 1)
                        .sum::<usize>()
                        > 4096)
            || !passages(&a.unfinished, 1024, &local)
            || a.bonus_xp > 300
            || a.endings.len() > 16
            || a.endings.iter().any(|e| {
                !local(&e.when)
                    || !outcome(e.quest, e.outcome)
                    || !game_rules::combat::prose(&e.text, 2048)
                    || a.assignment != Some(e.quest) && !a.when.all.contains(&Fact::Active(e.quest))
            })
            || a.rooms.iter().any(|r| {
                !local(&r.access)
                    || !passages(&r.descriptions, 8192, &local)
                    || r.at == game_rules::adventure::Place(0, 0) && !r.access.unconditional()
                    || r.victory
                        .as_ref()
                        .is_some_and(|key| r.enemy.is_none() || shared(key))
                    || r.work.iter().any(|w| {
                        use game_rules::adventure::Verb;
                        shared(&w.id)
                            || w.check.as_ref().is_some_and(|c| {
                                shared(&c.failed)
                                    || !skill(&c.skill)
                                    || !(5..=30).contains(&c.dc)
                                    || !game_rules::combat::prose(&c.failure, 2048)
                            })
                            || !local(&w.when)
                            || !text(&w.name, 40)
                            || !game_rules::combat::prose(&w.result, 2048)
                            || !game_rules::combat::prose(&w.hint, 1024)
                            || matches!(
                                w.verb,
                                Verb::Examine | Verb::Talk | Verb::Force | Verb::Pray
                            )
                    })
            })
            || !ok(&a.when)
            || !local(&a.requires)
            || a.requires.all.contains(&Fact::Completed(a.id))
            || a.requires.all.contains(&Fact::Home(true))
            || a.rooms.iter().any(|r| {
                r.unique.is_some_and(|id| {
                    id == 0
                        || !possessions.insert(id)
                        || r.item
                            .as_ref()
                            .is_none_or(|k| b.good(k).is_ok_and(|g| g.usage.is_some()))
                })
            })
            || a.when.all.contains(&Fact::Completed(a.id))
            || !text(&a.name, 60)
            || !game_rules::combat::prose(&a.description, 4096)
            || !game_rules::combat::prose(&a.objective, 1024)
            || !(1..=20).contains(&a.level)
            || a.threat > 5
            || !a.rooms.iter().all(|r| {
                r.recovered
                    .as_ref()
                    .is_none_or(|n| r.unique.is_some() && discovery(n))
                    && valid_key(&r.id)
                    && text(&r.name, 48)
                    && game_rules::combat::prose(&r.description, 8192)
                    && r.discovery
                        .as_ref()
                        .is_none_or(|n| r.at != game_rules::adventure::Place(0, 0) && discovery(n))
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
    let mut assigned = BTreeSet::new();
    for c in &b.campaigns {
        if !text(&c.title, 60)
            || !ok(&c.when)
            || c.chapters.is_empty()
            || unique(c.chapters.iter().map(|x| x.id), 32).is_err()
            || !c.chapters.iter().all(|x| {
                text(&x.title, 60)
                    && !x.quests.is_empty()
                    && x.quests
                        .iter()
                        .all(|id| quest(*id).is_some() && assigned.insert(*id))
            })
        {
            return Err(format!("invalid campaign {}", c.id));
        }
    }
    for q in &b.quests {
        if !text(&q.title, 160)
            || !ok(&q.when)
            || q.when
                .all
                .iter()
                .any(|f| matches!(f,Fact::Resolved(id) | Fact::Active(id)|Fact::Outcome(id,_) if *id==q.id))
            || q.outcomes.is_empty()
            || unique(q.outcomes.iter().map(|o| o.id), 16).is_err()
            || !q.outcomes.iter().all(|o| game_rules::combat::prose(&o.text, 2048))
        {
            return Err(format!("invalid quest {}", q.id));
        }
    }
    quest_dependencies(b)?;
    for x in b.discoveries() {
        if !game_rules::combat::prose(&x.text, 2048) {
            return Err(format!("invalid discovery {}", x.id));
        }
    }
    let mut linked = BTreeSet::new();
    let mut owners = BTreeSet::new();
    for p in &b.npcs {
        let dialogue = b
            .script(p)
            .ok_or_else(|| format!("missing dialogue for {}", p.name))?;
        if !owners.insert(&p.dialogue) {
            return Err(format!("duplicate conversation owner {}", p.dialogue));
        }
        if p.journal.len() > 12
            || p.journal.iter().any(|n| {
                !ok(&n.when)
                    || !match &n.source {
                        NoteSource::Discovery(id) => discovery(id),
                        NoteSource::Outcome(id, n) => outcome(*id, *n),
                        NoteSource::Text(s) => game_rules::combat::prose(s, 1024),
                    }
            })
            || !ok(&p.when)
            || p.entity.as_ref().is_some_and(|id| !linked.insert(id))
            || !text(&p.name, 48)
            || !game_rules::combat::prose(&p.description, 2048)
            || p.title.as_ref().is_some_and(|v| !text(v, 48))
            || p.introduction.as_ref().is_some_and(|v| !text(v, 48))
            || !p.home && !placed(p)
            || p.entity
                .as_ref()
                .is_some_and(|k| !b.entities.iter().any(|e| e.id == *k))
        {
            return Err(format!("invalid person {}", p.id));
        }
        crate::dialogue::validate(b, p, dialogue, &fact, &skill, placed(p))
            .map_err(|e| format!("play/dialogue/{}.yaml: {e}", dialogue.id))?;
    }
    if owners.len() != b.dialogue.len() {
        return Err("dialogue has no NPC".into());
    }
    Ok(())
}
