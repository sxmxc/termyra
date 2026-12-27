//! Exercise only shipped definitions and the authoritative command path.
use game_rules::{
    CharacterId,
    adventure::{Command::*, Direction::*, *},
    combat::{Aim, CompanyAction, Decision, Hero, InventoryAction, Skill, Trade},
};
use std::collections::BTreeSet;
const ROOT: &str = "../../content";

fn play(g: &mut Game, b: &Book, commands: &[Command]) {
    for cmd in commands {
        let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(g).unwrap()).unwrap();
        assert!(restored.valid_world(b), "before {cmd:?}");
        let events = g
            .apply(b, cmd.clone())
            .unwrap_or_else(|err| panic!("{cmd:?} at {:?}: {err:?}", restored.story.conversation));
        assert_eq!(restored.apply(b, cmd.clone()).unwrap(), events);
        assert_eq!(g, &restored);
    }
}
fn reject(g: &mut Game, b: &Book, cmd: Command) {
    let before = g.clone();
    assert!(g.apply(b, cmd).is_err());
    assert_eq!(&before, g);
}
fn business(g: &Game, b: &Book, person: u32) -> Vec<u32> {
    g.campaign_business(b, b.npcs.iter().find(|p| p.id == person).unwrap())
}

fn says(g: &Game, b: &Book, phrase: &str) {
    let exchange = g.conversation(b).unwrap();
    assert!(
        exchange
            .lines
            .iter()
            .any(|line| line.text().contains(phrase)),
        "expected {phrase:?} in {:?}",
        exchange.lines
    );
}

fn finish(book: &Book, quest: u32, outcome: u32) -> Command {
    let (script, option) = book
        .options()
        .find(|(_, o)| {
            dialogue::effects(o)
                .any(|e| matches!(e,quest::StoryEffect::Finish(q,n) if (*q,*n)==(quest,outcome)))
        })
        .unwrap();
    Reply(script.symbols.option_key(option.id).unwrap().into())
}
fn opening(g: &mut Game, b: &Book) {
    play(g, b, &[Talk(10), Leave, Talk(11)]);
    discuss(g, b, "tapping back");
    supper(g, b);
}
fn supper(g: &mut Game, b: &Book) {
    play(
        g,
        b,
        &[
            Reply("join_supper".into()),
            Reply("sit_down".into()),
            Reply("earthquake".into()),
            Reply("bench".into()),
            Reply("departure".into()),
            Leave,
            Talk(10),
            Reply("letter".into()),
            Reply("ask_trust".into()),
            Leave,
        ],
    );
    reject(g, b, Talk(11));
    reject(g, b, Story(100));
}
#[test]
fn every_founder_can_reach_the_ward_and_only_the_warlock_hears_the_levy() {
    let registry = termyra_content::load(ROOT).unwrap();
    let data = registry.data();
    let b = termyra_content::load_play(ROOT, data).unwrap();
    assert_eq!(b.classes.len(), 9);
    let mut withdrew = false;
    for (index, class) in b.classes.iter().enumerate() {
        let build = data.recommend("human", &class.id, None).unwrap();
        let (actor, grants) = data.resolve(&build).unwrap();
        let h = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
        let mut g = Game::new(h, 31 + index as u64, &b);
        g.hero.origin = b.guide.background(&build);
        g.initialize_inventory(
            &b,
            &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
        )
        .unwrap();
        assert!(g.postings(&b).is_empty());
        let mut asked = g.clone();
        play(
            &mut asked,
            &b,
            &[Talk(1), Reply("whistle".into()), Leave, Talk(4)],
        );
        reject(&mut asked, &b, Reply("cat".into()));
        assert!(asked.story.quests.is_empty());
        let mut breakfast = g.clone();
        play(
            &mut breakfast,
            &b,
            &[
                Talk(1),
                Reply("whistle".into()),
                Reply("promise".into()),
                Leave,
                Talk(4),
                Reply("cat".into()),
                Leave,
                Talk(1),
                Reply("pans".into()),
                Leave,
            ],
        );
        assert!(b.chapter(30).is_none());
        assert_eq!(breakfast.story.quests.len(), 1);
        assert_eq!(breakfast.story.quests[&30], Some(1));
        opening(&mut g, &b);
        if class.id != "warlock" {
            reject(&mut g, &b, Talk(20));
            reject(&mut g, &b, Story(200));
            let mut team = g.clone();
            for seed in 1..100 {
                team = g.clone();
                team.initialize_company(&b, CharacterId(seed.try_into().unwrap()))
                    .unwrap();
                if let Some(m) = team
                    .company
                    .as_ref()
                    .unwrap()
                    .candidates
                    .iter()
                    .find(|m| m.hero.class == "warlock")
                {
                    let id = m.key();
                    play(&mut team, &b, &[Company(CompanyAction::Hire(id, 0))]);
                    break;
                }
            }
            assert!(
                team.company
                    .as_ref()
                    .unwrap()
                    .active()
                    .any(|m| m.hero.class == "warlock")
            );
            reject(&mut team, &b, Talk(20));
            reject(&mut team, &b, Story(200));
        } else {
            let mut checks = BTreeSet::new();
            for seed in 0..32 {
                let mut trial = Game::new(g.hero.clone(), seed, &b);
                trial.inventory = g.inventory.clone();
                opening(&mut trial, &b);
                checks.insert(inheritance(&trial, &b));
                if checks.len() == 2 {
                    break;
                }
            }
            assert_eq!(checks.len(), 2);
        }
        for (route, who, ask, send, guide, request, choice) in [
            (1, 3, "register", "convoy", 13, "tally", "lift"),
            (2, 4, "names", "sisters", 14, "night", "rest"),
            (3, 6, "parcel", "sent", 6, "rope", "rope"),
            (4, 10, "", "alone", 0, "", "ration"),
        ] {
            let mut run = g.clone();
            play(&mut run, &b, &[Talk(who)]);
            if !ask.is_empty() {
                play(&mut run, &b, &[Reply(ask.into())]);
            }
            assert_eq!(run.story.quests[&11], None);
            play(
                &mut run,
                &b,
                &[
                    Reply(send.into()),
                    Leave,
                    Story(100),
                    Walk(East),
                    Walk(West),
                    Extract,
                ],
            );
            assert!(!run.story.finished.contains(&100));
            play(&mut run, &b, &[Story(100), Walk(East)]);
            for other in [6, 13, 14] {
                if other != guide {
                    reject(&mut run, &b, Talk(other));
                }
            }
            if guide != 0 {
                play(&mut run, &b, &[Talk(guide), Reply(request.into()), Leave]);
            }
            play(&mut run, &b, &[Walk(East), Talk(12)]);
            if route == 2 {
                let exchange = run.conversation(&b).unwrap();
                assert!(
                    exchange
                        .choices
                        .iter()
                        .any(|(id, label, _)| id == "rest" && label.contains("fitters on water"))
                );
            }
            for other in ["lift", "rest", "rope"] {
                if other != choice {
                    reject(&mut run, &b, Reply(other.into()));
                }
            }
            play(&mut run, &b, &[Reply(choice.into())]);
            if route == 2 {
                says(&run, &b, "still need help");
                play(&mut run, &b, &[Leave, Talk(12)]);
                says(&run, &b, "fitters are carrying the water");
                reject(&mut run, &b, Reply("ration".into()));
            }
            if route == 4 {
                play(&mut run, &b, &[Reply("copper".into())]);
            }
            play(
                &mut run,
                &b,
                &[
                    Leave,
                    Extract,
                    Talk(10),
                    Reply(["clerk", "sisters", "parcel", "rations"][route as usize - 1].into()),
                    Leave,
                ],
            );
            assert_eq!(run.story.quests[&12], Some(route));
            reject(&mut run, &b, Story(100));
            let work = run.postings(&b);
            assert_eq!(work.len(), usize::from(route != 4));
            assert!(g.postings(&b).is_empty());
            if let Some(e) = work.first() {
                assert_eq!(e.spec.quest.as_ref().unwrap().source, Some(route));
                reject(&mut g, &b, Depart(e.id));
                let mut other = run.clone();
                play(&mut other, &b, &[Depart(e.id)]);
                assert!(other.valid_world(&b));
                reject(&mut other, &b, Depart(e.id));
            }
            if route == 4 {
                play(
                    &mut run,
                    &b,
                    &[
                        Talk(10),
                        Reply("stores".into()),
                        Reply("decline_stores".into()),
                        Leave,
                    ],
                );
                assert!(run.postings(&b).is_empty());
                play(
                    &mut run,
                    &b,
                    &[
                        Talk(10),
                        Reply("stores".into()),
                        Reply("need".into()),
                        Leave,
                    ],
                );
                let job = run.postings(&b).pop().unwrap();
                assert_eq!(job.spec.quest.as_ref().unwrap().source, Some(5));
                let mut attempt = run.clone();
                play(&mut attempt, &b, &[Depart(job.id)]);
                let Context::Dungeon(r) = &attempt.context else {
                    panic!()
                };
                let dir = r
                    .passages(0)
                    .into_iter()
                    .find(|p| p.barrier == Barrier::Open)
                    .unwrap()
                    .dir;
                play(&mut attempt, &b, &[Walk(dir)]);
                if matches!(&attempt.context,Context::Dungeon(r) if r.encounter.is_none()) {
                    let back = match dir {
                        North => South,
                        South => North,
                        East => West,
                        West => East,
                    };
                    let mut returned = attempt.clone();
                    play(&mut returned, &b, &[Walk(back), Extract]);
                    assert_eq!(returned.story.quests[&31], None);
                    let receipt = returned.record.receipt.as_ref().unwrap();
                    assert!(receipt.summary.contains("Withdrew"));
                    assert!(receipt.story.iter().any(|text| text.contains("No bounty")));
                    assert_eq!(returned.postings(&b).len(), 1);
                    withdrew = true;
                    play(&mut attempt, &b, &[Abandon]);
                    assert_eq!(attempt.story.quests[&31], None);
                    assert_eq!(attempt.record.receipt.as_ref().unwrap().bounty, 0);
                    assert_eq!(attempt.postings(&b).len(), 1);
                    // Abandoning early retains the same promise and cannot reroll the posting.
                    assert_eq!(attempt.postings(&b)[0], job);
                    play(&mut attempt, &b, &[Depart(job.id)]);
                }
            }
            let memory = run.story.clone();
            let id = run.board().unwrap()[0].id;
            play(&mut run, &b, &[Depart(id)]);
            assert_eq!(memory, run.story);
        }
    }
    assert!(withdrew);
}

