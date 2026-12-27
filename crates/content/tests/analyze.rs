//! Offline diagnostics. Run through just analyze so the inputs are recorded first.
use game_rules::{adventure::*, combat::*, encounter::Choice};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
};

#[path = "analysis/battle.rs"]
mod battle;
#[path = "analysis/layout.rs"]
mod layout;
#[path = "analysis/trace.rs"]
mod trace;

#[derive(Deserialize)]
struct Plan {
    mode: String,
    start: u64,
    count: u64,
    offer: Option<u32>,
    ranks: Vec<usize>,
}

struct Output {
    rows: BufWriter<File>,
    failures: BufWriter<File>,
    totals: BTreeMap<String, usize>,
}
impl Output {
    fn count(&mut self, key: &str) {
        *self.totals.entry(key.into()).or_default() += 1;
    }
    fn save(&mut self, row: Value) {
        let status = row["status"].as_str().unwrap();
        self.count(status);
        if !matches!(status, "departed" | "win" | "completed" | "returned") {
            writeln!(self.failures, "{row}").unwrap();
        }
        writeln!(self.rows, "{row}").unwrap();
    }
}

#[test]
#[ignore = "offline measurement via just analyze"]
fn analyze() {
    let dir = PathBuf::from(std::env::var_os("TERMYRA_ANALYSIS").expect("run just analyze"));
    let p: Plan = serde_json::from_reader(File::open(dir.join("manifest.json")).unwrap()).unwrap();
    let file = |name: &str| BufWriter::new(File::create_new(dir.join(name)).unwrap());
    let mut out = Output {
        rows: file("records.jsonl"),
        failures: file("failures.jsonl"),
        totals: BTreeMap::new(),
    };
    let root = "../../content";
    let creation = termyra_content::load(root).unwrap();
    let data = creation.data();
    let book = termyra_content::load_play(root, data).unwrap();
    let b = &book;
    for class in b
        .classes
        .iter()
        .filter(|c| p.mode == "combat" || c.id == "mage" || p.offer.is_none() && c.id == "warlock")
    {
        let seeds = if class.id == "mage" || p.mode == "adventures" {
            p.count
        } else {
            4
        };
        let build = data.recommend("human", &class.id, None).unwrap();
        let (actor, grants) = data.resolve(&build).unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &b.gear).unwrap();
        let items: Vec<_> = grants.iter().map(|v| v.item.clone()).collect();
        let prepare = |seed, level, size, alternate| -> Result<Game, Error> {
            let mut g = Game::new(hero.clone(), seed, b);
            g.initialize_inventory(b, &items)?;
            g.hero.origin = b.guide.background(&build);
            g.initialize_company(b, game_rules::CharacterId(1.try_into().unwrap()))?;
            let path = if p.mode == "combat" {
                (seed % 3) as u8
            } else {
                0
            };
            train(&mut g, b, level, size, path, alternate)?;
            // Generate the measured board at the trained level, with untouched board stream.
            let mut home = Game::new(g.hero, seed, b);
            home.company = g.company;
            home.inventory = g.inventory;
            home.xp = g.xp;
            Ok(home)
        };
        for seed in p.start..p.start + seeds {
            let profiles = if p.mode == "combat" {
                vec![
                    (1, 1),
                    (1, 2),
                    (1, 4),
                    (3, 1),
                    (5, 2),
                    (7, 4),
                    (11, 1),
                    (14, 2),
                    (15, 4),
                    (17, 2),
                    (10, 1),
                    (10, 2),
                    (10, 4),
                    (20, 1),
                    (20, 2),
                    (20, 4),
                ]
            } else {
                let r = p.ranks[seed as usize];
                vec![(1 + (r % 20) as u8, 1 + (r / 20 % 4) as u8)]
            };
            for (level, size) in profiles {
                let mut key = json!({"seed":seed,"level":level,"size":size});
                key["build"] = json!(build);
                let alternate = p.mode == "combat" && seed % 2 == 1;
                let game = match prepare(seed, level, size, alternate) {
                    Ok(g) => g,
                    Err(e) => {
                        key["status"] = json!(format!("fixture {e:?}"));
                        out.save(key);
                        continue;
                    }
                };
                assert_eq!(game.hero.level, level);
                assert_eq!(
                    game.company.as_ref().unwrap().active().count() + 1,
                    usize::from(size)
                );
                key["direction"] = json!(game.hero.development);
                key["mastery"] = json!(game.hero.mastery);
                key["party"] = json!(
                    std::iter::once(&game.hero)
                        .chain(game.company.as_ref().unwrap().active().map(|m| &m.hero))
                        .map(|h| (&h.class, h.level, &h.path))
                        .collect::<Vec<_>>()
                );
                if p.mode == "adventures" && p.offer.is_none() {
                    let rank = p.ranks[seed as usize];
                    if class.id == "warlock" {
                        let mut g = game;
                        g.story.quests.insert(20, Some(1));
                        g.story.quests.insert(21, Some(2));
                        measure_posting(g, b, rank, 6, &mut out);
                        continue;
                    }
                    measure_postings(&game, b, rank, &mut out);
                    if rank < 1000 {
                        campaign_board(&game, b, seed, &mut out);
                    }
                }
                out.count("boards");
                let entries = game.board().unwrap();
                let independent = if p.mode == "adventures" {
                    game.destinations(b)
                } else {
                    vec![]
                };
                for entry in entries.iter().chain(&independent) {
                    if p.offer.is_some_and(|v| v != entry.id)
                        || p.mode == "combat" && entry != entries.last().unwrap()
                    {
                        continue;
                    }
                    out.count("offers");
                    let mut row = key.clone();
                    row["id"] = json!(entry.id);
                    row["spec"] = json!(entry.spec);
                    let mut g = game.clone();
                    if let Err(e) = g.apply(b, Command::Depart(entry.id)) {
                        row["status"] = json!(format!("departure {e:?}"));
                        out.save(row);
                        continue;
                    }
                    if p.mode == "combat" {
                        out.count("departures");
                        row["alternate"] = json!(alternate);
                        battle::compare(&g, b, &row, &mut out);
                        if level == 20 {
                            // Hold seed, gear, path and company fixed while varying mastery and direction.
                            let mut other = prepare(seed, level, size, !alternate).unwrap();
                            assert_eq!(other.board().unwrap(), entries);
                            row["paired"] = json!(true);
                            row["alternate"] = json!(!alternate);
                            row["direction"] = json!(other.hero.development);
                            row["mastery"] = json!(other.hero.mastery);
                            other.apply(b, Command::Depart(entry.id)).unwrap();
                            battle::compare(&other, b, &row, &mut out);
                        }
                        continue;
                    }
                    let r = p.ranks[seed as usize];
                    let d = run(&g);
                    row["rank"] = json!(r);
                    row["task"] =
                        json!(d.spec.generated().unwrap().quest.as_ref().map(|q| &q.task));
                    row["brief"] = json!(d.spec.generated().unwrap().brief());
                    row["layout"] = layout::measure(d, b);
                    row["rooms"] = json!(d.rooms);
                    row["quiet"] = json!(d.groups.is_empty());
                    row["entry"] = json!(if entry.spec.has_quest() {
                        "posted"
                    } else {
                        "independent"
                    });
                    assert!(g.valid_world(b), "invalid departure {seed}: {}", entry.id);
                    row["company_percent"] = json!(d.company_percent);
                    row["status"] = json!("departed");
                    out.save(row);
                    if r < 1000 || p.offer.is_some() {
                        for (force, explore) in [(false, false), (true, false), (false, true)] {
                            let mut result = trace::play(g.clone(), b, force, explore);
                            result["entry"] = json!(if entry.spec.has_quest() {
                                "posted"
                            } else {
                                "independent"
                            });
                            result["seed"] = json!(seed);
                            result["id"] = json!(entry.id);
                            out.save(result)
                        }
                    }
                }
            }
        }
    }
    out.rows.flush().unwrap();
    out.failures.flush().unwrap();
    let mut stages = file("aggregate.json");
    serde_json::to_writer(&mut stages, &out.totals).unwrap();
    stages.flush().unwrap();
    let mut summary = file("summary.md");
    writeln!(
        summary,
        "# {}\n\nPlay {}, save {}. Sampled {} seeds. Counts by stage and outcome.\n",
        p.mode,
        b.release.version,
        Game::SAVE_VERSION,
        p.count
    )
    .unwrap();
    for (name, n) in out.totals {
        writeln!(summary, "- {name} {n}").unwrap();
    }
    summary.flush().unwrap();
}

