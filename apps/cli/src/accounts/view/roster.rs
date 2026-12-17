use super::super::roster::Roster;
use super::*;
use protocol::roster::CharacterState;

fn fit(text: &str, width: usize) -> String {
    let mut out = String::new();
    for g in text.graphemes(true) {
        if out.width() + g.width() > width {
            break;
        }
        out.push_str(g);
    }
    out.push_str(&" ".repeat(width - out.width()));
    out
}

impl Roster {
    pub(super) fn render(&self, t: &Theme, w: usize, room: usize, lines: &mut Vec<Line<'static>>) {
        let page = &self.page;
        let heading = if page.archive {
            "Archives"
        } else {
            "Characters"
        };
        lines.push(Line::styled(
            format!("{heading}   {}/{} active", page.used, page.slots),
            t.title,
        ));
        if room >= 12 {
            lines.push(Line::default())
        }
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
            return;
        };
        let state = match selected.state {
            CharacterState::Active => "Active",
            CharacterState::Expired => "Expired",
            CharacterState::Recoverable => "Recoverable",
            CharacterState::Retired => "Retired",
            CharacterState::Deceased => "Deceased",
        };
        let wide = w >= 72;
        let col = if wide { w * 3 / 5 } else { w };
        let size = (col - 6).min(24);
        let label = |name: &str, level: &str| format!("{name:size$} {level:>2}");
        let top = lines.len();
        lines.push(Line::styled(
            format!(
                "  {}{}",
                label("NAME", "LV"),
                if col >= 45 { "  CLASS" } else { "" }
            ),
            t.muted,
        ));
        let visible = room
            .saturating_sub(lines.len() + if wide { 0 } else { 4 })
            .max(1);
        let start = self.selected.saturating_sub(visible - 1);
        for (i, row) in page.rows.iter().enumerate().skip(start).take(visible) {
            let mut text = label(
                &row.name,
                &row.level
                    .map_or_else(|| "--".to_owned(), |value| value.to_string()),
            );
            if col >= 45 {
                text.push_str("  ");
                text.push_str(&fit(
                    row.class.as_deref().unwrap_or("Unknown"),
                    col - text.len() - 3,
                ));
            }
            lines.push(t.row(text, i == self.selected));
        }
        let width = if wide { w - col - 3 } else { w };
        let details = [
            Span::styled(selected.name.clone(), t.title),
            Span::raw(fit(
                selected.race.as_deref().unwrap_or("Race unavailable"),
                width,
            )),
            Span::raw(fit(
                selected.class.as_deref().unwrap_or("Class unavailable"),
                width,
            )),
            Span::styled(state, t.muted),
        ];
        if wide {
            lines.resize(lines.len().max(top + details.len()), Line::default());
            for (i, line) in lines[top..].iter_mut().enumerate() {
                let pad = col + 1 - line.width();
                line.push_span(Span::styled(format!("{:pad$}{} ", "", t.bar), t.edge));
                if let Some(part) = details.get(i) {
                    line.push_span(part.clone())
                }
            }
        } else {
            lines.extend(details.into_iter().map(Line::from))
        }
    }
}
