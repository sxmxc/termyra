use super::*;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::Span,
    widgets::Block,
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

mod fields;
mod theme;
use theme::Theme;
mod directory;

impl Form {
    fn directory_open(&self) -> bool {
        self.screen == Screen::SignedIn && !self.account && self.inside.is_none()
    }

    fn commands(&self, t: &Theme, w: usize, busy: bool) -> Vec<Line<'static>> {
        let mut commands = vec![];
        if busy {
            commands.push(("Esc", "Cancel", false))
        } else if self.directory_open() {
            let list = self.list.as_deref().unwrap_or_default();
            if !list.is_empty() {
                commands.push(("Up/Down", "Select", false));
                if self.field >= list.len() {
                    commands.push(("Enter", "Select", false))
                } else if list[self.field].available {
                    commands.push(("Enter", "Join", false))
                }
            }
            commands.push(("R", "Refresh", self.field == list.len()));
            commands.push(("A/Esc", "Account", self.field == list.len() + 1));
        } else if self.screen == Screen::Menu || self.screen == Screen::SignedIn {
            if self.inside.is_none() {
                commands.push(("Up/Down", "Move", false));
            }
            commands.push(("Enter", "Select", false));
            if self.screen == Screen::SignedIn {
                commands.push(("Esc", "Back", false))
            }
        } else {
            commands.push(("Tab", "Move", false));
            if self.screen == Screen::Login && self.field == 3 {
                commands.push(("Space", "Toggle", false))
            } else {
                let label = if self.field + 1 < self.screen.range().end {
                    "Next"
                } else if self.field <= self.submit_index() {
                    "Submit"
                } else {
                    "Select"
                };
                commands.push(("Enter", label, false));
            }
            commands.push(("Esc", "Back", false))
        }
        let mut lines = vec![];
        let mut line = Line::default();
        for (key, label, focus) in commands {
            let key = format!("[{key}]");
            if line.width() + key.len() + label.len() + 4 > w {
                lines.push(line);
                line = Line::default()
            }
            if line.width() > 0 {
                line.push_span("   ")
            }
            if focus {
                line.push_span(Span::styled(format!(">{key} {label}"), t.selected))
            } else {
                line.push_span(Span::styled(key, t.title));
                line.push_span(Span::styled(format!(" {label}"), t.muted))
            }
        }
        lines.push(line);
        lines
    }

    fn menu(&self, t: &Theme, w: usize, room: usize, lines: &mut Vec<Line<'static>>) {
        let items = if self.account {
            [
                ("Return to realms", "Esc"),
                ("Log out", "L"),
                ("Log out everywhere", ""),
            ]
        } else {
            [("Log in", "L"), ("Create account", "1"), ("Quit", "q")]
        };
        for (i, (label, key)) in items.into_iter().enumerate() {
            if room >= 12 {
                lines.push(Line::default())
            }
            let size = w - 7;
            lines.push(t.row(format!("{label:size$} {key:>3}"), self.field == i))
        }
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
            let inset = u16::from(area.width >= 50) * 2;
            let width = area.width - 2 * inset;
            let full = usize::from(width);
            let menu = self.screen == Screen::Menu || self.account;
            let directory = self.directory_open();
            let context = if directory {
                "Realms"
            } else if self.account {
                "Account"
            } else if self.inside.is_some() {
                "Realm"
            } else if menu {
                ""
            } else {
                "Authentication"
            };
            let initials = title
                .split_whitespace()
                .filter_map(|s| s.chars().next())
                .take(3)
                .collect::<String>()
                .to_ascii_uppercase();
            let mut header = Line::default();
            let online = self.status == "Online" && !busy;
            let space = full.saturating_sub(if online { 10 } else { 0 });
            if title.len() + initials.len() + 3 <= space {
                header.push_span(Span::styled(format!("{initials} / "), t.title))
            }
            header.push_span(Span::raw(title.to_owned()).bold());
            if !context.is_empty() && header.width() + context.len() + 3 <= space {
                header.push_span(Span::styled(format!(" / {context}"), t.muted));
            }
            if online {
                let gap = full.saturating_sub(header.width() + 8).max(1);
                header.push_span(Span::styled(format!("{:gap$}* Online", ""), t.success))
            }
            let head = Paragraph::new(header).wrap(Wrap { trim: false });
            let top = head.line_count(width) as u16;
            let mut foot = vec![];
            if busy || !online && !self.status.is_empty() {
                foot.push(Line::styled(
                    if busy { "Connecting..." } else { self.status },
                    if busy { t.muted } else { t.warning },
                ))
            }
            foot.push(t.divider(full));
            foot.extend(self.commands(&t, full, busy));
            let foot = Paragraph::new(foot).wrap(Wrap { trim: false });
            let bottom = area.height.saturating_sub(foot.line_count(width) as u16);
            let room = usize::from(bottom.saturating_sub(top + 1));
            let w = full.min(if directory {
                110
            } else if menu {
                40
            } else {
                56
            });
            let mut lines = vec![];
            let mut cursor = None;
            if let Some(i) = self.inside {
                if let Some(entry) = self.list.as_ref().and_then(|l| l.get(i)) {
                    lines.push(Line::styled(
                        format!("Connected to {}", entry.name),
                        t.title,
                    ));
                }
                lines.push(t.row("Return to realms", true));
            } else {
                let heading = if directory {
                    "Choose a realm"
                } else if self.account {
                    "Account"
                } else {
                    self.screen.name()
                };
                lines.push(Line::styled(heading, t.title).bold());
                if room >= 11 {
                    lines.push(Line::default())
                }
                if menu {
                    self.menu(&t, w, room, &mut lines)
                } else if directory {
                    self.directory(&t, w, room, &mut lines)
                } else {
                    cursor = self.fields(&t, w, &mut lines)
                }
            }
            if lines.len() > room {
                if let Some((_, cy)) = &mut cursor {
                    *cy = lines[..*cy]
                        .iter()
                        .filter(|line| !line.spans.is_empty())
                        .count();
                }
                lines.retain(|line| !line.spans.is_empty());
            }
            let body = Paragraph::new(lines).wrap(Wrap { trim: false });
            let height = body.line_count(w as u16);
            if height > room {
                frame.render_widget(
                    Paragraph::new("More room needed. Enlarge terminal to continue.")
                        .wrap(Wrap { trim: false }),
                    area,
                );
                return;
            }
            frame.render_widget(head, Rect::new(inset, 0, width, top));
            frame.render_widget(t.divider(full), Rect::new(inset, top, width, 1));
            frame.render_widget(foot, Rect::new(inset, bottom, width, area.height - bottom));
            let gap = (room - height) / 2;
            let x = (area.width - w as u16) / 2;
            let y = top + 1 + if directory { gap.min(2) } else { gap } as u16;
            frame.render_widget(body, Rect::new(x, y, w as u16, height as u16));
            if !busy && let Some((cx, cy)) = cursor {
                frame.set_cursor_position((x + cx as u16, y + cy as u16))
            }
        })?;
        Ok(())
    }
}