fn run(g: &Game) -> &Expedition {
    let Context::Dungeon(d) = &g.context else {
        panic!("expected departure")
    };
    d
}
fn train(
    g: &mut Game,
    b: &Book,
    level: u8,
    size: u8,
    path_index: u8,
    alternate: bool,
) -> Result<(), Error> {
    g.gold = 100;
    for _ in 1..size {
        let t = g.company.as_ref().unwrap();
        g.apply(
            b,
            Command::Company(CompanyAction::Hire(t.candidates[0].key(), t.fee(b)?)),
        )?;
    }
    let mut ids = vec![0];
    g.xp = 4000;
    for m in &mut g.company.as_mut().unwrap().members {
        m.xp = g.xp;
        ids.push(m.key());
    }
    if level > 1 {
        for id in ids {
            let mut plan = game_rules::combat::Development::default();
            let path = b.progression.path_levels[0];
            if !alternate && level >= path {
                plan.picks[usize::from(path - 2)] = path_index
            }
            if alternate {
                let (h, kit) = if id == 0 {
                    (&g.hero, &g.inventory)
                } else {
                    let m = g
                        .company
                        .as_ref()
                        .unwrap()
                        .members
                        .iter()
                        .find(|m| m.key() == id)
                        .unwrap();
                    (&m.hero, &m.kit)
                };
                let class = b.classes.iter().find(|c| c.id == h.class).unwrap();
                for l in 2..=level {
                    if l == path {
                        plan.picks[usize::from(l - 2)] = path_index;
                    }
                    let (prior, preview) = b.progression.project(h, kit, g.xp, b, l, plan)?;
                    let row = preview.steps.last().unwrap();
                    let slot = usize::from(l - 2);
                    if row.mastery {
                        let mut base = 0;
                        let mut pick = 1.min(row.options.len() - 1);
                        let earlier = if l > 2 {
                            b.progression
                                .project(h, kit, g.xp, b, l - 1, plan)?
                                .0
                                .mastery
                        } else {
                            Default::default()
                        };
                        for skill in class.skills.iter().filter(|s| {
                            s.unlock.unwrap_or(1) < l
                                && (s.path.is_none() || s.path == prior.path)
                                && !earlier.contains_key(&s.id)
                        }) {
                            if skill.path.is_some() && !skill.mastery.is_empty() {
                                pick = base
                                    + usize::try_from(size.trailing_zeros()).unwrap()
                                        % skill.mastery.len();
                                break;
                            }
                            base += skill.mastery.len();
                        }
                        plan.picks[slot] = pick as u8;
                    } else if l == b.progression.path_levels[2] {
                        plan.picks[slot] = 1;
                    }
                }
            }
            g.apply(b, Command::Company(CompanyAction::Advance(id, level, plan)))?;
        }
    }
    Ok(())
}