#[test]
fn night_book_reread_preserves_objective_but_only_first_read_refreshes_the_inn() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let mut g = founder("warlock", &b);
    g.story.quests.insert(20, None);
    let visit = [Story(200), Walk(East), Interact(0, Verb::Read)];
    let initial = g.clone();
    play(&mut g, &b, &visit);
    play(&mut g, &b, &[Walk(West), Extract]);
    let xp = u64::from(b.progression.discovery);
    assert_eq!(g.xp, initial.xp + xp);
    assert_ne!(g.board(), initial.board());
    assert_ne!(g.company, initial.company);
    let first = g.clone();
    for _ in 0..2 {
        play(&mut g, &b, &visit);
        assert!(quest::Fact::Read("indentures".into()).holds(&g));
        assert!(!g.complete(&b));
        play(&mut g, &b, &[Walk(West), Extract]);
        assert_eq!(g.xp, first.xp);
        assert_eq!(g.record.receipt.as_ref().unwrap().xp, 0);
        assert_eq!(g.board(), first.board());
        assert_eq!(g.company, first.company);
        assert_eq!(g.inventory.account, first.inventory.account);
        assert_eq!(g.story.quests[&20], None);
    }
    // Abandonment still banks earned XP, so cannot reopen the same claim.
    let mut abandoned = initial;
    play(&mut abandoned, &b, &visit);
    play(&mut abandoned, &b, &[Abandon]);
    let before = abandoned.clone();
    play(&mut abandoned, &b, &visit);
    play(&mut abandoned, &b, &[Walk(West), Extract]);
    assert_eq!(abandoned.xp, before.xp);
    assert_eq!(abandoned.board(), before.board());
}

fn inheritance(g: &Game, b: &Book) -> &'static str {
    let mut game = g.clone();
    play(
        &mut game,
        b,
        &[
            Talk(20),
            Reply("commission".into()),
            Leave,
            Story(200),
            Walk(East),
            Take,
            Talk(21),
        ],
    );
    reject(&mut game, b, Reply("mark".into()));
    play(
        &mut game,
        b,
        &[
            Leave,
            Interact(0, Verb::Read),
            Talk(21),
            Reply("mark".into()),
            Reply("handwriting".into()),
        ],
    );
    let exchange = game.conversation(b).unwrap();
    let next = if game.story.discoveries.contains(&202) {
        "compare_seals"
    } else {
        "feel_mark"
    };
    assert_eq!(exchange.choices.len(), 1);
    assert_eq!(exchange.choices[0].0, next);
    assert!(
        exchange.lines[0]
            .text()
            .starts_with(if next == "compare_seals" {
                "See how"
            } else {
                "The damp"
            })
    );
    play(
        &mut game,
        b,
        &[Reply(next.into()), Leave, Extract, Talk(20)],
    );
    let before = game.gold;
    for (choice, options) in [
        ("paid", vec!["coach"]),
        ("concealed", vec!["bread"]),
        ("substitute", vec!["dawn", "learn_oiling"]),
    ] {
        let mut branch = game.clone();
        play(&mut branch, b, &[Reply(choice.into()), Leave, Talk(21)]);
        assert_eq!(branch.gold, before + if choice == "paid" { 8 } else { 0 });
        assert!(
            !branch
                .inventory
                .stacks
                .iter()
                .any(|s| s.unique == Some(200))
        );
        let ids: BTreeSet<_> = branch
            .conversation(b)
            .unwrap()
            .choices
            .iter()
            .map(|r| r.0.clone())
            .collect();
        assert_eq!(
            ids.contains("contest"),
            choice == "concealed" && next == "compare_seals"
        );
        for id in ["coach", "bread", "dawn", "learn_oiling"] {
            assert_eq!(ids.contains(id), options.contains(&id));
        }
        if choice == "paid" {
            let mut spare = branch.clone();
            reject(&mut spare, b, Reply("knife".into()));
            let trade = |t, k, p| Command::Inventory(InventoryAction::Trade(t, k, 1, p));
            let key = spare
                .inventory
                .stacks
                .iter()
                .find(|s| s.item == "dirk" && s.worn.is_some())
                .unwrap()
                .key;
            play(
                &mut spare,
                b,
                &[Leave, Command::Inventory(InventoryAction::Remove(key))],
            );
            play(&mut spare, b, &[trade(Trade::Favorite, key, 0), Talk(21)]);
            reject(&mut spare, b, Reply("knife".into()));
            play(
                &mut spare,
                b,
                &[
                    Leave,
                    trade(Trade::Favorite, key, 0),
                    Talk(21),
                    Reply("knife".into()),
                    Leave,
                ],
            );
            assert_eq!(spare.story.quests[&21], Some(2));
            play(
                &mut spare,
                b,
                &[
                    Talk(21),
                    Reply("again".into()),
                    Leave,
                    Talk(20),
                    Reply("bond_crew".into()),
                    Leave,
                    Talk(21),
                    Reply("crew".into()),
                    Leave,
                ],
            );
            assert_eq!(spare.story.quests[&22], Some(3));
            assert!(!spare.inventory.stacks.iter().any(|s| s.key == key));
            assert_eq!(
                spare.postings(b)[0].spec.quest.as_ref().unwrap().source,
                Some(6)
            );
        }
        if choice == "concealed" {
            let mut family = branch.clone();
            reject(&mut family, b, Reply("bring_families".into()));
            play(
                &mut family,
                b,
                &[
                    Leave,
                    Talk(4),
                    Reply("names".into()),
                    Reply("sisters".into()),
                    Leave,
                    Story(100),
                    Walk(East),
                    Talk(14),
                    Reply("night".into()),
                    Leave,
                    Walk(East),
                    Talk(12),
                    Reply("rest".into()),
                ],
            );
            let mut silent = family.clone();
            play(
                &mut silent,
                b,
                &[
                    Leave,
                    Extract,
                    Talk(10),
                    Reply("sisters".into()),
                    Leave,
                    Talk(21),
                ],
            );
            reject(&mut silent, b, Reply("bring_families".into()));
            play(
                &mut family,
                b,
                &[
                    Reply("witnesses".into()),
                    Leave,
                    Extract,
                    Talk(10),
                    Reply("sisters".into()),
                    Leave,
                    Talk(21),
                    Reply("bring_families".into()),
                    Leave,
                ],
            );
            assert_eq!(family.story.quests[&21], Some(3));
            assert!(family.story.discoveries.contains(&204));
        }
        if choice == "concealed" && next == "feel_mark" {
            let mut witness = branch.clone();
            reject(&mut witness, b, Reply("call_cael".into()));
            play(
                &mut witness,
                b,
                &[
                    Leave,
                    Talk(4),
                    Reply("register".into()),
                    Leave,
                    Talk(21),
                    Reply("call_cael".into()),
                    Leave,
                ],
            );
            assert_eq!(witness.story.quests[&21], Some(3));
        }
        play(&mut branch, b, &[Reply(options[0].into()), Leave]);
        assert!(branch.story.quests[&21].is_some());
        assert_eq!(branch.story.quests[&11], None);
        reject(&mut branch, b, Story(200));
    }
    next
}

