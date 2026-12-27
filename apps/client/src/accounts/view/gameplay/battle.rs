use super::*;
mod history;
pub(in crate::accounts::view) mod popup;
use crate::accounts::play::battle::{Panel, Popup};
use history::initiative;
use protocol::play::*;
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length},
        Layout,
    },
    widgets::{List, ListItem, ListState},
};
pub(in crate::accounts::view) fn duration(c: Condition, n: u8) -> String {
    use Condition::*;
    match c {
        Ward => format!("Absorb {n} until next turn after a foe acts"),
        Armor => format!("+{n} AC"),
        Burn => format!("{n} main action{}", if n == 1 { "" } else { "s" }),
        Regrowth => format!("{n} turn start{}", if n == 1 { "" } else { "s" }),
        Curse => format!("{n} turn{}", if n == 1 { "" } else { "s" }),
        Counter => "First survived hit or next turn after a foe acts".into(),
        Guard => "Until next turn after a foe acts".into(),
        Wounds => format!("{n} untreated"),
        Exhaustion => "Until treated".into(),
        Downed => "At zero HP".into(),
        Slow => "Through delayed action".into(),
        Expose | Weaken | Veil => "Next attack".into(),
        Mark => "Next hit".into(),
        Root => "Next heavy strike".into(),
    }
}
fn name(b: &Combat, id: u16) -> &str {
    if let Some(m) = b.party.iter().find(|m| m.0 == id) {
        &m.1
    } else if id == 0 {
        "You"
    } else {
        b.foes
            .iter()
            .find(|f| f.id == id)
            .map(|f| f.name.as_str())
            .or_else(|| b.retired.iter().find(|v| v.0 == id).map(|v| v.1.as_str()))
            .unwrap_or("Departed foe")
    }
}
fn short(b: &Combat, id: u16) -> String {
    let s = name(b, id);
    if b.party.iter().any(|m| m.0 == id) {
        return s.split_whitespace().next().unwrap_or(s).into();
    }
    if let Some((base, n)) = s.split_once(" #") {
        format!("{}#{n}", base.split_whitespace().last().unwrap_or(base))
    } else {
        s.split_whitespace().last().unwrap_or(s).into()
    }
}
pub(in crate::accounts::view) use crate::accounts::play::battle::{effect, rider};
fn lost_target(b: &Combat, f: &Opponent) -> bool {
    matches!(
        f.intent,
        Intent::Cover | Intent::Mend | Intent::Rally | Intent::Banner
    ) && f.target != 0
        && !b.foes.iter().any(|v| v.id == f.target && v.hp > 0)
}
fn intent(b: &Combat, f: &Opponent) -> String {
    use Intent::*;
    if lost_target(b, f) {
        return "Target lost · action will fail".into();
    }
    let target = short(b, f.target);
    match f.intent {
        Cover => format!("Shield {target} (+{} AC until they act)", f.cover),
        Mend => format!("Heal {target} up to {} HP", f.mend),
        Banner if f.target == 0 => "Overextend: exposed next".into(),
        Banner | Rally => format!("Queue Crush for {target}"),
        Crush | Surface => "Heavy strike / Defend to block".into(),
        Toll | Alarm => "Channel: summon reinforcement".into(),
        Sing => format!("Channel: burn {} HP for {} turns", f.burn_hp, f.burn_turns),
        Distract => "Hinder your next attack".into(),
        Brace | Burrow => format!("Armor +{} until next turn", f.brace),
        Attack if f.ranged => "Ranged attack / either rank".into(),
        Attack => "Melee attack".into(),
        Prepare => "Acts next round".into(),
        Interrupted => "Channel interrupted".into(),
    }
}
pub(in crate::accounts::view) fn reason(a: &OptionView) -> &'static str {
    match a.reason {
        None => "Ready",
        Some(Reason::Depleted) => "Depleted",
        Some(Reason::Full) => "No benefit",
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
fn preview(a: &OptionView, f: &Opponent, pool: &str) -> String {
    let mut text = format!("{} / {}", a.name, if a.quick { "Quick" } else { "Main" });
    if a.aim != Aim::SelfOnly {
        text += &format!(" / {}", f.name)
    }
    if let Some((_, p, [lo, hi])) = a.previews.iter().find(|v| v.0 == f.id) {
        if *hi == 0 {
            return format!(
                "{} / {} immune / {} / Try [1] Attack",
                a.name,
                f.name,
                if a.reason.is_some() {
                    reason(a).to_owned()
                } else {
                    cost(a)
                }
            );
        }
        text += &format!(" / {}% / {lo}-{hi} normal", f32::from(*p) / 100.);
        if let Some((_, v)) = f.known.iter().find(|v| Some(v.0) == a.element) {
            text += &format!(" {v:?}")
        }
    }
    if a.heal > 0 {
        text += &format!(" / +{} HP", a.heal)
    }
    if a.cost > 0 {
        text += &format!(" / {} {}", a.cost, pool);
    } else {
        text += &format!(" / {}", cost(a));
    }
    if a.reason.is_some() {
        text += &format!(" / {}", reason(a))
    }
    text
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
        let picture =
            Art::fit(t, &format!("enemy/{}", foe.species), area, 81).filter(|_| area.height >= 35);
        let history = ui.popup == Some(Popup::History);
        let ended =
            ui.previous.is_some() || matches!(ui.popup, Some(Popup::Result(_) | Popup::Defeat));
        let inactive = ended || b.saves.is_some();
        let [head, actors, order, log, detail, strip, rule, foot] = Layout::vertical([
            Length(if area.height >= 23 { 3 } else { 1 }),
            Length(if picture.is_some() {
                16
            } else if narrow {
                8
            } else if wide {
                11
            } else {
                8
            }),
            Length(if area.height >= 22 { 2 } else { 1 }),
            Fill(1),
            Length(if self.playback.is_some() {
                0
            } else if narrow {
                2
            } else {
                1
            }),
            Length(u16::from(self.playback.is_none())),
            Length(u16::from(area.height >= 20)),
            Length(1),
        ])
        .areas(area);
        let acting = b
            .order
            .first()
            .and_then(|id| b.party.iter().find(|m| m.0 == *id))
            .map_or(row.name.as_str(), |m| m.1.as_str());
        // Playback groups an ability and its cost in the same frame.
        let last = match b.records.as_slice() {
            [.., used, cost]
                if matches!(cost.3, Fact::Points(n) if n < 0)
                    && matches!(used.3, Fact::Used(_))
                    && used.1 == cost.1 =>
            {
                Some(used)
            }
            records => records.last(),
        };
        let action = last.filter(|r| {
            matches!(
                r.3,
                Fact::Used(_)
                    | Fact::Intent(_)
                    | Fact::Hit(..)
                    | Fact::Miss(..)
                    | Fact::Escape(..)
                    | Fact::Summon
                    | Fact::Empowered
            )
        });
        let current = if self.playback.is_some() {
            action.map_or("", |r| if r.1 == 0 { &row.name } else { name(b, r.1) })
        } else {
            acting
        };
        let phase = match ui.popup {
            Some(Popup::History) => "HISTORY",
            _ if self.playback.is_some() => "PLAYBACK",
            Some(Popup::Lost) => "CONTROL LOST",
            Some(Popup::Defeat) => "OUTCOME",
            Some(Popup::Result(BattleResult::Victory)) => "VICTORY",
            Some(Popup::Result(_)) => "ESCAPED",
            _ if b.saves.is_some() => "DOWNED",
            _ => "YOUR TURN",
        };
        let top = Rect::new(head.x, head.y + u16::from(head.height > 1), head.width, 1);
        f.render_widget(
            Line::styled(format!("COMBAT  /  ROUND {:02}", b.round), t.title),
            top,
        );
        f.render_widget(
            Line::styled(
                if narrow || current.is_empty() {
                    if b.party.is_empty() || current.is_empty() {
                        phase.into()
                    } else {
                        current.into()
                    }
                } else {
                    format!("{current}  /  {phase}")
                },
                t.success,
            )
            .right_aligned(),
            top,
        );
        let (left, right) = if let Some(art) = picture {
            let [left, image, right] = Layout::horizontal([Fill(1), Length(43), Length(32)])
                .spacing(1)
                .areas(actors);
            art.draw(f, image, t);
            (left, right)
        } else if narrow {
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
        let main = if inactive { "Inactive" } else { "Main ready" };
        let quick = if inactive {
            "-"
        } else if b.quick {
            "ready"
        } else {
            "spent"
        };
        if narrow {
            f.render_widget(
                Paragraph::new(format!(
                    "HP {}/{}  {} {}/{}\nAC {}  Quick {quick}",
                    s.hp, s.max_hp, s.resource, s.points, s.capacity, s.armor
                )),
                right,
            )
        } else {
            if !b.party.is_empty() {
                let inner = panel(f, right, t, "COMPANY", false);
                let status = format!(" AC {}  Quick {quick}", s.armor);
                let space = usize::from(inner.width).saturating_sub(status.len());
                let mut lines = vec![
                    Line::styled(format!("{}{status}", sheet::fit(acting, space)), t.title),
                    Line::styled(
                        format!("{} {}/{}", s.resource, s.points, s.capacity),
                        t.magic,
                    ),
                ];
                for m in &b.party {
                    let selected = if self.playback.is_some() {
                        b.records.last().is_some_and(|r| r.1 == m.0)
                    } else {
                        b.order.first() == Some(&m.0)
                    };
                    let label = m.1.split_whitespace().next().unwrap_or(&m.1);
                    lines.push(Line::styled(
                        format!(
                            "{} {} {:<10.10} {}/{}",
                            if selected { ">" } else { " " },
                            if m.3 { "B" } else { "F" },
                            label,
                            m.4,
                            m.5
                        ),
                        if m.4 == 0 {
                            t.danger.into()
                        } else if selected {
                            t.selected
                        } else {
                            t.ink.into()
                        },
                    ))
                }
                lines.push(Line::styled(conditions(&b.effects), t.warning));
                f.render_widget(Paragraph::new(lines), inner)
            } else {
                let hero = panel(f, right, t, "HERO", false);
                let [bio, gauges, status] =
                    Layout::vertical([Length(if wide { 3 } else { 2 }), Length(2), Fill(1)])
                        .areas(hero);
                f.render_widget(
                    Paragraph::new(vec![
                        Line::styled(format!("{}   Lv {}", row.name, self.scene.level), t.ink),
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
                for r in b
                    .records
                    .iter()
                    .rev()
                    .take(if self.reduced { 0 } else { ui.feedback })
                {
                    if r.2 == 0
                        && matches!(
                            r.3,
                            Fact::Hit(..) | Fact::Heal(_) | Fact::Damage(_) | Fact::Points(_)
                        )
                    {
                        let y = gauges.y + u16::from(matches!(r.3, Fact::Points(_)));
                        f.buffer_mut().set_style(
                            Rect::new(gauges.x, y, gauges.width, 1),
                            Style::new().bold().underlined(),
                        );
                    }
                }
                let mut lines = vec![
                    Line::styled(
                        format!(
                            "Quick {quick} / {} item{}",
                            s.supplies,
                            if s.supplies == 1 { "" } else { "s" }
                        ),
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
        }
        let hint = self.battle_list(f, left, t, b, foe);
        let sequence = if self.playback.is_some()
            && let Some(record) = action
        {
            if record.1 == record.2 {
                format!("ACTING  {current}")
            } else {
                format!(
                    "ACTING  {current} > {}",
                    if record.2 == 0 {
                        &row.name
                    } else {
                        name(b, record.2)
                    }
                )
            }
        } else if self.playback.is_some() {
            String::new()
        } else if inactive {
            "ORDER   Suspended".into()
        } else {
            initiative(b, order.width.into())
        };
        f.render_widget(
            Line::styled(
                if ended {
                    "ORDER   Encounter ended".into()
                } else {
                    sequence
                },
                t.title,
            ),
            order,
        );
        let inner = panel(f, log, t, "COMBAT LOG", false);
        let mut compact = history::compact(
            b,
            &row.name,
            &s.resource,
            self.settings,
            t,
            inner.height.into(),
            inner.width.into(),
        );
        if !ended
            && self.playback.is_none()
            && let Some(line) = s.log.last()
        {
            compact.push(Line::styled(line.as_str(), t.warning));
        }
        let lines = Paragraph::new(compact).wrap(Wrap { trim: true });
        let scroll = lines
            .line_count(inner.width)
            .saturating_sub(inner.height.into());
        f.render_widget(lines.scroll((scroll as u16, 0)), inner);
        let hint = if inactive || self.playback.is_some() {
            String::new()
        } else {
            hint
        };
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
            if inactive || self.playback.is_some() {
                break;
            }
            let label = if narrow {
                format!("[{}]{}", i + 1, ["Atk", "Skill", "Item", "Def", "More"][i])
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
        } else if history {
            if narrow {
                "[PgUp] [PgDn] [Esc] Back"
            } else {
                "[PgUp] Older  [PgDn] Newer  [Esc] Back"
            }
        } else if ended {
            "[Enter] Continue    [L] History"
        } else if self.playback.is_some() {
            if foot.width < 53 {
                "[Space] Speed up [X] Skip [P][L]"
            } else {
                "[Space] Speed up  [X] Skip  [P] Settings  [L] History"
            }
        } else if ui.popup == Some(Popup::Confirm) {
            if ui.choice(b).is_some_and(|a| a.reason.is_some()) {
                "[Esc] Back"
            } else {
                "[Enter] Confirm    [Esc] Cancel"
            }
        } else if b.saves.is_some() {
            if narrow {
                "[Enter] Roll  [L] Log  [Esc]"
            } else {
                "[Enter] Roll death save   [L] History   [Esc] Menu"
            }
        } else if ui.popup == Some(Popup::Lost) {
            "[Esc] Menu"
        } else if ui.popup.is_some() || b.saves.is_some() {
            "[Enter] Continue    [Esc] Back"
        } else {
            match ui.panel {
                Panel::Enemies if !b.recipients(Skill::Aid).is_empty() => {
                    "[H] Rescue   [I] Inspect   [L] History   [Esc] Menu"
                }
                Panel::Enemies => {
                    "[I] Inspect   [C] Conditions   [L] History   [/] Chat   [Esc] Menu"
                }
                Panel::Targets if ui.choice(b).is_some_and(|a| a.aim == Aim::Pair) => {
                    "[Space] Toggle   [Enter] Choose / Confirm both   [S] Sheet   [Esc] Back"
                }
                Panel::Targets => "[Up/Down] Target   [Enter] Confirm   [S] Sheet   [Esc] Back",
                _ => "[Up/Down] Browse   [Enter] Select   [Esc] Back",
            }
        };

        if ui.popup.is_some() || b.saves.is_some() {
            self.social.targets.borrow_mut().clear();
            self.popup(f, area, t, b, foe, &row.name)
        }
        f.render_widget(Line::styled(footer, t.title), foot);
        for (token, key) in [
            ("[PgUp]", "PageUp"),
            ("[PgDn]", "PageDown"),
            ("[Enter]", "Enter"),
            ("[Esc]", "Escape"),
            ("[/]", "/"),
            ("[H]", "h"),
            ("[I]", "i"),
            ("[L]", "l"),
            ("[C]", "c"),
            ("[S]", "s"),
            ("[Space]", "Space"),
            ("[X]", "x"),
            ("[P]", "p"),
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
        let inactive = ui.previous.is_some()
            || b.saves.is_some()
            || matches!(ui.popup, Some(Popup::Result(_) | Popup::Defeat));
        let wide = r.height >= 11;
        let narrow = r.width < 50;
        let title = match ui.panel {
            Enemies => "ENEMIES".into(),
            Skills => b.menu.to_uppercase(),
            Items => "COMBAT ITEMS".into(),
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
        let w = if wide && r.width >= 54 { 24 } else { 17 };
        match ui.panel {
            Enemies | Targets => {
                selected = ui.foe;
                columns = if narrow {
                    "   FOE       LV HP     INTENT".into()
                } else {
                    format!("  {:w$}LV HP      AC INTENT", "FOE")
                };
                for v in &b.foes {
                    let flag = if v.hp == 0 {
                        "-"
                    } else if ui.selected.contains(&v.id)
                        || ui.panel == Targets && ui.choice(b).is_some_and(|a| a.aim == Aim::All)
                    {
                        "*"
                    } else if v.rank == Rank::Elite {
                        "!"
                    } else {
                        " "
                    };
                    let intent = if v.hp == 0 {
                        "Down".into()
                    } else if inactive || self.playback.is_some() {
                        "-".into()
                    } else if lost_target(b, v) {
                        "Target lost".into()
                    } else if v.intent == Intent::Interrupted {
                        "Stopped".into()
                    } else if matches!(v.intent, Intent::Cover | Intent::Mend | Intent::Rally) {
                        format!("{:?} {}", v.intent, short(b, v.target))
                    } else {
                        format!("{:?}", v.intent)
                    };
                    let health = format!("{}/{}", v.hp, v.max);
                    let line = if narrow {
                        format!(
                            "{flag}{:10.10}{:<3}{health:7}{intent}",
                            short(b, v.id),
                            v.level
                        )
                    } else {
                        let mut text = format!(
                            "{flag}{:width$.width$}{:<3}{health:8}{:<3}{intent:10}",
                            v.name,
                            v.level,
                            v.ac,
                            width = w - 1
                        );
                        if !v.effects.is_empty() {
                            let effects = conditions(&v.effects);
                            let room = usize::from(list.width).saturating_sub(text.width() + 3);
                            if effects.width() <= room {
                                text.push(' ');
                                text.push_str(&effects)
                            } else if room >= 3 {
                                text.push_str(" [C]")
                            }
                        }
                        text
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
                        _ if a.effect == Effect::Interrupt && !foe.intent.channel() => {
                            "No active channel to interrupt".into()
                        }
                        _ => format!(
                            "{}  {}",
                            a.element.map_or(String::new(), |e| format!("{e:?}")),
                            effect(a.effect, a.strength, a.regrowth_hp)
                        ),
                    };
                    hint = if a.reason.is_some() {
                        format!("{} / {} / {}", a.name, reason(a), cost(a))
                    } else {
                        preview(a, foe, &self.scene.resource)
                    }
                } else {
                    summary = if b.delayed.contains(&foe.id) && !inactive {
                        "* Delayed to last next round".into()
                    } else if inactive || self.playback.is_some() {
                        String::new()
                    } else {
                        intent(b, foe)
                    };
                    hint = format!(
                        "Target  {}   /   AC {}   /   {:?}   {}",
                        foe.name,
                        foe.ac,
                        foe.intent,
                        conditions(&foe.effects)
                    )
                }
            }
            Items => {
                columns = "  STOCK   ITEM / EFFECT".into();
                for a in ui.list(b) {
                    let hp = if a.heal > 0 {
                        format!(" +{} HP", a.heal)
                    } else {
                        String::new()
                    };
                    let blocked = if a.reason.is_some() {
                        format!(" / {}", reason(a))
                    } else {
                        String::new()
                    };
                    rows.push((
                        format!("{:<8}{}{hp}{blocked}", cost(a), a.name),
                        if a.reason.is_some() { t.muted } else { t.ink },
                    ));
                }
                if let Some(a) = ui.choice(b) {
                    let target = if a.skill == Skill::Aid {
                        "Main / downed ally"
                    } else if a.quick {
                        "Quick / self"
                    } else {
                        "Main / self"
                    };
                    summary = format!("{target} / {}", reason(a));
                    hint = a
                        .item_effect
                        .clone()
                        .unwrap_or_else(|| preview(a, foe, &self.scene.resource));
                } else {
                    hint = "No usable combat items in your pack".into();
                }
            }
            Skills => {
                columns = format!("  {:w$}{:9}{}", "NAME", "COST", "STATUS");
                for a in ui.list(b) {
                    let status = reason(a);
                    rows.push((
                        format!("{:w$}{:9}{status}", a.name, cost(a)),
                        if a.reason.is_some() { t.muted } else { t.ink },
                    ))
                }
                if let Some(a) = ui.choice(b) {
                    summary = format!(
                        "{} {}",
                        a.element.map_or(String::new(), |e| format!("{e:?}")),
                        effect(a.effect, a.strength, a.regrowth_hp)
                    );
                    hint = if a.reason.is_some() {
                        format!("{} / {} / {}", a.name, reason(a), cost(a))
                    } else {
                        preview(a, foe, &self.scene.resource)
                    }
                } else {
                    hint = "No class actions available".into()
                }
            }
            More => {
                columns = "  NAME             KEY      ACTION".into();
                rows.extend([
                    ("Inspect          I        Free".into(), t.ink),
                    ("Conditions       C        Free".into(), t.ink),
                    ("Flee                      Main".into(), t.warning),
                    ("Character Sheet  S        Free".into(), t.ink),
                ]);
                summary = if ui.row == 2 {
                    b.actions
                        .iter()
                        .find(|a| a.skill == Skill::Flee)
                        .filter(|a| a.reason.is_some())
                        .map_or_else(
                            || format!("{} / {}% success", b.escape.0, b.escape.3),
                            |a| reason(a).into(),
                        )
                } else {
                    "No turn spent while browsing".into()
                };
                hint = "Choose an option".into()
            }
        }
        f.render_widget(Line::styled(columns, t.muted), header);
        let step = if wide && list.height >= 7 { 2 } else { 1 };
        let mut state = ListState::default().with_selected((!inactive).then_some(selected));
        let items = rows.iter().enumerate().map(|(i, (s, c))| {
            let hit = matches!(ui.panel, Enemies | Targets)
                && b.foes.get(i).is_some_and(|v| {
                    b.records
                        .iter()
                        .rev()
                        .take(if self.reduced { 0 } else { ui.feedback })
                        .any(|r| {
                            r.2 == v.id
                                && matches!(
                                    r.3,
                                    Fact::Hit(..)
                                        | Fact::Heal(_)
                                        | Fact::Interrupted
                                        | Fact::Defeated
                                )
                        })
                });
            let mut lines = vec![Line::styled(
                format!(
                    "{} {s}",
                    if hit {
                        "!"
                    } else if i == selected && !inactive {
                        ">"
                    } else {
                        " "
                    }
                ),
                if hit {
                    Style::new().fg(*c).bold().underlined()
                } else {
                    Style::new().fg(*c)
                },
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
}
fn conditions(list: &[(Condition, u8)]) -> String {
    list.iter()
        .map(|(e, n)| format!("{e:?} {n}"))
        .collect::<Vec<_>>()
        .join(", ")
}
