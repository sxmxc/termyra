//! Service-free presentation fixtures. Never perform an operation returned by dispatch.
use super::*;
use play::{Play, ScreenMode};
use protocol::{creation::*, play::*, roster::*};
use roster::{Mode, Roster};
use social::Focus;

fn profile() -> Preview {
    Preview {
        class_id: "mage".into(),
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
    let progression: serde_json::Value =
        serde_json::from_str(include_str!("../../../../content/play/progression.json")).unwrap();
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
                class_id: v["id"].as_str().unwrap().into(),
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
                specialization_level: progression["path_levels"][0].as_u64().unwrap() as u8,
                ability: disciplines.iter().find(|d| d["id"] == v["id"]).map(|d| {
                    let signature = d["skills"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|skill| skill["id"] == 0)
                        .unwrap();
                    StartingAbility {
                        name: signature["name"].as_str().unwrap().into(),
                        resource: d["resource"].as_str().unwrap().into(),
                        damage: signature["damage"].as_str().unwrap().into(),
                        cost: signature["cost"].as_u64().unwrap() as u8,
                        healing: signature["healing"].as_u64().unwrap() as u8,
                    }
                }),
            }),
        }
    })
    .collect()
}
fn adventure(name: &str, sheet: Sheet) -> Play {
    if name.starts_with("fight-") || matches!(name, "combat" | "abilities" | "items" | "chat") {
        return battle_fixture(name, sheet);
    }
    let mut s: Scene =
        serde_json::from_str(include_str!("../../../../tests/support/tavern.json")).unwrap();
    let generated: std::collections::BTreeMap<String, Scene> =
        serde_json::from_str(include_str!("../../../../tests/support/exploration.json"))
            .expect("exported realm scenes");
    if let Some(scene) = generated
        .into_iter()
        .find_map(|(key, scene)| (key == name).then_some(scene))
    {
        s = scene;
    } else if name.starts_with("explore-") || name == "exploration" {
        s.location = "Gallery of masks".into();
        s.description = "A silent bell hangs above the stone arch.".into();
        s.log = vec!["Entered the gallery.".into()];
        let moves = vec![
            (Move::North, "North"),
            (Move::West, "West"),
            (Move::Take, "Take supplies"),
        ];
        let mut exploration = Exploration {
            explore: false,
            engage: vec![],
            members: vec![],
            recent: vec![],
            terms: None,
            withdrawal: false,
            risks: vec![],
            completion_xp: 0,
            bonus_xp: 0,
            scouts: vec![],
            lead: 0,
            party: vec![],
            rooms: vec![
                ("Gallery".into(), None),
                (s.location.clone(), None),
                ("Bell porch".into(), None),
            ],
            dungeon: "The Bell Crypt".into(),
            objective: "Defeat The Bell Widow".into(),
            carried: 14,
            keys: vec!["Brass key".into()],
            objects: vec![
                Visible {
                    person: None,
                    read: false,
                    document: None,
                    unavailable: vec![],
                    key: Some("Iron key".into()),
                    name: "Rusted chest".into(),
                    aliases: vec!["chest".into()],
                    state: "locked".into(),
                    detail: None,
                    actions: vec![Verb::Examine, Verb::Pick, Verb::Force],
                },
                Visible {
                    person: None,
                    read: false,
                    document: None,
                    unavailable: vec![],
                    key: Some("Brass key".into()),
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
            "explore-treasure" => {
                exploration.objects[0].state = "open".into();
                exploration.objects[0].key = None;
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
            map: vec![[-1, 0], [0, 0], [-1, 1]],
            details: vec!["Defeat The Bell Widow".into(), "Carried: 0 gold".into()],
            choices: moves
                .into_iter()
                .map(|(action, label)| ChoiceView {
                    action,
                    label: label.into(),
                })
                .collect(),
        };
    }
    if name == "pact" {
        s.resource = "Pact Charges".into();
    }
    assert!(s.valid());
    let mut p = Play::new(Box::new(s), sheet);
    p.mode = match name {
        "board" => ScreenMode::Board,
        "prepare" => ScreenMode::Prepare,
        "rest" => ScreenMode::Rest,

        _ => ScreenMode::Main,
    };
    p.journey = 1;
    if name == "explore-map" {
        p.input(KeyCode::Char('~'));
    }
    if name == "explore-complete" {
        p.prompt.replace("vent ".into())
    }
    if name == "explore-ambiguous" {
        p.prompt.replace("x chest".into());
        p.input(KeyCode::Enter);
    }

    let c = &mut p.social;
    c.online = Some(2);
    c.players = vec![protocol::social::Player {
        role: Default::default(),
        username: "rowan".into(),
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
    if name == "purchase" {
        let mut f = preview_company::fixture(31);
        f.play_mut()
            .unwrap()
            .pack
            .as_mut()
            .unwrap()
            .resolve("buy shortbow");
        return f;
    }
    if name == "training-auto" {
        let mut f = preview_company::fixture(30);
        let a = f
            .roster
            .as_mut()
            .unwrap()
            .live
            .as_mut()
            .unwrap()
            .data
            .advancement
            .as_mut()
            .unwrap();
        a.steps.truncate(1);
        a.steps[0].options.clear();
        return f;
    }
    if let Some(case) = name.strip_prefix("social-") {
        use protocol::social::{Event, Role};
        let mut form = fixture("tavern");
        form.preferences.saved.names = match case {
            "username" => settings::Names::Username,
            "combined" | "short" => settings::Names::Both,
            _ => settings::Names::Character,
        };
        form.preferences.saved.short = case == "short";
        form.sync_settings(false);
        let c = &mut form.play_mut().unwrap().social;
        c.players[0].name = "Rowan Ashford".into();
        c.players[0].username = "lantern".into();
        let sender = c.players[0].clone();
        let h = c.histories.entry(c.key(0)).or_default();
        h.lines.clear();
        h.lines.push_back(social::ChatLine {
            sender: Some(sender),
            id: Some("1".into()),
            text: "Ready for the board?".into(),
            minute: 720,
        });
        match case {
            "block" => {
                c.focus = Focus::Actions;
                c.action = 2;
            }
            "report" => {
                c.history_index = Some(0);
                c.input(KeyCode::Enter, true, true);
            }
            "review" | "admin" | "login" | "shutdown" => {
                c.role = Role::Administrator;
                c.open_staff(case != "review", None);
                match case {
                    "login" => {
                        c.staff_command("admin login");
                    }
                    "shutdown" => {
                        c.staff_command("shutdown 15m Scheduled maintenance");
                    }
                    "review" => {
                        c.receive(Event::Staff{output:"#14  @lantern  open  Unwanted contact\nVerified · 12:00 UTC\nReady for the board?".into()},"1");
                    }
                    _ => {}
                }
            }
            "notice" => c.receive(
                Event::Notice {
                    text: "Maintenance in 300s · Scheduled maintenance".into(),
                },
                "1",
            ),
            _ => {}
        }
        return form;
    }
    if let Some(id) = name.strip_prefix("emblem-") {
        let mut form = fixture("class");
        if let Mode::Create(editor) = &mut form.roster.as_mut().unwrap().mode
            && let creation::Step::Options(_, choices, _) = &editor.step
            && let Some(i) = choices.iter().position(
                |c| matches!(&c.context,Some(Context::Class{class_id,..}) if class_id==id),
            )
        {
            editor.focus = i;
        }
        return form;
    }
    if let Some(section) = name.strip_prefix("journal-") {
        let mut form = fixture("tavern");
        let p = form.play_mut().unwrap();
        let quests: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../../../content/play/quests/roads.json"))
                .unwrap();
        for (i, q) in quests.iter().take(2).enumerate() {
            p.scene.story.journal.push(JournalEntry::Quest {
                title: q["title"].as_str().unwrap().into(),
                chapter: Some(("The Roads Below".into(), "An Empty Chair".into())),
                purpose: None,
                resolution: (i == 0).then(|| q["outcomes"][0]["text"].as_str().unwrap().into()),
                discoveries: if i == 0 {
                    q["discoveries"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .take(2)
                        .map(|d| d["text"].as_str().unwrap().into())
                        .collect()
                } else {
                    vec![]
                },
            });
        }
        let brin: serde_json::Value =
            serde_json::from_str(include_str!("../../../../content/play/npcs/brin.json")).unwrap();
        p.scene.story.journal.push(JournalEntry::Person {
            id: 11,
            name: brin[0]["name"].as_str().unwrap().into(),
            description: brin[0]["description"].as_str().unwrap().into(),
            notes: if section == "meeting" {
                vec![]
            } else {
                vec![quests[0]["discoveries"][2]["text"].as_str().unwrap().into()]
            },
        });
        if let PlayState::Combat(b) = &fixture("fight-13").play_mut().unwrap().scene.state {
            for f in &b.foes {
                p.scene.story.journal.push(JournalEntry::Creature {
                    species: f.species.clone(),
                    name: f.name.clone(),
                    role: f.role,
                    ranged: f.ranged,
                    known: f.known.clone(),
                });
            }
        }
        p.reading.section = match section {
            "people" | "meeting" => 3,
            "bestiary" => 4,
            "completed" => 1,
            "discoveries" => 2,
            _ => 0,
        };
        if section == "long" {
            p.reading.section = 3;
            if let Some(JournalEntry::Person { description, .. }) = p
                .scene
                .story
                .journal
                .iter_mut()
                .find(|e| matches!(e, JournalEntry::Person { .. }))
            {
                *description="Rain has darkened the shoulders of her coat. The sleeves have been taken up with two different colours of thread.\n\nShe rests one palm against the table. Between her fingers the grain of the wood runs in thin black lines.\n\nThere is a brass whistle on the cord at her neck. Its edge is worn almost flat.".into();
            }
        }
        p.open_journal();
        p.reading.detail = true;
        return form;
    }
    if name == "no-art" {
        let mut f = fixture("fight-13");
        f.preferences.saved.artwork = false;
        f.sync_settings(false);
        return f;
    }
    if let Some(n) = name.strip_prefix("company-").and_then(|s| s.parse().ok()) {
        return preview_company::fixture(n);
    }
    if let Some(n) = match name {
        "inventory" => Some(2),
        "equipment" => Some(7),
        "compare" => Some(5),
        _ => name.strip_prefix("inventory-").and_then(|n| n.parse().ok()),
    } {
        return preview_pack::fixture(n);
    }
    let mut f = Form {
        online: Some(true),
        available: true,
        ..Default::default()
    };
    if let Some(scenario) = name.strip_prefix("tavern-") {
        let mut form = fixture("tavern");
        let p = form.play_mut().unwrap();
        if scenario == "return" {
            p.scene.log = vec![
                "Withdrew with 12 gold.".into(),
                "Level up available [L]".into(),
            ];
        } else {
            p.reading.people = true;
            if scenario == "crowd" {
                p.scene.story.people=(1..=24).map(|n|(n,format!("Visitor {n} · Weaver"),"A weathered traveller wears a blue coat patched with wool. A long bundle wrapped in linen rests against the leg of the bench.".into())).collect();
                p.reading.person = 23;
            }
        }
        return form;
    }
    if name == "version" {
        let mut f = fixture("tavern");
        for c in "/version".chars() {
            f.dispatch(KeyCode::Char(c));
        }
        f.dispatch(KeyCode::Enter);
        return f;
    }
    if name == "settings" {
        f.dispatch(KeyCode::Char('p'));
        return f;
    }
    if name == "title" {
        return f;
    }
    if matches!(name, "login" | "login-file" | "login-consent" | "register") {
        f.local = cfg!(target_os = "linux") && name.starts_with("login-");
        f.open(if name.starts_with("login") {
            Screen::Login
        } else {
            Screen::Register
        });
        if f.local {
            f.field = 3;
            if name == "login-consent" {
                f.toggle_remember();
            }
        }
        return f;
    }
    f.open(Screen::SignedIn);
    let live = if name.starts_with("sheet") {
        let n = match name {
            "sheet-attributes" => 2,
            "sheet-skills" => 3,
            "sheet-equipment" => 5,
            _ => name
                .strip_prefix("sheet-")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1),
        };
        let mut data: std::collections::BTreeMap<String, protocol::inspection::Report> =
            serde_json::from_str(include_str!("../../../../tests/support/sheet.json")).unwrap();
        let key = match (name, n) {
            ("sheet-warrior", _) => "martial",
            ("sheet-mage", _) => "caster",
            ("sheet-fever", _) => "fever",
            (_, 13..=15) => "depleted",
            (_, 16) => "rested",
            _ => "sheet",
        };
        let mut l = inspection::Live::new(data.remove(key).unwrap());
        assert!(l.data.valid());
        l.tab = match n {
            1..=12 => (n - 1) % 6,
            13 => 3,
            15 => 2,
            _ => 0,
        };
        l.rows = [0, 5, 3, if n == 13 { 3 } else { 2 }, 0, 2, 0, 0, 0];
        if name == "sheet-initiative" {
            l.rows[0] = 1;
        }
        if name == "sheet-mage" {
            l.tab = 3;
            l.rows[3] = 0;
        }
        if n == 15 {
            l.input(KeyCode::Char('f'));
        }
        l.popup = matches!(name, "sheet-fever" | "sheet-initiative") || matches!(n, 7..=12 | 14);
        Some(Box::new(l))
    } else {
        None
    };
    let (name, tab) = match name {
        "class-training" => ("class", 1),
        "class-equipment" => ("class", 2),
        "class-progression" => ("class", 3),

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
                package: (!matches!(name, "fight-split" | "fight-chief" | "fight-borer"))
                    .then(|| "Ash Staff".into()),
                recover_until: None,
            })),
            id: "1".into(),
            name: "Arlen".into(),
            race: Some("Human".into()),
            class: Some(
                match name {
                    "fight-split" => "Ranger",
                    "fight-borer" => "Warrior",
                    "fight-chief" => "Paladin",
                    _ => "Mage",
                }
                .into(),
            ),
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
        live,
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

fn battle_fixture(name: &str, sheet: Sheet) -> Play {
    use play::battle::{Panel, Popup::*};
    let mut scenes: std::collections::BTreeMap<String, Scene> =
        serde_json::from_str(include_str!("../../../../tests/support/combat.json")).unwrap();
    let key = match name {
        "fight-13" | "fight-16" => "boss",
        "fight-01" | "fight-elite" | "fight-cover" | "fight-company" => name,
        "fight-four" => "four",
        "fight-split" => "split",
        "fight-borer" => "borer",
        "fight-chief" => "chief",
        _ => "combat",
    };
    let mut s = scenes.remove(key).unwrap();
    let PlayState::Combat(b) = &mut s.state else {
        panic!()
    };
    if matches!(name, "fight-14" | "fight-08") {
        b.records.truncate(7);
        b.records.extend([
            Record(1, 0, 3, Fact::Used(Skill::Ability(1))),
            Record(1, 0, 3, Fact::Hit(14, 5, 13, false, 4)),
            Record(1, 0, 3, Fact::Interrupted),
            Record(1, 2, 0, Fact::Intent(Intent::Attack)),
            Record(1, 2, 0, Fact::Miss(4, 1, 11)),
            Record(2, 0, 0, Fact::Ready),
            Record(2, 0, 0, Fact::Used(Skill::Defend)),
            Record(2, 2, 0, Fact::Intent(Intent::Crush)),
            Record(2, 2, 0, Fact::Block),
            Record(3, 0, 0, Fact::Ready),
        ]);
        b.round = 3;
        b.foes[2].intent = Intent::Interrupted;
        b.foes[2].hp = 2;
    }
    if name == "fight-09" {
        s.points = 0;
        for a in &mut b.actions {
            if a.cost > 0 {
                a.reason = Some(Reason::Depleted)
            }
        }
    }
    if name == "items" {
        let mut tea = b
            .actions
            .iter()
            .find(|a| matches!(a.skill, Skill::Use(_)))
            .unwrap()
            .clone();
        tea.name = "Ember tea +2 Mana".into();
        tea.item_effect = Some("Restores up to 2 HP. Restores up to 2 resource points.".into());
        tea.skill = Skill::Use(3);
        tea.stock = 2;
        tea.heal = 0;
        s.hp = s.max_hp;
        s.supplies = 4;
        for action in b
            .actions
            .iter_mut()
            .filter(|a| matches!(a.skill, Skill::Use(_)))
        {
            action.heal = 0;
            action.reason = Some(Reason::Full);
        }
        b.actions.push(tea);
    }
    if name == "fight-06" {
        b.quick = false;
        s.hp = s.max_hp;
        s.supplies = 1;
        b.consumed.push((1, "Rowan cordial".into()));
        b.actions.retain(|a| a.skill != Skill::Use(1));
        for a in &mut b.actions {
            if a.quick {
                a.reason = Some(Reason::Spent)
            }
        }
        b.records.extend([
            Record(2, 0, 0, Fact::Used(Skill::Use(1))),
            Record(2, 0, 0, Fact::Heal(2)),
        ])
    }
    if matches!(name, "fight-17" | "fight-21") {
        let recovered = name == "fight-21";
        b.saves = Some(if recovered { [2, 1] } else { [1, 2] });
        for roll in [13, 6, if recovered { 7 } else { 11 }] {
            b.records.push(Record(2, 0, 0, Fact::Save(roll)));
        }
        s.hp = 0
    }
    if name == "fight-19" {
        b.effects = vec![
            (Condition::Ward, 3),
            (Condition::Burn, 1),
            (Condition::Exhaustion, 1),
        ]
    }
    if name == "fight-08" {
        b.records
            .insert(b.records.len() - 1, Record(3, 1, 0, Fact::Miss(6, 2, 11)))
    }
    assert!(s.valid());
    let mut p = Play::new(Box::new(s), sheet);
    p.battle.foe = if key == "combat" { 2 } else { 0 };
    p.battle.popup = match name {
        "fight-01" => None,
        "fight-07" | "fight-elite" => Some(Inspect),
        "fight-14" => Some(History),

        "fight-18" => Some(Lost),
        "fight-19" => Some(Conditions),

        _ => None,
    };
    let keys = match name {
        "abilities" | "fight-03" => "2j",
        "fight-04" => "2j!",
        "fight-05" => "3",
        "items" => "3jj",
        "fight-09" => "2",
        "fight-10" => "4",
        "fight-11" => "5",
        "fight-12" => "5jj!",
        "fight-22" => "2jjj!",
        "fight-split" => "2jjj!!j",
        _ => "",
    };
    for c in keys.chars() {
        p.input(match c {
            'j' => KeyCode::Down,
            '!' => KeyCode::Enter,
            _ => KeyCode::Char(c),
        });
    }
    if name == "fight-split" {
        assert!(p.battle.panel == Panel::Targets)
    }
    if name == "chat" || name == "fight-15" {
        p.social.focus = Focus::Edit;
        p.social.tab = 1;
    }
    if p.social.tab == 1 {
        p.social
            .histories
            .entry(p.social.key(1))
            .or_default()
            .lines
            .push_back("12:00 Rowan   Still in the crypt?".into());
    }
    p.social.online = Some(24);
    p.battle.feedback = match name {
        "fight-06" => 2,
        "fight-08" => 12,
        _ => 0,
    };
    if matches!(name, "fight-16" | "fight-20" | "fight-21") {
        let death = name == "fight-21";
        let win = name == "fight-16";
        let mut out = adventure(
            if death { "tavern" } else { "exploration" },
            p.sheet.clone(),
        );
        let b = p.combat().unwrap();
        out.scene.hp = if death { 1 } else { 6 };
        out.scene.points = if win { 0 } else { 2 };
        out.scene.location = if death {
            "Tin Bell".into()
        } else if win {
            p.scene.location.clone()
        } else {
            b.escape.0.clone()
        };
        out.scene.supplies = if death { 0 } else { 2 };
        out.scene.armor = p.scene.armor;
        out.scene.log.clear();
        if death {
            out.scene
                .log
                .push("Death save 4 vs 10 · Revived at the tavern. Expedition spoils lost.".into());
            out.scene.result = Some(Ending::Save {
                roll: 4,
                saves: [3, 1],
            });
        } else {
            if win
                && let PlayState::Expedition {
                    exploration,
                    choices,
                    ..
                } = &mut out.scene.state
            {
                exploration.objective = "Guardian slain · return for reward".into();
                choices.last_mut().unwrap().label = "Take 4 gold + Rowan cordial".into();
            }
            out.scene.result = Some(Ending::Battle {
                result: if win {
                    BattleResult::Victory
                } else {
                    BattleResult::Escaped
                },
                round: 2,
                foes: b
                    .foes
                    .iter()
                    .map(|f| FinalFoe(f.id, if win { 0 } else { f.hp }, f.ac, vec![]))
                    .collect(),
                effects: vec![],
                records: if win {
                    vec![
                        Record(2, 0, 1, Fact::Used(Skill::Ability(0))),
                        Record(2, 0, 0, Fact::Points(-2)),
                        Record(2, 0, 1, Fact::Hit(16, 5, 11, false, 12)),
                        Record(2, 1, 1, Fact::Defeated),
                    ]
                } else {
                    vec![Record(2, 0, 0, Fact::Escape(15, 1, 12, true))]
                },
            });
        }
        out.resume_battle(&p);
        return out;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    pub(super) fn render(f: &Form, w: u16, h: u16) -> String {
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
    fn force_playback_and_archived_checks_use_visible_facts() {
        let mut f = fixture("explore-failure");
        let p = f.play_mut().unwrap();
        p.settings.detailed_rolls = false;
        let old = p.clone();
        p.scene.revision = "12".into();
        p.archive(&old.scene);
        p.scene.log = vec![
            "You stop the danger.".into(),
            "Lost 1 HP.".into(),
            "Sable contracts Fever.".into(),
        ];
        p.scene.hp -= 1;
        p.scene.ailments = vec!["Sable / Fever".into()];
        let PlayState::Expedition { exploration, .. } = &mut p.scene.state else {
            panic!()
        };
        exploration.outcome = Some(ResultView {
            verb: Verb::Force,
            damage: 1,
            check: None,
            discovery: true,
            gold: 0,
        });
        p.present(&old);
        assert_eq!(p.scene.hp, old.scene.hp);
        p.playback_input(KeyCode::Char(' '));
        assert_eq!(p.scene.hp, old.scene.hp - 1);
        assert!(p.scene.ailments.is_empty());
        assert_eq!(p.scene.log.last().unwrap(), "Lost 1 HP.");
        let frame = render(&f, 100, 30);
        assert_eq!(frame.matches("[Space]").count(), 1);
        assert!(
            frame.contains("acrobatics · Failure") && !frame.contains("d20"),
            "{frame}"
        );
        let p = f.play_mut().unwrap();
        p.advance_frame();
        assert!(p.playback.is_none());
        assert_eq!(p.scene.ailments, ["Sable / Fever"]);
        assert_eq!(p.scene.log.last().unwrap(), "Sable contracts Fever.");
    }

    #[test]
    fn defeat_is_a_consequence_not_an_action() {
        let mut f = fixture("fight-08");
        let p = f.play_mut().unwrap();
        let old = p.clone();
        p.scene.revision = "531".into();
        let PlayState::Combat(b) = &mut p.scene.state else {
            panic!()
        };
        let foe = &mut b.foes[0];
        b.serial += 2;
        b.records.extend([
            Record(1, 0, foe.id, Fact::Hit(15, 2, 10, false, foe.hp)),
            Record(1, foe.id, foe.id, Fact::Defeated),
        ]);
        foe.hp = 0;
        p.present(&old);
        assert!(render(&f, 80, 24).contains("ACTING"));
        f.play_mut().unwrap().advance_frame();
        let frame = render(&f, 80, 24);
        assert!(
            !frame.contains("ACTING") && frame.contains("falls"),
            "{frame}"
        );
        assert_eq!(f.play_mut().unwrap().combat().unwrap().foes[0].hp, 0);
    }

    #[test]
    fn versions_follow_the_connected_realm() {
        let mut f = fixture("realms");
        for (entry, version) in f
            .list
            .as_mut()
            .unwrap()
            .iter_mut()
            .zip(["0.8.1-dev+gabc", "0.9.1"])
        {
            entry.details = Some(protocol::RealmStatus {
                status: protocol::Availability::Online,
                players: Some(1),
                capacity: 64.try_into().unwrap(),
                software: Some(protocol::Software {
                    accounts: "0.3.0".into(),
                    server: Some(version.into()),
                    content: Some(12),
                    contracts: Some(protocol::CONTRACTS),
                }),
            });
        }
        let wide = render(&f, 100, 30);
        assert!(
            wide.contains("VERSION")
                && wide.contains("0.8.1")
                && wide.contains("0.9.1")
                && !wide.contains("gabc"),
            "{wide}"
        );
        let info = f.list.as_mut().unwrap()[0].details.as_mut().unwrap();
        info.software.as_mut().unwrap().server = Some("1.0.0-alpha.10.dev+gabc".into());
        let prerelease = render(&f, 100, 30);
        assert!(prerelease.contains("1.0.0-alpha.10") && !prerelease.contains(".dev"));
        f.selected = 1;
        let narrow = render(&f, 38, 20);
        assert!(
            narrow.contains("Server 0.9.1") && narrow.contains("Death is permanent."),
            "{narrow}"
        );
        let mut roster = fixture("roster");
        roster.list = f.list;
        roster.inside = Some(1);
        let screen = render(&roster, 120, 32);
        assert!(
            screen.contains(concat!(
                "Client ",
                env!("CARGO_PKG_VERSION"),
                " · Server 0.9.1"
            )),
            "{screen}"
        );
        roster.inside = None;
        assert!(!render(&roster, 120, 32).contains("Server 0.9.1"));
    }

    #[test]
    fn tavern_tabs_and_contacts_use_the_panel_height() {
        for (w, h) in [(80, 24), (100, 30), (120, 40), (200, 60), (48, 26)] {
            for scene in ["tavern", "tavern-empty", "tavern-crowd", "tavern-return"] {
                let view = render(&fixture(scene), w, h);
                let mut rows = view.lines().skip_while(|s| !s.contains("TAVERN"));
                assert!(rows.next().unwrap().contains("Tin Bell"), "{view}");
                assert!(rows.next().unwrap().contains("Services"), "{view}");
                if scene == "tavern-crowd" {
                    assert!(
                        view.contains("Visitor 24") && view.contains("bench."),
                        "{view}"
                    );
                    if h >= 40 {
                        assert!(view.matches("Visitor ").count() > 6, "{view}");
                    }
                } else if scene == "tavern" {
                    assert!(
                        rows.take(5).any(|r| r.contains("Adventure board")),
                        "{view}"
                    );
                }
            }
        }
    }
    #[test]
    fn introductions_and_training_respect_pacing_and_motion() {
        use settings::{Motion, Palette, Speed};
        for (speed, motion) in [
            (Speed::Relaxed, Motion::Off),
            (Speed::Normal, Motion::Off),
            (Speed::Fast, Motion::Off),
            (Speed::Instant, Motion::Off),
            (Speed::Normal, Motion::On),
        ] {
            let mut f = fixture("tavern");
            let mut path = fixture("company-30");
            for form in [&mut f, &mut path] {
                form.preferences.saved.theme = Palette::Monochrome;
                form.preferences.saved.event_speed = speed;
                form.preferences.saved.reduced_motion = motion;
            }
            let play = f.play_mut().unwrap();
            play.scene.story.opening = true;
            play.scene.story.prologue =
                Some(["Orchard".into(), "Library".into(), "Arrival".into()]);
            play.reading.revealed = 0;
            path.play_mut().unwrap().reveal = 0;
            let still = motion == Motion::On || speed == Speed::Instant;
            assert_eq!(
                f.sync_settings(false),
                if still { 0 } else { 8 * speed.delay() }
            );
            assert_eq!(
                path.sync_settings(false),
                if still { 0 } else { speed.delay() }
            );
            for (w, h) in [(40, 24), (80, 24), (160, 50)] {
                let frame = render(&f, w, h);
                assert!(
                    frame.contains("Orchard") && !frame.contains("[Services]"),
                    "{frame}"
                );
                assert_eq!(frame.contains("Arrival"), still);
                assert_eq!(render(&path, w, h).contains("guardian"), still);
            }
            let play = f.play_mut().unwrap();
            if !still {
                assert!(play.input(KeyCode::Char(' ')).is_none());
                assert_eq!(play.delay(), 350);
                assert!(play.input(KeyCode::Enter).is_none());
            }
            assert!(matches!(
                play.input(KeyCode::Char('x')),
                Some(CharacterCommand::Play {
                    action: Some(Move::Arrive),
                    ..
                })
            ));
        }
    }
    #[test]
    fn shared_sheet_previews_include_the_selected_subject() {
        for (w, h) in [(80, 24), (112, 30)] {
            for (scene, marker) in [
                ("company-03", "OTTIE QUICKREED"),
                ("company-11", "2/5 Deployed"),
                ("company-29", "ADVANCEMENT"),
                ("company-30", "guardian"),
                ("company-43", "Default"),
            ] {
                let view = render(&fixture(scene), w, h);
                assert!(view.contains(marker), "{scene} {marker} {view}");
            }
            let mut tavern = fixture("tavern");
            let view = render(&tavern, w, h);
            assert!(
                view.contains("[Services]") && view.contains("People"),
                "{view}"
            );
            let play = tavern.play_mut().unwrap();
            let revision = play.scene.revision.clone();
            assert!(play.input(KeyCode::Right).is_none());
            assert!(play.input(KeyCode::Enter).is_none());
            assert_eq!(play.scene.revision, revision);
            let people = render(&tavern, w, h);
            assert!(
                people.contains("[People]") && people.contains("No one is available to talk."),
                "{people}"
            );
        }
    }

    #[test]
    fn settlement_and_company_controls_fit() {
        for (w, h) in [(80, 24), (40, 24), (120, 36)] {
            let company = render(&fixture("company-07"), w, h);
            for marker in ["Company", "[G] Gear", "[F] You", "[S] Sheet", "[A]"] {
                assert!(company.contains(marker), "{marker} {company}");
            }
            let bag = render(&fixture("company-27"), w, h);
            for marker in ["Field 12 XP", "Completion 50 XP", "Extract"] {
                assert!(bag.contains(marker), "{marker} {bag}");
            }
            assert!(!bag.contains("Bonus"), "{bag}");
        }
    }
    #[test]
    fn journal_wraps_rewards_and_exposes_open_on_the_first_compact_frame() {
        let mut form = fixture("tavern");
        let play = form.play_mut().unwrap();
        play.scene.story.journal = [68, 12].map(|xp| {
            JournalEntry::Expedition(format!(
                "The Night Orchard / Complete / +{xp} XP / +16 g / rooms 6, fights 1, discoveries 1, doses 0 / stacks 1 secured"
            ))
        }).into();
        play.open_journal();
        play.reading.section = 1;
        for (width, height) in [(100, 30), (80, 24), (100, 30)] {
            let view = render(&form, width, height);
            for amount in ["+68 XP", "+12 XP"] {
                assert!(view.contains(amount), "{view}");
            }
            assert_eq!(view.contains("[Enter] Open"), width == 80, "{view}");
            if width == 100 {
                assert!(view.contains('…'), "{view}");
            }
        }
    }

    #[test]
    fn returned_finds_need_no_quest_reward_on_receipt_or_journal() {
        for scene in ["company-28", "company-34"] {
            let mut form = fixture(scene);
            let bag = &mut form.play_mut().unwrap().pack.as_mut().unwrap().data;
            bag.journal = vec!["Bell Crypt / Returned / +8 XP".into()];
            let receipt = bag.receipt.as_mut().unwrap();
            receipt.bounty = 0;
            receipt.keys = 1;
            let view = render(&form, 80, 24);
            assert!(view.contains("Bell Crypt / Returned"), "{view}");
            assert!(
                !view.contains("Quest reward") && !view.contains("0 g reward"),
                "{view}"
            );
            if scene == "company-34" {
                assert!(view.contains("1 key expired"), "{view}");
            }
        }
    }
    #[test]
    fn long_return_evidence_scrolls_without_losing_the_decision() {
        for (width, height) in [(48, 24), (80, 24), (120, 32)] {
            let mut form = fixture("exploration");
            let play = form.play_mut().unwrap();
            let PlayState::Expedition { exploration, .. } = &mut play.scene.state else {
                panic!()
            };
            exploration.withdrawal = false;
            exploration.terms = Some(format!(
                "Witness account. {}",
                "More evidence. ".repeat(145)
            ));
            exploration.completion_xp = 35;
            exploration.bonus_xp = 10;
            play.prompt.confirm = Some(Move::Extract);
            play.prompt.feedback = Some("Return? [Y] Yes  [Esc] Cancel".into());
            let first = render(&form, width, height);
            assert!(
                first.contains("Witness account") && first.contains("Cancel"),
                "{first}"
            );
            for _ in 0..20 {
                form.dispatch(KeyCode::PageDown);
            }
            let last = render(&form, width, height);
            for part in ["Field", "Completion 35", "Bonus 10", "Cancel"] {
                assert!(last.contains(part), "{part} {last}");
            }
            form.dispatch(KeyCode::Esc);
            assert!(form.play_mut().unwrap().prompt.confirm.is_none());
        }
    }
    #[test]
    fn force_decision_is_local_and_specific() {
        for scene in ["company-53", "company-54"] {
            let mut f = fixture(scene);
            let p = f.play_mut().unwrap();
            let protocol::play::PlayState::Expedition { exploration: e, .. } = &p.scene.state
            else {
                unreachable!()
            };
            let action = e.objects[e.risks[0].slot as usize].name.clone();
            let target = action.as_str();
            for (w, h) in [(80, 24), (112, 30), (48, 26)] {
                let screen = render(&f, w, h);
                for text in [
                    target,
                    "Rowan Vale",
                    "HP",
                    "extra prize",
                    "Cancel",
                    if scene == "company-53" {
                        "Fever"
                    } else {
                        "Force"
                    },
                ] {
                    assert!(screen.contains(text), "{text}: {screen}");
                }
                assert!(!screen.contains("Secure collected loot"));
                assert!(!screen.to_lowercase().contains("alarm"));
            }
            let p = f.play_mut().unwrap();
            let before = serde_json::to_string(&p.scene).unwrap();
            let pending = p.prompt.confirm.clone().unwrap();
            assert!(p.input(KeyCode::Esc).is_none());
            assert_eq!(before, serde_json::to_string(&p.scene).unwrap());
            assert!(p.prompt.confirm.is_none());
            p.prompt.replace(format!("force {action}"));
            assert!(p.input(KeyCode::Enter).is_none());
            assert!(
                matches!(p.input(KeyCode::Char('y')),Some(CharacterCommand::Play{action:Some(m),..}) if m==pending)
            );
            assert!(p.input(KeyCode::Char('y')).is_none());
        }
    }
    #[test]
    fn compatibility_is_scoped_to_the_requested_operation() {
        use KeyCode::*;
        let mut f = fixture("roster");
        let mut contracts = protocol::CONTRACTS;
        contracts.gameplay += 1;
        f.list.as_mut().unwrap()[0].details = Some(protocol::RealmStatus {
            status: protocol::Availability::Online,
            players: Some(1),
            capacity: 64.try_into().unwrap(),
            software: Some(protocol::Software {
                accounts: "0.1.1".into(),
                server: Some("0.3.0".into()),
                content: Some(4),
                contracts: Some(contracts),
            }),
        });
        assert!(matches!(f.dispatch(Enter), Action::Stay));
        assert!(f.info.as_ref().unwrap().contains("Client update"));
        f.dispatch(Esc);
        assert!(matches!(
            f.dispatch(Char('i')),
            Action::Send(CharacterCommand::Character { .. })
        ));
        let software = f.list.as_mut().unwrap()[0]
            .details
            .as_mut()
            .unwrap()
            .software
            .as_mut()
            .unwrap();
        software.contracts = Some(protocol::CONTRACTS);
        assert!(matches!(
            f.dispatch(Enter),
            Action::Send(CharacterCommand::Inspect { select: true, .. })
        ));
    }
    #[test]
    fn version_preserves_unsent_chat() {
        use KeyCode::*;
        let mut f = fixture("tavern");
        f.play_mut().unwrap().social.draft().insert_str("unsent");
        for key in "/version".chars().map(Char).chain([Enter, Esc]) {
            assert!(matches!(f.dispatch(key), Action::Stay));
        }
        assert_eq!(f.play_mut().unwrap().social.draft().lines()[0], "unsent");
    }
    #[test]
    fn version_is_local_and_restores_play() {
        use KeyCode::*;
        for scene in ["tavern", "exploration", "fight-02", "inventory-05"] {
            let mut f = fixture(scene);
            let before = render(&f, 80, 24);
            if scene.starts_with("inventory") {
                assert!(matches!(f.dispatch(Char('v')), Action::Stay));
            } else {
                for key in "/version".chars().map(Char).chain([Enter]) {
                    assert!(matches!(f.dispatch(key), Action::Stay), "{scene}");
                }
            }
            assert!(render(&f, 80, 24).contains("VERSION"), "{scene}");
            assert!(matches!(f.dispatch(Esc), Action::Stay));
            assert_eq!(render(&f, 80, 24), before, "{scene}");
        }
    }
    #[test]
    fn sheet_modal_restores_callers_and_selection() {
        use KeyCode::*;
        for (scene, key) in [
            ("board", Char('c')),
            ("prepare", Char('C')),
            ("fight-split", Char('s')),
            ("roster", Char('i')),
        ] {
            let mut f = fixture(scene);
            let before = render(&f, 80, 24);
            assert!(
                matches!(
                    f.dispatch(key),
                    Action::Send(CharacterCommand::Character { .. })
                ),
                "{scene}"
            );
            f.roster.as_mut().unwrap().live = fixture("sheet-03").roster.unwrap().live;
            for k in [
                Char('f'),
                Right,
                Down,
                Left,
                Enter,
                Char('d'),
                Char('/'),
                Right,
            ] {
                assert!(matches!(f.dispatch(k), Action::Stay))
            }
            assert!(render(&f, 80, 24).contains("INSPECT / INVESTIGATION"));
            f.dispatch(Esc);
            assert!(render(&f, 112, 30).contains("[F] Trained"));
            f.dispatch(Esc);
            assert_eq!(before, render(&f, 80, 24));
        }
        for alias in ["character", "status", "score"] {
            let mut f = fixture("exploration");
            let p = f.play_mut().unwrap();
            p.prompt.replace(alias.into());
            assert!(matches!(
                p.input(Enter),
                Some(CharacterCommand::Character {
                    revision: Some(_),
                    ..
                })
            ));
            assert!(p.exploring());
            assert_eq!(p.prompt.past.back().unwrap(), alias);
        }
    }
    #[test]
    fn item_history_is_independent_of_current_resource() {
        let mut f = fixture("items");
        let text = render(&f, 80, 24);
        assert!(text.contains("2 left  Ember tea +2 Mana") && !text.contains("Heal 0"));
        let p = f.play_mut().unwrap();
        let PlayState::Combat(b) = &mut p.scene.state else {
            panic!()
        };
        b.consumed.push((3, "Ember tea".into()));
        b.records.push(Record(1, 0, 0, Fact::Used(Skill::Use(3))));
        for a in &mut b.actions {
            if a.skill == Skill::Use(3) {
                a.name = "Ember tea +2 Focus".into();
            }
        }
        let text = render(&f, 80, 24);
        assert!(text.contains("uses Ember tea") && !text.contains("uses Ember tea +2 Focus"));
    }
    #[test]
    fn directional_retreat_uses_the_chosen_exit() {
        use KeyCode::*;
        let mut f = fixture("fight-12");
        let p = f.play_mut().unwrap();
        let PlayState::Combat(b) = &mut p.scene.state else {
            panic!()
        };
        b.retreats = vec![
            (Heading::South, "Chapel".into()),
            (Heading::West, "Vault".into()),
        ];
        p.scene.log = vec!["You hear movement to the West.".into()];
        assert!(render(&f, 80, 24).contains("> South"));
        assert!(matches!(f.dispatch(Down), Action::Stay));
        assert!(render(&f, 32, 14).contains("> West"));
        assert!(matches!(
            f.dispatch(Enter),
            Action::Send(CharacterCommand::Play {
                action: Some(Move::Retreat(Heading::West)),
                ..
            })
        ));
    }
    #[test]
    fn explicit_combat_selection_and_cancel() {
        use KeyCode::*;
        let mut f = fixture("fight-split");
        assert!(render(&f, 80, 24).contains("1/2 selected"));
        for key in [Char(' '), Char(' '), Enter] {
            assert!(matches!(f.dispatch(key), Action::Stay))
        }
        assert!(render(&f, 112, 30).contains("2/2 selected"));
        assert!(matches!(
            f.dispatch(Enter),
            Action::Send(CharacterCommand::Play {
                action: Some(Move::Decide(Decision {
                    targets: [1, 2],
                    ..
                })),
                ..
            })
        ));
        let mut f = fixture("fight-09");
        assert!(matches!(f.dispatch(Enter), Action::Stay));
        f.dispatch(Down);
        f.dispatch(Enter);
        let before = render(&f, 80, 24);
        f.dispatch(Char('i'));
        assert!(render(&f, 80, 24).contains("INSPECT"));
        f.dispatch(Esc);
        assert_eq!(before, render(&f, 80, 24));
        f.dispatch(Up);
        assert!(matches!(
            f.dispatch(Enter),
            Action::Send(CharacterCommand::Play {
                action: Some(Move::Decide(Decision {
                    skill: Skill::Ability(1),
                    targets: [2, 0],
                    ..
                })),
                ..
            })
        ));
        let mut f = fixture("fight-05");
        f.dispatch(Enter);
        assert!(render(&f, 80, 24).contains("ROWAN CORDIAL"));
        assert!(matches!(
            f.dispatch(Enter),
            Action::Send(CharacterCommand::Play {
                action: Some(Move::Decide(Decision {
                    skill: Skill::Use(1),
                    ..
                })),
                ..
            })
        ));
        let mut f = fixture("fight-14");
        let initial = render(&f, 80, 24);
        f.dispatch(Up);
        assert_ne!(initial, render(&f, 80, 24));
        f.dispatch(Down);
        render(&f, 32, 14);
        assert_eq!(initial, render(&f, 80, 24));
    }
    #[test]
    fn linux_consent_is_readable_at_minimum_size() {
        if cfg!(target_os = "linux") {
            let f = fixture("login-consent");
            for (w, h) in [(32, 14), (80, 24)] {
                let view = render(&f, w, h);
                assert!(
                    view.contains("not encrypted") && view.contains("> Cancel"),
                    "{view}"
                );
            }
        }
    }
    #[test]
    fn resolved_battle_and_feedback_are_read_only() {
        let victory = render(&fixture("company-25"), 80, 24);
        assert!(victory.contains("Group defeated"), "{victory}");
        use KeyCode::*;
        for (scene, finish) in [
            ("fight-16", "Glass Comet"),
            ("fight-20", "escaped"),
            ("fight-21", "Death save  d20 4"),
        ] {
            let mut f = fixture(scene);
            let view = render(&f, 80, 24);
            assert!(!view.contains("[1] Attack"));
            if scene == "fight-16" {
                assert!(view.contains("0/20") && !view.contains("Toll"), "{view}");
            }
            assert!(matches!(f.dispatch(Char('l')), Action::Stay));
            assert!(render(&f, 80, 24).contains(finish));
            assert!(matches!(f.dispatch(Esc), Action::Stay));
            assert_eq!(render(&f, 80, 24), view);
        }
        let mut f = fixture("fight-08");
        let p = f.play_mut().unwrap();
        let old = p.clone();
        p.scene.revision = "531".into();
        let PlayState::Combat(b) = &mut p.scene.state else {
            panic!()
        };
        b.serial += 3;
        b.records.extend([
            Record(1, 0, 1, Fact::Used(Skill::Weapon)),
            Record(1, 0, 1, Fact::Hit(15, 2, 10, false, 2)),
            Record(2, 0, 0, Fact::Ready),
        ]);
        let hp = b.foes[0].hp;
        b.foes[0].hp -= 2;
        p.present(&old);
        assert_eq!(p.delay(), 550);
        let reconnect = play::Play::new(p.scene.clone(), p.sheet.clone());
        assert!(reconnect.playback.is_none());
        f.dispatch(Char('l'));
        assert_eq!(f.play_mut().unwrap().delay(), 0);
        f.dispatch(Esc);
        f.dispatch(Char('p'));
        assert!(render(&f, 80, 24).contains("Event speed"));
        f.dispatch(Right);
        f.dispatch(Esc);
        assert_eq!(f.preferences.saved, settings::Settings::default());
        let p = f.play_mut().unwrap();
        assert_eq!(p.delay(), 550);
        assert_eq!(p.combat().unwrap().foes[0].hp, hp);
        assert!(matches!(f.dispatch(Enter), Action::Stay));
        assert!(!render(&f, 80, 24).contains("CHOOSE TARGET"));
        f.dispatch(Char(' '));
        let p = f.play_mut().unwrap();
        assert_eq!(p.combat().unwrap().foes[0].hp, hp - 2);
        assert!(p.delay() < 250);
        assert!(p.input(Char('x')).is_none());
        assert_eq!(p.delay(), 0);
        assert_eq!(p.combat().unwrap().round, old.combat().unwrap().round);
        p.settings.event_speed = settings::Speed::Instant;
        p.present(&old);
        assert!(p.playback.is_none());
    }
    #[test]
    fn named_tabs_show_the_selected_section_on_first_draw() {
        for (name, tab, content) in [
            ("class-training", "Training", "Training options"),
            ("class-equipment", "Equipment", "Mage Dirk"),
            ("class-progression", "Progression", "Elementalist"),
            ("sheet-attributes", "Attributes", "Charisma"),
            ("sheet-skills", "Skills", "Investigation"),
            ("sheet-equipment", "Equipment", "Dirk"),
            ("review-training", "Training", "Arcana"),
        ] {
            let f = fixture(name);
            if !name.starts_with("sheet") {
                assert_eq!(f.profile_tabs().unwrap()[f.profile_tab], tab, "{name}");
            }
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
                "Tiefling",
                "Gravekeeper",
                "Armor class",
                "Experience",
                "24 g",
                "Supplies",
                "1/2",
                "6/10",
            ] {
                assert!(text.contains(label), "{text}");
            }
            assert!(!text.contains("Cost"));
            assert!(text.lines().any(|l| l.contains("HP") && l.contains("6/10")));
        }
        form.dispatch(KeyCode::PageDown);
        let scrolled = render(&form, 32, 14);
        assert!(scrolled.contains("Proficiency"), "{scrolled}");
        form.dispatch(KeyCode::Right);
        assert!(render(&form, 32, 14).contains("Charisma"));
        form.dispatch(KeyCode::Left);
        assert_eq!(render(&form, 32, 14), scrolled);
    }
    #[test]
    fn map_owns_the_workspace() {
        for (width, height) in [(80, 24), (112, 30), (35, 38)] {
            let view = render(&fixture("explore-map"), width, height);
            assert!(view.contains("DUNGEON MAP") && view.contains("Secret"));
            assert!(view.contains("Elite"), "{view}");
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
                    assert!(text.contains("Pact Charges"));
                }
            }
        }
        let mut f = fixture("class");
        assert!(render(&f, 80, 24).contains("Glass Comet"));
        assert!(matches!(f.dispatch(KeyCode::Right), Action::Stay));
        assert!(render(&f, 112, 30).contains("Training options"));
        let mut f = fixture("sheet");
        f.dispatch(KeyCode::Right);
        assert!(render(&f, 80, 24).contains("SAVE"));
    }
    #[test]
    fn readiness_points_to_the_tavern_for_rest() {
        let mut form = fixture("board");
        form.play_mut()
            .unwrap()
            .scene
            .ailments
            .push("Exhausted".into());
        for key in [None, Some(KeyCode::Enter)] {
            if let Some(key) = key {
                form.dispatch(key);
            }
            for (w, h) in [(80, 24), (120, 40)] {
                let view = render(&form, w, h);
                assert!(view.contains("Ailments · rest in tavern"), "{view}");
            }
        }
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
        f.dispatch(KeyCode::Char('2'));
        assert!(render(&f, 80, 24).contains("Glass Comet"));
        f.dispatch(KeyCode::Char('/'));
        for c in "123dat".chars() {
            assert!(matches!(f.dispatch(KeyCode::Char(c)), Action::Stay));
        }
        f.dispatch(KeyCode::Esc);
        f.dispatch(KeyCode::Esc);
        assert!(matches!(f.dispatch(KeyCode::Enter), Action::Stay));
        assert!(matches!(
            f.dispatch(KeyCode::Enter),
            Action::Send(CharacterCommand::Play {
                action: Some(Move::Decide(Decision {
                    skill: Skill::Ability(0),
                    ..
                })),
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
    fn independent_return_shows_only_field_rewards_and_preserves_the_destination() {
        for fixture_name in ["exploration", "company-27"] {
            let mut f = fixture(fixture_name);
            let p = f.play_mut().unwrap();
            let PlayState::Expedition {
                exploration,
                choices,
                ..
            } = &mut p.scene.state
            else {
                panic!()
            };
            exploration.explore = true;
            exploration.withdrawal = false;
            exploration.dungeon = "Bell Crypt · Lost Singers".into();
            exploration.objective = "Explore freely.".into();
            exploration.terms = None;
            exploration.completion_xp = 0;
            exploration.bonus_xp = 0;
            exploration.keys.clear();
            p.scene.earned = 8;
            if let Some(pack) = &mut p.pack {
                pack.data.bounty = 0;
                pack.data.xp = 8;
            } else {
                choices.push(ChoiceView {
                    action: Move::Extract,
                    label: "Return home with your finds".into(),
                });
                assert!(enter(p, "return").is_none());
                assert_eq!(p.prompt.confirm, Some(Move::Extract));
            }
            for (width, height) in [(40, 24), (80, 24), (120, 36)] {
                let text = tests::render(&f, width, height);
                for part in [
                    "Bell Crypt",
                    "Lost Singers",
                    "Field 8 XP",
                    "Return home",
                    "Esc",
                ] {
                    assert!(text.contains(part), "{part} missing in {text}");
                }
                for part in [
                    "WITHDRAW",
                    "Completion",
                    "Bonus",
                    "Quest reward",
                    "keys expire",
                ] {
                    assert!(!text.contains(part), "unexpected {part} in {text}");
                }
            }
            assert!(matches!(f.dispatch(KeyCode::Esc), Action::Stay));
            assert!(f.play_mut().unwrap().prompt.confirm.is_none());
        }
    }
    #[test]
    fn assistance_feedback_shares_the_reason_for_equivalent_approaches() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        let PlayState::Expedition { exploration, .. } = &mut p.scene.state else {
            panic!()
        };
        let o = &mut exploration.objects[0];
        o.name = "Porters".into();
        o.aliases.clear();
        o.key = None;
        o.actions.clear();
        o.unavailable = vec![
            (Verb::Help, "Already done.".into()),
            (Verb::Calm, "Already done.".into()),
        ];
        assert!(enter(p, "actions porters").is_none());
        let text = p.prompt.feedback.as_ref().unwrap();
        assert!(text.contains("calm/help"));
        assert_eq!(text.matches("Already done.").count(), 1);
        for command in ["help porters", "aid porters", "calm porters"] {
            assert!(enter(p, command).is_none());
            assert!(
                p.prompt
                    .feedback
                    .as_ref()
                    .unwrap()
                    .contains("Already done.")
            );
        }
    }
    #[test]
    fn perceived_groups_and_wait_use_authoritative_choices() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        let PlayState::Expedition {
            exploration,
            choices,
            ..
        } = &mut p.scene.state
        else {
            panic!()
        };
        exploration.engage = vec![(7, "Watch".into()), (2, "Watch".into())];
        for action in [Move::Engage(2), Move::Engage(7), Move::Wait] {
            choices.push(ChoiceView {
                action,
                label: "Action".into(),
            });
        }
        assert!(enter(p, "attack watch").is_none());
        assert!(p.prompt.confirm.is_none());
        assert!(enter(p, "attack 2").is_none());
        assert_eq!(p.prompt.confirm, Some(Move::Engage(2)));
        p.input(KeyCode::Esc);
        assert!(matches!(
            enter(p, "wait"),
            Some(protocol::roster::CharacterCommand::Play {
                action: Some(Move::Wait),
                ..
            })
        ));
        let PlayState::Expedition { exploration, .. } = &mut p.scene.state else {
            panic!()
        };
        exploration.engage.truncate(1);
        assert!(enter(p, "attack").is_none());
        assert!(p.prompt.confirm.is_none());
        assert!(p.prompt.feedback.as_deref().unwrap().contains("1. Watch"));
    }
    #[test]
    fn authored_targets_share_completion_ambiguity_and_conversation() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        let PlayState::Expedition { exploration, .. } = &mut p.scene.state else {
            panic!()
        };
        let label = "A traveller";
        let mut person = exploration.objects[0].clone();
        person.person = Some(21);
        person.name = label.into();
        person.aliases.clear();
        person.actions = vec![Verb::Talk];
        person.state = "A traveller is here.".into();
        p.scene.story.people = vec![(21, label.into(), "Wet sleeves.".into())];
        exploration.objects = vec![person.clone()];
        for verb in ["talk", "talk to", "ask"] {
            p.prompt.replace(format!("{verb} tra"));
            assert!(p.candidates().iter().any(|s| s.contains("traveller")));
            assert!(matches!(
                enter(p, &format!("{verb} the traveller")),
                Some(CharacterCommand::Play {
                    action: Some(Move::Talk(21)),
                    ..
                })
            ));
        }
        assert!(enter(p, "examine traveller").is_none());
        assert_eq!(p.prompt.feedback.as_deref(), Some("Wet sleeves."));
        let PlayState::Expedition { exploration, .. } = &mut p.scene.state else {
            panic!()
        };
        person.person = Some(22);
        exploration.objects.push(person);
        p.scene
            .story
            .people
            .push((22, label.into(), "Grey coat.".into()));
        assert!(enter(p, "talk traveller").is_none());
        assert!(p.prompt.feedback.as_ref().unwrap().contains("Which"));
        assert!(matches!(
            enter(p, "ask traveller 2"),
            Some(CharacterCommand::Play {
                action: Some(Move::Talk(22)),
                ..
            })
        ));
        let PlayState::Expedition {
            exploration,
            choices,
            ..
        } = &mut p.scene.state
        else {
            panic!()
        };
        for (o, name) in exploration.objects.iter_mut().zip(["Ada Grey", "Ada Lane"]) {
            o.name = format!("{name} · Guide");
            o.aliases.push(name.into());
        }
        choices.push(protocol::play::ChoiceView {
            action: Move::Interact(0, Verb::Talk),
            label: "Ask Ada Grey".into(),
        });
        p.prompt.replace("talk to ada g".into());
        assert!(p.candidates().contains(&"talk to ada grey".to_owned()));
        assert!(enter(p, "talk ada").is_none());
        assert!(p.prompt.feedback.as_ref().unwrap().contains("Which"));
        for (line, action) in [
            ("talk to Ada Grey", Move::Talk(21)),
            ("ask Ada Grey", Move::Interact(0, Verb::Talk)),
            ("talk Ada Lane · Guide", Move::Talk(22)),
        ] {
            assert!(
                matches!(enter(p, line), Some(CharacterCommand::Play { action: Some(a), .. }) if a == action)
            );
        }
    }
    #[test]
    fn lead_uses_names_and_gear_follows_a_reserve() {
        let mut f = fixture("company-16");
        let p = f.play_mut().unwrap();
        p.identify_player("Orla Vale");
        let PlayState::Expedition { exploration, .. } = &mut p.scene.state else {
            panic!()
        };
        exploration.party[1].1 = "Nim Reed".into();
        let nim = exploration.party[1].0;
        exploration.lead = exploration.party[2].0;
        for (name, id) in [("nim", nim), ("Orla", 0), ("orla vale", 0), ("founder", 0)] {
            assert!(
                matches!(enter(p, &format!("lead {name}")), Some(CharacterCommand::Play{action: Some(Move::Lead(actor)), ..}) if actor == id)
            );
        }
        let mut f = fixture("company-07");
        let ui = &mut f
            .roster
            .as_mut()
            .unwrap()
            .live
            .as_mut()
            .unwrap()
            .party
            .as_mut()
            .unwrap()
            .ui;
        let id = ui.selected_member().unwrap().key;
        let mut directory = ui.data.clone();
        let row = directory.rows.iter_mut().find(|m| m.key == id).unwrap();
        row.name = "Nell".into();
        row.position = None;
        *ui = play::company::CompanyUi::new(directory, Some(ui));
        assert!(tests::render(&f, 100, 30).contains("Nell"));
        assert!(
            matches!(f.dispatch(KeyCode::Char('g')), Action::Send(CharacterCommand::Character{member: Some(key), ..}) if key == id)
        );
    }
    #[test]
    fn contextual_commands_keep_room_focus() {
        let mut f = fixture("explore-complete");
        let p = f.play_mut().unwrap();
        p.prompt.clear();
        assert!(p.candidates().contains(&"turn exhaust wheel".into()));
        assert_ne!(p.candidates()[0], "abandon");
        assert!(enter(p, "use wheel").is_none());
        assert!(
            !p.prompt
                .feedback
                .as_ref()
                .unwrap()
                .contains("turn exhaust wheel")
        );
        assert!(matches!(
            enter(p, "turn the exhaust wheel"),
            Some(CharacterCommand::Play {
                action: Some(Move::Interact(0, Verb::Vent)),
                ..
            })
        ));
        assert!(enter(p, "return").is_none());
        assert!(p.prompt.feedback.as_deref().unwrap().contains("entrance"));
        assert!(enter(p, "withdraw").is_none());
        assert!(p.prompt.feedback.as_deref().unwrap().contains("entrance"));
    }
    #[test]
    fn completion_discloses_only_applicable_techniques() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        let PlayState::Expedition { exploration, .. } = &mut p.scene.state else {
            panic!()
        };
        let seal = &mut exploration.objects[0];
        seal.name = "Burial seal".into();
        seal.aliases = vec!["seal".into()];
        seal.actions = vec![Verb::Consecrate, Verb::Examine];
        assert!(p.candidates().contains(&"pray burial seal".into()));
        assert!(enter(p, "actions seal").is_none());
        assert!(p.prompt.feedback.as_ref().unwrap().contains("pray"));
        p.prompt.replace("look at the bur".into());
        assert_eq!(p.candidates(), ["look at the burial seal"]);
        assert!(matches!(
            enter(p, "look at the seal"),
            Some(CharacterCommand::Play {
                action: Some(Move::Interact(0, Verb::Examine)),
                ..
            })
        ));
        assert!(matches!(
            enter(p, "pray at the seal"),
            Some(CharacterCommand::Play {
                action: Some(Move::Interact(0, Verb::Consecrate)),
                ..
            })
        ));
        assert!(enter(p, "talk to the merchant").is_none());
    }
    #[test]
    fn quest_verbs_use_visible_targets_and_prerequisites() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        let PlayState::Expedition { exploration: e, .. } = &mut p.scene.state else {
            panic!()
        };
        e.objects = vec![
            Visible {
                person: None,
                key: None,
                name: "dispatch".into(),
                aliases: vec!["letter".into()],
                state: "Held by the porter.".into(),
                detail: None,
                actions: vec![Verb::Examine],
                read: false,
                document: None,
                unavailable: vec![(Verb::Take, "Held by the porter.".into())],
            },
            Visible {
                person: None,
                key: None,
                name: "porter".into(),
                aliases: vec![],
                state: "A porter waits.".into(),
                detail: None,
                actions: vec![Verb::Talk],
                read: false,
                document: None,
                unavailable: vec![(Verb::Persuade, "Hear them first.".into())],
            },
            Visible {
                person: None,
                key: None,
                name: "deed".into(),
                aliases: vec![],
                state: "Two seals.".into(),
                detail: Some("Hours.".into()),
                actions: vec![],
                read: true,
                document: None,
                unavailable: vec![(Verb::Read, "Hours.".into())],
            },
            Visible {
                person: None,
                key: None,
                name: "Millers".into(),
                aliases: vec![],
                state: "Waiting.".into(),
                detail: None,
                actions: vec![Verb::Present],
                read: false,
                document: Some(2),
                unavailable: vec![],
            },
        ];
        for (line, why) in [
            ("show the deed to the porter", "does not concern"),
            ("ask porter about cargo", "Topics"),
            ("take the letter", "Held by the porter"),
            ("persuade porter", "Hear them first"),
            ("resolve job", "Unknown command"),
        ] {
            assert!(enter(p, line).is_none());
            assert!(
                p.prompt.feedback.as_deref().unwrap().contains(why),
                "{:?}",
                p.prompt.feedback
            );
        }
        for (line, n, v) in [
            ("talk to the porter", 1, Verb::Talk),
            ("speak to the porter", 1, Verb::Talk),
            ("show the deed to the Millers", 3, Verb::Present),
        ] {
            assert!(
                matches!(enter(p,line),Some(CharacterCommand::Play{action:Some(Move::Interact(k,a)),..}) if n==k && a==v)
            );
        }
        let PlayState::Expedition { exploration: e, .. } = &mut p.scene.state else {
            panic!()
        };
        e.objects[2].name = "badge".into();
        e.objects[2].read = false;
        e.objects[2].unavailable.clear();
        assert!(matches!(
            enter(p, "show badge to Millers"),
            Some(CharacterCommand::Play {
                action: Some(Move::Interact(3, Verb::Present)),
                ..
            })
        ));
    }
    #[test]
    fn identical_local_retries_show_one_warning_and_keep_new_feedback() {
        let mut f = fixture("explore-ambiguous");
        let p = f.play_mut().unwrap();
        for _ in 0..3 {
            assert!(enter(p, "open chest").is_none());
            assert!(p.prompt.feedback.as_ref().unwrap().contains("Which chest"));
            assert!(p.prompt.replies.is_empty());
        }
        assert!(enter(p, "look").is_none());
        assert_eq!(p.prompt.replies.len(), 1);
        assert!(p.prompt.replies[0].contains("Which chest"));
        assert!(!p.prompt.feedback.as_ref().unwrap().contains("Which chest"));
    }
    #[test]
    fn returning_to_exploration_keeps_the_last_action_and_restores_context() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        p.scene.log = vec!["The catch gives way.".into()];
        let revision = p.scene.revision.clone();
        p.resume_exploration();
        assert_eq!(p.scene.log[0], format!("Resumed at {}.", p.scene.location));
        assert_eq!(p.scene.log[1], p.scene.description);
        assert_eq!(p.scene.log[2], "The catch gives way.");
        assert_eq!(p.scene.revision, revision);
    }
    #[test]
    fn revisits_show_changed_room_text_once_even_for_identical_names() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        let mut step = |x, description: &str| {
            let old = p.scene.clone();
            p.scene.revision = (old.revision.parse::<u64>().unwrap() + 1).to_string();
            p.scene.description = description.into();
            p.scene.log = vec!["Back at the steps.".into()];
            let PlayState::Expedition { exploration, .. } = &mut p.scene.state else {
                panic!()
            };
            exploration.markers = vec![([x, 0], 'E')];
            p.archive(&old);
            p.scene.log.iter().any(|line| line == description)
        };
        step(0, "One miner waits.");
        step(1, "The store is empty.");
        assert!(step(0, "Both miners are here."));
        assert!(!step(1, "The store is empty."));
        assert!(!step(0, "Both miners are here."));
    }
    #[test]
    fn room_feedback_distinguishes_scenery_groups_and_unavailable_actions() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        p.scene.description = "A man splints his ankle beside a broken wheel.".into();
        let PlayState::Expedition { exploration: e, .. } = &mut p.scene.state else {
            panic!()
        };
        let mut arch = e.objects[0].clone();
        arch.name = "arch".into();
        arch.actions = vec![Verb::Brace];
        arch.aliases.clear();
        let slot = e.objects.len() as u8;
        e.objects.push(arch);
        e.engage = vec![(3, "Rock Rat".into())];
        e.objects[0].actions = vec![Verb::Examine];
        e.objects[0].unavailable = vec![(Verb::Disarm, "Clear the grille first.".into())];
        let inspect = format!("actions {}", e.objects[0].name);
        for (command, expected) in [
            ("actions man", "separately"),
            ("talk to the man", "separately"),
            ("actions the broken wheel", "separately"),
            ("actions broken whee", "No matching"),
            ("actions rock rat", "attack"),
            ("calm rat", "attack"),
            ("actions ghost", "No matching"),
            (inspect.as_str(), "examine"),
        ] {
            assert!(enter(p, command).is_none());
            let reply = p.prompt.feedback.as_deref().unwrap();
            assert!(reply.contains(expected), "{command}: {reply}");
        }
        assert!(
            p.prompt
                .feedback
                .as_ref()
                .unwrap()
                .contains("Clear the grille")
        );
        for line in ["brace arch", "repair arch"] {
            assert!(matches!(enter(p, line), Some(CharacterCommand::Play{
                action:Some(Move::Interact(n,Verb::Brace)), ..
            }) if n == slot));
        }
    }
    #[test]
    fn company_quick_status_and_compact_comparisons_remain_legible() {
        let mut f = fixture("company-18");
        for quick in [true, false] {
            let p = f.play_mut().unwrap();
            p.scene.resource = "Pact Charges".into();
            let PlayState::Combat(b) = &mut p.scene.state else {
                panic!()
            };
            b.quick = quick;
            let text = tests::render(&f, 80, 24);
            assert!(
                text.contains("Pact Charges")
                    && text.contains(if quick { "Quick ready" } else { "Quick spent" }),
                "{text}"
            );
        }
        let mut f = fixture("inventory-05");
        let p = f.play_mut().unwrap();
        let pack = p.pack.as_mut().unwrap();
        let key = pack.selected().unwrap().key;
        let row = pack.data.rows.iter_mut().find(|r| r.key == key).unwrap();
        row.proposed.as_mut().unwrap().changes = vec![("intimidation".into(), 2, 3)];
        for w in [80, 35, 120] {
            let text = tests::render(&f, w, 38);
            assert!(text.contains("Gravebound Blade"), "{text}");
            if w == 35 {
                assert!(text.contains("intimidation  +2 > +3"), "{text}");
                f.dispatch(KeyCode::PageDown);
                let text = tests::render(&f, w, 38);
                assert!(text.contains("Damage type  "), "{text}");
            }
            assert_eq!(
                f.play_mut()
                    .unwrap()
                    .pack
                    .as_ref()
                    .unwrap()
                    .selected()
                    .unwrap()
                    .key,
                key
            );
        }
    }
    #[test]
    fn remaining_approaches_and_components() {
        let mut f = fixture("explore-ambiguous");
        let p = f.play_mut().unwrap();
        let PlayState::Expedition { exploration: e, .. } = &mut p.scene.state else {
            panic!()
        };
        e.objects[0].state = "A painted cloud covers the lid.".into();
        let mut inventory = fixture("inventory-05");
        let mut bag = inventory.play_mut().unwrap().pack.take().unwrap();
        assert!(matches!(
            enter(p, "examine cloud"),
            Some(CharacterCommand::Bag { .. })
        ));
        bag.resolve_in(&std::mem::take(&mut p.query), Some(&p.scene));
        assert!(bag.message.contains("separately"));
        p.scene.description = "Sword cuts score the boards.".into();
        bag.data.rows[0].name = "Sword".into();
        bag.data.rows[0].loose = true;
        assert!(matches!(
            enter(p, "get the sword"),
            Some(CharacterCommand::Bag { .. })
        ));
        bag.resolve_in(&std::mem::take(&mut p.query), Some(&p.scene));
        assert!(bag.matches.contains(&0));
        bag.typing = true;
        bag.dialog = None;
        bag.matches.clear();
        p.pack = Some(bag);
        assert!(enter(p, "get the sword").is_none());
        assert!(p.pack.take().unwrap().matches.contains(&0));
        let PlayState::Expedition { exploration: e, .. } = &mut p.scene.state else {
            panic!()
        };
        e.objects[0].aliases.push("trigger".into());
        e.objects[0].actions = vec![Verb::Disarm, Verb::Secure];
        e.objects[1].actions = vec![Verb::Threaten, Verb::Force];
        e.objects[1].unavailable = vec![(Verb::Persuade, "Failed.".into())];
        for (line, slot, verb) in [
            ("seal trigger", 0, Verb::Secure),
            ("disarm trigger", 0, Verb::Disarm),
            ("intimidate chest 2", 1, Verb::Threaten),
        ] {
            assert!(
                matches!(enter(p,line),Some(CharacterCommand::Play{action:Some(Move::Interact(i,v)),..}) if i==slot && v==verb)
            );
        }
        assert!(enter(p, "actions chest").is_none());
        assert!(p.prompt.feedback.as_ref().unwrap().contains("Which chest"));
        assert!(enter(p, "actions chest 2").is_none());
        let text = p.prompt.feedback.as_ref().unwrap();
        assert!(text.contains("force") && text.contains("Failed"));
        assert!(matches!(
            enter(p, "search belongings"),
            Some(CharacterCommand::Bag { .. })
        ));
    }
    #[test]
    fn downed_shortcut_only_sends_the_offered_death_save() {
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        p.scene.hp = 0;
        assert!(p.input(KeyCode::Enter).is_none());
        assert!(p.input(KeyCode::Char('1')).is_none());
        let PlayState::Expedition { choices, .. } = &mut p.scene.state else {
            panic!()
        };
        choices.push(ChoiceView {
            label: "Roll death save".into(),
            action: Move::DeathSave,
        });
        assert!(matches!(
            p.input(KeyCode::Enter),
            Some(CharacterCommand::Play {
                action: Some(Move::DeathSave),
                ..
            })
        ));
    }

    #[test]
    fn bulk_collection_never_selects_an_object() {
        for available in [false, true] {
            let mut f = fixture("exploration");
            let p = f.play_mut().unwrap();
            let PlayState::Expedition {
                exploration,
                choices,
                ..
            } = &mut p.scene.state
            else {
                panic!()
            };
            if !available {
                choices.retain(|c| c.action != Move::Take);
            }
            let object = |name: &str, action| Visible {
                name: name.into(),
                state: format!("You see {name}."),
                aliases: vec![],
                actions: vec![action],
                person: None,
                key: None,
                document: None,
                detail: None,
                unavailable: vec![],
                read: false,
            };
            exploration.objects = vec![
                object("appointment seals", Verb::Take),
                object("call line", Verb::Disarm),
                object("writ", Verb::Read),
                object("altar", Verb::Consecrate),
                object("ledger", Verb::Investigate),
                object("counter", Verb::Search),
            ];
            if available {
                exploration.objects.push(object("Iron key", Verb::Take));
                exploration.objects.push(object("chest", Verb::Loot));
            }
            for line in ["TAKE   ALL", "get all"] {
                let sent = enter(p, line);
                if available {
                    assert!(matches!(
                        sent,
                        Some(CharacterCommand::Play {
                            action: Some(Move::Take),
                            ..
                        })
                    ));
                } else {
                    assert!(sent.is_none());
                    assert!(
                        p.prompt
                            .feedback
                            .as_deref()
                            .unwrap()
                            .contains("No loose loot")
                    );
                }
            }
            for line in [
                "take",
                "get",
                "disarm",
                "pray",
                "investigate",
                "search",
                "take writ",
            ] {
                assert!(enter(p, line).is_none(), "{line}");
                assert!(p.prompt.feedback.is_some());
            }
            assert!(matches!(
                enter(p, "study ledger"),
                Some(CharacterCommand::Play {
                    action: Some(Move::Interact(4, Verb::Investigate)),
                    ..
                })
            ));
            assert!(matches!(
                enter(p, "take appointment seals"),
                Some(CharacterCommand::Play {
                    action: Some(Move::Interact(0, Verb::Take)),
                    ..
                })
            ));
            if available {
                assert!(matches!(
                    enter(p, "get key"),
                    Some(CharacterCommand::Play {
                        action: Some(Move::Interact(6, Verb::Take)),
                        ..
                    })
                ));
                assert!(matches!(
                    enter(p, "loot chest"),
                    Some(CharacterCommand::Play {
                        action: Some(Move::Interact(7, Verb::Loot)),
                        ..
                    })
                ));
            }
        }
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
        for (line, tab) in [("i", 7), ("inventory", 7), ("eq", 4), ("equipment", 4)] {
            assert!(
                matches!(enter(p,line),Some(CharacterCommand::Character { member: None, revision: Some(revision), .. }) if revision == p.scene.revision)
            );
            assert_eq!(p.sheet_tab, tab);
            assert!(p.query.is_empty());
        }
    }
    #[test]
    fn map_restores_drafts_and_keys_are_specific() {
        use protocol::roster::CharacterCommand;
        let mut f = fixture("exploration");
        let p = f.play_mut().unwrap();
        for (command, expected) in [
            ("actions gate", "You have the Brass key."),
            ("actions chest", "Unlock requires the Iron key."),
            ("unlock chest with iron key", "Requires the Iron key."),
            ("use iron key on gate", "Requires the Brass key."),
        ] {
            assert!(enter(p, command).is_none());
            assert!(p.prompt.feedback.as_ref().unwrap().contains(expected));
        }
        for line in [
            "use iron key on gate",
            "unlock gate with unknown",
            "use brass key on",
            "exmaine chest",
        ] {
            assert!(enter(p, line).is_none());
        }
        assert!(p.prompt.feedback.as_ref().unwrap().contains("examine"));
        for line in [
            "unlock gate with key",
            "use brass key on gate",
            "unlock the gate with the brass key",
            "use a brass key on the gate",
        ] {
            assert!(matches!(
                enter(p, line),
                Some(CharacterCommand::Play {
                    action: Some(Move::Interact(1, Verb::Unlock)),
                    ..
                })
            ));
        }
        p.prompt.replace("search ch".into());
        p.input(KeyCode::Char('~'));
        let start = p.prompt.cursor;
        p.input(KeyCode::Tab);
        assert_ne!(start, p.prompt.cursor);
        p.input(KeyCode::Esc);
        assert!(!p.prompt.expanded);
        assert_eq!(p.prompt.line(), "search ch");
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
