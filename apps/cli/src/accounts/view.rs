use super::*;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::Span,
    widgets::Block,
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy)]
enum Depth {
    Mono,
    Basic,
    Indexed,
    Rgb,
}
struct Theme {
    title: Color,
    action: Color,
    muted: Color,
    warning: Color,
    selected: Style,
    base: Style,
    rule: &'static str,
}
impl Theme {
    fn detect() -> Self {
        let term = env::var("TERM").unwrap_or_default();
        let depth = if env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty()) {
            Depth::Mono
        } else {
            match env::var("SUD_COLOR").as_deref() {
                Ok("mono") => Depth::Mono,
                Ok("ansi") => Depth::Basic,
                Ok("256") => Depth::Indexed,
                Ok("truecolor") => Depth::Rgb,
                _ if term == "dumb" => Depth::Mono,
                _ if matches!(env::var("COLORTERM").as_deref(), Ok("truecolor" | "24bit")) => {
                    Depth::Rgb
                }
                _ if term.contains("256color") => Depth::Indexed,
                _ => Depth::Basic,
            }
        };
        let color = |rgb: u32, index, basic| match depth {
            Depth::Mono => Color::Reset,
            Depth::Basic => basic,
            Depth::Indexed => Color::Indexed(index),
            Depth::Rgb => Color::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
        };
        let dark =
            env::var("SUD_BACKGROUND").as_deref() == Ok("dark") && !matches!(depth, Depth::Mono);
        let base = if dark {
            Style::new()
                .fg(color(0xd5d9e0, 253, Color::White))
                .bg(color(0x10131a, 233, Color::Black))
        } else {
            Style::new()
        };
        let selected = if dark {
            base.bg(color(0x293b50, 24, Color::Blue)).bold()
        } else {
            Style::new().bold().reversed()
        };
        Self {
            base,
            selected,
            title: color(0xd6ad60, 179, Color::Yellow),
            action: color(0x83bde8, 110, Color::Cyan),
            muted: if dark {
                color(0xa4afc3, 146, Color::White)
            } else {
                Color::Reset
            },
            warning: color(0xe9ac56, 215, Color::Yellow),
            rule: if env::var_os("SUD_ASCII").is_some() || term == "dumb" {
                "----- <+> -----"
            } else {
                "───── ◇ ─────"
            },
        }
    }
    fn row(&self, text: impl Into<String>, focus: bool) -> Line<'static> {
        let text = format!("{} {} ", if focus { ">" } else { " " }, text.into());
        Line::styled(
            text,
            if focus {
                self.selected
            } else {
                Style::new().fg(self.action)
            },
        )
    }
}

