mod editor;
mod gameplay;
mod roster;
mod sheet;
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
mod header;
mod theme;
use theme::Theme;
mod directory;

fn outline(t: &Theme, name: &str, focus: bool) -> Block<'static> {
    let mut block = Block::bordered()
        .border_style(if focus { t.title } else { t.edge })
        .title(Line::styled(
            format!("  {name} "),
            if focus { t.title } else { t.ink },
        ))
        .padding(ratatui::widgets::Padding::horizontal(1));
    if t.rule == "-" {
        block = block.border_set(ratatui::symbols::border::Set {
            top_left: "+",
            top_right: "+",
            bottom_left: "+",
            bottom_right: "+",
            vertical_left: "|",
            vertical_right: "|",
            horizontal_top: "-",
            horizontal_bottom: "-",
        })
    }
    block
}
fn panel(f: &mut ratatui::Frame<'_>, r: Rect, t: &Theme, name: &str, focus: bool) -> Rect {
    let block = outline(t, name, focus).style(t.panel);
    let inner = block.inner(r);
    f.render_widget(block, r);
    inner
}

impl Form {
    pub(super) fn directory_open(&self) -> bool {
        self.screen == Screen::SignedIn && !self.account && self.inside.is_none()
    }

    pub(super) fn hints(&self, w: usize, busy: bool) -> Vec<(&'static str, &'static str, bool)> {
        let mut commands = vec![];
        if busy {
            commands.push(("Esc", "Cancel", false))
        } else if let Some(r) = &self.roster {
            use super::roster::Mode;
            if let Mode::Create(editor) = &r.mode {
                editor.hints(&mut commands)
            } else if let Mode::Play(play) = &r.mode {
                play.hints(&mut commands)
            } else if !matches!(r.mode, Mode::List) {
                if matches!(r.mode, Mode::Confirm(..)) {
                    commands.push(("Y", "Confirm", false))
                }
                if matches!(r.mode, Mode::Manage) {
                    if r.page.archive {
                        commands.push(("U", "Restore", false))
                    } else {
                        commands.extend([("D", "Delete", false), ("T", "Retire", false)])
                    }
                }
                commands.push(("Esc", "Back", false));
            } else {
                if let Some(row) = r.page.rows.get(r.selected) {
                    if r.page.archive {
                        commands.push(("Enter", "Inspect", false));
                        if row.state == protocol::roster::CharacterState::Recoverable {
                            commands.push(("M", "Manage", false))
                        }
                    } else {
                        commands.extend([
                            ("Enter", "Select", false),
                            ("I", "Inspect", false),
                            ("M", "Manage", false),
                        ]);
                    }
                    commands.push(("Up/Down", "Move", false))
                }
                if !r.page.archive && r.page.used < u32::from(r.page.slots) {
                    if r.page.rows.is_empty() {
                        commands.extend([("Up/Down", "Move", false), ("Enter", "Select", false)])
                    } else {
                        commands
                            .extend([("Q", "Quick create", false), ("C", "Custom create", false)])
                    }
                }
                commands.push((
                    "A",
                    if r.page.archive { "Active" } else { "Archives" },
                    false,
                ));
                if r.page.more {
                    commands.push(("N", "Next", false))
                }
                if !r.after.is_empty() {
                    commands.push(("F", "First", false))
                }
                commands.push(("R", "Refresh", false));
                commands.push(("Esc", "Realms", false))
            }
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
                commands.push(("Up/Down", "Navigate", false));
            }
            commands.push(("Enter", "Select", false));
            if self.screen == Screen::SignedIn {
                commands.push(("Esc", "Back", false))
            }
        } else {
            commands.push(("Tab", "Next", false));
            if w >= 53 {
                commands.push(("Shift+Tab", "Previous", false))
            }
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
        commands
    }
    fn commands(&self, t: &Theme, w: usize, busy: bool) -> Vec<Line<'static>> {
        let commands = self.hints(w, busy);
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
            [("Log in", "L"), ("Create account", "C"), ("Quit", "Q")]
        };
        for (i, (label, key)) in items.into_iter().enumerate() {
            if cfg!(target_arch = "wasm32") && key == "Q" {
                continue;
            }
            if room >= 12 {
                lines.push(Line::default())
            }
            let keys = if key.is_empty() {
                String::new()
            } else {
                format!("[{key}]")
            };
            let marker = if self.field == i { ">" } else { " " };
            let key_width = if self.account { 6 } else { 4 };
            let rest = w - key_width - 2;
            let mut row = Line::from(vec![
                Span::raw(format!("{marker} ")),
                Span::styled(format!("{keys:key_width$}"), t.title),
                Span::styled(
                    format!("{label:rest$}"),
                    if self.account && i == 2 {
                        t.danger
                    } else {
                        t.ink
                    },
                ),
            ]);
            if self.field == i {
                for part in &mut row.spans {
                    part.style = t.selected;
                }
            }
            lines.push(row)
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn draw(&self, term: &mut DefaultTerminal, title: &str, busy: bool) -> Result<()> {
        term.draw(|frame| self.render(frame, title, busy))?;
        Ok(())
    }
    pub(super) fn render(&self, frame: &mut ratatui::Frame<'_>, title: &str, busy: bool) {
        let t = Theme::detect();
        let area = frame.area();
        #[cfg(target_arch = "wasm32")]
        self.body.set(Rect::default());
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
        let head = Paragraph::new(self.header(title, full, &t)).wrap(Wrap { trim: false });
        let top = head.line_count(width) as u16;
        let mut foot = vec![];
        if busy || !self.status.is_empty() {
            foot.push(Line::styled(
                if busy && self.roster.is_some() {
                    "Waiting for realm..."
                } else if busy {
                    "Connecting..."
                } else {
                    self.status
                },
                if busy {
                    t.muted
                } else {
                    t.feedback(self.status)
                },
            ))
        }
        foot.push(t.divider(full));
        foot.extend(self.commands(&t, full, busy));
        let foot = Paragraph::new(foot).wrap(Wrap { trim: false });
        let bottom =
            area.height
                .saturating_sub((foot.line_count(width) as u16).max(if area.height >= 24 {
                    3
                } else {
                    2
                }));
        let room = usize::from(bottom.saturating_sub(top + 1));
        frame.render_widget(
            Block::default().style(t.strip),
            Rect::new(0, 0, area.width, top),
        );
        frame.render_widget(head, Rect::new(inset, 0, width, top));

        frame.render_widget(foot, Rect::new(inset, bottom, width, area.height - bottom));
        if self.screen == Screen::Menu && title == "Termyra" && area.width >= 46 && bottom >= 19 {
            let y = 2 + area.height.saturating_sub(24) / 2;
            let art = [
                (r" _____", 0xb0ffefu32),
                (r"|_   _|", 0x97ffebu32),
                (r"  | | ___ _ __ _ __ ___  _   _ _ __ __ _", 0x7cf5e8u32),
                (r"  | |/ _ \ '__| '_ ` _ \| | | | '__/ _` |", 0x6be9e6u32),
                (r"  | |  __/ |  | | | | | | |_| | | | (_| |", 0x56d7e5u32),
                (r"  \_/\___|_|  |_| |_| |_|\__, |_|  \__,_|", 0x48badau32),
                (r"                          __/ |", 0x459cceu32),
                (r"                         |___/", 0x428abeu32),
            ];
            for (n, (line, rgb)) in art.into_iter().enumerate() {
                let color = if matches!(t.title, Color::Rgb(107, 233, 230)) {
                    Color::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
                } else {
                    t.title
                };
                frame.render_widget(
                    Line::styled(line, color),
                    Rect::new(area.width / 2 - 21, y + n as u16, 42, 1),
                );
            }
            let x = area.width / 2 - 17;
            frame.render_widget(t.divider(34), Rect::new(x, y + 9, 34, 1));
            let menu = Rect::new(x, y + 10, 34, 6);
            let mut rows = Vec::new();
            self.menu(&t, 34, 12, &mut rows);
            frame.render_widget(Paragraph::new(rows), menu);
            frame.render_widget(
                Line::styled("Enter", t.selected.fg(t.title)),
                Rect::new(x + 28, y + 11 + self.field as u16 * 2, 5, 1),
            );
            #[cfg(target_arch = "wasm32")]
            self.body.set(menu);
            return;
        }
        if let Some(roster) = &self.roster
            && let super::roster::Mode::Play(play) = &roster.mode
            && let Some(row) = roster.page.rows.get(roster.selected)
        {
            let area = Rect::new(inset, top, width, bottom.saturating_sub(top));
            play.social.targets.borrow_mut().clear();
            let full = area.width >= 76
                && area.height >= 20
                && matches!(
                    play.mode,
                    super::play::ScreenMode::Main | super::play::ScreenMode::Rest
                )
                && matches!(play.scene.state, protocol::play::PlayState::Tavern(_));
            if full && let protocol::play::PlayState::Tavern(h) = &play.scene.state {
                play.lobby(frame, area, &t, row, h, &roster.scroll);
            } else {
                play.draw_game(frame, area, &t, row, &roster.scroll);
            }
            play.overlay(frame, area, &t, full);
            return;
        }
        use super::{creation::Step, roster::Mode};
        let auth = !menu && !directory && self.roster.is_none() && area.width >= 54 && room >= 17;
        let panes = if full >= 76 && room >= 16 {
            match self.roster.as_ref().map(|r| &r.mode) {
                None if directory => Some(("SELECT REALM", "RULESET")),
                Some(Mode::List)
                    if self
                        .roster
                        .as_ref()
                        .is_some_and(|r| !r.page.rows.is_empty()) =>
                {
                    Some(("ROSTER", "CHARACTER"))
                }
                Some(Mode::Create(e)) => match &e.step {
                    Step::Options(protocol::creation::Category::Class, ..) => {
                        Some(("CLASS", "CLASS PROFILE"))
                    }
                    Step::Options(protocol::creation::Category::Purchase, ..)
                    | Step::Slot(protocol::creation::Category::Purchase) => {
                        Some(("POINT BUY", "PREVIEW"))
                    }
                    Step::Options(..) => Some(("OPTIONS", "PREVIEW")),
                    Step::Customize | Step::Slot(_) => Some(("CUSTOMIZE", "BUILD")),
                    _ => None,
                },
                _ => None,
            }
        } else {
            None
        };
        let room = room.saturating_sub(if panes.is_some() { 3 } else { 0 });
        let full = if panes.is_some() { full - 4 } else { full };
        let w = full.min(if directory || self.roster.is_some() {
            110
        } else if auth {
            42
        } else if menu {
            40
        } else {
            56
        });
        let mut lines = vec![];
        let mut cursor = None;
        if let Some(roster) = &self.roster {
            if let super::roster::Mode::Create(editor) = &roster.mode {
                cursor = editor.render(
                    &t,
                    w,
                    room,
                    &mut lines,
                    self.inside
                        .and_then(|i| self.list.as_ref()?.get(i))
                        .is_some_and(|entry| entry.ruleset.permanent_death()),
                )
            } else {
                roster.render(&t, w, room, &mut lines)
            }
        } else {
            let heading = if directory {
                "Choose a realm"
            } else if self.account {
                "Account"
            } else {
                self.screen.name()
            };
            if auth {
                lines.push(Line::default())
            } else {
                lines.push(Line::styled(heading, t.title).bold());
            }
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
        if panes.is_some() && !lines.is_empty() {
            frame.render_widget(
                std::mem::take(&mut lines[0]),
                Rect::new(inset, top + 1, width, 1),
            );
        }
        let body = Paragraph::new(lines).wrap(Wrap { trim: false });
        let height = body.line_count(w as u16);
        if height > room {
            frame.render_widget(ratatui::widgets::Clear, area);
            frame.render_widget(
                Paragraph::new("More room needed. Enlarge terminal to continue.")
                    .wrap(Wrap { trim: false }),
                area,
            );
            return;
        }
        let gap = (room - height) / 2;
        let x = (area.width - w as u16) / 2;
        let mut frames = None;
        let y = if let Some((master, detail)) = panes {
            let viewport = Rect::new(x - 2, top + 2, w as u16 + 4, bottom - top - 2);
            let col = if directory {
                (w * 60 / 100).min(48) + 1
            } else {
                (w * 55 / 100).min(w - 31)
            };
            let [left, right] = ratatui::layout::Layout::horizontal([
                ratatui::layout::Constraint::Length(col as u16 + 3),
                ratatui::layout::Constraint::Fill(1),
            ])
            .spacing(1)
            .areas(viewport);
            frames = Some((left, right, master, detail));
            panel(frame, left, &t, master, true);
            panel(frame, right, &t, detail, false);
            top + 3
        } else if auth {
            let outer = Rect::new(
                x - 3,
                top + (bottom - top - height as u16 - 2) / 2,
                w as u16 + 6,
                height as u16 + 2,
            );
            panel(frame, outer, &t, &self.screen.name().to_uppercase(), true);
            outer.y + 1
        } else {
            top + 1
                + if directory || self.roster.is_some() {
                    gap.min(2)
                } else {
                    gap
                } as u16
        };
        frame.render_widget(body, Rect::new(x, y, w as u16, height as u16));
        if let Some((left, right, master, detail)) = frames {
            frame.render_widget(outline(&t, master, true), left);
            frame.render_widget(outline(&t, detail, false), right);
            let gap = Rect::new(left.right(), left.y, 1, left.height);
            frame.render_widget(ratatui::widgets::Clear, gap);
            frame.render_widget(Block::default().style(t.base), gap);
        }
        #[cfg(target_arch = "wasm32")]
        self.body.set(Rect::new(x, y, w as u16, height as u16));
        if !busy && let Some((cx, cy)) = cursor {
            frame.set_cursor_position((x + cx as u16, y + cy as u16))
        }
    }
}
