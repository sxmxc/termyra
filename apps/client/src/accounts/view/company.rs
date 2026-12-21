use super::*;
use crate::accounts::play::{Play, company::CompanyUi};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
    widgets::{List, ListState},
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
            Line::styled(if ui.recruits { "Recruit" } else { "Company" }, t.title),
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
        if ui.confirm.is_none() && !ui.typing && !ui.details {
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
            "[Enter] Hire\n[I] Inspect [S] Sheet"
        } else if ui.recruits {
            "[Enter] Hire   [I] Inspect   [S] Sheet"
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
                Line::styled("EQUIPMENT", t.title),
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
            let text = if !ui.message.is_empty() {
                ui.message.clone()
            } else if ui.recruits {
                "[S] Candidate sheet  [Esc] Back".into()
            } else {
                "[S] Sheet  [A] Advancement  [Esc] Back".into()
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
        if let Some((_, question)) = &ui.confirm {
            let height = 11;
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
