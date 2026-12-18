use super::*;
use crate::accounts::play::battle::{Panel, Popup};
use protocol::play::*;
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length},
        Layout,
    },
    widgets::{List, ListItem, ListState},
};
fn name(b: &Combat, id: u16) -> &str {
    if id == 0 {
        "You"
    } else {
        b.foes
            .iter()
            .find(|f| f.id == id)
            .map_or("Departed foe", |f| &f.name)
    }
}
fn short(b: &Combat, id: u16) -> String {
    let s = name(b, id);
    if let Some((base, n)) = s.split_once(" #") {
        format!("{}#{n}", base.split_whitespace().last().unwrap_or(base))
    } else {
        s.split_whitespace().last().unwrap_or(s).into()
    }
}
fn effect(e: Effect) -> &'static str {
    use Effect::*;
    match e {
        None => "",
        Interrupt => "Interrupt channel",
        Expose => "Expose: -2 AC next attack",
        Iron => "Ward 5, counter 2",
        Sanctuary => "Ward 4 until next turn",
        Weaken => "Disadvantage next attack",
        Root => "Stop next charge",
        Mark => "+2 next hit",
        Cleanse => "Remove Burn",
        Entangle => "Root + Weaken",
        Regrowth => "+2 HP next 3 turns",
        Veil => "Hinder next attack",
        Curse => "+1 on hits for 2 turns",
        Leech => "Heal 3 on hit, 5 cursed",
        Slow => "Act last next round",
        Ward => "Absorb 5 until next turn",
    }
}
fn intent(b: &Combat, f: &Opponent) -> String {
    use Intent::*;
    let target = short(b, f.target);
    match f.intent {
        Mend => format!("Channel: heal {target} 4 HP"),
        Banner if f.target == 0 => "Overextend: exposed next".into(),
        Banner | Rally => format!("Order {target} to crush"),
        Burrow => "+2 AC, then surface".into(),
        Crush | Surface => "Heavy strike / Defend to block".into(),
        Toll | Alarm => "Channel: summon reinforcement".into(),
        Sing => "Channel: burn 1 HP for 2 turns".into(),
        Distract => "Hinder your next attack".into(),
        Brace => "Armor +2 until next turn".into(),
        Attack => "Melee attack".into(),
        Prepare => "Acts next round".into(),
        Interrupted => "Channel interrupted".into(),
    }
}
fn reason(a: &OptionView) -> &'static str {
    match a.reason {
        None => "Ready",
        Some(Reason::Depleted) => "Depleted",
        Some(Reason::Full) => "Full HP",
        Some(Reason::Spent) => "Quick spent",
        Some(Reason::NeedPair) => "Need 2 foes",
        Some(Reason::Trapped) => "No safe exit",
    }
}
fn cost(a: &OptionView) -> String {
    if a.stock > 0 {
        format!("{} left", a.stock)
    } else if a.cost == 0 {
        "Free".into()
    } else {
        format!("{} pts", a.cost)
    }
}
fn preview(a: &OptionView, f: &Opponent) -> String {
    let mut text = format!("{} / {}", a.name, if a.quick { "Quick" } else { "Main" });
    if a.aim != Aim::SelfOnly {
        text += &format!(" / {}", f.name)
    }
    if let Some((_, p, [lo, hi])) = a.previews.iter().find(|v| v.0 == f.id) {
        text += &format!(" / {}% / {lo}-{hi} dmg", f32::from(*p) / 100.);
        if let Some((_, v)) = f.known.iter().find(|v| Some(v.0) == a.element) {
            text += &format!(" {v:?}")
        }
    }
    if a.heal > 0 {
        text += &format!(" / +{} HP", a.heal)
    }
    text += &format!(" / {}", cost(a));
    if a.reason.is_some() {
        text += &format!(" / {}", reason(a))
    }
    text
}
fn result(b: &Combat, t: &Theme, Record(round, id, to, event): Record) -> Line<'static> {
    let who = name(b, id);
    let target = name(b, to);
    use Fact::*;
    let (s, c) = match event {
        Initiative(n) => (format!("{who} rolls initiative {n}"), t.muted),
        Used(skill) => (
            format!(
                "{who} use {}",
                b.actions
                    .iter()
                    .find(|a| a.skill == skill)
                    .map_or("tonic", |a| &a.name)
            ),
            t.title,
        ),
        Hit(d, m, ac, crit, n) => (
            format!(
                "{who} > {target}  {}  {d} {m:+} vs AC {ac}   -{n} HP",
                if crit { "CRITICAL" } else { "hit" }
            ),
            if to == 0 { t.danger } else { t.success },
        ),
        Miss(d, m, ac) => (
            format!("{who} > {target}  miss  {d} {m:+} vs AC {ac}"),
            t.muted,
        ),
        Block => ("Guard blocks the heavy strike".into(), t.success),
        Absorb(n) => (format!("Ward absorbs {n} damage"), t.magic),
        Trait(el, v) => (format!("{target} / {v:?} to {el:?}"), t.warning),
        Heal(n) => (format!("{target} +{n} HP"), t.success),
        Points(n) => (format!("Resource {n:+}"), t.magic),
        Applied(e, n) => (format!("{target} / {e:?} {n}"), t.magic),
        Expired(e) => (format!("{target} / {e:?} ends"), t.muted),
        Intent(i) => (format!("{who} / {i:?}"), t.warning),
        Interrupted => (format!("Interrupted: {target}"), t.title),
        Fizzle => (format!("{who} / action fizzles"), t.muted),
        Summon => (format!("{who} summons {target}"), t.warning),
        Defeated => (format!("{who} falls"), t.success),
        Escape(d, m, dc, ok) => (
            format!(
                "Flee {d} {m:+} vs DC {dc} / {}",
                if ok { "escaped" } else { "failed" }
            ),
            t.warning,
        ),
        Damage(n) => (format!("{target} -{n} HP"), t.danger),
        Ready => ("Your turn.   Main ready".into(), t.success),
    };
    Line::from(vec![
        Span::styled(format!(" {round:02}  "), t.muted),
        Span::styled(s, c),
    ])
}
impl Play {
    pub(in crate::accounts::view) fn draw_battle(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        row: &CharacterRow,
        b: &Combat,
    ) {
        let ui = &self.battle;
        let Some(foe) = b.foes.get(ui.foe) else {
            return;
        };
        let wide = area.height >= 29 && area.width >= 90;
        let narrow = area.width < 66;
        let history = ui.popup == Some(Popup::History);
        let [head, actors, order, log, detail, strip, rule, foot] = Layout::vertical([
            Length(if area.height >= 23 { 3 } else { 1 }),
            Length(if narrow {
                8
            } else if wide {
                11
            } else {
                8
            }),
            Length(if area.height >= 22 { 2 } else { 1 }),
            Fill(1),
            Length(if narrow { 2 } else { 1 }),
            Length(1),
            Length(u16::from(area.height >= 20)),
            Length(1),
        ])
        .areas(area);
        let phase = match ui.popup {
            Some(Popup::Contact) => "CONTACT",
            Some(Popup::Lost) => "CONTROL LOST",
            Some(Popup::Defeat) => "DEFEAT",
            Some(Popup::Result(BattleResult::Victory)) => "VICTORY",
            Some(Popup::Result(_)) => "ESCAPED",
            _ if b.saves.is_some() => "DOWNED",
            _ => "YOUR TURN",
        };
        let top = Rect::new(head.x, head.y + u16::from(head.height > 1), head.width, 1);
        f.render_widget(
            Line::styled(
                format!(
                    "{}  /  ROUND {:02}",
                    if b.boss { "BOSS" } else { "COMBAT" },
                    b.round
                ),
                t.title,
            ),
            top,
        );
        f.render_widget(
            Line::styled(
                if narrow {
                    phase.into()
                } else {
                    format!("{}  /  {phase}", row.name)
                },
                t.success,
            )
            .right_aligned(),
            top,
        );
        let (left, right) = if narrow {
            let [r, l] = Layout::vertical([Length(2), Fill(1)]).areas(actors);
            (l, r)
        } else {
            let [l, r] = Layout::horizontal([
                Fill(1),
                Length(29 + area.width.saturating_sub(76) * 11 / 32),
            ])
            .spacing(1)
            .areas(actors);
            (l, r)
        };
        let s = &self.scene;
        let main = if b.saves.is_some() || ui.previous.is_some() {
            "Main spent"
        } else {
            "Main ready"
        };
        let quick = if b.quick { "ready" } else { "spent" };
        if narrow {
            f.render_widget(
                Paragraph::new(format!(
                    "HP {}/{}  {} {}/{}\nAC {}  Quick {quick}",
                    s.hp,
                    s.max_hp,
                    resource(&s.resource),
                    s.points,
                    s.capacity,
                    s.armor
                )),
                right,
            )
        } else {
            let hero = panel(f, right, t, "HERO", false);
            let [bio, gauges, status] =
                Layout::vertical([Length(if wide { 3 } else { 2 }), Length(2), Fill(1)])
                    .areas(hero);
            f.render_widget(
                Paragraph::new(vec![
                    Line::styled(
                        format!("{}   Lv {}", row.name, row.level.unwrap_or(1)),
                        t.ink,
                    ),
                    Line::styled(
                        format!(
                            "{} / AC {}",
                            row.class.as_deref().unwrap_or("Hero"),
                            s.armor
                        ),
                        t.muted,
                    ),
                ]),
                bio,
            );
            social::meters(f, gauges, t, s);
            let mut lines = vec![
                Line::styled(
                    format!("Quick {quick}  /  {} tonics", s.tonics),
                    if b.quick { t.success } else { t.warning },
                ),
                Line::styled(
                    if b.effects.is_empty() {
                        format!("{main}  /  Solo")
                    } else {
                        format!("{main}  {}", conditions(&b.effects))
                    },
                    t.magic,
                ),
            ];
            if wide {
                lines.insert(0, Line::raw(""));
                lines.push(Line::styled(
                    row.summary
                        .as_ref()
                        .and_then(|s| s.package.clone())
                        .unwrap_or_default(),
                    t.muted,
                ))
            }
            f.render_widget(Paragraph::new(lines), status)
        }
        let hint = self.battle_list(f, left, t, b, foe);
        let sequence = b
            .order
            .iter()
            .map(|&id| {
                if id == 0 {
                    format!("[{}]", if narrow { "You" } else { &row.name })
                } else {
                    short(b, id)
                }
            })
            .collect::<Vec<_>>()
            .join(if narrow { ">" } else { "  >  " });
        f.render_widget(Line::styled(format!(" ORDER   {sequence}"), t.title), order);
        let inner = panel(
            f,
            log,
            t,
            if history {
                "COMBAT LOG / HISTORY"
            } else {
                "COMBAT LOG"
            },
            history,
        );
        let end = b
            .records
            .len()
            .saturating_sub(if history { ui.offset } else { 0 });
        let begin = end.saturating_sub(inner.height.into());
        f.render_widget(
            Paragraph::new(
                b.records[begin..end]
                    .iter()
                    .map(|r| result(b, t, *r))
                    .collect::<Vec<_>>(),
            ),
            inner,
        );
        if history {
            scrollbar(f, inner, b.records.len(), begin, t)
        }
        f.render_widget(
            Paragraph::new(hint)
                .style(t.title)
                .wrap(Wrap { trim: true }),
            detail,
        );
        let mut x = strip.x;
        for (i, label) in ["Attack", &b.menu, "Items", "Defend", "More"]
            .iter()
            .enumerate()
        {
            let label = if narrow {
                format!("[{}]", i + 1)
            } else {
                format!("[{}] {label}", i + 1)
            };
            let r = Rect::new(x, strip.y, label.width() as u16, 1).intersection(strip);
            f.render_widget(
                Line::styled(
                    label.clone(),
                    if ui.category == i {
                        t.selected
                    } else {
                        Style::new().fg(t.ink)
                    },
                ),
                r,
            );
            self.social
                .targets
                .borrow_mut()
                .push((r, label, (i + 1).to_string()));
            x += r.width
                + if wide {
                    6
                } else if area.width >= 76 {
                    3
                } else {
                    1
                }
        }
        f.render_widget(t.divider(usize::from(rule.width)), rule);
        let footer = if self.social.focus != crate::accounts::social::Focus::Game {
            "[Tab] Channel   [Enter] Send   [Esc] Back"
        } else if ui.popup == Some(Popup::Confirm) {
            "[Enter] Confirm    [Esc] Cancel"
        } else if b.saves.is_some() {
            "[Enter] Roll death save    [Esc] Menu"
        } else if ui.popup == Some(Popup::Lost) {
            "[Esc] Menu"
        } else if history {
            "[Up/Down] Scroll   [Esc] Back"
        } else if ui.popup.is_some() || b.saves.is_some() {
            "[Enter] Continue    [Esc] Back"
        } else {
            match ui.panel {
                Panel::Enemies => {
                    "[I] Inspect   [C] Conditions   [L] History   [/] Chat   [Esc] Menu"
                }
                Panel::Targets if ui.choice(b).is_some_and(|a| a.aim == Aim::Pair) => {
                    "[Space] Toggle   [Enter] Choose / Confirm both   [Esc] Back"
                }
                Panel::Targets => "[Up/Down] Target   [Enter] Confirm   [Esc] Back",
                _ => "[Up/Down] Browse   [Enter] Select   [Esc] Back",
            }
        };
        f.render_widget(Line::styled(footer, t.title), foot);
        if ui.popup.is_some() || b.saves.is_some() {
            self.social.targets.borrow_mut().clear();
            self.popup(f, area, t, b, foe)
        }
        for (token, key) in [
            ("[Enter]", "Enter"),
            ("[Esc]", "Escape"),
            ("[/]", "/"),
            ("[I]", "i"),
            ("[L]", "l"),
            ("[C]", "c"),
            ("[Space]", "Space"),
        ] {
            if let Some(i) = footer.find(token) {
                let r =
                    Rect::new(foot.x + i as u16, foot.y, token.len() as u16, 1).intersection(foot);
                if !r.is_empty() {
                    self.social
                        .targets
                        .borrow_mut()
                        .push((r, token.into(), key.into()))
                }
            }
        }
    }
    fn battle_list(
        &self,
        f: &mut Frame<'_>,
        r: Rect,
        t: &Theme,
        b: &Combat,
        foe: &Opponent,
    ) -> String {
        use Panel::*;
        let ui = &self.battle;
        let wide = r.height >= 11;
        let narrow = r.width < 41;
        let title = match ui.panel {
            Enemies => "ENEMIES".into(),
            Skills => b.menu.to_uppercase(),
            Items => "QUICK ITEMS".into(),
            More => "MORE".into(),
            Targets => "CHOOSE TARGET".into(),
        };
        let inner = panel(f, r, t, &title, ui.panel != Enemies);
        let [header, list, note] = Layout::vertical([
            Length(u16::from(inner.height > 4)),
            Fill(1),
            Length(u16::from(inner.height > 4)),
        ])
        .areas(inner);
        let mut rows = vec![];
        let mut selected = ui.row;
        let mut summary = String::new();
        let hint;
        let columns;
        let w = if wide { 24 } else { 17 };
        match ui.panel {
            Enemies | Targets => {
                selected = ui.foe;
                columns = if narrow {
                    "  FOE        HP    AC INTENT".into()
                } else {
                    format!("  {:w$}HP      AC   INTENT", "FOE")
                };
                for v in &b.foes {
                    let flag = if v.hp == 0 {
                        "x"
                    } else if ui.selected.contains(&v.id)
                        || ui.panel == Targets && ui.choice(b).is_some_and(|a| a.aim == Aim::All)
                    {
                        "*"
                    } else {
                        " "
                    };
                    let intent = if v.hp == 0 {
                        "Down".into()
                    } else {
                        format!("{:?}", v.intent)
                    };
                    let health = format!("{}/{}", v.hp, v.max);
                    let line = if narrow {
                        format!(
                            "{flag}{:10.10}{health:6}{:<3}{intent}",
                            short(b, v.id),
                            v.ac
                        )
                    } else {
                        format!(
                            "{flag}{:width$}{health:8}{:<5}{intent:10} {}",
                            v.name,
                            v.ac,
                            conditions(&v.effects),
                            width = w - 1
                        )
                    };
                    rows.push((
                        line,
                        if v.hp == 0 {
                            t.muted
                        } else if v.intent.heavy() {
                            t.warning
                        } else if v.intent.channel() {
                            t.magic
                        } else {
                            t.ink
                        },
                    ));
                }
                if ui.panel == Targets
                    && let Some(a) = ui.choice(b)
                {
                    summary = match a.aim {
                        Aim::Pair => format!("{}/2 selected   {}", ui.selected.len(), a.name),
                        Aim::All => "All living foes / independent rolls".into(),
                        _ => format!(
                            "{}  {}",
                            a.element.map_or(String::new(), |e| format!("{e:?}")),
                            effect(a.effect)
                        ),
                    };
                    hint = preview(a, foe)
                } else {
                    summary = intent(b, foe);
                    hint = format!(
                        "Target  {}   /   AC {}   /   {:?}   {}",
                        foe.name,
                        foe.ac,
                        foe.intent,
                        conditions(&foe.effects)
                    )
                }
            }
            Skills | Items => {
                columns = format!(
                    "  {:w$}{:9}{}",
                    "NAME",
                    if ui.panel == Skills { "COST" } else { "STOCK" },
                    "STATUS"
                );
                for a in ui.list(b) {
                    let status = if a.stock > 0 && a.reason.is_none() {
                        format!("Heal {}", a.heal)
                    } else {
                        reason(a).into()
                    };
                    rows.push((
                        format!("{:w$}{:9}{status}", a.name, cost(a)),
                        if a.reason.is_some() { t.muted } else { t.ink },
                    ))
                }
                if let Some(a) = ui.choice(b) {
                    summary = format!(
                        "{} {}",
                        a.element.map_or(String::new(), |e| format!("{e:?}")),
                        effect(a.effect)
                    );
                    hint = preview(a, foe)
                } else {
                    hint = "No combat tonics in your pack".into()
                }
            }
            More => {
                columns = "  NAME             KEY      ACTION".into();
                rows.extend([
                    ("Inspect          I        Free".into(), t.ink),
                    ("Conditions       C        Free".into(), t.ink),
                    ("Flee                      Main".into(), t.warning),
                ]);
                summary = "No turn spent while browsing".into();
                hint = "Choose an option".into()
            }
        }
        f.render_widget(Line::styled(columns, t.muted), header);
        let step = if wide && list.height >= 7 { 2 } else { 1 };
        let mut state = ListState::default().with_selected(Some(selected));
        let items = rows.iter().enumerate().map(|(i, (s, c))| {
            let mut lines = vec![Line::styled(
                format!("{} {s}", if i == selected { ">" } else { " " }),
                *c,
            )];
            if step == 2 && i + 1 < rows.len() {
                lines.push(Line::styled(" ".repeat(list.width.into()), t.panel))
            }
            ListItem::new(lines)
        });
        f.render_stateful_widget(
            List::new(items).highlight_style(t.selected),
            list,
            &mut state,
        );
        for (i, (text, _)) in rows.iter().enumerate().skip(state.offset()) {
            let y = list.y + (i - state.offset()) as u16 * step;
            if y < list.bottom() {
                self.social.targets.borrow_mut().push((
                    Rect::new(list.x, y, list.width, 1),
                    text.clone(),
                    format!("foe:{i}"),
                ))
            }
        }
        f.render_widget(Line::styled(summary, t.title), note);
        hint
    }
    fn popup(&self, f: &mut Frame<'_>, area: Rect, t: &Theme, b: &Combat, foe: &Opponent) {
        use Popup::*;
        let ui = &self.battle;
        let (title, lines) = match ui.popup {
            Some(Contact) => (
                self.scene.location.to_uppercase(),
                vec![
                    format!("Hostiles blocking your path: {}", b.foes.len()),
                    b.records
                        .iter()
                        .find_map(|r| match r {
                            Record(_, 0, _, Fact::Initiative(n)) => {
                                Some(format!("Your initiative {n}"))
                            }
                            _ => None,
                        })
                        .unwrap_or_default(),
                    b.foes
                        .iter()
                        .map(|v| format!("{} {}", short(b, v.id), v.initiative))
                        .collect::<Vec<_>>()
                        .join("  "),
                    "Your turn. Choose your action.".into(),
                ],
            ),
            Some(Inspect) => (
                format!("INSPECT / {}", foe.name),
                vec![
                    format!(
                        "HP {}/{}     AC {}    Initiative {}",
                        foe.hp, foe.max, foe.ac, foe.initiative
                    ),
                    intent(b, foe),
                    conditions(&foe.effects),
                    if foe.known.is_empty() {
                        "Traits unknown".into()
                    } else {
                        foe.known
                            .iter()
                            .map(|(e, a)| format!("{a:?} to {e:?}"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    },
                ],
            ),
            Some(Conditions) => {
                let mut lines = vec![];
                for (who, list) in std::iter::once(("You", &b.effects))
                    .chain(b.foes.iter().map(|v| (v.name.as_str(), &v.effects)))
                {
                    for &(e, n) in list {
                        lines.push(format!("{who} / {e:?} {n}  {}", explain(e)))
                    }
                }
                if lines.is_empty() {
                    lines.push("No active conditions.".into())
                }
                ("CONDITIONS".into(), lines)
            }
            Some(Confirm) => {
                let Some(a) = ui.choice(b) else { return };
                match a.skill {
                    Skill::Defend => (
                        "DEFEND".into(),
                        vec![
                            "Incoming attacks have disadvantage.".into(),
                            "Block telegraphed heavy strikes.".into(),
                            "".into(),
                            "Until next turn  /  Main action".into(),
                        ],
                    ),
                    Skill::Flee => {
                        let (exit, m, dc, p) = &b.escape;
                        (
                            format!("FLEE TO {}", exit.to_uppercase()),
                            vec![
                                format!("DEX {m:+}  /  DC {dc}  /  {p}% success"),
                                "Failure spends your main action.".into(),
                                "".into(),
                                "Keep loot. The expedition continues.".into(),
                            ],
                        )
                    }
                    _ => (
                        a.name.to_uppercase(),
                        vec![
                            "Target   Self".into(),
                            preview(a, foe),
                            effect(a.effect).into(),
                        ],
                    ),
                }
            }
            Some(Lost) => (
                "CONTROL LOST".into(),
                vec![
                    "This session cannot submit the turn.".into(),
                    "Return to roster and reselect.".into(),
                    "No action will be replayed.".into(),
                ],
            ),
            Some(Result(r)) => (
                format!("{r:?}").to_uppercase(),
                vec![
                    self.scene.location.clone(),
                    self.scene.log.join(" "),
                    "[Enter] Return to exploration".into(),
                ],
            ),
            Some(Defeat) => ("RECOVERY".into(), self.scene.log.clone()),
            None if b.saves.is_some() => {
                let [fail, pass] = b.saves.unwrap_or_default();
                (
                    "DOWNED".into(),
                    vec![
                        format!("Death saves   {pass} of 3"),
                        format!("Failures      {fail} of 3"),
                        "Roll 10 or higher to succeed.".into(),
                        "[Enter] Roll death save".into(),
                    ],
                )
            }
            _ => return,
        };
        let r = modal(
            f,
            area,
            t,
            if ui.popup == Some(Conditions) { 64 } else { 50 },
            (lines.len() + 5) as u16,
        );
        let inner = panel(f, r, t, &title, true);
        f.render_widget(
            Paragraph::new(lines.join("\n"))
                .style(t.ink)
                .wrap(Wrap { trim: true }),
            inner,
        )
    }
}
fn conditions(list: &[(Condition, u8)]) -> String {
    list.iter()
        .map(|(e, n)| format!("{e:?} {n}"))
        .collect::<Vec<_>>()
        .join(", ")
}
fn explain(c: Condition) -> &'static str {
    use Condition::*;
    match c {
        Guard => "Block heavy blows until next turn",
        Ward => "Absorb damage until next turn",
        Counter => "Retaliate on first melee hit",
        Weaken | Veil => "Next attack at disadvantage",
        Expose => "-2 AC on next attack",
        Root => "Cancel next charge",
        Mark => "+2 on next hit",
        Burn => "Lose 1 HP each turn",
        Slow => "Last next round",
        Curse => "+1 on hits",
        Regrowth => "Recover 2 HP per turn",
        Armor => "AC bonus until next action",
    }
}
