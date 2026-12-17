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
            let state = if entry.available {
                "Available"
            } else {
                "Offline"
            };
            // Validated protocol labels are printable ASCII.
            let name = if entry.name.len() > size {
                format!("{}...", &entry.name[..size - 3])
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
                    Span::styled(
                        state,
                        if entry.available {
                            t.success
                        } else {
                            t.warning
                        },
                    ),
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