#[test]
fn fan_walk_search_and_both_realms_use_regular_combat() {
    let registry = termyra_content::load(ROOT).unwrap();
    let data = registry.data();
    let b = termyra_content::load_play(ROOT, data).unwrap();
    let class = b.classes.iter().find(|c| c.id == "warrior").unwrap();
    let build = data.recommend("human", &class.id, None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let mut hero = Hero::initialize(&actor, &grants, 1, class, &b).unwrap();
    hero.origin = b.guide.background(&build);
    let mut saw_light_only = false;
    let mut rescued = false;
    let mut died = false;
    for seed in 0..64 {
        let mut g = Game::new(hero.clone(), seed, &b);
        g.initialize_inventory(
            &b,
            &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
        )
        .unwrap();
        if saw_light_only {
            opening(&mut g, &b);
        } else {
            play(&mut g, &b, &[Talk(10), Leave, Talk(11)]);
            supper(&mut g, &b);
        }
        play(
            &mut g,
            &b,
            &[
                Talk(10),
                Reply("alone".into()),
                Leave,
                Story(100),
                Walk(East),
                Walk(North),
            ],
        );
        assert!(g.story.discoveries.contains(&106));
        reject(&mut g, &b, Talk(12));
        for _ in 0..128 {
            let Context::Dungeon(r) = &g.context else {
                break;
            };
            if g.hero.hp == 0 {
                let mut normal = g.clone();
                for _ in 0..5 {
                    normal.apply_in_realm(&b, DeathSave, false).unwrap();
                    g.apply_in_realm(&b, DeathSave, true).unwrap();
                    if normal.context == Context::Home {
                        break;
                    }
                }
                assert_eq!(normal.context, Context::Home);
                assert!(normal.hero.hp > 0 && !normal.story.finished.contains(&100));
                assert_eq!(normal.story, g.story);
                if g.context == Context::Fallen {
                    died = true;
                    reject(&mut g, &b, Story(100));
                    play(&mut normal, &b, &[Story(100)]);
                }
                break;
            }
            let Some(fight) = &r.encounter else {
                play(&mut g, &b, &[Walk(South), Walk(East), Talk(12)]);
                if !saw_light_only {
                    reject(&mut g, &b, Reply("signal".into()));
                    play(&mut g, &b, &[Reply("eldest".into())]);
                    says(&g, &b, "Without an answer");
                    play(&mut g, &b, &[Leave, Talk(12)]);
                    says(&g, &b, "till morning");
                    reject(&mut g, &b, Reply("fitters".into()));
                    saw_light_only = true;
                    break;
                }
                play(
                    &mut g,
                    &b,
                    &[
                        Reply("signal".into()),
                        Reply("fitters".into()),
                        Leave,
                        Extract,
                        Talk(10),
                        Reply("rescue".into()),
                        Leave,
                    ],
                );
                assert_eq!(g.story.quests[&12], Some(5));
                assert_eq!(
                    g.postings(&b)[0].spec.quest.as_ref().unwrap().source,
                    Some(4)
                );
                rescued = true;
                break;
            };
            let cmd = Decide(Decision {
                encounter: fight.room,
                skill: if rescued {
                    Skill::Defend
                } else {
                    Skill::Weapon
                },
                targets: if rescued { [0, 0] } else { [1, 0] },
            });
            play(&mut g, &b, &[cmd]);
        }
        if rescued && died {
            return;
        }
    }
    panic!("expected both rescue and permanent death");
}

fn founder(class_id: &str, b: &Book) -> Game {
    seeded(class_id, b, 31)
}
fn seeded(class_id: &str, b: &Book, seed: u64) -> Game {
    let registry = termyra_content::load(ROOT).unwrap();
    let data = registry.data();
    let build = data.recommend("human", class_id, None).unwrap();
    let (actor, grants) = data.resolve(&build).unwrap();
    let class = b.classes.iter().find(|c| c.id == class_id).unwrap();
    let mut h = Hero::initialize(&actor, &grants, 1, class, b).unwrap();
    h.origin = b.guide.background(&build);
    let mut g = Game::new(h, seed, b);
    g.initialize_inventory(
        b,
        &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
    )
    .unwrap();
    g.initialize_company(b, CharacterId(1.try_into().unwrap()))
        .unwrap();
    g.story.opening = true;
    play(&mut g, b, &[Arrive]);
    g
}

fn attempt(g: &mut Game, b: &Book, key: &str) {
    let Context::Dungeon(run) = &g.context else {
        panic!()
    };
    let (i, w) = g
        .field_actions(b)
        .enumerate()
        .find(|(_, w)| w.id == key)
        .unwrap_or_else(|| panic!("missing {key} at {}", run.rooms[run.position].archetype));
    let slot = (run.rooms[run.position].objects.len() + i) as u8;
    play(
        g,
        b,
        &[Interact(slot, Verb::Examine), Interact(slot, w.verb)],
    );
}
fn work(g: &mut Game, b: &Book, key: &str) {
    attempt(g, b, key);
    assert!(g.story.decisions.contains(key), "{key}");
}
fn discuss(g: &mut Game, b: &Book, topics: &str) {
    for topic in topics.split_whitespace() {
        play(g, b, &[Reply(topic.into())]);
    }
}

fn journey(g: &mut Game, b: &Book, id: u32, path: &str) {
    play(g, b, &[Story(id)]);
    for step in path.split_whitespace() {
        let dir = match step {
            "N" => North,
            "S" => South,
            "E" => East,
            "W" => West,
            _ => {
                work(g, b, step);
                continue;
            }
        };
        play(g, b, &[Walk(dir)]);
    }
    play(g, b, &[Extract]);
    assert!(g.story.finished.contains(&id), "{id}");
    reject(g, b, Story(id));
}
fn between(g: &mut Game, b: &Book, q: u32) {
    match q {
        41 => {
            journey(g, b, 402, "cool E shade S E seed E");
            journey(
                g,
                b,
                403,
                if g.story.decisions.contains("prop_cart") {
                    "E S rails N rope N E E S patched survey_repaired"
                } else {
                    "E rope N E E S surveyed"
                },
            );
            journey(g, b, 404, "portage E public_bay S delivered");
        }
        42 => journey(g, b, 412, "E lamps N rinse_bell E press_bell E shoes"),
        43 => {
            journey(
                g,
                b,
                422,
                if g.story.quests[&42] == Some(2) {
                    "E borrow prime E evac_bath"
                } else {
                    "E prime E evac_bath"
                },
            );
            eprintln!("end III {} {}", g.xp, b.progression.earned(g.xp));
            journey(g, b, 423, "E wheel_off axle E N W witness");
        }
        44 => journey(
            g,
            b,
            432,
            if g.story.quests[&43] == Some(2) {
                "W wagon W joint_guard E E N"
            } else {
                "E decoy N chapel W"
            },
        ),
        45 => {
            journey(g, b, 442, "beds E drop_rail S E mill");
            if g.hero.class == "mage" && g.hero.level >= 16 {
                let mut fight = g.clone();
                play(&mut fight, b, &[Story(443)]);
                work(&mut fight, b, "caught");
                play(&mut fight, b, &[Walk(East), Walk(East)]);
                // Companions can win initiative. Wait for the mage's own turn.
                while let Some(ally) = fight.acting_companion() {
                    let Context::Dungeon(run) = &fight.context else {
                        panic!()
                    };
                    let battle = run.encounter.as_ref().unwrap();
                    assert!(battle.round == 1 && ally.hero.hp > 0);
                    let defend = Decide(Decision {
                        encounter: battle.room,
                        skill: Skill::Defend,
                        targets: [0, 0],
                    });
                    play(&mut fight, b, &[defend]);
                }
                let Context::Dungeon(run) = &fight.context else {
                    panic!()
                };
                let battle = run.encounter.as_ref().unwrap();
                assert!(
                    !battle.wiped(),
                    "guard formation wiped before command: {:?}",
                    battle.log
                );
                let rules = b.classes.iter().find(|c| c.id == fight.hero.class).unwrap();
                let choices = battle
                    .choices(&fight.hero, rules, b, &Default::default())
                    .unwrap();
                let spell = choices
                    .iter()
                    .filter(|a| {
                        matches!(a.skill, Skill::Ability(_))
                            && a.dice.is_some()
                            && matches!(a.aim, Aim::All | Aim::One)
                            && a.reason(battle, &fight.hero).is_none()
                    })
                    .max_by_key(|a| a.cost)
                    .unwrap();
                let targets = if spell.aim == Aim::All {
                    [0, 0]
                } else {
                    [battle.living().next().unwrap().id, 0]
                };
                eprintln!(
                    "level {} against {} guards: {}",
                    fight.hero.level,
                    battle.living().count(),
                    spell.name
                );
                let cast = Decide(Decision {
                    encounter: battle.room,
                    skill: spell.skill,
                    targets,
                });
                play(&mut fight, b, &[cast]);
            }
            if g.hero.class == "warrior" {
                play(g, b, &[Story(443)]);
                work(g, b, "caught");
                play(g, b, &[Walk(East), Walk(North)]);
                work(g, b, "crew");
                play(g, b, &[Walk(South), Talk(47)]);
                discuss(
                    g,
                    b,
                    "child term winter nursery mill family refusal answer intervene",
                );
                play(g, b, &[Leave]);
                work(g, b, "sen");
                play(g, b, &[Extract]);
                assert!(g.story.finished.contains(&443));
                reject(g, b, Story(443));
            } else {
                journey(g, b, 443, "caught E N crew S sen");
            }
        }
        _ => {}
    }
}

fn shop(g: &mut Game, b: &Book, q: u32, route: &str, retain: bool) {
    // Price a usable purchase on a branch without changing the
    // funding or choices of the matched campaign replay.
    let stock = &g.inventory.account.consignments;
    let quote = stock.iter().find(|(s, unit)| {
        u64::from(*unit) <= g.gold
            && g.fitting(b, s, false).is_ok()
            && g.load(b).unwrap() + u16::from(s.weight(b).unwrap()) <= g.capacity()
    });
    eprintln!(
        "shop {} {route} {q} gold={} price={}",
        g.hero.class,
        g.gold,
        quote.map_or(0, |v| v.1)
    );
    if let Some((item, price)) = quote {
        let mut buyer = g.clone();
        let buy = Inventory(InventoryAction::Trade(Trade::Buy, item.key, 1, *price));
        reject(
            &mut buyer,
            b,
            Inventory(InventoryAction::Trade(Trade::Buy, item.key, 1, price - 1)),
        );
        play(&mut buyer, b, &[Rest]);
        assert_eq!(buyer.inventory.account.consignments, *stock);
        let preview = buyer.fitting(b, item, false).unwrap();
        play(&mut buyer, b, std::slice::from_ref(&buy));
        reject(&mut buyer, b, buy);
        assert_eq!(buyer.gold, g.gold - u64::from(*price));
        let bought = buyer.inventory.stacks.last().unwrap();
        assert_eq!(bought.roll, item.roll);
        assert_eq!(bought.item, item.item);
        assert_eq!(
            buyer
                .comparison(b, InventoryAction::Equip(bought.key, false))
                .unwrap(),
            preview
        );
        if retain {
            *g = buyer;
            return;
        }
        let sell = Inventory(InventoryAction::Trade(
            Trade::Sell,
            bought.key,
            1,
            bought.sale(&b.market).unwrap(),
        ));
        play(&mut buyer, b, std::slice::from_ref(&sell));
        reject(&mut buyer, b, sell);
        assert!(buyer.gold < g.gold);
    }
}

#[test]
fn quiet_delivery_and_a_clear_ladder_rescue_both_without_the_signal() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let mut g = founder("warrior", &b);
    play(&mut g, &b, &[Talk(10), Leave, Talk(11)]);
    supper(&mut g, &b);
    play(&mut g, &b, &[Talk(6)]);
    discuss(&mut g, &b, "parcel sent");
    play(
        &mut g,
        &b,
        &[
            Leave,
            Story(100),
            Walk(East),
            Talk(6),
            Reply("rope".into()),
            Leave,
            Walk(East),
            Talk(12),
        ],
    );
    reject(&mut g, &b, Reply("signal".into()));
    play(
        &mut g,
        &b,
        &[
            Reply("rope".into()),
            Leave,
            Extract,
            Talk(10),
            Reply("parcel".into()),
            Leave,
            Talk(40),
            Reply("enter_duct".into()),
            Leave,
            Story(401),
            Walk(East),
            Walk(West),
            Extract,
            Story(401),
            Walk(East),
            Interact(0, Verb::Read),
            Walk(North),
            Walk(South),
            Walk(East),
            Walk(East),
            Talk(41),
        ],
    );
    reject(&mut g, &b, Reply("send_fitters".into()));
    discuss(&mut g, &b, "ladder");
    says(&g, &b, "move the beam");
    play(
        &mut g,
        &b,
        &[
            Leave,
            Walk(West),
            Interact(0, Verb::Move),
            Walk(East),
            Talk(41),
        ],
    );
    says(&g, &b, "ladder clear");
    play(
        &mut g,
        &b,
        &[Reply("send_fitters".into()), Leave, Extract, Talk(11)],
    );
    assert_eq!(g.story.quests[&40], Some(3));
    assert!(!g.story.discoveries.contains(&107));
    discuss(&mut g, &b, "examination space");
}

