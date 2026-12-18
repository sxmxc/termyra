//! Service-free presentation fixtures. Never perform an operation returned by dispatch.
use super::*;
use play::{Play, ScreenMode};
use protocol::{creation::*, play::*, roster::*};
use roster::{Mode, Roster};
use social::Focus;

fn profile() -> Preview {
    Preview {
        race: "Human".into(),
        class: "Mage".into(),
        background: "Scholar".into(),
        package: "Ash Staff".into(),
        attributes: [8, 13, 15, 17, 12, 10],
        purchased: [8, 13, 14, 15, 12, 10],
        bonuses: [0, 0, 1, 2, 0, 0],
        modifiers: [-1, 1, 2, 3, 1, 0],
        costs: [0, 5, 7, 9, 4, 2],
        remaining: 0,
        skills: vec!["Arcana".into(), "Investigation".into()],
        choices: vec![],
        traits: vec![],
        items: vec!["Ash Staff".into()],
        proficiencies: vec!["Staves".into()],
        pending: vec![],
        details: None,
    }
}
fn classes() -> Vec<Choice> {
    let disciplines: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../content/play/disciplines/starting.json"
    ))
    .unwrap();
    fn definitions(data: &str) -> Vec<serde_json::Value> {
        serde_json::from_str(data).expect("preview definitions")
    }
    let skills = definitions(include_str!("../../../../content/skills/core.json"));
    let proficiencies = definitions(include_str!(
        "../../../../content/proficiencies/equipment.json"
    ));
    macro_rules! catalog {
        ($($id:literal),*) => {[$((
            include_str!(concat!("../../../../content/classes/", $id, "/class.json")),
            include_str!(concat!("../../../../content/classes/", $id, "/specializations.json")),
            include_str!(concat!("../../../../content/equipment/packages/", $id, ".json")),
        )),*]}
    }
    catalog!(
        "bard", "cleric", "druid", "mage", "paladin", "ranger", "rogue", "warlock", "warrior"
    )
    .into_iter()
    .enumerate()
    .map(|(i, (data, paths, kits))| {
        let v: serde_json::Value = serde_json::from_str(data).expect("class fixture");
        let labels = |key: &str, source: &[serde_json::Value]| {
            v[key]
                .as_array()
                .expect("class choices")
                .iter()
                .map(|id| {
                    let entry = source
                        .iter()
                        .find(|entry| entry["id"] == *id)
                        .expect("catalog entry");
                    entry["display_name"]
                        .as_str()
                        .expect("display name")
                        .to_owned()
                })
                .collect()
        };
        let a = &v["recommended_attributes"]["purchased"];
        Choice {
            index: i as u16,
            name: v["display_name"].as_str().unwrap().into(),
            description: v["description"].as_str().unwrap().into(),
            effects: labels("specializations", &definitions(paths)),
            context: Some(Context::Class {
                training: labels("trained_skills", &skills),
                options: labels("skill_options", &skills),
                packages: labels("starting_packages", &definitions(kits)),
                proficiencies: labels("equipment_proficiencies", &proficiencies),
                recommended: [
                    "strength",
                    "dexterity",
                    "constitution",
                    "intelligence",
                    "wisdom",
                    "charisma",
                ]
                .map(|k| a[k].as_u64().unwrap() as u8),
                specialization_level: 5,
                ability: disciplines
                    .iter()
                    .find(|d| d["id"] == v["id"])
                    .map(|d| StartingAbility {
                        name: d["ability"].as_str().unwrap().into(),
                        resource: d["resource"].as_str().unwrap().into(),
                        damage: d["damage"].as_str().unwrap().into(),
                        cost: d["cost"].as_u64().unwrap() as u8,
                        healing: d["healing"].as_u64().unwrap() as u8,
                    }),
            }),
        }
    })
    .collect()
}
fn adventure(name: &str, sheet: Sheet) -> Play {
    let mut s: Scene =
        serde_json::from_str(include_str!("../../../../tests/support/tavern.json")).unwrap();
    if let PlayState::Tavern(t) = &mut s.state {
        t.board.destinations = [
            (
                "Crypt",
                "The Bell Widow",
                "Silence",
                "Bone needles / Grave curse",
            ),
            (
                "Goblin Warrens",
                "Scrapfang Chief",
                "Defeat",
                "Tripwire spikes / Spring blade",
            ),
            (
                "Abandoned Mine",
                "The Deep Borer",
                "Slay",
                "Loose shale / Snapping cable",
            ),
        ]
        .map(|(family, boss, objective, warning)| Destination {
            family: family.into(),
            boss: boss.into(),
            objective: objective.into(),
            warning: warning.into(),
        })
        .to_vec();
        for (i, c) in t.board.contracts.iter_mut().enumerate() {
            c.destination = Some((i % 3) as u8);
            c.name = [
                "The Bell Crypt",
                "Scrapfang Warrens",
                "Cinderdeep",
                "Blackstone Ossuary",
            ][i]
                .into();
            c.rooms = [6, 11, 18, 6][i];
        }
    }
    if name.starts_with("explore-")
        || matches!(
            name,
            "exploration" | "combat" | "abilities" | "items" | "chat"
        )
    {
        let fighting = !name.starts_with("explor");
        s.location = "Gallery of masks".into();
        s.description = "A silent bell hangs above the stone arch.".into();
        s.log = vec!["Entered the gallery.".into()];
        let moves = if name == "explore-entry" {
            vec![(Move::North, "North")]
        } else if fighting {
            vec![
                (Move::Attack, "Attack"),
                (Move::Ability, "Class ability"),
                (Move::Defend, "Defend"),
            ]
        } else {
            vec![
                (Move::North, "North"),
                (Move::West, "West"),
                (Move::Take, "Take supplies"),
            ]
        };
        let mut exploration = Exploration {
            dungeon: "The Bell Crypt".into(),
            objective: "Defeat The Bell Widow".into(),
            carried: 14,
            keys: vec!["Brass key".into()],
            objects: vec![
                Visible {
                    name: "Rusted chest".into(),
                    aliases: vec!["chest".into()],
                    state: "locked".into(),
                    detail: None,
                    actions: vec![Verb::Examine, Verb::Pick, Verb::Force],
                },
                Visible {
                    name: "Choir gate".into(),
                    aliases: vec!["gate".into()],
                    state: "locked".into(),
                    detail: None,
                    actions: vec![Verb::Examine, Verb::Unlock],
                },
            ],
            links: vec![
                ([0, 0], [0, -1], Link::Open),
                ([0, 0], [-1, 0], Link::Open),
                ([-1, 0], [-1, 1], Link::Open),
                ([0, 0], [1, 0], Link::Locked),
            ],
            markers: vec![([-1, 1], 'E')],
            outcome: None,
        };
        match name {
            "explore-entry" => {
                s.location = "Bell porch".into();
                s.description = "Wind rings the smallest bell. The others have no tongues.".into();
                s.log = vec!["Find and defeat the keeper.".into()];
                exploration.objects[0].name = "Ivory inscription".into();
                exploration.objects[0].actions = vec![Verb::Examine, Verb::Read];
                exploration.objects[1].name = "Bronze lever".into();
                exploration.objects[1].actions = vec![Verb::Pull, Verb::Search];
                for o in &mut exploration.objects {
                    o.state = "visible".into();
                    o.aliases.clear()
                }
                exploration.links.truncate(1);
                exploration.markers.clear();
                exploration.keys.clear();
                exploration.carried = 0;
            }
            "explore-secret" | "explore-map" => {
                exploration.links.push(([-1, 1], [0, 1], Link::Secret));
                s.log = vec!["The wall slides away. A secret passage opens.".into()]
            }
            "explore-success" | "explore-failure" | "explore-hazard" => {
                let success = name == "explore-success";
                let hazard = name == "explore-hazard";
                exploration.outcome = Some(ResultView {
                    verb: Verb::Disarm,
                    discovery: false,
                    gold: 0,
                    damage: u8::from(hazard),
                    check: Some(Check {
                        skill: "Sleight of hand".into(),
                        die: if success { 14 } else { 3 },
                        modifier: 1,
                        training: 2,
                        target: 10,
                        success,
                    }),
                });
                s.log = vec![
                    if success {
                        "The trigger comes free."
                    } else if hazard {
                        "Bone needles · 1 damage."
                    } else {
                        "That approach fails. You cannot try it again."
                    }
                    .into(),
                ]
            }
            "explore-treasure" => {
                exploration.objects[0].state = "open".into();
                exploration.objects[0].actions = vec![Verb::Loot, Verb::Close];
                s.log = vec!["Coins shine inside. Loot the chest.".into()]
            }
            "explore-back" => s.log = vec!["You retrace your steps to the gallery.".into()],
            "explore-ambiguous" => {
                exploration.objects[1] = exploration.objects[0].clone();
                exploration.objects[1].name = "Lacquered chest".into()
            }
            _ => {}
        }
        s.state = PlayState::Expedition {
            exploration: Box::new(exploration),
            map: if name == "explore-entry" {
                vec![[0, 0]]
            } else {
                vec![[-1, 0], [0, 0], [-1, 1]]
            },
            details: vec!["Defeat The Bell Widow".into(), "Carried: 0 gold".into()],
            choices: moves
                .into_iter()
                .map(|(action, label)| ChoiceView {
                    action,
                    label: label.into(),
                })
                .collect(),
            battle: fighting.then(|| {
                Box::new(Battle {
                    enemy: "Clay sentinel".into(),
                    hp: 6,
                    maximum: 8,
                    defense: 12,
                    round: 2,
                    charged: true,
                    enemy_first: false,
                    initiative: [16, 9],
                    ability: "Glass Comet".into(),
                    cost: 2,
                    effect: "Magic damage".into(),
                })
            }),
        };
    }
    if name == "pact" {
        s.resource = "PactCharges".into();
    }
    assert!(s.valid());
    let mut p = Play::new(Box::new(s), sheet);
    p.mode = match name {
        "board" => ScreenMode::Board,
        "prepare" => ScreenMode::Prepare,
        "rest" => ScreenMode::Rest,
        "abilities" => ScreenMode::Ability,
        "items" => ScreenMode::Item,
        "sheet" => ScreenMode::Sheet,
        _ => ScreenMode::Main,
    };
    p.contract = 1;
    p.prompt.expanded = name == "explore-map";
    if name == "explore-complete" {
        p.prompt.replace("examine ".into())
    }
    if name == "explore-ambiguous" {
        p.prompt.replace("x chest".into());
        p.input(KeyCode::Enter);
    }

    let c = &mut p.social;
    c.online = Some(2);
    c.players = vec![protocol::social::Player {
        id: "2".into(),
        name: "Rowan".into(),
        class: "Warrior".into(),
        level: 1,
    }];
    c.selected = "2".into();
    c.focus = match name {
        "presence" => Focus::Players,
        "actions" => Focus::Actions,
        "whisper" | "chat" | "explore-chat" => Focus::Edit,
        _ => Focus::Game,
    };
    if name == "whisper" {
        c.peer = "2".into();
        c.tab = 2;
        c.contacts.insert(c.peer.clone(), c.players[0].clone());
    }
    if name == "chat" || name == "explore-chat" {
        c.tab = 1;
    }
    c.histories
        .entry(c.key(c.tab))
        .or_default()
        .lines
        .push_back("12:00 Rowan  Ready for the board?".into());
    p
}
pub(super) fn fixture(name: &str) -> Form {
    let mut f = Form {
        online: Some(true),
        available: true,
        ..Default::default()
    };
    if name == "title" {
        return f;
    }
    if matches!(name, "login" | "register") {
        f.open(if name == "login" {
            Screen::Login
        } else {
            Screen::Register
        });
        return f;
    }
    f.open(Screen::SignedIn);
    let (name, tab) = match name {
        "class-training" => ("class", 1),
        "class-equipment" => ("class", 2),
        "class-progression" => ("class", 3),
        "sheet-attributes" => ("sheet", 1),
        "sheet-skills" => ("sheet", 2),
        "sheet-equipment" => ("sheet", 3),
        "review-training" => ("review", 2),
        other => (other, 0),
    };
    f.profile_tab = tab;
    f.username = Some("Arlen".into());
    f.list = Some(
        ["Ashenfall", "Blackmarsh"]
            .into_iter()
            .enumerate()
            .map(|(i, n)| protocol::RealmInfo {
                name: n.into(),
                id: (i + 1).to_string(),
                ruleset: if i == 0 {
                    protocol::Ruleset::NormalV1
                } else {
                    protocol::Ruleset::HardcoreV1
                },
                available: true,
                details: None,
                endpoint: "wss://example.invalid/ws".into(),
            })
            .collect(),
    );
    if name == "realms" {
        return f;
    }
    f.inside = Some(0);
    let build = profile();
    assert!(build.valid());
    let sheet = Sheet {
        profile: Some(Box::new(build.clone())),
        id: "1".into(),
        attributes: build.attributes,
        pronouns: Some("they/them".into()),
        items: 1,
        trained: 2,
    };
    let rows = if name == "empty" {
        vec![]
    } else {
        vec![CharacterRow {
            summary: Some(Box::new(Summary {
                readiness: Some(Readiness {
                    hp: 6,
                    max_hp: 8,
                    armor: 12,
                    resource: "Mana".into(),
                    points: 4,
                    capacity: 8,
                    expedition: false,
                }),
                background: Some("Scholar".into()),
                attributes: None,
                trained: Some(2),
                items: 1,
                package: Some("Ash Staff".into()),
                recover_until: None,
            })),
            id: "1".into(),
            name: "Arlen".into(),
            race: Some("Human".into()),
            class: Some("Mage".into()),
            level: Some(1),
            state: CharacterState::Active,
        }]
    };
    let mode = match name {
        "roster" | "empty" => Mode::List,
        "class" | "attributes" | "review" | "identity" => {
            let mut e = creation::Editor::default();
            e.custom = true;
            e.fields[0] = "Arlen".into();
            e.cursor = 5;
            e.build = Some(Box::new(build));
            e.step = match name {
                "class" => {
                    e.focus = 3;
                    let choices = classes();
                    assert!(choices.iter().all(Choice::valid));
                    creation::Step::Options(Category::Class, choices, false)
                }
                "attributes" => creation::Step::Slot(Category::Purchase),
                "review" => creation::Step::Review(String::new()),
                _ => creation::Step::Identity,
            };
            Mode::Create(Box::new(e))
        }
        _ => Mode::Play(Box::new(adventure(name, sheet))),
    };
    f.roster = Some(Roster {
        scroll: Default::default(),
        page: RosterPage {
            slots: 5,
            used: rows.len() as u32,
            archive: false,
            more: false,
            rows,
        },
        selected: 0,
        after: String::new(),
        mode,
        notice: "",
        serial: 0,
    });
    f
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run() -> Result<()> {
    use crossterm::event::read;
    let mut args = env::args().skip(2);
    let mut form = fixture(&args.next().unwrap_or_default());
    if let Some(width) = args.next() {
        let size = ratatui::layout::Rect::new(
            0,
            0,
            width.parse()?,
            args.next().unwrap_or_default().parse()?,
        );
        let mut terminal = ratatui::Terminal::with_options(
            ratatui::backend::CrosstermBackend::new(std::io::stdout()),
            ratatui::TerminalOptions {
                viewport: ratatui::Viewport::Fixed(size),
            },
        )?;
        terminal.draw(|f| form.render(f, "Termyra", false))?;
        return Ok(());
    }
    let mut terminal = ratatui::init();
    let result = (|| loop {
        form.draw(&mut terminal, "Termyra", false)?;
        if let Event::Key(k) = read()?
            && k.kind == KeyEventKind::Press
        {
            if k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                break Ok(());
            }
            let _ = form.dispatch(k.code);
        }
    })();
    ratatui::restore();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    fn render(f: &Form, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|frame| f.render(frame, "Termyra", false))
            .unwrap();
        term.backend()
            .buffer()
            .content
            .chunks(w.into())
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
    #[test]
    fn named_tabs_show_the_selected_section_on_first_draw() {
        for (name, tab, content) in [
            ("class-training", "Training", "Training options"),
            ("class-equipment", "Equipment", "Mage Dirk"),
            ("class-progression", "Progression", "Elementalist"),
            ("sheet-attributes", "Attributes", "Base Add Total Mod Cost"),
            ("sheet-skills", "Skills", "Investigation"),
            ("sheet-equipment", "Equipment", "Ash Staff"),
            ("review-training", "Training", "Arcana"),
        ] {
            let f = fixture(name);
            assert_eq!(f.profile_tabs().unwrap()[f.profile_tab], tab, "{name}");
            for (w, h) in [(80, 24), (112, 30)] {
                let text = render(&f, w, h);
                assert!(text.contains(content), "{name}: {text}");
                assert!(text.contains(&format!("[{tab}]")), "{name}: {text}");
                if name.starts_with("class-") {
                    assert!(
                        text.lines()
                            .any(|line| line.contains("[F] First")
                                && line.contains("[Left/Right] Tabs")),
                        "{text}"
                    );
                }
            }
        }
    }

    #[test]
    fn sheet_groups_status_and_preserves_each_tab_offset() {
        let mut form = fixture("sheet");
        for width in [80, 112, 160] {
            let text = render(&form, width, 24);
            for label in [
                "Human",
                "Scholar",
                "Armor class 12",
                "Experience  50",
                "Gold        24",
                "Tonics      0",
            ] {
                assert!(text.contains(label), "{text}");
            }
            let line = text.lines().find(|l| l.contains("6/8")).unwrap();
            let (_, meter) = line.split_once("HP").unwrap();
            assert!(meter.split_once("6/8").unwrap().0.chars().count() < 36);
        }
        form.dispatch(KeyCode::PageDown);
        let scrolled = render(&form, 32, 14);
        assert!(scrolled.contains("PgUp/Dn  4-"), "{scrolled}");
        form.dispatch(KeyCode::Right);
        assert!(render(&form, 32, 14).contains("PgUp/Dn  1-"));
        form.dispatch(KeyCode::Left);
        assert_eq!(render(&form, 32, 14), scrolled);
    }

    #[test]
    fn map_owns_the_workspace() {
        for (width, height) in [(80, 24), (112, 30)] {
            let view = render(&fixture("explore-map"), width, height);
            assert!(view.contains("DUNGEON MAP") && view.contains("Secret"));
            assert!(!view.contains("Rusted chest") && !view.contains("DUNGEON MASTER"));
        }
    }
    #[test]
    fn responsive_scenes_and_tabs() {
        for name in [
            "title",
            "login",
            "empty",
            "roster",
            "realms",
            "sheet",
            "class",
            "attributes",
            "identity",
            "review",
            "tavern",
            "board",
            "prepare",
            "rest",
            "exploration",
            "combat",
            "abilities",
            "chat",
            "pact",
        ] {
            let form = fixture(name);
            for (w, h) in [
                (32, 14),
                (38, 18),
                (80, 24),
                (100, 30),
                (112, 30),
                (120, 40),
                (160, 50),
            ] {
                let text = render(&form, w, h);
                if w >= 80 {
                    assert!(!text.contains("More room needed"), "{name} {w}");
                }
                if name == "pact" && w >= 80 {
                    assert!(text.contains("Pact charges"));
                }
            }
        }
        let mut f = fixture("class");
        assert!(render(&f, 80, 24).contains("Glass Comet"));
        assert!(matches!(f.dispatch(KeyCode::Right), Action::Stay));
        assert!(render(&f, 112, 30).contains("Training options"));
        let mut f = fixture("sheet");
        f.dispatch(KeyCode::Right);
        assert!(render(&f, 80, 24).contains("Base Add Total Mod Cost"));
    }
    #[test]
    fn modals_capture_input_and_restore_selection() {
        let mut f = fixture("board");
        let before = render(&f, 80, 24);
        f.dispatch(KeyCode::Enter);
        assert!(render(&f, 80, 24).contains("PREPARE EXPEDITION"));
        for key in [
            KeyCode::Down,
            KeyCode::Char('/'),
            KeyCode::Enter,
            KeyCode::Esc,
        ] {
            assert!(matches!(f.dispatch(key), Action::Stay));
        }
        assert_eq!(before, render(&f, 80, 24));
        let mut f = fixture("combat");
        f.dispatch(KeyCode::Down);
        assert!(render(&f, 80, 24).contains("Glass Comet"));
        f.dispatch(KeyCode::Char('/'));
        for c in "123dat".chars() {
            assert!(matches!(f.dispatch(KeyCode::Char(c)), Action::Stay));
        }
        f.dispatch(KeyCode::Esc);
        f.dispatch(KeyCode::Esc);
        assert!(matches!(
            f.dispatch(KeyCode::Enter),
            Action::Send(CharacterCommand::Play {
                action: Some(Move::Ability),
                ..
            })
        ));
    }
}

