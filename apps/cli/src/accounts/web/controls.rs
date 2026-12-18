//! Accessible input regions attached to cells in the shared layout.
use super::*;
use creation::Step;
use play::ScreenMode;
use protocol::play::PlayState;
use roster::Mode;
use unicode_width::UnicodeWidthStr;

pub(super) enum Target {
    Key(String),
    Row(usize),
    Contract(usize),
    Service(usize),
    Input(usize),
}
#[derive(serde::Serialize)]
pub(super) struct Control {
    label: String,
    x: usize,
    y: usize,
    width: usize,
    pub(super) selected: bool,
    selectable: bool,
    kind: &'static str,
    autocomplete: &'static str,
    value: String,
    #[serde(skip)]
    pub target: Target,
}
impl Control {
    pub(super) fn button(
        label: &str,
        x: usize,
        y: usize,
        width: usize,
        target: Target,
        selected: bool,
    ) -> Self {
        Self {
            label: label.into(),
            x,
            y,
            width,
            selected,
            selectable: matches!(
                target,
                Target::Row(_) | Target::Contract(_) | Target::Service(_)
            ),
            target,
            kind: "button",
            autocomplete: "off",
            value: String::new(),
        }
    }
}
pub(super) fn key(k: &str) -> Option<KeyCode> {
    use KeyCode::*;
    Some(match k {
        "Enter" => Enter,
        "Escape" | "Esc" => Esc,
        "Space" => Char(' '),
        "ArrowUp" | "Up" => Up,
        "ArrowDown" | "Down" => Down,
        "ArrowLeft" => Left,
        "ArrowRight" => Right,
        "Home" => Home,
        "End" => End,
        "PageDown" => PageDown,
        "PageUp" => PageUp,
        "Delete" => Delete,
        "Backspace" => Backspace,
        "Tab" => Tab,
        "Shift+Tab" => BackTab,
        s if s.len() == 1 => Char(s.chars().next()?),
        _ => return None,
    })
}
impl Form {
    pub(super) fn replace(&mut self, i: usize, value: String, focus: bool) -> bool {
        if i == 100
            && let Some(p) = self.play_mut()
        {
            if value.len() > 320 || value.chars().any(char::is_control) {
                return false;
            }
            let draft = p.social.draft();
            if draft.lines()[0] != value {
                *draft = ratatui_textarea::TextArea::from([value]);
                draft.move_cursor(ratatui_textarea::CursorMove::End);
            }
            return true;
        }
        if value.chars().any(char::is_control) {
            return false;
        }
        if let Some(roster::Roster {
            mode: Mode::Create(e),
            ..
        }) = &mut self.roster
        {
            if !matches!(e.step, Step::Identity)
                || i >= 2
                || !value.is_ascii()
                || value.len() > [24, 48][i]
            {
                return false;
            }
            if focus || e.focus == i {
                e.focus = i;
                e.cursor = value.len()
            }
            e.fields[i] = value;
        } else {
            if !self.screen.range().contains(&i) || value.len() > 1024 {
                return false;
            }
            if focus || self.field == i {
                self.field = i;
                self.cursor = value.len()
            }
            self.values[i] = value;
        }
        true
    }
    pub(super) fn select_row(&mut self, i: usize) {
        match &mut self.roster {
            Some(r) => match &mut r.mode {
                Mode::Create(e) => e.focus = i,
                Mode::List => r.selected = i,
                _ => {}
            },
            None => {
                if self.directory_open() {
                    self.selected = i
                }
                self.field = i;
            }
        }
    }
    pub(super) fn controls(&self, lines: &[String], out: &mut Vec<Control>, width: usize) {
        if let Some(r) = &self.roster
            && let Mode::Play(p) = &r.mode
        {
            p.controls(lines, out);
        } else {
            self.body_controls(lines, out);
        }
        let mut end = lines.len();
        for (shortcut, label, _) in self
            .hints(width.saturating_sub(if width >= 50 { 4 } else { 0 }), false)
            .into_iter()
            .rev()
        {
            let token = format!("[{shortcut}] {label}");
            let Some((y, line)) = lines[..end]
                .iter()
                .enumerate()
                .rev()
                .find(|(_, s)| s.contains(&token))
            else {
                continue;
            };
            end = y + 1;
            let x = line
                .split_once(&token)
                .map_or(0, |(prefix, _)| prefix.width());
            if shortcut == "Up/Down" {
                out.push(Control::button(
                    "Previous",
                    x,
                    y,
                    4,
                    Target::Key("Up".into()),
                    false,
                ));
                out.push(Control::button(
                    "Next",
                    x + 4,
                    y,
                    token.width() - 4,
                    Target::Key("Down".into()),
                    false,
                ));
            } else {
                let k = shortcut.split('/').next().unwrap_or(shortcut);
                out.push(Control::button(
                    label,
                    x,
                    y,
                    token.width(),
                    Target::Key(k.into()),
                    false,
                ));
            }
        }
        if let Some((y, line)) = lines
            .iter()
            .enumerate()
            .find(|(_, s)| s.contains("PgUp/Dn  "))
        {
            let x = line.find("PgUp/Dn").unwrap_or_default();
            out.push(Control::button(
                "Scroll up",
                x,
                y,
                4,
                Target::Key("PageUp".into()),
                false,
            ));
            out.push(Control::button(
                "Scroll down",
                x + 4,
                y,
                7,
                Target::Key("PageDown".into()),
                false,
            ));
        }
        out.sort_by_key(|b| (b.y, b.x));
    }
    fn body_controls(&self, lines: &[String], out: &mut Vec<Control>) {
        let rect = self.body.get();
        let (x, y, w, h) = (
            rect.x as usize,
            rect.y as usize,
            rect.width as usize,
            rect.height as usize,
        );
        if h == 0 {
            return;
        }
        let body: Vec<_> = lines[y..y + h]
            .iter()
            .map(|s| s.chars().skip(x).take(w).collect::<String>())
            .collect();
        let row = |i: usize| body[i].trim_start_matches('>').trim();
        if let Some(r) = &self.roster {
            let (focus, col, identity) = match &r.mode {
                Mode::Create(e) if !matches!(e.step, Step::Review(_)) => (
                    e.focus,
                    if w >= 66 {
                        (w * 55 / 100).min(w - 31)
                    } else {
                        w
                    },
                    Some(e),
                ),
                Mode::List if r.page.rows.is_empty() => {
                    for (j, label) in ["[Q] Quick create", "[C] Custom create", "[A] Archives"]
                        .into_iter()
                        .enumerate()
                    {
                        if let Some(i) = (0..h).find(|&i| row(i) == label) {
                            out.push(Control::button(
                                &label[4..],
                                x,
                                y + i,
                                w,
                                Target::Row(j),
                                r.selected == j,
                            ))
                        }
                    }
                    return;
                }
                Mode::List => (
                    r.selected,
                    if w >= 66 {
                        (w * 55 / 100).min(w - 31)
                    } else {
                        w
                    },
                    None,
                ),
                _ => return,
            };
            let Some(mark) = body.iter().position(|s| s.starts_with('>')) else {
                return;
            };
            for (i, line) in body.iter().enumerate().skip(2) {
                if !line.starts_with("  ") && !line.starts_with("> ") {
                    break;
                }
                let Some(j) = (i + focus).checked_sub(mark) else {
                    continue;
                };
                let text = line.chars().take(col).collect::<String>();
                let label = text.trim_start_matches('>').trim();
                if label.is_empty() {
                    break;
                }
                if let Some(e) = identity
                    && matches!(e.step, Step::Identity)
                    && j < 2
                {
                    let mut c = Control::button(
                        ["Name", "Pronouns"][j],
                        x + 12,
                        y + i,
                        col - 13,
                        Target::Input(j),
                        focus == j,
                    );
                    c.kind = "text";
                    c.value = e.fields[j].clone();
                    out.push(c);
                } else {
                    let label = if identity.is_none() {
                        let Some(v) = r.page.rows.get(j) else { break };
                        &v.name
                    } else {
                        label
                    };
                    out.push(Control::button(
                        label,
                        x,
                        y + i,
                        col,
                        Target::Row(j),
                        focus == j,
                    ));
                }
            }
        } else if self.directory_open() {
            let Some(entries) = &self.list else { return };
            let Some(mark) = body.iter().position(|s| s.starts_with('>')) else {
                return;
            };
            let Some(start) = body
                .iter()
                .position(|s| s.trim_start().starts_with("REALM "))
            else {
                return;
            };
            let col = if w >= 70 { (w * 60 / 100).min(48) } else { w };
            let rows: Vec<_> = (start + 1..h)
                .filter(|&i| {
                    body[i].chars().take(col).any(|c| !c.is_whitespace())
                        && body[i].starts_with(['>', ' '])
                })
                .collect();
            let Some(offset) = rows.iter().position(|&i| i == mark) else {
                return;
            };
            for (n, &i) in rows.iter().enumerate() {
                let Some(j) = (self.selected + n).checked_sub(offset) else {
                    continue;
                };
                let Some(entry) = entries.get(j) else { break };
                let state = if entry.available {
                    "Available"
                } else {
                    "Offline"
                };
                out.push(Control::button(
                    &format!("{} · {state}", entry.name),
                    x,
                    y + i,
                    col,
                    Target::Row(j),
                    self.field == j,
                ));
            }
        } else if self.screen == Screen::Menu || self.account {
            let mut n = 0;
            for i in 1..h {
                if row(i).is_empty() {
                    continue;
                }
                let s = row(i).split_once(']').map_or(row(i), |(_, v)| {
                    v.trim().trim_end_matches("Enter").trim_end()
                });
                out.push(Control::button(
                    s,
                    x,
                    y + i,
                    w,
                    Target::Row(n),
                    self.field == n,
                ));
                n += 1;
            }
        } else {
            let mut j = self.screen.range().start;
            for (i, line) in body.iter().enumerate().skip(1) {
                if self.screen.range().contains(&j) {
                    let prefix = if w < 43 { 3 } else { 21 };
                    if line.as_bytes().get(prefix - 1) != Some(&b'[') {
                        continue;
                    }
                    let (label, kind, autocomplete) = match (self.screen, j) {
                        (_, 0) => ("Username", "text", "username"),
                        (Screen::Login, 1) => ("Username or email", "text", "username"),
                        (_, 1) => ("Email", "email", "email"),
                        (Screen::Reset, 2) => ("New password", "password", "new-password"),
                        (Screen::Register, 2) => ("Password", "password", "new-password"),
                        (_, 2) => ("Password", "password", "current-password"),
                        _ => ("Email code", "password", "one-time-code"),
                    };
                    let mut c = Control::button(
                        label,
                        x + prefix,
                        y + i,
                        w - prefix - 1,
                        Target::Input(j),
                        self.field == j,
                    );
                    c.kind = kind;
                    c.autocomplete = autocomplete;
                    c.value = self.values[j].clone();
                    out.push(c);
                    j += 1;
                } else if line.starts_with("  ") || line.starts_with("> ") {
                    let text = row(i).trim_matches(['[', ']']).trim();
                    if text.is_empty() {
                        continue;
                    }
                    let mut c = Control::button(text, x, y + i, w, Target::Row(j), self.field == j);
                    if self.screen == Screen::Login && j == 3 {
                        c.label = "Remember me".into();
                        c.kind = "checkbox";
                        c.value = self.remember.to_string();
                    }
                    out.push(c);
                    j += 1;
                }
            }
        }
    }
}
impl play::Play {
    fn controls(&self, lines: &[String], out: &mut Vec<Control>) {
        for (r, label, key) in self.social.targets.borrow().iter() {
            let mut button = Control::button(
                label,
                r.x.into(),
                r.y.into(),
                r.width.into(),
                Target::Key(key.clone()),
                false,
            );
            if key == "input" {
                button.kind = "text";
                button.target = Target::Input(100);
                button.selected = true;
                button.value = self
                    .social
                    .history()
                    .map(|h| h.draft.lines()[0].clone())
                    .unwrap_or_default();
            }
            out.push(button);
        }
        if self.social.focus != social::Focus::Game {
            return;
        }
        let t = self.targets.get();
        if let PlayState::Tavern(home) = &self.scene.state
            && t.step > 0
        {
            for n in (0..t.area.height).step_by(t.step as usize) {
                let i = (t.offset + usize::from(n)) / usize::from(t.step);
                let y = usize::from(t.area.y + n);
                let (label, target, selected) = match self.mode {
                    ScreenMode::Main => {
                        let Some(s) = home.services.get(i) else { break };
                        let (_, name, _) = play::service_info(*s);
                        (name.to_string(), Target::Service(i), i == self.service)
                    }
                    ScreenMode::Board if i < home.board.contracts.len() => (
                        lines[y]
                            .chars()
                            .skip(t.area.x.into())
                            .take(t.area.width.into())
                            .collect::<String>()
                            .trim_start_matches([' ', '>'])
                            .trim()
                            .to_owned(),
                        Target::Contract(i),
                        i == self.contract,
                    ),
                    _ => break,
                };
                out.push(Control::button(
                    &label,
                    t.area.x.into(),
                    y,
                    t.area.width.into(),
                    target,
                    selected,
                ));
            }
        }
        if self.mode == ScreenMode::Main
            && let PlayState::Expedition { choices, .. } = &self.scene.state
        {
            for (i, c) in choices.iter().enumerate() {
                let key = (i + 1).to_string();
                let token = format!("[{key}] ");
                for (y, line) in lines.iter().enumerate() {
                    if let Some((left, _)) = line.split_once(&token) {
                        out.push(Control::button(
                            &format!("{token}{}", c.label),
                            left.width(),
                            y,
                            c.label.width() + 4,
                            Target::Key(key),
                            false,
                        ));
                        break;
                    }
                }
            }
        }
    }
}