#[test]
fn every_class_can_resolve_the_road_alone_and_return_to_work() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let read = Interact(0, Verb::Read);
    for (index, class) in b.classes.iter().enumerate() {
        for route in ["direct", "early", "spaced"] {
            let full = route != "direct";
            let spaced = route == "spaced";
            eprintln!("route {} {route}", class.id);
            let mut g = founder(&class.id, &b);
            if full {
                journey(&mut g, &b, 101, "E bait S joint E E plank W W N oats");
                if index % 2 == 1 {
                    let key = g.company.as_ref().unwrap().candidates[0].key();
                    play(&mut g, &b, &[Company(CompanyAction::Hire(key, 0))]);
                }
            }
            opening(&mut g, &b);
            let ending = index as u32 % 7 + 1;
            play(
                &mut g,
                &b,
                &[
                    Talk(3),
                    Reply("register".into()),
                    Reply("convoy".into()),
                    Leave,
                ],
            );
            if full {
                journey(
                    &mut g,
                    &b,
                    102,
                    "brass E prop_cart E E answer_pipe sump_open E",
                );
            }
            play(
                &mut g,
                &b,
                &[
                    Story(100),
                    Walk(East),
                    Talk(13),
                    Reply("tally".into()),
                    Leave,
                    Walk(East),
                    Talk(12),
                    Reply("lift".into()),
                    Leave,
                    Extract,
                    Talk(10),
                    Reply("clerk".into()),
                    Leave,
                ],
            );
            let stages = [
                (
                    40,
                    vec![
                        Walk(East),
                        read.clone(),
                        Walk(North),
                        Walk(South),
                        Walk(East),
                        Walk(East),
                    ],
                    if ending == 1 { 2 } else { 1 },
                ),
                (
                    41,
                    vec![
                        Walk(South),
                        read.clone(),
                        Walk(East),
                        Walk(East),
                        read.clone(),
                        Walk(West),
                        Walk(North),
                    ],
                    if ending == 3 { 2 } else { 1 },
                ),
                (
                    42,
                    vec![
                        Walk(West),
                        read.clone(),
                        Walk(South),
                        Walk(East),
                        Walk(South),
                    ],
                    if ending == 4 {
                        3
                    } else if ending == 3 {
                        2
                    } else {
                        1
                    },
                ),
                (
                    43,
                    vec![
                        Walk(North),
                        read.clone(),
                        Walk(West),
                        read.clone(),
                        Walk(East),
                        Walk(East),
                        read.clone(),
                        Walk(North),
                    ],
                    if ending == 3 { 2 } else { 1 },
                ),
                (
                    44,
                    vec![
                        Walk(South),
                        Walk(East),
                        Walk(North),
                        read.clone(),
                        Walk(South),
                        Walk(East),
                    ],
                    if ending == 7 { 3 } else { 1 },
                ),
                (
                    45,
                    vec![
                        Walk(East),
                        read.clone(),
                        Walk(North),
                        Walk(West),
                        read.clone(),
                        Walk(North),
                        Walk(South),
                        Walk(East),
                        Walk(East),
                        Walk(North),
                    ],
                    match ending {
                        2 | 6 => 2,
                        3 => 3,
                        _ => 1,
                    },
                ),
            ];
            for (q, path, choice) in stages {
                if full && q == 42 {
                    start_personal(&mut g, &b);
                }
                if full && q == if spaced { 44 } else { 42 } {
                    finish_personal(&mut g, &b);
                }
                if q == 40 || q == 45 {
                    eprintln!("before quest {q} {} {}", g.xp, b.progression.earned(g.xp));
                }
                if q != 40 {
                    assert!(business(&g, &b, 40).is_empty());
                }
                between(&mut g, &b, q);
                assert_eq!(business(&g, &b, 40), [q]);
                if q == 41 {
                    play(&mut g, &b, &[Talk(40)]);
                    discuss(&mut g, &b, "life ovens kingdom life rain sound life");
                    reject(&mut g, &b, Reply("rain".into()));
                    play(&mut g, &b, &[Leave]);
                    eprintln!("end II {} {}", g.xp, b.progression.earned(g.xp));
                }
                let id = q * 10 + 1;
                play(
                    &mut g,
                    &b,
                    &[
                        Talk(40),
                        Reply(
                            [
                                "enter_duct",
                                "visit_court",
                                "hear_pump_hand",
                                "present_records",
                                "follow_toll_road",
                                "last_shift",
                            ][(q - 40) as usize]
                                .into(),
                        ),
                        Leave,
                        Story(id),
                    ],
                );
                if q == 40 {
                    play(&mut g, &b, &[Walk(East), Walk(West), Extract]);
                    assert!(!g.story.finished.contains(&id));
                    play(&mut g, &b, &[Story(id)]);
                }
                play(&mut g, &b, &path);
                if q == 44 && ending == 7 {
                    play(
                        &mut g,
                        &b,
                        &[
                            Walk(West),
                            Walk(South),
                            Interact(0, Verb::Force),
                            Walk(North),
                            Walk(East),
                        ],
                    );
                }
                play(&mut g, &b, &[Talk(q + 1)]);
                if q == 44 && ending == 7 {
                    discuss(&mut g, &b, "drain");
                    says(&g, &b, "charge is safe");
                }
                if route == "direct" {
                    discuss(
                        &mut g,
                        &b,
                        match q {
                            40 => "rope",
                            41 => "father consent",
                            42 => "winters hearing office",
                            43 => "order seal",
                            45 => "hands_on deeper explore preparation",
                            _ => "",
                        },
                    );
                }
                if q == 45 && class.id == "druid" {
                    // Isolate the harvest from the independent working bypass.
                    let mut garden = g.clone();
                    garden.story.quests.insert(42, Some(2));
                    garden.story.quests.insert(68, Some(1));
                    garden.story.quests.insert(69, None);
                    reject(&mut garden, &b, Reply("relief".into()));
                    garden.story.quests.insert(69, Some(2));
                    reject(&mut garden, &b, Reply("relief".into()));
                    let mut fed = garden.clone();
                    fed.story.quests.insert(69, Some(1));
                    play(&mut fed, &b, &[Reply("relief".into())]);
                    assert!(fed.story.decisions.contains("relief_crews"));
                    let Context::Dungeon(run) = &mut garden.context else {
                        panic!()
                    };
                    let pit = run
                        .rooms
                        .iter()
                        .position(|room| room.archetype == "nest")
                        .unwrap();
                    run.rooms[pit].visited = true;
                    let guard = run.groups.iter_mut().find(|g| g.home == pit).unwrap();
                    guard.resolution = GroupResolution::Victory;
                    guard.members.clear();
                    play(&mut garden, &b, &[Reply("relief".into())]);
                    assert_eq!(garden.story.quests[&69], Some(2));
                }
                if q == 45 {
                    if matches!(ending, 2 | 6) {
                        play(
                            &mut g,
                            &b,
                            &[Reply("independent".into()), Reply("patients".into())],
                        );
                    }
                    if matches!(ending, 5 | 6) {
                        play(&mut g, &b, &[Reply("relief".into())]);
                    }
                }
                play(&mut g, &b, &[finish(&b, q, choice), Leave]);
                if q == 40 && index == 0 {
                    let mut interrupted = g.clone();
                    play(
                        &mut interrupted,
                        &b,
                        &[
                            Abandon,
                            Story(id),
                            Walk(East),
                            Walk(East),
                            Walk(East),
                            Talk(41),
                        ],
                    );
                    reject(&mut interrupted, &b, Reply("haul".into()));
                    play(&mut interrupted, &b, &[Leave, Extract]);
                    assert_eq!(interrupted.story.quests[&40], Some(choice));
                    assert!(interrupted.story.finished.contains(&id));
                }
                play(&mut g, &b, &[Extract]);
                assert!(g.story.finished.contains(&id));
                assert!(g.record.receipt.as_ref().unwrap().story.iter().any(|s| s
                    == &g.company.iter().flat_map(|t| t.active()).fold(
                        String::from("Company · You"),
                        |line, m| format!("{line} · {}", m.name)
                    )));
                reject(&mut g, &b, Story(id));
                reject(&mut g, &b, Extract);
                if q == 40 {
                    if choice == 2 {
                        reject(&mut g, &b, Talk(11));
                    } else {
                        play(&mut g, &b, &[Talk(11)]);
                        reject(&mut g, &b, Reply("answer_tap".into()));
                        discuss(&mut g, &b, "examination boots");
                        play(&mut g, &b, &[Leave]);
                    }
                }
                shop(&mut g, &b, q, route, spaced);
                let level = b.progression.earned(g.xp);
                if level > g.hero.level {
                    play(
                        &mut g,
                        &b,
                        &[Company(CompanyAction::Advance(
                            0,
                            level,
                            Default::default(),
                        ))],
                    );
                }
            }
            assert_eq!(business(&g, &b, 40), [46]);
            play(
                &mut g,
                &b,
                &[
                    Talk(40),
                    Reply("call_delegates".into()),
                    Reply("settle".into()),
                ],
            );
            if ending != 3 {
                reject(&mut g, &b, Reply("crown".into()));
            }
            assert!(b.progression.earned(g.xp) >= 16);
            eprintln!("before crossing {} {}", g.xp, b.progression.earned(g.xp));
            let choice = ending;
            play(
                &mut g,
                &b,
                &[
                    Reply(
                        [
                            "seal",
                            "delegate",
                            "crown",
                            "hearings",
                            "free_and_seal",
                            "free_and_open",
                            "evacuate",
                        ][(choice - 1) as usize]
                            .into(),
                    ),
                    Leave,
                ],
            );
            assert_eq!(g.story.quests[&46], None);
            play(&mut g, &b, &[Story(461)]);
            work(&mut g, &b, "safe");
            play(&mut g, &b, &[Walk(East), Walk(West), Extract, Talk(40)]);
            reject(&mut g, &b, Reply("settle".into()));
            play(&mut g, &b, &[Leave, Story(461), Walk(East), Walk(East)]);
            work(&mut g, &b, "orders");
            let job = [
                "closing", "midwife", "convoy", "terms", "empty", "both", "child",
            ][(choice - 1) as usize];
            for _ in 2..choice {
                play(&mut g, &b, &[Walk(East)])
            }
            if choice == 1 {
                play(&mut g, &b, &[Walk(West)])
            }
            play(&mut g, &b, &[Walk(South)]);
            work(&mut g, &b, &format!("step_{job}"));
            match choice {
                2 | 5 => play(&mut g, &b, &[Walk(South)]),
                3 | 4 | 7 => {
                    play(&mut g, &b, &[Walk(North)]);
                    work(
                        &mut g,
                        &b,
                        match choice {
                            3 => "escort_wagon",
                            4 => "deposition",
                            _ => "back_count",
                        },
                    );
                    play(&mut g, &b, &[Walk(South)]);
                    if choice == 7 {
                        play(&mut g, &b, &[Walk(South)]);
                    }
                }
                _ => {}
            }
            if choice == 5 {
                work(&mut g, &b, "adult_shift");
                play(&mut g, &b, &[Walk(North)])
            }
            work(&mut g, &b, job);
            if matches!(choice, 2 | 7) {
                play(&mut g, &b, &[Walk(North)])
            }
            play(&mut g, &b, &[Walk(North)]);
            for _ in choice..3 {
                play(&mut g, &b, &[Walk(East)])
            }
            for _ in 3..choice {
                play(&mut g, &b, &[Walk(West)])
            }
            play(&mut g, &b, &[Walk(North)]);
            work(&mut g, &b, "signal");
            play(&mut g, &b, &[Extract]);
            assert!(g.homecoming(&b).is_some());
            play(&mut g, &b, &[Arrive]);
            reject(&mut g, &b, Story(461));
            assert!(business(&g, &b, 40).is_empty());
            play(&mut g, &b, &[Talk(10)]);
            says(
                &g,
                &b,
                if ending == 1 {
                    "brass heels"
                } else {
                    "beside Brin"
                },
            );
            play(&mut g, &b, &[Leave]);
            play(&mut g, &b, &[Talk(40)]);
            discuss(&mut g, &b, "orin sick lanterns home");
            let letters = [
                "read_sealed_letter",
                "read_delegates_letter",
                "read_crown_letter",
                "read_hearings_letter",
                "read_crews_letter",
                "read_open_letter",
                "read_evacuation_letter",
            ];
            for (i, key) in letters.iter().enumerate() {
                if i + 1 == choice as usize {
                    discuss(&mut g, &b, key);
                } else {
                    reject(&mut g, &b, Reply((*key).into()));
                }
            }
            play(&mut g, &b, &[Leave]);
            if ending != 1 {
                play(&mut g, &b, &[Talk(11)]);
                reject(&mut g, &b, Reply("examination".into()));
                discuss(&mut g, &b, "shaft tell_orin answer_tap");
                play(&mut g, &b, &[Leave]);
            }
            for regular in 1..=6 {
                play(&mut g, &b, &[Talk(regular)]);
                discuss(
                    &mut g,
                    &b,
                    if regular == 1 {
                        "below mirrors"
                    } else {
                        "below"
                    },
                );
                reject(&mut g, &b, Reply("below".into()));
                play(&mut g, &b, &[Leave]);
            }
            eprintln!(
                "{} full={full} {} XP level {}",
                class.id,
                g.xp,
                b.progression.earned(g.xp)
            );
            assert_eq!(g.story.quests[&46], Some(choice));
            assert!(g.postings(&b).iter().any(|o| {
                o.spec
                    .quest
                    .as_ref()
                    .unwrap()
                    .source
                    .is_some_and(|s| s >= 10)
            }));
            if !full {
                let mut later = g.clone();
                start_personal(&mut later, &b);
                finish_personal(&mut later, &b);
                assert_eq!(later.story.quests[&46], Some(choice));
                reject(&mut later, &b, Story(461));
            }
            let job = g.board().unwrap()[0].id;
            play(&mut g, &b, &[Depart(job)]);
        }
    }
}