fn window(value: &str, cursor: usize, secret: bool, width: usize) -> (String, usize) {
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
    fn fields(
        &self,
        theme: &Theme,
        w: usize,
        lines: &mut Vec<Line<'static>>,
    ) -> Option<(usize, usize)> {
        let mut cursor = None;
        let compact = w < 43;
        for i in self.screen.range() {
            let label = match (self.screen, i) {
                (Screen::Login, 1) => "Username or email",
                (Screen::Reset, 2) => "New password",
                _ => ["Username", "Email", "Password", "Email code"][i],
            };
            let focused = self.field == i;
            let value = &self.values[i];
            let prefix = if compact {
                lines.push(Line::from(label));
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
            let mark = if focused { ">" } else { " " };
            let color = if focused { theme.title } else { theme.muted };
            lines.push(Line::from(vec![
                Span::styled(format!("{mark} {lead}["), color),
                Span::raw(text),
                Span::styled("]", color),
            ]));
        }
        if self.screen == Screen::Login {
            let label = if !self.available {
                "[-] Remember unavailable"
            } else if self.remember {
                "[x] Remember me"
            } else {
                "[ ] Remember me"
            };
            lines.push(theme.row(label, self.field == 3))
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
            lines.push(theme.row(label, self.field == submit + i))
        }
        cursor
    }

    fn directory(&self, t: &Theme, w: usize, h: usize, lines: &mut Vec<Line<'static>>) {
        let list = self.list.as_deref().unwrap_or_default();
        if self.account {
            for (i, label) in ["Return to realms", "Log out", "Log out everywhere"]
                .into_iter()
                .enumerate()
            {
                lines.push(t.row(label, self.field == i))
            }
            return;
        }
        if let Some(i) = self.inside {
            if let Some(entry) = list.get(i) {
                lines.push(
                    Line::from(format!("Connected to {}", entry.name))
                        .bold()
                        .centered(),
                );
            }
            lines.push(t.row("Return to realms", true).centered());
            return;
        }
        let wide = w >= 74;
        let col = if wide { w - 32 } else { w };
        let visible = h.saturating_sub(14).max(1);
        let start = self.selected.saturating_sub(visible - 1);
        let top = lines.len();
        for (i, entry) in list.iter().enumerate().skip(start).take(visible) {
            let label = if entry.available {
                "Available"
            } else {
                "Offline"
            };
            let size = col - 15;
            let name = if entry.name.len() > size {
                format!("{}...", &entry.name[..size - 3])
            } else {
                entry.name.clone()
            };
            let mut row = t.row(format!("{name:size$} {label:<9}"), self.field == i);
            if i == self.selected && self.field != i {
                row = row.bold()
            }
            lines.push(row)
        }
        if let Some(entry) = list.get(self.selected) {
            let hard = entry.ruleset.permanent_death();
            let details = if hard {
                ["Hardcore rules", "Death is permanent.", "Memorial archive."]
            } else {
                ["Normal rules", "Recover after death.", ""]
            };
            for (i, label) in details.into_iter().enumerate() {
                let color = if i == 0 {
                    t.title
                } else if hard {
                    t.warning
                } else {
                    t.muted
                };
                if wide {
                    if lines.len() <= top + i {
                        lines.push(Line::default())
                    }
                    let line = &mut lines[top + i];
                    let pad = col.saturating_sub(line.width());
                    line.spans
                        .push(Span::styled(format!("{:pad$} |  {label}", ""), color));
                } else if !label.is_empty() {
                    lines.push(Line::styled(label, color))
                }
            }
            if entry.name.len() > col - 15 {
                lines.push(Line::from(entry.name.clone()))
            }
        }
        lines.push(Line::default());
        lines.push(t.row("Refresh realms", self.field == list.len()));
        lines.push(t.row("Account", self.field == list.len() + 1));
    }
    pub(super) fn draw(&self, term: &mut DefaultTerminal, title: &str, busy: bool) -> Result<()> {
        let t = Theme::detect();
        term.draw(|frame| {
            let area = frame.area();
            frame.render_widget(Block::default().style(t.base), area);
            if area.width < 32 || area.height < 14 {
                frame.render_widget(
                    Paragraph::new("Resize to 32x14 or larger").wrap(Wrap { trim: false }),
                    area,
                );
                return;
            }
            let signed = self.screen == Screen::SignedIn;
            let menu = self.screen == Screen::Menu;
            let max = if signed && !self.account && self.inside.is_none() {
                88
            } else if menu {
                48
            } else {
                52
            };
            let w = usize::from(area.width.min(max));
            let h = usize::from(area.height);
            let mut lines = Vec::new();
            if menu && h >= 21 {
                for art in [
                    "       /\\       ",
                    "  *    ||    *  ",
                    " /\\  ==++==  /\\ ",
                    "/  \\   ||   /  \\",
                    "       \\/       ",
                ] {
                    lines.push(Line::styled(art, t.title).centered())
                }
                lines.push(Line::default());
            }
            lines.push(Line::from(title.to_owned()).fg(t.title).bold().centered());
            if h >= 18 {
                lines.push(Line::styled(t.rule, t.title).centered());
            }
            let heading = if self.inside.is_some() {
                "Realm"
            } else if self.account {
                "Account"
            } else if signed {
                "Choose a realm"
            } else {
                self.screen.name()
            };
            lines.push(Line::from(heading).fg(t.muted).centered());
            lines.push(Line::default());
            let mut cursor = None;
            if menu {
                for (i, label) in ["Log in", "Create account", "Quit"].into_iter().enumerate() {
                    lines.push(t.row(format!("{label:16}"), self.field == i).centered());
                }
            } else if signed {
                self.directory(&t, w, h, &mut lines)
            } else {
                cursor = self.fields(&t, w, &mut lines)
            }
            lines.push(Line::default());
            let hint = if busy {
                "Esc Cancel"
            } else if menu {
                "Up/Down Move   Enter Select"
            } else if signed && self.inside.is_none() && !self.account && w < 40 {
                "Enter Join  Esc Account"
            } else if signed && !self.account && self.inside.is_none() {
                "Enter Join   R Refresh   Esc Account"
            } else if signed {
                "Enter Select   Esc Back"
            } else if self.screen == Screen::Login && self.field == 3 && self.available {
                "Space Toggle   Esc Back"
            } else if w < 40 {
                "Tab Move  Enter Next  Esc Back"
            } else {
                "Tab Move   Enter Next/submit   Esc Back"
            };
            lines.push(Line::styled(hint, t.muted).centered());
            let message = if busy {
                "Connecting..."
            } else if self.screen == Screen::Login && !self.available && self.status.is_empty() {
                "Secure storage unavailable. Log in normally."
            } else {
                self.status
            };
            lines.push(
                Line::styled(
                    message,
                    if message == "Service available" {
                        t.muted
                    } else {
                        t.warning
                    },
                )
                .centered(),
            );
            if h < 18 {
                if let Some((_, cy)) = &mut cursor {
                    *cy = lines[..*cy].iter().filter(|l| !l.spans.is_empty()).count();
                }
                lines.retain(|l| !l.spans.is_empty());
            }
            // Input labels and fields fit one row. A long title can wrap on compact terminals.
            let extra = if title.len() > w {
                Paragraph::new(title)
                    .wrap(Wrap { trim: false })
                    .line_count(w as u16)
                    .saturating_sub(1)
            } else {
                0
            };
            let content = Paragraph::new(lines).wrap(Wrap { trim: false });
            let height = content.line_count(w as u16);
            let x = area.x + (area.width - w as u16) / 2;
            let y = area.y + h.saturating_sub(height) as u16 / 2;
            let rect = Rect::new(x, y, w as u16, area.bottom() - y);
            if height > h {
                frame.render_widget(
                    Paragraph::new("More room needed. Enlarge terminal to continue.")
                        .wrap(Wrap { trim: false }),
                    area,
                );
                return;
            }
            if !busy && let Some((cx, cy)) = cursor {
                let offset = cy + extra;
                frame.set_cursor_position((x + cx as u16, y + offset as u16));
            }
            frame.render_widget(content, rect)
        })?;
        Ok(())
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