// Matched counterfactuals on the ordinary board. Production dialogue and
// custody paths are exercised separately in campaigns.rs.
fn measure_postings(game: &Game, b: &Book, rank: usize, out: &mut Output) {
    assert!(game.postings(b).is_empty());
    for (route, source, discovery) in [
        (1, 1, 102),
        (2, 2, 103),
        (3, 3, 104),
        (5, 4, 112),
        (4, 5, 111),
    ] {
        let mut g = game.clone();
        g.story.quests.insert(12, Some(route));
        g.story.discoveries.insert(discovery);
        if route == 4 {
            assert!(g.postings(b).is_empty());
            g.story.quests.insert(31, None);
        }
        measure_posting(g, b, rank, source, out);
    }
}

fn measure_posting(mut g: Game, b: &Book, rank: usize, source: u32, out: &mut Output) {
    let jobs = g.postings(b);
    let [job] = jobs.as_slice() else {
        out.count(&format!("source {source} missing or extra"));
        return;
    };
    let s = job.spec.quest.as_ref().unwrap();
    assert_eq!(s.source, Some(source));
    out.count(&format!("source {source} {}", s.id));
    if g.board().unwrap().iter().any(|e| {
        e.spec
            .quest
            .as_ref()
            .is_some_and(|q| q.all == s.all && q.any == s.any)
    }) {
        out.count(&format!("source {source} repeated assignment"));
    }
    if g.apply(b, Command::Depart(job.id)).is_err() || !g.valid_world(b) {
        out.count(&format!("source {source} generation failed"));
    } else if rank < 100 {
        let result = trace::play(g, b, false, false);
        out.count(&format!("source {source} trace {}", result["status"]));
    }
}

// Match the two mutually exclusive First Cart routes on the same board.
// Keep the V31 synthetic overload separate for longitudinal comparisons.
fn campaign_board(game: &Game, b: &Book, seed: u64, out: &mut Output) {
    for (label, route, settled) in [
        ("freight", Some((4, "freight")), false),
        ("landing", Some((1, "public_bay")), false),
        ("settled", Some((4, "freight")), true),
        ("stress freight", None, false),
        ("stress settled", None, true),
    ] {
        let mut g = game.clone();
        g.story.finished.insert(404);
        if let Some((outcome, decision)) = route {
            g.story.quests.insert(11, Some(outcome));
            g.story.quests.insert(1404, Some(1));
            g.story
                .decisions
                .extend([decision.into(), "delivered".into()]);
        } else {
            // Impossible combination, including a Rogue posting on a Mage.
            g.story.finished.insert(722);
            g.story
                .decisions
                .extend(["freight".into(), "public_bay".into(), "smuggle".into()]);
        }
        if settled {
            g.story.quests.insert(46, Some(1 + (seed % 7) as u32));
        }
        let jobs = g.postings(b);
        if let Some((outcome, _)) = route {
            for (source, expected) in [(15, outcome == 4), (19, outcome == 1)] {
                assert_eq!(
                    jobs.iter()
                        .any(|job| job.spec.quest.as_ref().unwrap().source == Some(source)),
                    expected && !settled
                );
            }
        }
        let mut seen = Vec::new();
        for entry in g.board().unwrap().iter().chain(&jobs) {
            let s = entry.spec.quest.as_ref().unwrap();
            let key = (&s.all, &s.any);
            if seen.contains(&key) {
                out.count(&format!("{label} repeated assignment"));
            }
            seen.push(key);
            if let Some(source) = s.source {
                out.count(&format!("{label} source {source} {}", s.id));
                let mut run = g.clone();
                assert!(run.apply(b, Command::Depart(entry.id)).is_ok() && run.valid_world(b));
            }
        }
    }
}
