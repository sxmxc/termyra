use super::super::creation::{ATTRS, EDITS, Editor, Step, label};
use super::sheet::{Pane, fit};
use super::*;
use protocol::creation::{Category::*, Context};

impl Editor {
    pub(super) fn hints(&self, out: &mut Vec<(&'static str, &'static str, bool)>) {
        match &self.step {
            Step::Review(_) => out.extend([("Y", "Create", false), ("X", "Cancel", false)]),
            Step::Identity => out.extend([("Tab", "Next", false), ("Enter", "Select", false)]),
            _ => out.extend([("Up/Down", "Move", false), ("Enter", "Select", false)]),
        }
        if let Step::Options(c, rows, more) = &self.step {
            if *more {
                out.push((
                    "N",
                    if *c == Class {
                        "More classes"
                    } else {
                        "More choices"
                    },
                    false,
                ))
            }
            if rows.first().is_some_and(|r| r.index > 0) || (*c == Class && self.focus > 0) {
                out.push(("F", if *c == Class { "First" } else { "First page" }, false))
            }
        }

        out.push((
            "Esc",
            if matches!(self.step, Step::Customize) {
                "Roster"
            } else {
                "Back"
            },
            false,
        ));
    }
    pub(super) fn draw_editor(
        &self,
        form: &Form,
        f: &mut ratatui::Frame<'_>,
        area: Rect,
        t: &Theme,
        hard: bool,
    ) {
        use ratatui::{
            layout::{Constraint::*, Layout},
            widgets::{List, ListState, Row, Table, TableState},
        };
        if self.build.is_none() && matches!(self.step, Step::Identity) {
            f.render_widget("Character creation", area);
            return;
        }
        let class = match &self.step {
            Step::Options(Class, rows, _) => {
                rows.get(self.focus).and_then(|row| match &row.context {
                    Some(Context::Class { class_id, .. }) => Some(class_id),
                    _ => None,
                })
            }
            Step::Review(_) => self.build.as_ref().map(|b| &b.class_id),
            _ => None,
        };
        let emblem = class.map(|id| format!("class/{id}"));
        let stacked = matches!(&self.step,Step::Options(Class,rows,_) if area.height>=rows.len() as u16+22 && area.width>=96);
        let area = emblem
            .as_ref()
            .filter(|_| !stacked)
            .map_or(area, |key| Art::beside(f, t, key, area, 80));
        let [header, content] =
            Layout::vertical([Length(if area.height >= 18 { 2 } else { 1 }), Fill(1)]).areas(area);
        let w = usize::from(area.width);
        let wide = w >= 66;
        let (master, detail) = if wide {
            let left = if matches!(self.step, Step::Options(Class | Race, ..)) {
                (area.width * 53 / 100).min(if stacked { 52 } else { 46 })
            } else {
                (area.width * 51 / 100).clamp(34, 54)
            };
            // Keep the four full tab labels visible at 80 columns when possible.
            let left = if let Some(tabs) = form.profile_tabs() {
                let labels = tabs.iter().map(|s| s.len() as u16).sum::<u16>();
                // Three separators, selection brackets, panel padding and gutter.
                left.min(area.width.saturating_sub(labels + 10).max(30))
            } else {
                left
            };
            let [a, b] = Layout::horizontal([Length(left), Fill(1)])
                .spacing(1)
                .areas(content);
            (a, b)
        } else {
            let [a, b] =
                Layout::vertical([Length((content.height / 2).max(5)), Fill(1)]).areas(content);
            (a, b)
        };
        let col = usize::from(master.width.saturating_sub(4));
        let room = usize::from(master.height);
        let mut details = Pane::new(t, detail.width.saturating_sub(4).max(1).into());
        let mut left = vec![];
        let mut cursor = None;
        let path = if self.custom { "Custom" } else { "Quick" };
        let mut stages = vec!["Race", "Class"];
        if self.custom || self.customized {
            stages.push("Customize")
        }
        stages.extend(["Identity", "Review"]);
        let current = match self.step {
            Step::Options(Race, ..) => 0,
            Step::Options(Class, ..) => 1,
            Step::Identity => stages.len() - 2,
            Step::Review(_) => stages.len() - 1,
            _ => 2,
        };
        let mut progress = Line::styled(
            format!("{path} creation  {}/{}  ", current + 1, stages.len()),
            t.muted,
        );
        for (i, name) in stages.iter().enumerate() {
            progress.push_span(Span::styled(
                format!(
                    "{}{}  ",
                    if i < current {
                        "+"
                    } else if i == current {
                        ">"
                    } else {
                        ""
                    },
                    name
                ),
                match i.cmp(&current) {
                    std::cmp::Ordering::Less => t.success,
                    std::cmp::Ordering::Equal => t.title,
                    _ => t.muted,
                },
            ))
        }
        if progress.width() > w {
            progress = Line::styled(
                format!(
                    "{path}  {}/{}  {}",
                    current + 1,
                    stages.len(),
                    stages[current]
                ),
                t.title,
            )
        }
        f.render_widget(progress, header);
        let mut row = |s: &str| left.push(t.row(fit(s, col - 3), left.len() == self.focus));
        let heading = match &self.step {
            Step::Options(c, rows, _) => {
                for r in rows {
                    match &r.context {
                        Some(Context::Purchase { affordable }) => row(&format!(
                            "{:>2}   {:>2} pt  {}",
                            r.name,
                            r.description,
                            if *affordable { "" } else { "over budget" }
                        )),
                        Some(Context::Skill { eligible: false }) => {
                            row(&format!("{}  unavailable", r.name))
                        }
                        _ => row(&r.name),
                    }
                }
                if let Some(r) = rows.get(self.focus) {
                    details.choice(r, self.build.as_deref(), self.slot.into(), form.profile_tab);
                    if self.build.is_some() && matches!(c, Race | Class | Background) {
                        details.text(
                            "Only compatible training and equipment carry over.",
                            t.warning,
                        )
                    }
                } else {
                    details.text("No choices available.", t.muted)
                }
                format!("Choose {}", label(*c))
            }
            Step::Customize => {
                row("Identity and review");
                for c in EDITS {
                    row(label(c))
                }
                row("Change race and class");
                if let Some(b) = &self.build {
                    details.origin(b);
                    details.allocation(b);
                    details.features(b)
                }
                "Customize build".into()
            }
            Step::Slot(c) => {
                if let Some(b) = &self.build {
                    if *c == Purchase {
                        details.title(format!("{} points remaining", b.remaining));
                        let i = self.focus.min(5);
                        details.title(
                            [
                                "Strength",
                                "Dexterity",
                                "Constitution",
                                "Intelligence",
                                "Wisdom",
                                "Charisma",
                            ][i],
                        );
                        details.text(
                            format!(
                                "Base {} + {} bonus = {} ({:+})",
                                b.purchased[i], b.bonuses[i], b.attributes[i], b.modifiers[i]
                            ),
                            t.ink,
                        );
                        details.text(
                            "Choose a base score from 8 to 15. Lower a score to free points.",
                            t.muted,
                        );
                    } else {
                        details.title(format!("{} editable · all filled", b.choices.len()));
                        details.training(b);
                        for skill in &b.choices {
                            row(skill)
                        }
                    }
                }
                label(*c).into()
            }
            Step::Identity => {
                for (i, name) in ["Name", "Pronouns"].iter().enumerate() {
                    let focus = i == self.focus;
                    let marker = if focus { ">" } else { " " };
                    let width = col - 13;
                    let (visible, pos) = fields::window(
                        &self.fields[i],
                        if focus { self.cursor } else { 0 },
                        false,
                        width,
                    );
                    let prefix = format!("{marker} {name:8} [");
                    if focus {
                        cursor = Some((prefix.len() + pos, left.len()))
                    }
                    left.push(Line::styled(
                        format!("{prefix}{visible:width$}]"),
                        if focus { t.field } else { t.base },
                    ));
                }
                for name in ["Review", "Suggest name", "Customize"] {
                    left.push(t.row(fit(name, col - 3), left.len() == self.focus))
                }
                if room > 13 && wide {
                    left.push(Line::default());
                    for s in [
                        "3-24 letters and separators.",
                        "Internal - or ' and one space",
                        "between names.",
                        "Pronouns optional.",
                    ] {
                        left.push(Line::styled(s, t.muted))
                    }
                } else {
                    details.text("3-24 letters with internal hyphens, apostrophes or one surname space. Pronouns optional.",t.muted)
                }
                if let Some(b) = &self.build {
                    details.origin(b);
                    details.pair("Package", &b.package);
                    details.stats(&b.attributes);
                }
                "Character identity".into()
            }
            Step::Review(_) => {
                let Some(b) = self.build.as_deref() else {
                    return;
                };
                let mut info = Pane::new(t, col);
                info.text("One slot. Class and background are permanent.", t.warning);
                if hard {
                    info.text("Hardcore · death archives permanently.", t.danger)
                } else {
                    info.text("Normal · recovery after death", t.muted)
                }
                if !self.fields[1].is_empty() {
                    info.pair("Pronouns", &self.fields[1])
                }
                info.origin(b);
                left = info.lines;
                match form.profile_tab {
                    1 => details.allocation(b),
                    2 => details.training(b),
                    3 => details.equipment(b),
                    _ => {
                        details.pair("Package", &b.package);
                        details.stats(&b.attributes);
                        details.traits(b)
                    }
                }
                format!("Create {}?", self.fields[0])
            }
        };
        let mut list = panel(f, master, t, &heading, true);
        if stacked
            && let Some(key) = emblem
            && let Step::Options(Class, rows, _) = &self.step
        {
            let [names, image] = Layout::vertical([Length(rows.len() as u16), Fill(1)]).areas(list);
            if let Some(art) = Art::fit(t, &key, image, 0) {
                list = names;
                art.draw(f, image, t);
            }
        }
        let detail = panel(
            f,
            detail,
            t,
            match self.step {
                Step::Options(Class, ..) => "CLASS PROFILE",
                Step::Slot(Purchase) => "PREVIEW",
                _ => "BUILD",
            },
            false,
        );
        let detail = form.tabs(f, detail, t);
        let scroll = if form.profile_tabs().is_some() {
            &form.profile_scroll[form.profile_tab]
        } else {
            &self.scroll
        };
        gameplay::reading(f, detail, details.lines, scroll, t);
        if let Step::Slot(Purchase) = self.step
            && let Some(b) = self.build.as_deref()
        {
            let rows = ATTRS.iter().enumerate().map(|(i, a)| {
                Row::new([
                    a.to_string(),
                    b.purchased[i].to_string(),
                    format!("+{}", b.bonuses[i]),
                    b.attributes[i].to_string(),
                    format!("{:+}", b.modifiers[i]),
                    b.costs[i].to_string(),
                ])
            });
            let table = Table::new(
                rows,
                [
                    Length(4),
                    Length(4),
                    Length(3),
                    Length(5),
                    Length(3),
                    Fill(1),
                ],
            )
            .header(Row::new(["Stat", "Base", "Add", "Total", "Mod", "Cost"]).style(t.muted))
            .highlight_symbol("> ")
            .row_highlight_style(t.selected);
            let mut state = TableState::default().with_selected(Some(self.focus));
            f.render_stateful_widget(table, list, &mut state);
            for (i, name) in ATTRS
                .iter()
                .enumerate()
                .skip(state.offset())
                .take(list.height.saturating_sub(1).into())
            {
                form.region(
                    Rect::new(
                        list.x,
                        list.y + 1 + (i - state.offset()) as u16,
                        list.width,
                        1,
                    ),
                    i,
                    name,
                );
            }
        } else if matches!(self.step, Step::Review(_)) {
            gameplay::reading(f, list, left, &self.scroll, t);
        } else {
            let mut state = ListState::default().with_selected(Some(self.focus));
            let labels = left
                .iter()
                .map(|l| {
                    l.to_string()
                        .trim_start_matches(['>', ' '])
                        .trim()
                        .to_owned()
                })
                .collect::<Vec<_>>();
            f.render_stateful_widget(List::new(left), list, &mut state);
            for (i, label) in labels
                .iter()
                .enumerate()
                .skip(state.offset())
                .take(list.height.into())
            {
                let name = match &self.step {
                    Step::Options(_, choices, _) => choices.get(i).map(|c| c.name.as_str()),
                    Step::Identity if i >= 5 => None,
                    _ => Some(label.as_str()),
                };
                if let Some(name) = name {
                    form.region(
                        Rect::new(list.x, list.y + (i - state.offset()) as u16, list.width, 1),
                        i,
                        name,
                    );
                }
            }
            scrollbar(
                f,
                Rect::new(list.right(), list.y, 1, list.height),
                labels.len(),
                state.offset(),
                t,
            );
            if let Some((x, y)) = cursor {
                f.set_cursor_position((
                    list.x + x as u16,
                    list.y + y.saturating_sub(state.offset()) as u16,
                ));
            }
        }
    }
}
