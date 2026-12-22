//! Exercise only shipped definitions and the authoritative command path.
use engine::{
    CharacterId,
    adventure::{Command::*, Direction::*, *},
    combat::{CompanyAction, Decision, Hero, InventoryAction, Skill, Trade},
};
use std::collections::BTreeSet;
const ROOT: &str = "../../content";

fn play(g: &mut Game, b: &Book, commands: &[Command]) {
    for &cmd in commands {
        let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(g).unwrap()).unwrap();
        assert!(restored.valid_world(b), "before {cmd:?}");
        let events = g
            .apply(b, cmd)
            .unwrap_or_else(|err| panic!("{cmd:?} at {:?}: {err:?}", restored.story.conversation));
        assert_eq!(restored.apply(b, cmd).unwrap(), events);
        assert_eq!(g, &restored);
    }
}
fn reject(g: &mut Game, b: &Book, cmd: Command) {
    let before = g.clone();
    assert!(g.apply(b, cmd).is_err());
    assert_eq!(&before, g);
}
fn opening(g: &mut Game, b: &Book) {
    play(
        g,
        b,
        &[
            Talk(10),
            Leave,
            Talk(11),
            Reply(1101),
            Reply(1102),
            Reply(1104),
            Reply(1106),
            Reply(1108),
            Leave,
            Talk(10),
            Reply(1006),
            Reply(1008),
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
        let h = Hero::initialize(&actor, &grants, 1, class, &b.gear).unwrap();
        let mut g = Game::new(h, 31 + index as u64, &b);
        g.hero.origin = b.guide.background(&build);
        g.initialize_inventory(
            &b,
            &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
        )
        .unwrap();
        assert!(g.postings(&b).is_empty());
        let mut asked = g.clone();
        play(&mut asked, &b, &[Talk(1), Reply(3001), Leave, Talk(4)]);
        reject(&mut asked, &b, Reply(3002));
        assert!(asked.story.quests.is_empty());
        let mut breakfast = g.clone();
        play(
            &mut breakfast,
            &b,
            &[
                Talk(1),
                Reply(3001),
                Reply(3004),
                Leave,
                Talk(4),
                Reply(3002),
                Leave,
                Talk(1),
                Reply(3003),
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
            (1, 3, 1201, 1203, 13, 1310, 1301),
            (2, 4, 1211, 1213, 14, 1320, 1302),
            (3, 6, 1221, 1222, 6, 1330, 1303),
            (4, 10, 0, 1003, 0, 0, 1305),
        ] {
            let mut run = g.clone();
            play(&mut run, &b, &[Talk(who)]);
            if ask != 0 {
                play(&mut run, &b, &[Reply(ask)]);
            }
            assert_eq!(run.story.quests[&11], None);
            play(
                &mut run,
                &b,
                &[
                    Reply(send),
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
                play(&mut run, &b, &[Talk(guide), Reply(request), Leave]);
            }
            play(&mut run, &b, &[Walk(East), Talk(12)]);
            for other in [1301, 1302, 1303] {
                if other != choice {
                    reject(&mut run, &b, Reply(other));
                }
            }
            play(&mut run, &b, &[Reply(choice)]);
            if route == 4 {
                play(&mut run, &b, &[Reply(1307)]);
            }
            play(
                &mut run,
                &b,
                &[Leave, Extract, Talk(10), Reply(1020 + route), Leave],
            );
            assert_eq!(run.story.quests[&12], Some(route));
            reject(&mut run, &b, Story(100));
            let work = run.postings(&b);
            assert_eq!(work.len(), usize::from(route != 4));
            assert!(g.postings(&b).is_empty());
            if let Some(e) = work.first() {
                assert_eq!(e.spec.source, Some(route));
                reject(&mut g, &b, Depart(e.id));
                let mut other = run.clone();
                play(&mut other, &b, &[Depart(e.id)]);
                assert!(other.valid_world(&b));
                reject(&mut other, &b, Depart(e.id));
            }
            if route == 4 {
                play(&mut run, &b, &[Talk(10), Reply(1030), Reply(1032), Leave]);
                assert!(run.postings(&b).is_empty());
                play(&mut run, &b, &[Talk(10), Reply(1030), Reply(1031), Leave]);
                let job = run.postings(&b).pop().unwrap();
                assert_eq!(job.spec.source, Some(5));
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
                    reject(&mut attempt, &b, Depart(job.id));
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

fn inheritance(g: &Game, b: &Book) -> u32 {
    let mut game = g.clone();
    play(
        &mut game,
        b,
        &[
            Talk(20),
            Reply(2002),
            Leave,
            Story(200),
            Walk(East),
            Take,
            Talk(21),
        ],
    );
    reject(&mut game, b, Reply(2101));
    play(
        &mut game,
        b,
        &[
            Leave,
            Interact(0, Verb::Read),
            Talk(21),
            Reply(2101),
            Reply(2105),
        ],
    );
    let next = match game.story.conversation.as_ref().unwrap().1.as_str() {
        "handwriting" => 2106,
        "damp" => 2107,
        _ => panic!(),
    };
    play(&mut game, b, &[Reply(next), Leave, Extract, Talk(20)]);
    let before = game.gold;
    for (choice, options) in [
        (2004, vec![2110]),
        (2005, vec![2114]),
        (2006, vec![2115, 2116]),
    ] {
        let mut branch = game.clone();
        play(&mut branch, b, &[Reply(choice), Leave, Talk(21)]);
        assert_eq!(branch.gold, before + if choice == 2004 { 8 } else { 0 });
        assert!(
            !branch
                .inventory
                .stacks
                .iter()
                .any(|s| s.unique == Some(200))
        );
        let ids: BTreeSet<_> = branch.responses(b).iter().map(|r| r.id).collect();
        assert_eq!(ids.contains(&2112), choice == 2005 && next == 2106);
        for id in [2110, 2114, 2115, 2116] {
            assert_eq!(ids.contains(&id), options.contains(&id));
        }
        if choice == 2004 {
            let mut spare = branch.clone();
            reject(&mut spare, b, Reply(2111));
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
            reject(&mut spare, b, Reply(2111));
            play(
                &mut spare,
                b,
                &[
                    Leave,
                    trade(Trade::Favorite, key, 0),
                    Talk(21),
                    Reply(2111),
                    Leave,
                ],
            );
            assert_eq!(spare.story.quests[&21], Some(2));
            assert!(!spare.inventory.stacks.iter().any(|s| s.key == key));
            assert_eq!(spare.postings(b)[0].spec.source, Some(6));
        }
        if choice == 2005 {
            let mut family = branch.clone();
            reject(&mut family, b, Reply(2113));
            play(
                &mut family,
                b,
                &[
                    Leave,
                    Talk(4),
                    Reply(1211),
                    Reply(1213),
                    Leave,
                    Story(100),
                    Walk(East),
                    Talk(14),
                    Reply(1320),
                    Leave,
                    Walk(East),
                    Talk(12),
                    Reply(1302),
                ],
            );
            let mut silent = family.clone();
            play(
                &mut silent,
                b,
                &[Leave, Extract, Talk(10), Reply(1022), Leave, Talk(21)],
            );
            reject(&mut silent, b, Reply(2113));
            play(
                &mut family,
                b,
                &[
                    Reply(1335),
                    Leave,
                    Extract,
                    Talk(10),
                    Reply(1022),
                    Leave,
                    Talk(21),
                    Reply(2113),
                    Leave,
                ],
            );
            assert_eq!(family.story.quests[&21], Some(3));
            assert!(family.story.discoveries.contains(&204));
        }
        if choice == 2005 && next == 2107 {
            let mut witness = branch.clone();
            reject(&mut witness, b, Reply(2117));
            play(
                &mut witness,
                b,
                &[
                    Leave,
                    Talk(4),
                    Reply(3010),
                    Leave,
                    Talk(21),
                    Reply(2117),
                    Leave,
                ],
            );
            assert_eq!(witness.story.quests[&21], Some(3));
        }
        play(&mut branch, b, &[Reply(options[0]), Leave]);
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
    let mut hero = Hero::initialize(&actor, &grants, 1, class, &b.gear).unwrap();
    hero.origin = b.guide.background(&build);
    let mut rescued = false;
    let mut died = false;
    for seed in 0..64 {
        let mut g = Game::new(hero.clone(), seed, &b);
        g.initialize_inventory(
            &b,
            &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
        )
        .unwrap();
        opening(&mut g, &b);
        play(
            &mut g,
            &b,
            &[
                Talk(10),
                Reply(1003),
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
                play(
                    &mut g,
                    &b,
                    &[
                        Walk(South),
                        Walk(East),
                        Talk(12),
                        Reply(1304),
                        Reply(1311),
                        Leave,
                        Extract,
                        Talk(10),
                        Reply(1025),
                        Leave,
                    ],
                );
                assert_eq!(g.story.quests[&12], Some(5));
                assert_eq!(g.postings(&b)[0].spec.source, Some(4));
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
