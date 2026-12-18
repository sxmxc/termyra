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
            if rows.first().is_some_and(|r| r.index > 0) {
                out.push(("F", "First page", false))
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
    pub(super) fn render(
        &self,
        t: &Theme,
        w: usize,
        room: usize,
        lines: &mut Vec<Line<'static>>,
        hard: bool,
    ) -> Option<(usize, usize)> {
        if self.build.is_none() && matches!(self.step, Step::Identity) {
            lines.push(Line::styled("Character creation", t.title));
            return None;
        }
        let mut left = vec![];
        let mut cursor = None;
        let wide = w >= 66;
        let col = if wide { (w * 55 / 100).min(w - 31) } else { w };
        let mut details = Pane::new(t, if wide { w - col - 3 } else { w });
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
        lines.push(progress);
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
                    details.choice(r, self.build.as_deref(), self.slot.into());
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
                    details.features(b, false)
                }
                "Customize build".into()
            }
            Step::Slot(c) => {
                if let Some(b) = &self.build {
                    if *c == Purchase {
                        for (i, a) in ATTRS.iter().enumerate() {
                            row(&format!(
                                "{a}  {:2} +{} = {:2}  {:+}  {:2}pt",
                                b.purchased[i],
                                b.bonuses[i],
                                b.attributes[i],
                                b.modifiers[i],
                                b.costs[i]
                            ))
                        }
                        details.title(format!("{} points remaining", b.remaining));
                        details.text(
                            "Choose a base score from 8 to 15. Lower a score to free points.",
                            t.ink,
                        );
                        details.allocation(b);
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
                        cursor = Some((prefix.len() + pos, 2 + left.len()))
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
                    details.allocation(b);
                    details.features(b, false)
                }
                "Character identity".into()
            }
            Step::Review(_) => {
                let b = self.build.as_deref()?;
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
                info.allocation(b);
                details.features(b, false);
                lines.push(Line::styled(format!("Create {}?", self.fields[0]), t.title));
                info.spread(details, lines, room.saturating_sub(2), w, &self.scroll);
                return None;
            }
        };
        lines.push(Line::styled(heading, t.title));
        let skip = details.draw(
            lines,
            left,
            self.focus,
            room.saturating_sub(2),
            w,
            &self.scroll,
        );
        cursor.map(|(x, y)| (x, y.saturating_sub(skip)))
    }
}