#[test]
fn founders_revisit_their_own_witnesses() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    for (q, class, path) in commissions() {
        let mut g = founder(class, &b);
        opening(&mut g, &b);
        assert_eq!(business(&g, &b, q), [q]);
        play(
            &mut g,
            &b,
            &[Talk(q), Reply("brief".into()), Leave, Story(q * 10)],
        );
        play(&mut g, &b, &path);
        if q == 70 {
            play(&mut g, &b, &[Talk(71)]);
            says(&g, &b, "Leave our name out");
            let stage = g.conversation(&b).unwrap();
            assert_eq!(stage.choices.len(), 3);
            assert!(
                stage
                    .choices
                    .iter()
                    .all(|(_, label, _)| !label.contains('?'))
            );
            play(&mut g, &b, &[Leave]);
            assert_eq!(g.story.quests[&70], None);
        }
        if matches!(q, 60 | 62 | 72) {
            let check = Reply("detail".into());
            play(&mut g, &b, &[Talk(q + 1), check.clone()]);
            let after = g.clone();
            play(&mut g, &b, &[check]);
            assert_eq!(after, g);
            play(&mut g, &b, &[Leave]);
        }
        for choice in 1..=if q == 70 { 3 } else { 2 } {
            let mut branch = g.clone();
            play(&mut branch, &b, &[Talk(q + 1), finish(&b, q, choice)]);
            if matches!((q, choice), (64 | 66, 2) | (70, _) | (74, 1)) {
                let first = branch.conversation(&b).unwrap().lines;
                play(&mut branch, &b, &[Leave, Talk(q + 1)]);
                let revisit = branch.conversation(&b).unwrap();
                assert_ne!(revisit.lines, first);
                assert!(revisit.choices.is_empty());
                assert_eq!(branch.story.quests[&q], Some(choice));
            }
            play(&mut branch, &b, &[Leave, Extract]);
            assert_eq!(business(&branch, &b, q), [q + 1]);
            play(&mut branch, &b, &[Talk(q)]);
            if (q == 68 && choice == 1) || q == 70 {
                let mut alternate = branch.clone();
                play(&mut alternate, &b, &[finish(&b, q + 1, 2)]);
                assert_eq!(alternate.story.quests[&q], Some(choice));
                assert_eq!(alternate.story.quests[&(q + 1)], Some(2));
                if q == 70 {
                    let text = alternate.conversation(&b).unwrap().lines;
                    assert!(text[0].text().contains("Linnet"));
                    assert!(!text[0].text().contains("glazier"));
                }
            }
            if choice != 1 {
                reject(&mut branch, &b, finish(&b, q + 1, 1));
            }
            let choice = choice.min(2);
            play(&mut branch, &b, &[finish(&b, q + 1, choice), Leave]);
            assert!(business(&branch, &b, q).is_empty());
            assert_eq!(branch.story.quests[&(q + 1)], Some(choice));
            reject(&mut branch, &b, Story(q * 10));
        }
    }
}

