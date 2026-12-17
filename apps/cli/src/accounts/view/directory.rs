use super::*;

impl Form {
    pub(super) fn directory(
        &self,
        t: &Theme,
        w: usize,
        room: usize,
        lines: &mut Vec<Line<'static>>,
    ) {
        let entries = self.list.as_deref().unwrap_or_default();
        let Some(current) = entries.get(self.selected) else {
            return;
        };
        let wide = w >= 70;
        let col = if wide { (w * 60 / 100).min(48) } else { w };
        let mode_width = if col >= 40 { 13 } else { 9 };
        let size = col - 14 - mode_width;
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
        if wide || current.name.len() > size {
            let width = if wide { w - col - 5 } else { w };
            for chunk in current.name.as_bytes().chunks(width).rev() {
                details.insert(0, Span::raw(String::from_utf8_lossy(chunk).into_owned()));
            }
        }
        if wide && room >= 14 {
            details.insert(details.len() - if hard { 2 } else { 1 }, Span::raw(""));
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
            details.push(Span::raw(match d.players {
                Some(n) if matches!(d.status, Online | Full | Draining) => {
                    format!("{label} · {n}/{} players", d.capacity)
                }
                _ => label.into(),
            }));
        } else if !current.available && (wide || room >= 13) {
            details.push(Span::styled("Offline. Try refresh.", t.danger));
        }
        let top = lines.len();
        lines.push(Line::styled(
            format!("  {:size$} {:mode_width$} {}", "REALM", "RULESET", "STATE"),
            t.muted,
        ));
        let space = room.saturating_sub(lines.len() + if wide { 0 } else { details.len() + 1 });
        let spaced = space > 2 * entries.len();
        let visible = space.max(1);
        let start = self.selected.saturating_sub(visible - 1);
        for (i, entry) in entries.iter().enumerate().skip(start).take(visible) {
            if spaced {
                lines.push(Line::default())
            }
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
            let marker = if i == self.selected { ">" } else { " " };
            let label = format!("{marker} {name:size$} {mode:mode_width$} ");
            let row = if self.field == i {
                Line::from(Span::styled(format!("{label}{state:9} "), t.selected))
            } else {
                Line::from(vec![
                    Span::raw(label),
                    Span::styled(state, if entry.available { t.success } else { t.danger }),
                ])
            };
            lines.push(row)
        }
        if wide {
            let count = (lines.len() - top).max(details.len());
            lines.resize(top + count, Line::default());
            for (i, line) in lines[top..].iter_mut().enumerate() {
                let pad = col + 2 - line.width();
                line.push_span(Span::styled(format!("{:pad$}{}  ", "", t.bar), t.edge));
                if let Some(part) = details.get(i) {
                    line.push_span(part.clone())
                }
            }
        } else {
            lines.push(Line::default());
            lines.extend(details.into_iter().map(Line::from))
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
            let mut lines = vec![Line::from("Choose a realm")];
            form.directory(&theme, width, room, &mut lines);
            assert!(lines.len() <= room);
            assert!(lines.iter().all(|line| line.width() <= width));
            let row = lines
                .iter()
                .find(|line| line.to_string().starts_with("> Realm 9"))
                .unwrap();
            assert_eq!(row.spans[0].style, theme.selected);
            assert!(
                row.spans
                    .iter()
                    .skip(1)
                    .all(|span| span.style != theme.selected)
            );
            assert!(
                lines
                    .iter()
                    .any(|line| line.to_string().contains("Death is permanent."))
            );
        }
    }
}
