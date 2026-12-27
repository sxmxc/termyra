pub(super) mod art;
use art::Art;
mod company;
pub(super) mod dusk;
mod editor;
mod gameplay;
mod inventory;
mod live;
mod profiles;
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
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod servers;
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
            if let Some(l) = &r.live {
                if l.tab == 8 {
                    if l.party.as_ref().is_some_and(|p| p.ui.busy()) {
                        return vec![("Enter", "Confirm", false), ("Esc", "Cancel", false)];
                    }
                    return vec![
                        ("Left/Right", "Tab", false),
                        ("Up/Down", "Member", false),
                        ("S", "Inspect", false),
                        ("Esc", "Back", false),
                    ];
                }
                if l.possessions() {
                    return vec![
                        ("Left/Right", "Tab", false),
                        ("Enter", "Choose", false),
                        if l.tab == 4 {
                            ("I", "Inventory", false)
                        } else {
                            ("K", "Equipment", false)
                        },
                        ("C", "Compare", false),
                        ("Esc", "Back", false),
                    ];
                }
                if !l.summary.is_empty() {
                    return vec![("Enter", "Continue", false), ("PgUp/Dn", "Scroll", false)];
                }
                if !l.popup && l.can_advance() {
                    if l.automatic() {
                        let mut hints = vec![("Enter", "Apply", false), ("Esc", "Later", false)];
                        if l.data
                            .advancement
                            .as_ref()
                            .is_some_and(|a| a.steps.len() > 1)
                        {
                            hints.insert(0, ("Up/Down", "Level", false));
                        }
                        return hints;
                    }
                    return vec![
                        ("Up/Down", "Level", false),
                        ("[ ]", "Change", false),
                        ("R", "Defaults", false),
                        ("Enter", "Review all", false),
                        ("Esc", "Later", false),
                    ];
                }
                if l.popup && l.can_advance() {
                    return vec![("Enter", "Confirm", false), ("Esc", "Cancel", false)];
                }
                if l.popup {
                    return vec![("Up/Down", "Browse", false), ("Esc", "Back", false)];
                }
                if w < 63 {
                    commands.extend([("Left/Right", "Tab", false), ("Up/Down", "Row", false)]);
                } else {
                    commands.extend([("Left/Right", "Tab", false), ("Up/Down", "Browse", false)])
                }
                if l.tab == 4 && l.party.is_some() {
                    commands.push(("I", "Inventory", false))
                }
                if l.tab == 2 {
                    commands.push(("F", if l.all { "Trained" } else { "All" }, false))
                }
                commands.extend([
                    (
                        "Enter",
                        if l.can_advance() { "Review" } else { "Inspect" },
                        false,
                    ),
                    ("Esc", "Back", false),
                ]);
                return commands;
            }
            if let Mode::Create(editor) = &r.mode {
                editor.hints(&mut commands)
            } else if let Mode::Play(play) = &r.mode {
                // The footer and browser controls are built before the journal
                // body. Use this frame's width including both panel edges.
                play.reading.compact.set(w < 88);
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
        } else if self.screen == Screen::SignedIn {
            commands.push(("P", "Settings", false));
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
                let label = if self.field + 1 < self.range().end {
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
        if !busy && self.profile_tabs().is_some() {
            commands.push(("Left/Right", "Tabs", false))
        }
        commands
    }
    fn commands(&self, t: &Theme, w: usize, busy: bool) -> Vec<Line<'static>> {
        let commands = self.hints(w, busy);
        let gap = if self.roster.as_ref().is_some_and(|r| r.live.is_some()) {
            "  "
        } else {
            "   "
        };
        let mut lines = vec![];
        let mut line = Line::default();
        for (key, label, focus) in commands {
            let key = format!("[{key}]");
            if line.width() + key.len() + label.len() + gap.len() + 1 > w {
                lines.push(line);
                line = Line::default()
            }
            if line.width() > 0 {
                line.push_span(gap)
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
        let items = &[
            ("Return to realms", "Esc"),
            ("Log out", "L"),
            ("Log out everywhere", ""),
            ("Quit game", "Q"),
        ];
        for (i, (label, key)) in items.iter().copied().enumerate() {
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
            let key_width = 6;
            let rest = w - key_width - 2;
            let mut row = Line::from(vec![
                Span::raw(format!("{marker} ")),
                Span::styled(format!("{keys:key_width$}"), t.title),
                Span::styled(
                    format!("{label:rest$}"),
                    if i == 2 { t.danger } else { t.ink },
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
        #[cfg(target_arch = "wasm32")]
        self.illustration.set(None);
        if let Some(draft) = self.preferences.draft {
            return self.draw_settings(frame, draft);
        }
        let theme = Theme::configured(self.preferences.saved);
        if let Some(super::roster::Mode::Play(play)) = self.roster.as_ref().map(|r| &r.mode)
            && let Some(p) = &play.social.panel
        {
            use ratatui::layout::{Constraint::*, Layout};
            let t = &theme;
            let area = frame.area();
            frame.render_widget(ratatui::widgets::Block::default().style(t.base), area);
            let r = modal(frame, area, t, 78, 24);
            let inner = panel(
                frame,
                r,
                t,
                if p.admin {
                    "ADMINISTRATION"
                } else {
                    "MODERATION"
                },
                true,
            );
            let [body, hints] = Layout::vertical([Fill(1), Length(2)]).areas(inner);
            let mut lines = vec![];
            let help = if !p.output.is_empty() {
                lines.extend(p.output.lines().map(|s| Line::styled(s.to_owned(), t.ink)));
                "[PgUp/Dn] Read   [Esc] Back"
            } else if p.login {
                lines.push(Line::styled("Separate administrator credential", t.title));
                lines.push(Line::styled(
                    format!("Input   {}", "*".repeat(p.value.chars().count().min(48))),
                    t.ink,
                ));
                "[Enter] Authenticate    [Esc] Cancel"
            } else if let Some(op) = &p.edit {
                lines.push(Line::styled(op.clone(), t.title));
                lines.push(Line::styled(p.usage(), t.muted));
                lines.push(Line::styled(format!("Input   {}", p.value), t.ink));
                if p.confirm {
                    "[Enter] Confirm   [Esc] Edit"
                } else {
                    "[Enter] Review    [Esc] Cancel"
                }
            } else {
                for (i, s) in p.items().iter().enumerate() {
                    lines.push(t.row(
                        format!("{} {s}", if i == p.index { ">" } else { " " }),
                        i == p.index,
                    ));
                }
                "[Up/Down] Select    [Enter] Open    [Esc] Close"
            };
            gameplay::reading(frame, body, lines, &p.scroll, t);
            frame.render_widget(
                Paragraph::new(help)
                    .wrap(Wrap { trim: true })
                    .style(t.title),
                hints,
            );
            return;
        }
        self.background(frame, title, busy, &theme);
        #[cfg(target_arch = "wasm32")]
        self.illustration.set(theme.illustration.get());
        if let Some(notice) = &self.restriction {
            let r = modal(frame, frame.area(), &theme, 74, 18);
            let inner = panel(frame, r, &theme, "REALM ACCESS · PgUp/Dn · Esc", true);
            gameplay::reading(
                frame,
                inner,
                vec![Line::styled(notice.clone(), theme.ink)],
                &self.restriction_scroll,
                &theme,
            );
            return;
        }
        let Some(message) = &self.info else { return };
        let area = frame.area();
        if area.width < 32 || area.height < 14 {
            return;
        }
        let t = Theme::configured(self.preferences.saved);
        let rect = modal(
            frame,
            area,
            &t,
            64,
            if message.is_empty() && area.width >= 56 {
                14
            } else {
                18
            },
        );
        let inner = panel(frame, rect, &t, "TERMYRA / VERSION", true);
        let software = self.software();
        let realm = self.realm();
        let unavailable = "Unknown";
        let mut lines = vec![];
        let mut row = |label: &str, value: &str| {
            lines.push(Line::from(vec![
                Span::styled(format!("{label:<12}"), t.muted),
                Span::styled(value.to_string(), t.ink),
            ]));
        };
        row("Client", env!("APP_BUILD"));
        row(
            "Server",
            software
                .and_then(|s| s.server.as_deref())
                .unwrap_or(unavailable),
        );
        row(
            "Accounts",
            software.map_or(unavailable, |s| s.accounts.as_str()),
        );
        row("Realm", realm.map_or("Disconnected", |r| &r.name));
        row(
            "Gameplay",
            &format!(
                "{} local / {} realm",
                protocol::play::PLAY_VERSION,
                software
                    .and_then(|s| s.contracts)
                    .map_or_else(|| "?".into(), |c| c.gameplay.to_string())
            ),
        );
        row(
            "Content",
            &software
                .and_then(|s| s.content)
                .map_or_else(|| unavailable.into(), |v| v.to_string()),
        );
        row("Revision", env!("APP_REVISION"));
        row("Target", env!("APP_TARGET"));
        if inner.height >= 12 && message.is_empty() {
            lines.insert(3, t.divider(inner.width.into()));
            lines.insert(7, t.divider(inner.width.into()));
        }
        if !message.is_empty() {
            lines.insert(0, Line::styled(message.clone(), t.warning));
        }
        let [body, footer] = ratatui::layout::Layout::vertical([
            ratatui::layout::Constraint::Fill(1),
            ratatui::layout::Constraint::Length(1),
        ])
        .areas(inner);
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
        frame.render_widget(Line::styled("[Esc] Close", t.title), footer);
    }
    fn draw_settings(&self, frame: &mut ratatui::Frame<'_>, draft: settings::Settings) {
        let t = Theme::configured(draft);
        let area = frame.area();
        frame.render_widget(ratatui::widgets::Block::default().style(t.base), area);
        if area.width < 32 || area.height < 14 {
            frame.render_widget(
                Paragraph::new("Settings · enlarge to 32×14 or Esc to cancel"),
                area,
            );
            return;
        }
        let r = modal(frame, area, &t, 62, 21);
        let inner = panel(frame, r, &t, "SETTINGS", true);
        let rows = draft.rows();
        let selected = self.preferences.row;
        let mut lines = vec![];
        let wide = inner.width >= 51;
        let mut focus_line = 0;
        for (i, (name, value, _)) in rows.iter().enumerate() {
            if inner.height >= 14 && (i == 0 || *name == "Event speed") {
                if i != 0 && inner.height >= 16 {
                    lines.push(Line::default())
                }
                lines.push(Line::styled(
                    if i == 0 { "DISPLAY" } else { "GAMEPLAY" },
                    t.title,
                ))
            }
            if selected == i {
                focus_line = lines.len();
            }
            lines.push(t.row(
                format!(
                    "{name:<width$} <{value}>",
                    width = if wide { 24 } else { 14 }
                ),
                i == selected,
            ))
        }
        if inner.height >= 16 {
            lines.push(t.divider(inner.width.into()))
        }
        lines.push(Line::styled(rows[selected].2, t.ink));
        if !self.preferences.warning.is_empty() {
            lines.push(Line::styled(self.preferences.warning, t.warning))
        }
        let actions = if wide {
            "[Up/Down] Select   [Left/Right] Change
[R] Restore defaults   [Enter] Apply   [Esc] Cancel"
        } else {
            "↑↓ Select  ←→ Change
[R] Defaults
[Enter] Apply  [Esc] Cancel"
        };
        let [body, footer] = ratatui::layout::Layout::vertical([
            ratatui::layout::Constraint::Fill(1),
            ratatui::layout::Constraint::Length(if wide { 2 } else { 3 }),
        ])
        .areas(inner);
        let above = Paragraph::new(lines[..focus_line].to_vec())
            .wrap(Wrap { trim: false })
            .line_count(body.width);
        let offset = (above + 4).saturating_sub(usize::from(body.height));
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((offset as u16, 0)),
            body,
        );
        frame.render_widget(Paragraph::new(actions).style(t.title), footer);
    }
    fn background(&self, frame: &mut ratatui::Frame<'_>, title: &str, busy: bool, t: &Theme) {
        let area = frame.area();
        #[cfg(target_arch = "wasm32")]
        self.body.set(Rect::default());
        #[cfg(target_arch = "wasm32")]
        {
            self.regions.borrow_mut().clear();
            self.tabs.borrow_mut().clear();
            self.body.set(Rect::default());
        }
        frame.render_widget(Block::default().style(t.base), area);
        if area.width < 32 || area.height < 14 {
            frame.render_widget(
                Paragraph::new("Resize to 32x14 or larger").wrap(Wrap { trim: false }),
                area,
            );
            return;
        }
        if let Some(super::roster::Mode::Play(p)) = self.roster.as_ref().map(|r| &r.mode)
            && p.scene.story.opening
        {
            p.social.targets.borrow_mut().clear();
            p.opening(frame, frame.area(), t);
            return;
        }
        if self.screen == Screen::Menu {
            if self.info.is_none() {
                self.dusk(frame, title, busy, t);
            }
            return;
        }
        let inset = u16::from(area.width >= 50) * 2;
        let width = area.width - 2 * inset;
        let full = usize::from(width);
        let menu = self.account;
        let directory = self.directory_open();
        let head = Paragraph::new(self.header(title, full, t)).wrap(Wrap { trim: false });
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
        if !cfg!(target_arch = "wasm32")
            && !self.server.is_empty()
            && self.screen != Screen::SignedIn
        {
            foot.push(Line::styled(format!("Server  {}", self.server), t.title));
        }
        foot.push(t.divider(full));
        let mut commands = self.commands(t, full, busy);
        // The existing minimum footer sometimes leaves the last row empty.
        // Use it without changing the height or wrapping any shortcut.
        if area.height >= 24
            && foot.len() == 1
            && commands.len() == 1
            && commands[0].width() <= full
        {
            commands.push(Line::default());
        }
        if let Some(line) = commands.last_mut() {
            let client = env!("CARGO_PKG_VERSION");
            let version = if self.inside.is_some() {
                let server = self
                    .realm()
                    .and_then(directory::server_version)
                    .unwrap_or("—");
                format!("Client {client} · Server {server}")
            } else {
                format!("v{client}")
            };
            if let Some(gap) = full.checked_sub(line.width() + version.width())
                && gap >= 3
            {
                line.push_span(Span::styled(
                    format!("{}{version}", " ".repeat(gap)),
                    t.muted,
                ));
            }
        }
        foot.extend(commands);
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
        let workspace = Rect::new(inset, top, width, bottom.saturating_sub(top));
        if let Some(live) = self.roster.as_ref().and_then(|r| r.live.as_deref()) {
            self.live(frame, workspace, t, live);
            return;
        }
        if let Some(roster) = &self.roster
            && let super::roster::Mode::Play(play) = &roster.mode
            && let Some(row) = roster.page.rows.get(roster.selected)
        {
            let area = Rect::new(inset, top, width, bottom.saturating_sub(top));
            play.social.targets.borrow_mut().clear();
            if play.announcement.is_some() && play.playback.is_none() {
                play.announcement_panel(frame, area, t);
                return;
            }
            if play.playback.is_some() && (play.company.is_some() || play.pack.is_some()) {
                let r = modal(frame, area, t, 68, 14);
                let body = panel(
                    frame,
                    r,
                    t,
                    if play.company.is_some() {
                        "COMPANY"
                    } else {
                        "INVENTORY"
                    },
                    true,
                );
                let lines = Paragraph::new(play.scene.log.join("\n"))
                    .style(t.ink)
                    .wrap(Wrap { trim: true });
                let scroll = lines
                    .line_count(body.width)
                    .saturating_sub(body.height.into());
                frame.render_widget(lines.scroll((scroll as u16, 0)), body);
                return;
            }
            if let Some(ui) = &play.company {
                return self.company(frame, area, t, play, ui);
            }
            if let Some(ui) = &play.pack {
                return self.inventory(frame, area, t, play, ui, row);
            }
            if let Some(b) = play.combat()
                && play.mode == super::play::ScreenMode::Main
            {
                let a = Rect::new(inset, 1, width, frame.area().height - 1);
                frame.render_widget(ratatui::widgets::Clear, a);
                frame.render_widget(Block::default().style(t.base), a);
                play.draw_battle(frame, a, t, row, b);
                play.overlay(frame, a, t, false);
                if busy || !roster.notice.is_empty() {
                    frame.render_widget(
                        Line::styled(
                            if busy {
                                "Waiting for realm..."
                            } else {
                                roster.notice
                            },
                            t.warning,
                        ),
                        Rect::new(inset, 1, width, 1),
                    )
                }
                return;
            }
            let full = area.width >= 76
                && area.height >= 20
                && matches!(
                    play.mode,
                    super::play::ScreenMode::Main | super::play::ScreenMode::Rest
                )
                && matches!(play.scene.state, protocol::play::PlayState::Tavern(_));
            play.draw_game(frame, area, t, row, &roster.scroll);
            play.overlay(frame, area, t, full);
            return;
        }
        let auth = !menu && !directory && self.roster.is_none() && area.width >= 54 && room >= 17;
        if let Some(r) = &self.roster {
            if let super::roster::Mode::Create(e) = &r.mode {
                let hard = self
                    .inside
                    .and_then(|i| self.list.as_ref()?.get(i))
                    .is_some_and(|entry| entry.ruleset.permanent_death());
                e.draw_editor(self, frame, workspace, t, hard);
            } else {
                r.draw_roster(self, frame, workspace, t);
            }
            return;
        }
        if directory {
            self.directory(frame, workspace, t);
            return;
        }
        let w = full.min(if auth {
            42
        } else if menu {
            40
        } else {
            56
        });
        let mut lines = vec![];
        let mut cursor = None;
        {
            let heading = if self.account {
                "Account"
            } else {
                self.screen.name()
            };
            if auth {
                lines.push(Line::default())
            } else {
                lines.push(Line::styled(heading, t.title).bold());
            }
            if !auth && room >= 11 {
                lines.push(Line::default())
            }
            if menu {
                self.menu(t, w, room, &mut lines)
            } else {
                cursor = self.fields(t, w, &mut lines)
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
        if height > room && self.consent.is_none() {
            frame.render_widget(ratatui::widgets::Clear, area);
            frame.render_widget(
                Paragraph::new("More room needed. Enlarge terminal to continue.")
                    .wrap(Wrap { trim: false }),
                area,
            );
            return;
        }
        let gap = room.saturating_sub(height) / 2;
        let x = (area.width - w as u16) / 2;
        let y = if auth && height + 2 <= usize::from(bottom - top) {
            let outer = Rect::new(
                x - 3,
                top + (bottom - top - height as u16 - 2) / 2,
                w as u16 + 6,
                height as u16 + 2,
            );
            panel(frame, outer, t, &self.screen.name().to_uppercase(), true);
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
        #[cfg(target_arch = "wasm32")]
        self.body.set(Rect::new(x, y, w as u16, height as u16));
        if let Some(save) = self.consent {
            let r = modal(frame, area, t, 54, 13);
            let body = panel(frame, r, t, "REMEMBER THIS ACCOUNT?", true);
            let button = |label, focus| {
                Span::styled(label, if focus { t.selected } else { t.panel.fg(t.ink) })
            };
            let mut lines = vec![
                Line::from("Linux file storage selected.").fg(t.title),
                Line::default(),
                Line::from("Save a sign-in token in a private file under your Linux account?"),
                Line::default(),
                Line::from(
                    "The token is not encrypted. Anyone who reads it may access your account.",
                )
                .fg(t.warning),
                Line::default(),
                Line::from(vec![
                    button(
                        if save {
                            "> Save locally"
                        } else {
                            "  Save locally"
                        },
                        save,
                    ),
                    "  ".into(),
                    button(if save { "  Cancel" } else { "> Cancel" }, !save),
                ]),
                Line::from("[Enter] Choose  [Esc] Back").fg(t.muted),
            ];
            if body.width < 42 {
                lines.retain(|l| !l.spans.is_empty());
            }
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
        } else if !busy && let Some((cx, cy)) = cursor {
            frame.set_cursor_position((x + cx as u16, y + cy as u16))
        }
    }
}

fn modal(f: &mut ratatui::Frame<'_>, area: Rect, t: &Theme, width: u16, height: u16) -> Rect {
    use ratatui::layout::Constraint::Length;
    let r = area.centered(
        Length(width.min(area.width)),
        Length(height.min(area.height)),
    );
    let dim = if t.edge == Color::Reset {
        Style::new().dim()
    } else {
        Style::new().fg(t.edge)
    };
    f.buffer_mut()
        .set_style(area, dim.bg(t.base.bg.unwrap_or(Color::Reset)));
    f.render_widget(ratatui::widgets::Clear, r);
    r
}
fn scrollbar(f: &mut ratatui::Frame<'_>, r: Rect, total: usize, position: usize, t: &Theme) {
    use ratatui::widgets::{Scrollbar, ScrollbarState};
    if total <= usize::from(r.height) || r.is_empty() {
        return;
    }
    let mut bar = Scrollbar::default()
        .begin_symbol(None)
        .end_symbol(None)
        .thumb_style(t.title);
    if t.rule == "-" {
        bar = bar.thumb_symbol("#").track_symbol(Some("|"))
    }
    f.render_stateful_widget(
        bar,
        r,
        &mut ScrollbarState::new(total - usize::from(r.height) + 1).position(position),
    );
}

fn expedition_xp(earned: u32, completion: u32, bonus: u32) -> String {
    let mut summary = format!("Field {earned} XP");
    if completion > 0 {
        summary.push_str(&format!(" · Completion {completion} XP"));
    }
    if bonus > 0 {
        summary.push_str(&format!(" · Bonus {bonus} XP"));
    }
    summary
}

fn supplies(count: u16) -> String {
    format!("{count} {}", if count == 1 { "supply" } else { "supplies" })
}