fn commissions() -> [(u32, &'static str, Vec<Command>); 8] {
    let read = Interact(0, Verb::Read);
    [
        (
            60,
            "warrior",
            vec![
                Walk(East),
                read.clone(),
                Walk(North),
                Walk(South),
                Walk(East),
            ],
        ),
        (62, "paladin", vec![Walk(North), read.clone(), Walk(East)]),
        (
            64,
            "ranger",
            vec![
                Walk(West),
                Walk(West),
                Walk(North),
                Interact(0, Verb::Force),
                Walk(East),
            ],
        ),
        (
            66,
            "cleric",
            vec![
                Walk(East),
                read.clone(),
                Walk(South),
                Walk(East),
                Walk(North),
                Walk(South),
            ],
        ),
        (
            68,
            "druid",
            vec![
                Walk(East),
                Walk(East),
                Walk(West),
                Walk(South),
                Interact(0, Verb::Force),
                Walk(East),
            ],
        ),
        (
            70,
            "bard",
            vec![Walk(South), read.clone(), Walk(West), Walk(North)],
        ),
        (
            72,
            "rogue",
            vec![
                Walk(West),
                read.clone(),
                Walk(South),
                Walk(East),
                Walk(East),
                Interact(0, Verb::Force),
                Walk(West),
            ],
        ),
        (
            74,
            "mage",
            vec![
                Walk(East),
                read.clone(),
                Walk(East),
                read,
                Walk(North),
                Walk(West),
            ],
        ),
    ]
}
fn start_personal(g: &mut Game, b: &Book) {
    if g.hero.class == "warlock" {
        assert_eq!(business(g, b, 20), [20]);
        play(
            g,
            b,
            &[
                Talk(20),
                Reply("commission".into()),
                Leave,
                Story(200),
                Walk(East),
                Take,
                Interact(0, Verb::Read),
                Talk(21),
                Reply("mark".into()),
                Reply("handwriting".into()),
            ],
        );
        let reply = if g.story.discoveries.contains(&202) {
            "compare_seals"
        } else {
            "feel_mark"
        };
        play(g, b, &[Reply(reply.into()), Leave, Extract]);
        assert_eq!(business(g, b, 20), [20]);
        play(g, b, &[Talk(20), Reply("substitute".into()), Leave]);
        assert_eq!(business(g, b, 21), [21]);
        play(g, b, &[Talk(21), Reply("dawn".into()), Leave]);
        assert_eq!(business(g, b, 21), [22]);
        play(g, b, &[Talk(21), Reply("again".into()), Leave]);
        assert!(business(g, b, 21).is_empty());
        play(g, b, &[Talk(20), Reply("bond_crew".into()), Leave]);
        assert_eq!(business(g, b, 21), [22]);
        play(g, b, &[Talk(21), Reply("crew".into()), Leave]);
        assert!(business(g, b, 21).is_empty());
        play(g, b, &[Talk(20)]);
        says(g, b, "watch house");
        play(g, b, &[Leave]);
        return;
    }
    let (q, _, path) = commissions()
        .into_iter()
        .find(|(_, class, _)| *class == g.hero.class)
        .unwrap();
    play(
        g,
        b,
        &[Talk(q), Reply("brief".into()), Leave, Story(q * 10)],
    );
    play(g, b, &path);
    play(
        g,
        b,
        &[
            Talk(q + 1),
            finish(b, q, 1),
            Leave,
            Extract,
            Talk(q),
            finish(b, q + 1, 1),
            Leave,
        ],
    );
}
fn finish_personal(g: &mut Game, b: &Book) {
    if g.hero.class == "warlock" {
        play(g, b, &[Story(201)]);
        work(g, b, "timing");
        play(g, b, &[Walk(East), Talk(48), Reply("shop".into()), Leave]);
        work(g, b, "cover");
        play(g, b, &[Extract]);
        journey(g, b, 202, "undertaking E hear_call E deny");
        play(g, b, &[Talk(21), Reply("account".into()), Leave]);
        return;
    }
    let (q, _, _) = commissions()
        .into_iter()
        .find(|(_, class, _)| *class == g.hero.class)
        .unwrap();
    match q {
        60 => {
            journey(g, b, 601, "pairs W S S E E N carried");
            journey(g, b, 602, "refuse E section");
        }
        62 => {
            journey(g, b, 621, "S boil N E dorm S nurses");
            journey(g, b, 622, "dirty E reform");
        }
        64 => {
            journey(g, b, 641, "does chaff S E tested flooded");
            journey(g, b, 642, "N E downwind E S high_road");
        }
        66 => journey(g, b, 661, "quiet E wait exclude S rehear"),
        68 => journey(g, b, 681, "branch E roses S E stock E N mixed"),
        70 => {
            journey(g, b, 701, "oar E permission answer_song N counter");
            journey(g, b, 702, "march E join S audience");
        }
        72 => {
            play(g, b, &[Story(721)]);
            work(g, b, "license");
            play(g, b, &[Walk(East)]);
            work(g, b, "drops");
            let gold = g.gold;
            work(g, b, "heavy");
            assert_eq!(g.gold, gold + 35);
            reject(g, b, Walk(East));
            play(g, b, &[Walk(West), Extract, Story(721), Walk(East)]);
            assert_eq!(g.gold, gold + 35);
            reject(g, b, Walk(East));
            play(g, b, &[Walk(South)]);
            assert!(!g.field_actions(b).any(|w| w.id == "decoy_exit"));
            work(g, b, "bribe");
            assert_eq!(g.gold, gold + 25);
            play(g, b, &[Extract]);
            journey(g, b, 722, "porter_relay E smuggle");
        }
        74 => {
            journey(g, b, 741, "hum E braced pulse N N E E pool");
            journey(g, b, 742, "east_load E mine_brake W west_load W selective");
        }
        _ => unreachable!(),
    }
    play(g, b, &[Talk(q), Reply("account".into()), Leave]);
}

#[test]
fn relief_column_only_reveals_the_chosen_approach() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let mut base = founder("warrior", &b);
    base.story.finished.insert(401);
    base.story.quests.insert(61, Some(1));
    play(&mut base, &b, &[Story(601)]);
    let visible = |g: &Game| {
        let Context::Dungeon(r) = &g.context else {
            panic!()
        };
        r.groups
            .iter()
            .filter(|group| g.can_observe(&b, group.location))
            .map(|group| group.lead.clone())
            .collect::<Vec<_>>()
    };
    assert!(visible(&base).is_empty());
    for (order, enemy) in [
        ("shields", Some("brute")),
        ("lift_wagon", Some("slinger")),
        ("pairs", None),
    ] {
        let mut game = base.clone();
        work(&mut game, &b, order);
        let resumed: Game = serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
        assert!(resumed.valid_world(&b));
        assert_eq!(
            visible(&resumed),
            enemy.into_iter().collect::<Vec<_>>(),
            "{order}"
        );
    }
}

