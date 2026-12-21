use super::*;
use crate::accounts::play::{Play, company::CompanyUi};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
    widgets::{List, ListState, Tabs},
};

impl Form {
    pub(super) fn company(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        p: &Play,
        ui: &CompanyUi,
    ) {
        let [tabs, body, notice] = Layout::vertical([Length(1), Fill(1), Length(1)]).areas(area);
        let active = ui.data.rows.iter().filter(|m| m.position.is_some()).count() + 1;
        let [menu, summary] =
            Layout::horizontal([Fill(1), Length(if tabs.width < 48 { 16 } else { 24 })])
                .areas(tabs);
        f.render_widget(
            Tabs::new(if ui.field {
                ["Field", "Company"]
            } else {
                ["Recruit", "Company"]
            })
            .select(usize::from(!ui.recruits))
            .style(t.muted)
            .highlight_style(t.selected),
            menu,
        );
        f.render_widget(
            Line::styled(
                if tabs.width < 48 {
                    format!("{active}/4 · {} g", p.scene.gold)
                } else {
                    format!("{active}/4 active   {} g", p.scene.gold)
                },
                t.warning,
            ),
            summary,
        );
        let [left, right] = if body.width >= 68 {
            Layout::horizontal([Fill(3), Fill(2)])
                .spacing(1)
                .areas(body)
        } else {
            Layout::vertical([Length(7), Fill(1)]).areas(body)
        };
        let list = panel(f, left, t, ui.title(), true);
        let detail = panel(
            f,
            right,
            t,
            if ui.recruits {
                "CANDIDATE"
            } else {
                "COMPANION"
            },
            false,
        );
        let ranks = if !ui.recruits && list.height >= 10 {
            4
        } else {
            0
        };
        let [formation, table, help] = Layout::vertical([
            Length(ranks),
            Fill(1),
            Length(if list.width < 40 { 3 } else { 2 }),
        ])
        .areas(list);
        if ranks > 0 {
            let mut lines = vec![Line::styled("FORMATION", t.title)];
            for back in [false, true] {
                let mut names = vec![];
                if ui.data.back == back {
                    names.push("You")
                }
                names.extend(
                    ui.rows()
                        .filter(|m| m.position.is_some() && m.back == back)
                        .map(|m| m.name.split_whitespace().next().unwrap_or(&m.name)),
                );
                lines.push(Line::styled(
                    format!(
                        "{:6} {}",
                        if back { "Back" } else { "Front" },
                        if names.is_empty() {
                            "—".into()
                        } else {
                            names.join(" / ")
                        }
                    ),
                    t.ink,
                ));
            }
            lines.push(t.divider(formation.width.into()));
            f.render_widget(Paragraph::new(lines), formation)
        }
        let rows = ui.rows().collect::<Vec<_>>();
        let mut state = ListState::default().with_selected(Some(ui.selected));
        let items = rows.iter().map(|m| {
            let role = if m.candidate {
                format!("{} g", ui.data.fee)
            } else if let Some(n) = m.position {
                format!("{} {}", n + 1, if m.back { "Back" } else { "Front" })
            } else {
                "Reserve".into()
            };
            Line::styled(
                if table.width < 40 {
                    let n = usize::from(table.width.saturating_sub(22));
                    format!("{:<n$.n$} {:<10.10} {role}", m.name, m.class)
                } else {
                    format!("{:<17} {:<9} {role}", m.name, m.class)
                },
                if ui.swap == Some(m.key) {
                    t.warning
                } else {
                    t.ink
                },
            )
        });
        f.render_stateful_widget(
            List::new(items)
                .highlight_symbol("> ")
                .highlight_style(t.selected),
            table,
            &mut state,
        );
        if ui.confirm.is_none() && ui.promotion.is_none() && !ui.typing && !ui.details {
            for (n, m) in rows
                .iter()
                .enumerate()
                .skip(state.offset())
                .take(table.height.into())
            {
                self.region(
                    Rect::new(
                        table.x,
                        table.y + (n - state.offset()) as u16,
                        table.width,
                        1,
                    ),
                    n,
                    &m.name,
                )
            }
            if !ui.field {
                p.social.targets.borrow_mut().push((
                    menu,
                    "Switch company tab".into(),
                    "Right".into(),
                ));
            }
        }
        if rows.is_empty() {
            f.render_widget(
                Paragraph::new(if ui.recruits {
                    "New recruits arrive after completing a contract."
                } else {
                    if ui.field {
                        "Travelling solo."
                    } else {
                        "Travelling solo. Use Left to recruit."
                    }
                })
                .wrap(Wrap { trim: true })
                .style(t.muted),
                table,
            );
        }
        let shortcuts = if ui.field {
            "[G] Gear [R] Rank\n[F] Your rank [I] Info"
        } else if ui.swap.is_some() {
            "Select a swap partner and press Enter."
        } else if ui.recruits && help.width < 40 {
            "[Enter] Hire [Right] Roster\n[I] Inspect [S] Sheet\n[F] Your rank"
        } else if ui.recruits {
            "[Enter] Hire   [Right] Roster\n[I] Inspect   [S] Sheet   [F] Your rank"
        } else if help.width < 40 {
            "[Enter] Deploy/reserve [I] Info\n[X] Swap [M] Shop [R] Rank\n[D] Dismiss [G] Gear [S] Sheet"
        } else {
            "[Enter] Deploy/reserve [X] Swap [M] Shop\n[R] Rank [D] Dismiss [G] Gear [I/S] Info"
        };
        f.render_widget(Paragraph::new(shortcuts).style(t.title), help);
        if let Some(m) = ui.selected_member() {
            let skills = m
                .skills
                .iter()
                .map(|(name, n)| format!("{name} {n:+}"))
                .collect::<Vec<_>>()
                .join(", ");
            let lines = vec![
                Line::styled(&m.name, t.title),
                Line::styled(format!("{} / {}", m.race, m.class), t.ink),
                Line::styled(format!("{} / {}", m.background, m.personality), t.muted),
                t.divider(detail.width.into()),
                Line::styled(
                    format!(
                        "HP {}/{}   AC {}   {}",
                        m.hp,
                        m.max,
                        m.ac,
                        if m.back { "Back" } else { "Front" }
                    ),
                    t.success,
                ),
                Line::styled(
                    format!(
                        "Lv {} {} {}   XP {}/{}",
                        m.growth.level,
                        m.resource,
                        m.points,
                        m.xp,
                        m.growth.next.map_or("cap".into(), |n| n.to_string())
                    ),
                    t.magic,
                ),
                Line::styled(
                    format!(
                        "STR {}  DEX {}  CON {}",
                        m.scores[0], m.scores[1], m.scores[2]
                    ),
                    t.ink,
                ),
                Line::styled(
                    format!(
                        "INT {}  WIS {}  CHA {}",
                        m.scores[3], m.scores[4], m.scores[5]
                    ),
                    t.ink,
                ),
                Line::styled(m.growth.path.clone().unwrap_or_default(), t.warning),
                Line::styled("TRAINING", t.title),
                Line::styled(skills, t.ink),
                Line::styled("PERSONAL KIT", t.title),
                Line::styled(m.kit.join(", "), t.ink),
            ];
            let widget = Paragraph::new(lines).wrap(Wrap { trim: true });
            let total = widget.line_count(detail.width);
            ui.scroll.set(
                ui.scroll
                    .get()
                    .min(total.saturating_sub(detail.height.into())),
            );
            f.render_widget(widget.scroll((ui.scroll.get() as u16, 0)), detail);
            scrollbar(
                f,
                Rect::new(detail.right(), detail.y, 1, detail.height),
                total,
                ui.scroll.get(),
                t,
            );
        }
        if ui.typing {
            let mut draft = p.prompt.draft.clone();
            draft.set_style(t.selected);
            f.render_widget(&draft, notice);
            p.social.targets.borrow_mut().push((
                notice,
                "Company command".into(),
                "command".into(),
            ));
        } else {
            let text = if ui.field && ui.message.is_empty() {
                "[S] Sheet  [Esc] Back".into()
            } else if ui.message.is_empty() && notice.width < 58 {
                if ui.data.founder.choices.is_empty() {
                    format!(
                        "[L] Lv {} · {} XP  [A] Member",
                        ui.data.founder.level, p.scene.xp
                    )
                } else {
                    "[L] LEVEL UP   [A] Member".into()
                }
            } else if ui.message.is_empty() {
                format!(
                    "{} [L] {} Lv {}  {}/{} XP  [A] Advance member",
                    if ui.data.founder.choices.is_empty() {
                        ""
                    } else {
                        "LEVEL UP"
                    },
                    p.player,
                    ui.data.founder.level,
                    p.scene.xp,
                    ui.data.founder.next.map_or("cap".into(), |n| n.to_string()),
                )
            } else {
                ui.message.clone()
            };
            f.render_widget(Line::styled(text, t.warning), notice)
        }
        if ui.details
            && let Some(m) = ui.selected_member()
        {
            let r = modal(f, f.area(), t, 68.min(area.width), 17.min(area.height));
            let inner = panel(
                f,
                r,
                t,
                if m.candidate {
                    "RECRUITMENT"
                } else {
                    "MANAGE COMPANION"
                },
                true,
            );
            let active = ui.data.rows.iter().filter(|m| m.position.is_some()).count();
            let role = if m.candidate {
                format!(
                    "Hire for {} g into {}",
                    ui.data.fee,
                    if active < 3 {
                        "active party"
                    } else {
                        "reserve"
                    }
                )
            } else if m.position.is_none() {
                "Reserve".into()
            } else if m.back {
                "Back rank".into()
            } else {
                "Front rank".into()
            };
            let skills = m
                .skills
                .iter()
                .map(|(k, v)| format!("{k} {v:+}"))
                .collect::<Vec<_>>()
                .join(", ");
            let lines = vec![
                Line::styled(
                    format!(
                        "{}   Lv {} {} / {}",
                        m.name, m.growth.level, m.race, m.class
                    ),
                    t.title,
                ),
                Line::styled(format!("{}   {}", m.background, m.personality), t.ink),
                t.divider(inner.width.into()),
                Line::styled(
                    format!(
                        "HP {}/{}   AC {}   {} {}   XP {}",
                        m.hp, m.max, m.ac, m.points, m.resource, m.xp
                    ),
                    t.success,
                ),
                Line::styled(format!("Skills   {skills}"), t.ink),
                Line::styled(format!("Equipment   {}", m.kit.join(", ")), t.ink),
                Line::styled(role, t.warning),
                Line::styled(
                    if ui.field {
                        "[G] Gear   [R] Change rank"
                    } else if m.candidate {
                        "[Enter] Review hire"
                    } else {
                        "[G] Gear   [A] Advance   [R] Change rank"
                    },
                    t.title,
                ),
                Line::styled("[S] Full sheet   [Esc] Back", t.title),
            ];
            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
        }
        if let Some((id, n)) = ui.promotion
            && ui.confirm.is_none()
            && let Some((name, growth)) = ui.growth(id)
        {
            let name = if id == 0 { &p.player } else { name };
            let Some(step) = growth.choices.get(n) else {
                return;
            };
            let r = modal(f, f.area(), t, 76.min(area.width), 20.min(area.height));
            let inner = panel(
                f,
                r,
                t,
                if growth.level == 4 {
                    "SPECIALIZATION"
                } else {
                    "LEVEL UP"
                },
                true,
            );
            let [body, hint] = Layout::vertical([Fill(1), Length(1)]).areas(inner);
            let xp = ui
                .data
                .rows
                .iter()
                .find(|m| m.key == id)
                .map_or_else(|| p.scene.xp.clone(), |m| m.xp.to_string());
            let mut lines = vec![
                Line::styled(
                    format!(
                        "{name}    Lv {} > {}     XP {xp} / {}",
                        growth.level,
                        step.1,
                        growth.next.unwrap_or_default()
                    ),
                    t.title,
                ),
                Line::styled(
                    format!(
                        "Max HP   {:>3} > {:<3}      Proficiency   +{} > +{}",
                        step.2[0], step.2[1], step.3[0], step.3[1]
                    ),
                    t.success,
                ),
                t.divider(body.width.into()),
            ];
            lines.push(Line::styled(
                if growth.level == 4 {
                    "CHOOSE A PATH"
                } else {
                    "TRAINING OPTIONS"
                },
                t.title,
            ));
            for (i, v) in growth.choices.iter().enumerate() {
                let selected = i == n;
                let batch = format!("Through level {} · {}", v.1, v.4);
                let label = if v.1 > growth.level + 1 {
                    &batch
                } else if v.4.is_empty() {
                    "Continue training"
                } else {
                    &v.4
                };
                lines.push(Line::styled(
                    format!("{} {label}", if selected { ">" } else { " " }),
                    if selected { t.selected } else { t.ink.into() },
                ));
            }
            lines.push(t.divider(body.width.into()));
            if step.5.is_empty() {
                lines.push(Line::styled("COMPANY READINESS", t.title));
                for m in ui.data.rows.iter().filter(|m| m.position.is_some()) {
                    lines.push(Line::styled(
                        format!(
                            "{:<18} Lv {:>2}    HP {:>3}/{:<3}    {}",
                            m.name,
                            m.growth.level,
                            m.hp,
                            m.max,
                            if m.growth.choices.is_empty() {
                                "Training current"
                            } else {
                                "Ready to advance"
                            }
                        ),
                        t.ink,
                    ));
                }
            }
            for ability in &step.5 {
                lines.push(Line::styled(
                    format!(
                        "L{} {} · {} {} · {} {}",
                        ability.level,
                        ability.name,
                        ability.cost,
                        ability.resource,
                        crate::accounts::play::company::target_label(ability.aim),
                        gameplay::battle::effect(
                            ability.effect,
                            ability.strength,
                            ability.regrowth_hp
                        )
                    ),
                    t.success,
                ));
                if let Some(extra) = ability.rider {
                    lines.push(Line::styled(gameplay::battle::rider(extra), t.ink));
                }
            }
            lines.push(Line::styled("Permanent on confirmation", t.warning));
            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), body);
            f.render_widget(
                Line::styled("[Up/Dn] Choice  [Enter] Review  [Esc] Later", t.title),
                hint,
            );
        }
        if let Some((_, question)) = &ui.confirm {
            let height = if ui.promotion.is_some() { 17 } else { 11 };
            let r = modal(f, f.area(), t, 58.min(area.width), height.min(area.height));
            let inner = panel(f, r, t, "CONFIRM", true);
            let [text, actions] = Layout::vertical([Fill(1), Length(1)]).areas(inner);
            f.render_widget(
                Paragraph::new(question.as_str())
                    .style(t.warning)
                    .wrap(Wrap { trim: true }),
                text,
            );
            f.render_widget(
                Line::styled("[Enter] Confirm      [Esc] Cancel", t.title),
                actions,
            )
        }
    }
}
