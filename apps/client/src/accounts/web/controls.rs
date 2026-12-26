//! Accessible input regions attached to cells in the shared layout.
use super::*;
use creation::Step;
use play::ScreenMode;
use protocol::play::PlayState;
use roster::Mode;
use unicode_width::UnicodeWidthStr;

pub(super) enum Target {
    Key(String),
    Setting(usize),
    Row(usize),
    Journey(usize),
    Service(usize),
    Input(usize),
}
#[derive(serde::Serialize)]
pub(super) struct Control {
    label: String,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    pub(super) selected: bool,
    selectable: bool,
    kind: &'static str,
    autocomplete: &'static str,
    value: String,
    #[serde(skip_serializing_if = "str::is_empty")]
    shortcuts: &'static str,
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
            height: 1,
            selected,
            selectable: matches!(
                target,
                Target::Setting(_) | Target::Row(_) | Target::Journey(_) | Target::Service(_)
            ),
            target,
            kind: "button",
            autocomplete: "off",
            value: String::new(),
            shortcuts: "",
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
    pub(super) fn browsing_options(&self) -> bool {
        matches!(self.roster.as_ref().map(|r| &r.mode),
            Some(Mode::Create(editor)) if matches!(editor.step, Step::Options(..)))
    }
    pub(super) fn replace(&mut self, i: usize, value: String, focus: bool) -> bool {
        if self.roster.as_ref().is_some_and(|r| r.live.is_some()) {
            return false;
        }
        if let Some(p) = self.play_mut()
            && let Some(panel) = &mut p.social.panel
        {
            if i != 102
                || panel.confirm
                || (!panel.login && panel.edit.is_none())
                || !panel.accepts(&value)
                || value.chars().any(char::is_control)
            {
                return false;
            }
            panel.value = value;
            return true;
        }
        if (i == 100 || i == 101)
            && let Some(p) = self.play_mut()
        {
            if value.len() > 320 || value.chars().any(char::is_control) {
                return false;
            }
            if i == 101 {
                if !(p.exploring() || p.typing()) || p.social.focus != social::Focus::Game {
                    return false;
                }
                if p.prompt.line() != value {
                    p.prompt.replace(value)
                }
                return true;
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
            if !self.range().contains(&i) || value.len() > 1024 {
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
            Some(r) if r.live.as_ref().is_some_and(|l| !l.possessions()) => {
                if let Some(l) = &mut r.live {
                    if l.tab == 8
                        && let Some(party) = &mut l.party
                    {
                        if i < party.ui.rows().count() && party.ui.confirm.is_none() {
                            party.ui.selected = i;
                            party.ui.scroll.set(0);
                        }
                    } else {
                        l.select(i)
                    }
                }
            }
            Some(r) => match &mut r.mode {
                Mode::Create(e) => {
                    if e.focus != i {
                        e.focus = i;
                        e.scroll.set(0);
                    }
                }
                Mode::List => r.selected = i,
                Mode::Play(p) if p.company.is_some() && p.pack.is_none() => {
                    if let Some(ui) = &mut p.company
                        && ui.confirm.is_none()
                        && i < ui.rows().count()
                    {
                        ui.selected = i;
                        ui.scroll.set(0)
                    }
                }
                Mode::Play(p) if p.pack.is_some() => {
                    use play::pack::Dialog;
                    if let Some(ui) = &mut p.pack {
                        match ui.dialog {
                            Some(Dialog::Actions) if i < ui.actions().len() => ui.choice = i,
                            Some(Dialog::Choose) if i < ui.matches.len() => ui.choice = i,
                            None if i < ui.list().len() => ui.rows[ui.tab] = i,
                            _ => {}
                        }
                    }
                }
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
        if let Some(Mode::Play(play)) = self.roster.as_ref().map(|r| &r.mode)
            && let Some(p) = &play.social.panel
        {
            if !p.confirm && (p.login || p.edit.is_some()) {
                let mut control = Control::button(
                    if p.login {
                        "Administrator credential"
                    } else {
                        "Arguments"
                    },
                    1,
                    lines
                        .iter()
                        .position(|l| l.contains("Input"))
                        .unwrap_or_default(),
                    width.saturating_sub(2),
                    Target::Input(102),
                    true,
                );
                control.kind = if p.login { "password" } else { "text" };
                control.autocomplete = "off";
                control.value = p.value.clone();
                out.push(control);
            }
            return;
        }
        if let Some(draft) = self.preferences.draft {
            for (i, (name, value, _)) in draft.rows().iter().enumerate() {
                if let Some((y, line)) = lines
                    .iter()
                    .enumerate()
                    .find(|(_, line)| line.contains(name) && line.contains('<'))
                {
                    let x = line.split_once(name).map_or(0, |(p, _)| p.width());
                    out.push(Control::button(
                        &format!("{name} {value}"),
                        x,
                        y,
                        line.width().saturating_sub(x + 1),
                        Target::Setting(i),
                        i == self.preferences.row,
                    ))
                }
            }
            for (token, label, key) in [
                ("[R]", "Restore defaults", "r"),
                ("[Enter]", "Apply", "Enter"),
                ("[Esc]", "Cancel", "Escape"),
            ] {
                if let Some((y, x)) = lines
                    .iter()
                    .enumerate()
                    .find_map(|(y, l)| l.split_once(token).map(|(s, _)| (y, s.width())))
                {
                    out.push(Control::button(
                        label,
                        x,
                        y,
                        token.len() + 1 + label.len().min(8),
                        Target::Key(key.into()),
                        false,
                    ))
                }
            }
            return;
        }
        if self.info.is_some() || self.restriction.is_some() {
            if let Some((y, x)) = lines
                .iter()
                .enumerate()
                .find_map(|(y, s)| s.find("[Esc] Close").map(|i| (y, s[..i].width())))
            {
                out.push(Control::button(
                    "Close",
                    x,
                    y,
                    11,
                    Target::Key("Escape".into()),
                    true,
                ));
            }
            return;
        }
        if self.screen == Screen::Menu {
            let layout = view::dusk::Layout::new(width as u16, lines.len() as u16);
            for (i, (_, label)) in self.menu_items().into_iter().enumerate() {
                let r = layout.row(i);
                out.push(Control::button(
                    label,
                    r.x.into(),
                    r.y.into(),
                    r.width.into(),
                    Target::Row(i),
                    self.field == i,
                ));
            }
            let r = layout.version();
            out.push(Control::button(
                "Version",
                r.x.into(),
                r.y.into(),
                r.width.into(),
                Target::Key("v".into()),
                false,
            ));
            return;
        }
        let live = self.roster.as_ref().and_then(|r| r.live.as_deref());
        if let Some(r) = &self.roster
            && let Mode::Play(p) = &r.mode
            && (p.scene.story.opening
                || p.announcement.is_some() && p.playback.is_none()
                || live.is_some_and(|l| l.can_advance() || !l.summary.is_empty()))
        {
            for (token, key, label) in [
                ("[Enter]", "Enter", "Continue"),
                ("[Space]", "Space", "Faster"),
                ("[X]", "x", "Skip"),
                ("[Esc]", "Escape", "Back"),
                ("[R]", "r", "Defaults"),
                ("[ ]", "]", "Next option"),
                ("[Q/E]", "e", "Next member"),
                ("[Up/Down]", "ArrowDown", "Next level"),
            ] {
                if let Some((y, x)) =
                    lines.iter().enumerate().rev().find_map(|(y, line)| {
                        line.split_once(token).map(|(left, _)| (y, left.width()))
                    })
                {
                    out.push(Control::button(
                        label,
                        x,
                        y,
                        token.len(),
                        Target::Key(key.into()),
                        false,
                    ))
                }
            }
            return;
        }
        if let Some(r) = &self.roster
            && live.is_none()
            && let Mode::Play(p) = &r.mode
        {
            if p.playback.is_some() && p.combat().is_none() && p.social.focus == social::Focus::Game
            {
                for (token, key, label) in [
                    ("[Space]", "Space", "Speed up"),
                    ("[X]", "x", "Skip"),
                    ("[P]", "p", "Settings"),
                ] {
                    if let Some((y, x)) = lines.iter().enumerate().rev().find_map(|(y, line)| {
                        line.split_once(token).map(|(left, _)| (y, left.width()))
                    }) {
                        out.push(Control::button(
                            label,
                            x,
                            y,
                            token.len(),
                            Target::Key(key.into()),
                            false,
                        ))
                    }
                }
                return;
            }
            if p.pack.is_none() || !p.social.targets.borrow().is_empty() {
                p.controls(lines, out);
                if p.typing() {
                    return;
                }
            }
            if p.combat().is_some()
                && p.mode == ScreenMode::Main
                && p.social.focus == social::Focus::Game
            {
                return;
            }
        } else {
            self.body_controls(lines, out);
        }
        if live.is_some_and(|l| !l.popup)
            && !self.tabs.borrow().is_empty()
            && let Some((y, line)) = lines
                .iter()
                .enumerate()
                .find(|(_, s)| s.contains("[Q] [E]"))
            && let Some((prefix, _)) = line.split_once("[Q] [E]")
        {
            for (offset, key, label) in [(0, "q", "Previous member"), (4, "e", "Next member")] {
                out.push(Control::button(
                    label,
                    prefix.width() + offset,
                    y,
                    3,
                    Target::Key(key.into()),
                    false,
                ));
            }
        }
        for (area, i, label) in self.tabs.borrow().iter() {
            out.push(Control::button(
                label,
                area.x.into(),
                area.y.into(),
                area.width.into(),
                Target::Key(format!("profile:{i}")),
                false,
            ));
        }
        if let Some(r) = &self.roster {
            for (area, index, label) in self.regions.borrow().iter() {
                let i = *index;
                let focus = if let Mode::Create(e) = &r.mode {
                    if matches!(e.step, Step::Identity) && i < 2 {
                        let mut c = Control::button(
                            ["Name", "Pronouns"][i],
                            usize::from(area.x) + 12,
                            area.y.into(),
                            usize::from(area.width).saturating_sub(13),
                            Target::Input(i),
                            e.focus == i,
                        );
                        c.kind = "text";
                        c.value = e.fields[i].clone();
                        out.push(c);
                        continue;
                    }
                    e.focus
                } else {
                    if let Mode::Play(p) = &r.mode
                        && live.is_none_or(|l| l.possessions())
                        && let Some(pack) = &p.pack
                    {
                        if pack.dialog.is_some() {
                            pack.choice
                        } else {
                            pack.rows[pack.tab]
                        }
                    } else {
                        if let Mode::Play(p) = &r.mode
                            && live.is_none()
                            && let Some(ui) = &p.company
                        {
                            ui.selected
                        } else {
                            live.map_or(r.selected, |l| {
                                if l.tab == 8 {
                                    l.party.as_ref().map_or(0, |p| p.ui.selected)
                                } else {
                                    l.selected()
                                }
                            })
                        }
                    }
                };
                out.push(Control::button(
                    label,
                    area.x.into(),
                    area.y.into(),
                    area.width.into(),
                    Target::Row(i),
                    focus == i,
                ));
            }
        }
        if self.directory_open() {
            for (area, index, label) in self.regions.borrow().iter() {
                out.push(Control::button(
                    label,
                    area.x.into(),
                    area.y.into(),
                    area.width.into(),
                    Target::Row(*index),
                    self.field == *index,
                ));
            }
        }
        let mut end =
            lines
                .len()
                .saturating_sub(if lines.len() > 15 && live.is_some_and(|l| l.popup) {
                    2
                } else {
                    0
                });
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
                let k = if shortcut == "/" {
                    "chat-overlay"
                } else if shortcut == "Left/Right" {
                    "ArrowRight"
                } else {
                    shortcut.split('/').next().unwrap_or(shortcut)
                };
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
        if self.account {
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
            let mut j = self.range().start;
            for (i, line) in body.iter().enumerate().skip(1) {
                if self.range().contains(&j) {
                    let prefix = if w < 43 { 3 } else { 21 };
                    if line.as_bytes().get(prefix - 1) != Some(&b'[') {
                        continue;
                    }
                    let (label, kind, autocomplete) = match (self.screen, j) {
                        (Screen::Register, 3) => ("Invitation", "password", "one-time-code"),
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
            if key.starts_with("story:") {
                button.height = r.height.into();
            }
            if key == "command" {
                button.kind = "text";
                button.target = Target::Input(101);
                button.selected = true;
                button.value = self.prompt.line().into();
                if self.exploring() {
                    button.shortcuts = "~[]";
                }
            }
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
        if self.reading_story()
            || (self.reading.people && self.mode == ScreenMode::Main)
            || self.company.is_some()
            || self.pack.is_some()
            || self.combat().is_some()
            || self.social.focus != social::Focus::Game
        {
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
                    ScreenMode::Board if i < home.board.journeys.len() => (
                        lines[y]
                            .chars()
                            .skip(t.area.x.into())
                            .take(t.area.width.into())
                            .collect::<String>()
                            .trim_start_matches([' ', '>'])
                            .trim()
                            .to_owned(),
                        Target::Journey(i),
                        i == self.journey,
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
            && !self.exploring()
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