#[cfg(test)]
mod exploration_tests {
    use super::*;
    fn enter(p: &mut Play, line: &str) -> Option<protocol::roster::CharacterCommand> {
        p.prompt.replace(line.into());
        p.input(KeyCode::Enter)
    }
    #[test]
    fn commands_require_exact_visible_targets() {
        use protocol::roster::CharacterCommand;
        let mut f = fixture("explore-ambiguous");
        let p = f.play_mut().unwrap();
        for invalid in [
            "open chest",
            "x chest",
            "x chest 3",
            "x chest 0",
            "go return",
            "north;east",
            "read altar",
            "take key",
            "attack",
        ] {
            assert!(enter(p, invalid).is_none(), "{invalid}");
            assert!(p.prompt.feedback.is_some());
        }
        for line in [
            "x chest 2",
            "LOOK at THE lacquered chest",
            "  Inspect    lacquered   chest ",
        ] {
            assert!(matches!(
                enter(p, line),
                Some(CharacterCommand::Play {
                    action: Some(Move::Interact(1, Verb::Examine)),
                    ..
                })
            ));
        }
        assert!(enter(p, "i").is_none());
        assert!(p.mode == ScreenMode::Inventory);
    }
    #[test]
    fn prompt_and_chat_are_separate() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        assert!(enter(p, "east").is_none());
        assert!(p.prompt.feedback.as_ref().unwrap().contains("locked"));
        p.prompt.replace("ta".into());
        assert_eq!(p.candidates(), ["take"]);
        p.prompt.clear();
        for c in "ex".chars() {
            f.dispatch(KeyCode::Char(c));
        }
        f.dispatch(KeyCode::Tab);
        assert_eq!(f.play_mut().unwrap().prompt.line(), "examine");
        f.dispatch(KeyCode::BackTab);
        assert_eq!(f.play_mut().unwrap().prompt.line(), "exits");
        f.dispatch(KeyCode::Enter);
        f.play_mut()
            .unwrap()
            .prompt
            .replace("/realm private draft".into());
        assert!(matches!(f.dispatch(KeyCode::Enter), Action::Chat(_)));
        f.dispatch(KeyCode::Up);
        assert_eq!(f.play_mut().unwrap().prompt.line(), "exits");
        f.dispatch(KeyCode::Down);
        assert_eq!(f.play_mut().unwrap().prompt.line(), "");
        f.dispatch(KeyCode::Char('n'));
        assert!(matches!(f.dispatch(KeyCode::Enter), Action::Send(_)));
        let mut f = fixture("combat");
        f.dispatch(KeyCode::Char('n'));
        assert!(f.play_mut().unwrap().prompt.line().is_empty());
    }
}
