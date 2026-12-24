use super::*;
pub(super) fn window(value: &str, cursor: usize, secret: bool, width: usize) -> (String, usize) {
    let mut left = Vec::new();
    let mut used = 0;
    let mask = |g: &str| if secret { "*".to_owned() } else { g.to_owned() };
    for g in value[..cursor].graphemes(true).rev() {
        let part = mask(g);
        if used + part.width() >= width {
            break;
        }
        used += part.width();
        left.push(part);
    }
    let mut text = left.into_iter().rev().collect::<String>();
    for g in value[cursor..].graphemes(true) {
        let part = mask(g);
        if text.width() + part.width() > width {
            break;
        }
        text.push_str(&part)
    }
    (text, used)
}

impl Form {
    pub(super) fn fields(
        &self,
        theme: &Theme,
        w: usize,
        lines: &mut Vec<Line<'static>>,
    ) -> Option<(usize, usize)> {
        let mut cursor = None;
        let compact = w < 43;
        if self.screen == Screen::Register {
            lines.push(Line::styled(
                "Public username across characters",
                theme.title,
            ));
        }
        for i in self.range() {
            let label = match (self.screen, i) {
                (Screen::Register, 3) => "Invitation",
                (Screen::Login, 1) => "Username or email",
                (Screen::Reset, 2) => "New password",
                _ => ["Username", "Email", "Password", "Email code"][i],
            };
            let focused = self.field == i;
            let value = &self.values[i];
            let color = if focused { theme.title } else { theme.muted };
            let prefix = if compact {
                lines.push(Line::styled(
                    format!("{} {label}", if focused { ">" } else { " " }),
                    color,
                ));
                3
            } else {
                21
            };
            let width = w - prefix - 1;
            let (mut text, x) = window(
                value,
                if focused { self.cursor } else { value.len() },
                i >= 2,
                width,
            );
            if focused {
                cursor = Some((prefix + x, lines.len()))
            }
            text.push_str(&" ".repeat(width - text.width()));
            let lead = if compact {
                String::new()
            } else {
                format!("{label:18}")
            };
            let mark = if focused && !compact { ">" } else { " " };
            lines.push(Line::from(vec![
                Span::styled(format!("{mark} {lead}["), color),
                Span::styled(text, if focused { theme.selected } else { theme.field }),
                Span::styled("]", color),
            ]));
            if compact {
                lines.push(Line::default());
            }
        }
        if self.screen == Screen::Login {
            let label = if self.remember {
                "[x] Remember me"
            } else if self.local {
                "[ ] Remember me (local file)"
            } else {
                "[ ] Remember me"
            };
            lines.push(if self.available {
                theme.row(label, self.field == 3)
            } else {
                Line::styled(
                    if w >= 45 {
                        "  [ ] Remember me (secure storage unavailable)"
                    } else {
                        "  [ ] Remember me (unavailable)"
                    },
                    theme.muted,
                )
            })
        }
        if matches!(self.screen, Screen::Register | Screen::Reset) {
            lines.push(Line::from("Password: 15-128 characters").fg(theme.muted))
        }
        lines.push(Line::default());
        let submit = self.submit_index();
        for (i, label) in [self.screen.name(), "Back"]
            .into_iter()
            .chain(self.links().iter().map(|s| s.name()))
            .enumerate()
        {
            if i == 2 {
                lines.push(theme.divider(w))
            }
            let focus = self.field == submit + i;
            if i == 0 {
                let mut row = theme.row(format!("[ {label} ]"), focus);
                if !focus {
                    row.spans[0].style = Style::new().fg(theme.title).bold();
                }
                lines.push(row)
            } else {
                lines.push(theme.row(label, focus))
            }
        }
        cursor
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn input_window_preserves_cells_and_hides_secrets() {
        let value = "abc界e\u{301}";
        assert_eq!(
            window(value, value.len(), false, 4),
            ("界e\u{301}".to_owned(), 3)
        );
        assert_eq!(window(value, value.len(), true, 4), ("***".to_owned(), 3));
        assert_eq!(window(value, 3, false, 5), ("abc界".to_owned(), 3));
    }
}