fn room_text<'a>(g: &Game, b: &'a Book) -> &'a str {
    let Context::Dungeon(run) = &g.context else {
        panic!()
    };
    let chamber = run
        .spec
        .adventure(b)
        .unwrap()
        .rooms
        .iter()
        .find(|r| r.id == run.rooms[run.position].archetype)
        .unwrap();
    ConditionalText::select(&chamber.descriptions, g).unwrap_or(&chamber.description)
}

#[test]
fn miners_reunite_on_the_steps_and_stay_out_of_the_store() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let mut g = founder("warrior", &b);
    g.story.quests.insert(11, Some(1));
    play(&mut g, &b, &[Story(102)]);
    work(&mut g, &b, "brass");
    play(&mut g, &b, &[Walk(East)]);
    work(&mut g, &b, "prop_cart");
    play(&mut g, &b, &[Walk(East)]);
    assert!(room_text(&g, &b).contains("My mate"));
    play(&mut g, &b, &[Walk(North), Walk(South)]);
    assert!(room_text(&g, &b).contains("two miners"));
    play(&mut g, &b, &[Walk(North)]);
    assert!(room_text(&g, &b).contains("south to the steps"));
}

#[test]
fn the_painted_landings_count_up_from_the_river() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let mut g = founder("ranger", &b);
    g.story.finished.insert(402);
    play(&mut g, &b, &[Story(403)]);
    assert!(room_text(&g, &b).contains("Across the shaft they counted up"));
    play(&mut g, &b, &[Walk(East)]);
    work(&mut g, &b, "rope");
    play(&mut g, &b, &[Walk(North), Walk(East)]);
    assert!(room_text(&g, &b).contains("climbs east"));
    play(&mut g, &b, &[Walk(East)]);
    assert!(room_text(&g, &b).contains("painted 18"));
    play(&mut g, &b, &[Walk(South)]);
    assert!(room_text(&g, &b).contains("painted 17"));
}

#[test]
fn relief_and_custody_open_distinct_approaches() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let base = founder("bard", &b);
    for (i, route, entry) in [
        (1, "E fence S delivered", East),
        (2, "N watch E E S S W delivered", North),
        (3, "W unload_open false_drop S S E E N delivered", West),
        (4, "S relay E delivered", South),
    ] {
        let mut g = base.clone();
        g.story.finished.insert(403);
        g.story.decisions.insert("wide".into());
        g.story.quests.insert(11, Some(i));
        let mut probe = g.clone();
        play(&mut probe, &b, &[Story(404)]);
        for d in [North, South, East, West] {
            if d != entry {
                reject(&mut probe, &b, Walk(d));
            }
        }
        if i == 3 {
            play(&mut probe, &b, &[Walk(West)]);
            work(&mut probe, &b, "unload_open");
            let to_hatch = [Walk(South), Walk(South), Walk(East), Walk(East)];
            play(&mut probe, &b, &to_hatch);
            reject(&mut probe, &b, Walk(North));
            assert!(room_text(&probe, &b).contains("back to Nett"));
            play(
                &mut probe,
                &b,
                &[Walk(West), Walk(West), Walk(North), Walk(North)],
            );
            work(&mut probe, &b, "false_drop");
            play(&mut probe, &b, &to_hatch);
            assert!(room_text(&probe, &b).contains("points north"));
            play(&mut probe, &b, &[Walk(North)]);
        }
        journey(&mut g, &b, 404, route);
    }
    for (i, route) in [
        (1, "E decoy N hide W"),
        (2, "W wagon W withdraw E E N"),
        (3, "S sound tow S bags N N N"),
    ] {
        let mut g = base.clone();
        g.story.finished.insert(431);
        g.story.quests.insert(43, Some(i));
        if i == 3 {
            let mut probe = g.clone();
            play(&mut probe, &b, &[Story(432), Walk(South)]);
            let depth = probe.field_actions(&b).find(|w| w.id == "sound").unwrap();
            assert_eq!(depth.verb, Verb::Investigate);
            assert!(depth.hint.starts_with("Investigate"));
        }
        journey(&mut g, &b, 432, route);
        assert_eq!(g.story.quests[&43], Some(i));
    }
}

#[test]
fn waiting_bearers_can_be_helped_once_in_the_kitchens() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let mut g = founder("warrior", &b);
    g.story.finished.insert(441);
    play(&mut g, &b, &[Story(442)]);
    work(&mut g, &b, "beds");
    play(&mut g, &b, &[Walk(North)]);
    let Context::Dungeon(run) = &g.context else {
        panic!()
    };
    let room = &run.rooms[run.position];
    assert_eq!(room.archetype, "kitchens");
    let index = g.field_actions(&b).position(|w| w.id == "second").unwrap();
    let help = Interact((room.objects.len() + index) as u8, Verb::Help);
    play(&mut g, &b, std::slice::from_ref(&help));
    assert!(g.story.decisions.contains("second"));
    reject(&mut g, &b, help);
}

#[test]
fn field_work_survives_withdrawal_and_rejects_spent_or_unaffordable_actions() {
    let registry = termyra_content::load(ROOT).unwrap();
    let mut b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let site = b.adventures.iter_mut().find(|a| a.id == 102).unwrap();
    site.id = 9102;
    site.name = "The trial yard".into();
    let mut results = BTreeSet::new();
    for seed in 0..32 {
        if results.len() == 2 {
            break;
        }
        let mut g = seeded("ranger", &b, seed);
        g.story.quests.insert(11, Some(4));
        g.gold = 2;
        play(&mut g, &b, &[Story(9102)]);
        reject(&mut g, &b, Interact(1, Verb::Help));
        reject(&mut g, &b, Walk(East));
        work(&mut g, &b, "brass");
        reject(&mut g, &b, Interact(0, Verb::Secure));
        play(&mut g, &b, &[Walk(East)]);
        work(&mut g, &b, "prop_cart");
        play(&mut g, &b, &[Walk(East), Walk(East)]);
        let mut trial = g;
        play(&mut trial, &b, &[Interact(0, Verb::Investigate)]);
        reject(&mut trial, &b, Interact(0, Verb::Investigate));
        let success = trial.story.decisions.contains("quiet_drain");
        results.insert(success);
        if !success {
            play(&mut trial, &b, &[Walk(South), Walk(North)]);
        }
        work(&mut trial, &b, "sump_open");
        play(
            &mut trial,
            &b,
            &[
                Abandon,
                Story(9102),
                Walk(East),
                Walk(East),
                Walk(East),
                Walk(East),
                Extract,
            ],
        );
        assert_eq!(trial.story.quests[&1102], Some(1));
    }
    assert_eq!(results.len(), 2);
}

#[test]
fn bait_and_a_cleared_nest_give_different_return_paths() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let mut g = founder("warrior", &b);
    play(&mut g, &b, &[Story(101), Walk(East)]);
    let mut quiet = g.clone();
    work(&mut quiet, &b, "bait");
    reject(&mut quiet, &b, Walk(East));
    play(&mut quiet, &b, &[Walk(South), Walk(East)]);
    play(&mut g, &b, &[Walk(East)]);
    for _ in 0..32 {
        let Context::Dungeon(run) = &g.context else {
            panic!()
        };
        let Some(encounter) = &run.encounter else {
            break;
        };
        let attack = Decide(Decision {
            encounter: encounter.room,
            skill: Skill::Weapon,
            targets: [encounter.living().next().unwrap().id, 0],
        });
        play(&mut g, &b, &[attack]);
    }
    assert!(g.story.decisions.contains("defeated_nest"));
    play(&mut g, &b, &[Walk(West), Walk(West), Extract]);
    let xp = g.xp;
    assert!(xp > 0);
    play(&mut g, &b, &[Story(101), Walk(East), Walk(East)]);
    let mut corrupt = g.clone();
    corrupt.story.decisions.remove("defeated_nest");
    assert!(!corrupt.valid_world(&b));
    reject(&mut g, &b, Walk(South));
    play(
        &mut g,
        &b,
        &[Walk(East), Walk(West), Walk(West), Walk(West), Extract],
    );
    assert_eq!(g.xp, xp);
}

