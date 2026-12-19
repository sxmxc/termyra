use super::super::roster::{Mode, Roster};
use super::sheet::{Pane, fit};
use super::*;
use protocol::roster::{CharacterState, Lifecycle};
fn status(state: CharacterState) -> &'static str {
    match state {
        CharacterState::Active => "Active",
        CharacterState::Expired => "Expired",
        CharacterState::Recoverable => "Recoverable",
        CharacterState::Retired => "Retired",
        CharacterState::Deceased => "Deceased",
    }
}
impl Roster {
    pub(super) fn draw_roster(
        &self,
        form: &Form,
        f: &mut ratatui::Frame<'_>,
        area: Rect,
        t: &Theme,
    ) {
        use ratatui::{
            layout::{Constraint::*, Layout},
            widgets::{Row, Table, TableState},
        };
        let page = &self.page;
        let heading = if page.archive {
            "Archives"
        } else {
            "Characters"
        };
        let [header, body] = Layout::vertical([Length(2), Fill(1)]).areas(area);
        f.render_widget(
            Line::styled(
                format!("{heading}   {}/{} active", page.used, page.slots),
                t.title,
            ),
            header,
        );
        let mut lines = vec![];
        let room = usize::from(body.height.saturating_sub(2));
        let w = usize::from(body.width.saturating_sub(4));
        let Some(selected) = page.rows.get(self.selected) else {
            lines.push(Line::styled(
                if !self.after.is_empty() {
                    "No further characters."
                } else if page.archive {
                    "No archived characters."
                } else {
                    "No active characters."
                },
                t.muted,
            ));
            if !page.archive && page.used < u32::from(page.slots) {
                let choices = ["[Q] Quick create", "[C] Custom create", "[A] Archives"];
                let help = [
                    "Choose race and class, then edit a recommended build.",
                    "Choose your background, scores, training, traits and equipment.",
                    "Inspect past characters or restore a recent deletion.",
                ];
                if room >= 11 {
                    lines.push(Line::default())
                }
                for (i, s) in choices.iter().enumerate() {
                    lines.push(t.row(fit(s, 20), self.selected == i));
                    if room >= 12 && w >= 66 || i == self.selected {
                        lines.push(Line::styled(format!("  {}", help[i]), t.muted))
                    }
                    if room >= 12 {
                        lines.push(Line::default())
                    }
                }
            }
            let inner = panel(f, body, t, "ROSTER", true);
            if !page.archive && page.used < u32::from(page.slots) {
                for (i, label) in ["Quick create", "Custom create", "Archives"]
                    .iter()
                    .enumerate()
                {
                    let y = if room >= 12 && w >= 66 {
                        2 + i * 3
                    } else {
                        1 + usize::from(room >= 11)
                            + i * (1 + usize::from(room >= 12))
                            + usize::from(i > self.selected)
                    };
                    if y < room {
                        form.region(
                            Rect::new(inner.x, inner.y + y as u16, inner.width, 1),
                            i,
                            label,
                        )
                    }
                }
            }
            f.render_widget(Paragraph::new(lines), inner);
            return;
        };
        let summary = selected.summary.as_deref();
        let wide = area.width >= 66;
        let [table, detail] = if wide {
            Layout::horizontal([Fill(1), Percentage(41)])
                .spacing(1)
                .areas(body)
        } else {
            Layout::vertical([Length(6), Fill(1)]).areas(body)
        };
        let table = panel(f, table, t, "ROSTER", true);
        let detail = panel(f, detail, t, "CHARACTER", false);
        let rows = page.rows.iter().map(|r| {
            Row::new([
                r.name.clone(),
                r.level.map_or_else(|| "--".into(), |v| v.to_string()),
                r.class.clone().unwrap_or_default(),
                status(r.state).to_owned(),
            ])
        });
        let widget = Table::new(
            rows,
            [
                Fill(1),
                Length(2),
                Length(8),
                Length(if page.archive { 11 } else { 6 }),
            ],
        )
        .header(Row::new(["NAME", "LV", "CLASS", "STATUS"]).style(t.muted))
        .highlight_symbol("> ")
        .row_highlight_style(t.selected);
        let mut state = TableState::default().with_selected(Some(self.selected));
        f.render_stateful_widget(widget, table, &mut state);
        if matches!(self.mode, Mode::List) {
            for (i, r) in page
                .rows
                .iter()
                .enumerate()
                .skip(state.offset())
                .take(table.height.saturating_sub(1).into())
            {
                form.region(
                    Rect::new(
                        table.x,
                        table.y + 1 + (i - state.offset()) as u16,
                        table.width,
                        1,
                    ),
                    i,
                    &r.name,
                );
            }
        }
        let mut pane = Pane::new(t, detail.width.max(1).into());
        pane.title(&selected.name);
        pane.pair("Race", selected.race.as_deref().unwrap_or("Unknown"));
        pane.pair("Class", selected.class.as_deref().unwrap_or("Unknown"));
        pane.pair("Status", status(selected.state));
        if let Some(s) = summary {
            if let Some(v) = &s.background {
                pane.pair("Background", v)
            }
            if let Some(v) = &s.recover_until {
                pane.pair("Until", v)
            }
        }
        let detail = if let Some(v) = summary.and_then(|s| s.readiness.as_ref()) {
            pane.pair("Armor class", v.armor);
            pane.text(
                if v.expedition {
                    "On expedition"
                } else {
                    "In town"
                },
                t.success,
            );
            let [text, bars] = Layout::vertical([Fill(1), Length(2)]).areas(detail);
            gameplay::draw_meters(
                f,
                bars,
                t,
                (v.hp, v.max_hp),
                (&v.resource, v.points, v.capacity),
            );
            text
        } else {
            detail
        };
        gameplay::reading(f, detail, pane.lines, &self.scroll, t);
        match &self.mode {
            Mode::Manage => {
                lines.push(Line::styled(format!("Manage {}", selected.name), t.title));
                if page.archive {
                    lines.push(Line::raw("[U] Restore to a free slot"));
                    if let Some(s) = summary.and_then(|s| s.recover_until.as_ref()) {
                        lines.push(Line::raw(format!("Recover until {s}")))
                    }
                } else {
                    lines.push(Line::styled("[D] Delete   Recover for 7 days", t.warning));
                    lines.push(Line::styled("[T] Retire   Permanent", t.danger))
                }
            }
            Mode::Confirm(change, _) => {
                let (verb, detail, color) = match change {
                    Lifecycle::Delete => (
                        "Delete",
                        "Free this slot. Recover within 7 days while the name is reserved.",
                        t.warning,
                    ),
                    Lifecycle::Retire => (
                        "Retire",
                        "Permanent. Free this slot and reserve the name for 30 days.",
                        t.danger,
                    ),
                    Lifecycle::Restore => (
                        "Restore",
                        "Use one free slot to return to the active roster.",
                        t.title,
                    ),
                };
                lines.push(Line::styled(format!("{verb} {}?", selected.name), color));
                lines.push(Line::raw(detail));
            }
            _ => return,
        }
        let r = modal(f, area, t, 52, 10);
        let inner = panel(f, r, t, "MANAGE", true);
        lines.push(Line::styled("[Esc] Cancel", t.selected));
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
    }
}
