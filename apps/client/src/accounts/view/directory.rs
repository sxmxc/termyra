use super::*;

pub(super) fn server_version(entry: &protocol::RealmInfo) -> Option<&str> {
    let build = entry
        .details
        .as_ref()?
        .software
        .as_ref()?
        .server
        .as_deref()?;
    // Match the client manifest version, keeping the complete release channel.
    let version = build.split('+').next()?;
    let release = version
        .strip_suffix("-dev")
        .or_else(|| version.strip_suffix(".dev"))
        .unwrap_or(version);
    (!release.is_empty()).then_some(release)
}

impl Form {
    pub(super) fn directory(&self, f: &mut ratatui::Frame<'_>, area: Rect, t: &Theme) {
        use ratatui::{
            layout::{Constraint::*, Layout},
            widgets::{Cell, Row, Table, TableState},
        };
        let entries = self.list.as_deref().unwrap_or_default();
        let wide = area.width >= 70 && area.height >= 12;
        let [header, body] =
            Layout::vertical([Length(if wide { 2 } else { 3 }), Fill(1)]).areas(area);
        f.render_widget(
            ratatui::widgets::Paragraph::new(
                "Choose a realm\nYour username is public across characters in social play.",
            )
            .wrap(ratatui::widgets::Wrap { trim: true })
            .style(t.title),
            header,
        );
        let Some(current) = entries.get(self.selected) else {
            return;
        };
        let (table, rules) = if wide {
            // Keep the 58% split while limiting the selectable row to 59 cells plus borders.
            let columns = (u32::from(body.width) * 58 / 100).min(63) as u16;
            let [a, b] = Layout::horizontal([Length(columns), Fill(1)])
                .spacing(1)
                .areas(body);
            (
                panel(f, a, t, "SELECT REALM", true),
                panel(f, b, t, "RULESET", false),
            )
        } else {
            let [a, b] = Layout::vertical([Fill(1), Length(5.min(body.height.saturating_sub(2)))])
                .areas(body);
            (a, b)
        };
        let version_width = entries
            .iter()
            .filter_map(server_version)
            .map(str::len)
            .max()
            .unwrap_or(0)
            .max(7) as u16;
        let versions = table.width >= 32 + version_width;
        let size = usize::from(
            table
                .width
                .saturating_sub(21 + if versions { version_width + 1 } else { 0 }),
        )
        .max(2);
        let room = usize::from(rules.height);
        let w = usize::from(rules.width).max(1);
        let hard = current.ruleset.permanent_death();
        let mut details = vec![
            Span::styled(
                if hard {
                    "Hardcore rules"
                } else {
                    "Normal rules"
                },
                t.title,
            ),
            Span::styled(
                if hard {
                    "Death is permanent."
                } else {
                    "Recover after death."
                },
                if hard { t.warning } else { t.muted },
            ),
        ];
        if hard {
            details.push(Span::raw("Memorial archive."))
        }
        let mut name_rows = 0usize;
        if wide || current.name.len() > size {
            let width = w;
            for chunk in current.name.as_bytes().chunks(width).rev() {
                name_rows += 1;
                details.insert(0, Span::raw(String::from_utf8_lossy(chunk).into_owned()));
            }
        }
        if wide && room >= 14 {
            details.insert(details.len() - if hard { 2 } else { 1 }, Span::raw(""));
        }
        if !versions {
            let version = server_version(current).unwrap_or("—");
            details.push(Span::styled(format!("Server {version}"), t.muted));
        }
        if let Some(d) = &current.details {
            use protocol::Availability::*;
            let label = match d.status {
                Provisioning => "Provisioning",
                Starting => "Starting",
                Online => "Online",
                Full => "Full",
                Draining => "Draining",
                Maintenance => "Maintenance",
                Offline => "Offline",
                Disabled => "Disabled",
                Stale => "Awaiting heartbeat",
            };
            let label = if self.directory_stale {
                format!("Last known · {label}")
            } else {
                label.into()
            };
            details.push(Span::raw(match d.players {
                Some(n) if matches!(d.status, Online | Full | Draining) => {
                    format!("{label} · {n}/{} players", d.capacity)
                }
                _ => label,
            }));
        } else if !current.available && (wide || room >= 13) {
            details.push(Span::styled("Offline. Try refresh.", t.danger));
        }

        // Keep rules and capacity visible even with a multi-line name.
        if details.len() > room && !wide {
            let keep = name_rows.saturating_sub(details.len() - room);
            details.drain(keep..name_rows);
        }
        f.render_widget(
            Paragraph::new(details.into_iter().map(Line::from).collect::<Vec<_>>()),
            rules,
        );
        let step = if usize::from(table.height) > 2 * entries.len() + 1 {
            2
        } else {
            1
        };
        let rows = entries.iter().map(|entry| {
            let mode = if entry.ruleset.permanent_death() {
                "Hardcore"
            } else {
                "Normal"
            };
            use protocol::Availability::*;
            let state = match entry.details.as_ref().map(|d| d.status) {
                Some(Full) => "Full",
                Some(Draining) => "Draining",
                Some(Disabled) => "Disabled",
                Some(Maintenance) => "Maint.",
                Some(Starting | Provisioning) => "Starting",
                Some(Stale) => "Stale",
                _ if entry.available => "Available",
                _ => "Offline",
            };
            // Validated protocol labels are printable ASCII.
            let name = if entry.name.len() > size {
                format!("{}~", &entry.name[..size - 1])
            } else {
                entry.name.clone()
            };
            let mut cells = vec![Cell::from(name), Cell::from(mode)];
            if versions {
                cells.push(Cell::from(server_version(entry).unwrap_or("—")).style(t.muted));
            }
            cells.push(Cell::from(state).style(if self.directory_stale {
                t.muted
            } else if entry.available {
                t.success
            } else {
                t.danger
            }));
            Row::new(cells).bottom_margin(step - 1)
        });
        let mut widths = vec![Fill(1), Length(8)];
        let mut labels = vec!["REALM", "RULESET"];
        if versions {
            widths.push(Length(version_width));
            labels.push("VERSION");
        }
        widths.push(Length(9));
        labels.push(if self.directory_stale {
            "LAST SEEN"
        } else {
            "STATE"
        });
        let widget = Table::new(rows, widths)
            .header(Row::new(labels).style(t.muted))
            .row_highlight_style(if self.field == self.selected {
                t.selected
            } else {
                t.base
            })
            .highlight_symbol("> ");
        let mut state = TableState::default().with_selected(Some(self.selected));
        f.render_stateful_widget(widget, table, &mut state);
        let visible = table.height.saturating_sub(1) / step;
        for (n, e) in entries
            .iter()
            .skip(state.offset())
            .take(visible.into())
            .enumerate()
        {
            let state_label = if e.available { "Available" } else { "Offline" };
            let prefix = if self.directory_stale {
                "Last known · "
            } else {
                ""
            };
            self.region(
                Rect::new(table.x, table.y + 1 + n as u16 * step, table.width, 1),
                state.offset() + n,
                &format!("{} · {prefix}{state_label}", e.name),
            );
        }
        if wide {
            scrollbar(
                f,
                Rect::new(table.right(), table.y + 1, 1, table.height - 1),
                entries.len(),
                state.offset(),
                t,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_long_realm_scrolls_into_view_without_style_bleed() {
        let entries = (1..=9)
            .map(|i| protocol::RealmInfo {
                name: format!("Realm {i} {}", "x".repeat(40)),
                id: i.to_string(),
                ruleset: protocol::Ruleset::HardcoreV1,
                available: false,
                details: None,
                endpoint: String::new(),
            })
            .collect();
        let form = Form {
            list: Some(entries),
            selected: 8,
            field: 8,
            screen: Screen::SignedIn,
            ..Default::default()
        };
        let theme = Theme::detect();
        for (width, room) in [(32, 11), (38, 13), (70, 18), (76, 20), (110, 36)] {
            let mut term =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, room)).unwrap();
            term.draw(|f| form.directory(f, f.area(), &theme)).unwrap();
            let buf = term.backend().buffer();
            let rows = buf.content.chunks(width as usize).collect::<Vec<_>>();
            let text =
                |r: &&[ratatui::buffer::Cell]| r.iter().map(|c| c.symbol()).collect::<String>();
            let row = rows.iter().find(|r| text(r).contains("> Realm 9")).unwrap();
            let marker = row.iter().find(|c| c.symbol() == ">").unwrap();
            assert_eq!(marker.bg, theme.selected.bg.unwrap_or_default());
            assert_eq!(marker.modifier, theme.selected.add_modifier);
            assert!(rows.iter().any(|r| text(r).contains("Death is permanent.")));
            assert!(rows.iter().all(|r| r.last().unwrap().bg != marker.bg
                || theme.selected.bg.is_none()
                || width < 70));
        }
    }
}