#[test]
fn permission_and_investigation_open_noncombat_routes() {
    let registry = termyra_content::load(ROOT).unwrap();
    let b = termyra_content::load_play(ROOT, registry.data()).unwrap();
    let mut bard = founder("bard", &b);
    bard.story.quests.insert(70, Some(2));
    bard.story.quests.insert(71, Some(1));
    journey(
        &mut bard,
        &b,
        701,
        "oar E private_song answer_song N patron_name",
    );
    journey(&mut bard, &b, 702, "march E pause_song S audience");

    let mut warlock = founder("warlock", &b);
    warlock.story.finished.insert(201);
    warlock.story.quests.insert(22, Some(1));
    warlock.story.decisions.insert("shutter_code".into());
    journey(&mut warlock, &b, 202, "undertaking E countercall E deny");

    let mut results = BTreeSet::new();
    for seed in 0..64 {
        let mut g = seeded("mage", &b, seed);
        g.story.finished.insert(741);
        g.story.quests.insert(75, Some(1));
        play(&mut g, &b, &[Story(742)]);
        attempt(&mut g, &b, "harmonics");
        let shortcut = g.story.decisions.contains("harmonics");
        assert_eq!(g.field_actions(&b).any(|w| w.id == "west_load"), shortcut);
        if !shortcut {
            work(&mut g, &b, "east_load");
            play(&mut g, &b, &[Walk(East)]);
            work(&mut g, &b, "mine_brake");
            play(&mut g, &b, &[Walk(West)]);
        }
        work(&mut g, &b, "west_load");
        play(&mut g, &b, &[Walk(West)]);
        work(&mut g, &b, "selective");
        play(&mut g, &b, &[Extract]);
        assert!(g.story.finished.contains(&742));
        results.insert(shortcut);
        if results.len() == 2 {
            break;
        }
    }
    assert_eq!(results.len(), 2);
}

/// Exercise the actual entry predicates, selected responses and save transitions.
/// Run with --nocapture to read the three routes in player order.
#[test]
fn lastbridge_visits_and_interruptions() {
    use game_rules::combat::Utterance::*;
    let registry = termyra_content::load(ROOT).unwrap();
    let data = registry.data();
    let b = termyra_content::load_play(ROOT, data).unwrap();
    for (race, class, background, job) in [
        ("halfling", "warlock", "gravekeeper", Some("plank")),
        ("goblin", "cleric", "soldier", Some("arch")),
        ("human", "warrior", "acolyte", None),
    ] {
        let build = data.recommend(race, class, Some(background)).unwrap();
        let (actor, grants) = data.resolve(&build).unwrap();
        let kit = b.classes.iter().find(|k| k.id == class).unwrap();
        let mut h = Hero::initialize(&actor, &grants, 1, kit, &b).unwrap();
        h.origin = b.guide.background(&build);
        let mut g = Game::new(h, 31, &b);
        g.initialize_inventory(
            &b,
            &grants.iter().map(|i| i.item.clone()).collect::<Vec<_>>(),
        )
        .unwrap();
        g.story.opening = true;
        println!(
            "# {race} · {background} · {class}\n\n{}\n",
            b.guide.opening(&g.hero).unwrap().join("\n\n")
        );
        play(&mut g, &b, &[Arrive]);
        let visit = |g: &mut Game, id, keys: &str| {
            play(g, &b, &[Talk(id)]);
            println!("## {}\n", g.conversation(&b).unwrap().person.name);
            let mut replies = keys.split_whitespace();
            loop {
                let x = g.conversation(&b).unwrap();
                for line in &x.lines {
                    match line {
                        Speech(t) => println!("**{}**  {t}\n", x.person.name),
                        Guest { speaker, text } => println!("**{speaker}**  {text}\n"),
                        PlayerSpeech(t) => println!("**You**  {t}\n"),
                        Narration(t) | PlayerAction(t) | Action(t) => println!("_{t}_\n"),
                    }
                }
                let Some(key) = replies.next() else { break };
                let choice = x
                    .choices
                    .iter()
                    .find(|v| v.0 == key)
                    .unwrap_or_else(|| panic!("{key} at {:?}", g.story.conversation));
                println!("> {}\n", choice.1);
                play(g, &b, &[Reply(key.into())]);
            }
            play(g, &b, &[Leave]);
        };
        if class == "warlock" {
            visit(
                &mut g,
                1,
                "brown_horse saddle racers frost shift witness ringing reach mother yard_families leave_it whistle promise",
            );
            visit(&mut g, 4, "graves unknown question");
            visit(&mut g, 4, "cat");
            visit(&mut g, 1, "pans");
            visit(&mut g, 11, "fog driver");
            visit(&mut g, 10, "surgeon patient case appetite finger");
            visit(
                &mut g,
                11,
                "finger wolf door_wolf tapping try join_supper return",
            );
        }
        if let Some(route) = job {
            let a = b.adventures.iter().find(|a| a.id == 101).unwrap();
            assert!(a.available(&g, &b));
            println!("## {}\n\n{}\n", a.name, a.description);
            play(&mut g, &b, &[Story(101)]);
            for step in ["E", "bait", "S", "joint", "E", "E", route, "W", "W", "N"] {
                let Context::Dungeon(run) = &g.context else {
                    panic!()
                };
                let room = a
                    .rooms
                    .iter()
                    .find(|r| r.at == run.rooms[run.position].at)
                    .unwrap();
                println!(
                    "**{}**  {}\n",
                    room.name,
                    ConditionalText::select(&room.descriptions, &g).unwrap_or(&room.description)
                );
                match step {
                    "E" => play(&mut g, &b, &[Walk(East)]),
                    "W" => play(&mut g, &b, &[Walk(West)]),
                    "S" => play(&mut g, &b, &[Walk(South)]),
                    "N" => play(&mut g, &b, &[Walk(North)]),
                    _ => {
                        let w = g.field_actions(&b).find(|w| w.id == step).unwrap();
                        println!("> {:?} {}\n\n{}\n", w.verb, w.name, w.result);
                        work(&mut g, &b, step);
                    }
                }
            }
            if route == "plank" {
                let w = g.field_actions(&b).find(|w| w.id == "oats").unwrap();
                println!("> Help {}\n\n{}\n", w.name, w.result);
                work(&mut g, &b, "oats");
            }
            play(&mut g, &b, &[Extract]);
            println!(
                "{}\n",
                g.record.receipt.as_ref().unwrap().story.join("\n\n")
            );
            assert_eq!(
                g.story.quests[&1101],
                Some(if route == "plank" { 1 } else { 2 })
            );
        }
        if class != "warlock" {
            assert!(g.story.met.is_empty());
            visit(&mut g, 10, "meal");
        }
        let mut interrupted = g.clone();
        play(
            &mut interrupted,
            &b,
            &[
                Talk(11),
                Reply("join_supper".into()),
                Reply("sit_down".into()),
            ],
        );
        let mut invitation = interrupted.clone();
        discuss(&mut invitation, &b, "company");
        play(&mut invitation, &b, &[Leave, Leave]);
        reject(&mut invitation, &b, Talk(10));
        discuss(&mut invitation, &b, "company wait");
        play(&mut invitation, &b, &[Leave]);
        reject(&mut invitation, &b, Reply("company".into()));
        discuss(&mut invitation, &b, "quiet bench departure");
        assert!(invitation.story.discoveries.contains(&100));
        for key in ["quiet", "door", "departure"] {
            play(&mut interrupted, &b, &[Leave, Leave]);
            reject(&mut interrupted, &b, Talk(10));
            reject(&mut interrupted, &b, Story(101));
            reject(&mut interrupted, &b, Reply("join_supper".into()));
            if key != "quiet" {
                reject(&mut interrupted, &b, Reply("earthquake".into()));
            }
            play(&mut interrupted, &b, &[Reply(key.into())]);
        }
        assert!(interrupted.story.discoveries.contains(&100));
        visit(
            &mut g,
            11,
            if job.is_some() {
                "join_supper sit_down earthquake bench departure"
            } else {
                "join_supper sit_down company roof quiet door departure"
            },
        );
        assert_eq!(g.story.discoveries.contains(&107), class == "warlock");
        reject(&mut g, &b, Story(101));
        if job.is_none() {
            visit(&mut g, 1, "house malt");
            visit(&mut g, 2, "leak stitching");
            visit(&mut g, 3, "goods linen marking");
            visit(&mut g, 4, "verse sing why");
            visit(&mut g, 5, "retired loss flat");
            visit(&mut g, 6, "miller wheelwright saddle");
        }
        if job.is_some() {
            visit(
                &mut g,
                10,
                "shaft hear home hurt people closing mint extent letter promise ask_trust alone",
            );
            assert_eq!(g.story.quests[&11], Some(4));
            play(&mut g, &b, &[Story(102)]);
        } else {
            visit(&mut g, 10, "letter ask_trust consult");
            visit(&mut g, 3, "register hide sums");
            visit(&mut g, 4, "names clean wait");
            visit(&mut g, 6, "parcel office barrel");
            assert_eq!(g.story.quests[&11], None);
            println!("# Alternative endings to the same visit\n");
            for (person, keys, outcome) in [
                (3, "resume_convoy convoy", 1),
                (4, "ask_healers sisters", 2),
                (6, "parcel sent", 3),
                (10, "alone", 4),
            ] {
                let mut route = g.clone();
                visit(&mut route, person, keys);
                assert_eq!(route.story.quests[&11], Some(outcome));
                play(&mut route, &b, &[Story(102)]);
            }
        }
    }
}
