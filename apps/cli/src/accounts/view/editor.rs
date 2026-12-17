use super::super::creation::{ATTRS, EDITS, Editor, Step, label};
use super::*;
use protocol::creation::{Category::*, Preview};

impl Editor {
    pub(super) fn hints(&self, out: &mut Vec<(&'static str, &'static str, bool)>) {
        match &self.step {
            Step::Review(_) => out.push(("Enter", "Confirm", false)),
            Step::Identity => out.extend([("Tab", "Next", false), ("Enter", "Select", false)]),
            _ => out.extend([("Up/Down", "Move", false), ("Enter", "Select", false)]),
        }
        if let Step::Options(_, rows, more) = &self.step {
            if *more {
                out.push(("N", "Next", false))
            }
            if rows.first().is_some_and(|r| r.index > 0) {
                out.push(("F", "First", false))
            }
        }
        out.push(("PgUp/Dn", "Details", false));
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
    ) -> Option<(usize, usize)> {
        if self.build.is_none() && matches!(self.step, Step::Identity) {
            lines.push(Line::styled("Character creation", t.title));
            return None;
        }
        let mut left = vec![];
        let mut details = vec![];
        let mut cursor = None;
        let wide = w >= 66 && !matches!(self.step, Step::Review(_));
        let col = if wide { (w * 2 / 5).max(30) } else { w };
        let mut row = |name: &str| {
            let mut text = String::new();
            for g in name.graphemes(true) {
                if text.width() + g.width() > col - 3 {
                    break;
                }
                text.push_str(g)
            }
            left.push(t.row(text, left.len() == self.focus))
        };
        let heading = match &self.step {
            Step::Options(c, rows, _) => {
                for choice in rows {
                    row(&choice.name)
                }
                if let Some(choice) = rows.get(self.focus) {
                    details.push((choice.name.clone(), t.title));
                    if *c == Purchase {
                        details.push((
                            format!(
                                "{}  Cost {} points",
                                ATTRS.get(usize::from(self.slot)).unwrap_or(&""),
                                choice.description
                            ),
                            t.ink,
                        ))
                    } else {
                        details.push((choice.description.clone(), t.ink))
                    }
                    let hint = match c {
                        Race => "Pending capabilities",
                        Class => "Specializations at level 5",
                        Trait => "Pending drawback",
                        Background => {
                            "Pending capability and knowledge. Incompatible training resets."
                        }
                        Package => "Starting items",
                        Skill => {
                            "Choose an untrained skill. The first choice uses class options when available."
                        }
                        Purchase => "Lower a purchase to free points.",
                        PlusTwo | PlusOne => "Choosing the other bonus swaps them.",
                    };
                    details.push((hint.into(), t.muted));
                    for effect in &choice.effects {
                        details.push((effect.clone(), if *c == Trait { t.warning } else { t.ink }))
                    }
                    if self.build.is_some() && matches!(c, Race | Class) {
                        details.push(("A new pair resets build choices.".into(), t.warning))
                    }
                } else {
                    details.push(("No choices available.".into(), t.muted))
                }
                format!("Choose {}", label(*c))
            }
            Step::Customize => {
                row("Identity and review");
                for c in EDITS {
                    row(label(c))
                }
                row("Change race and class");
                "Custom creation".into()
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
                        details.push(("Base + bonus = total, modifier and cost.".into(), t.muted));
                    } else {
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
                        cursor = Some((prefix.len() + pos, 1 + left.len()))
                    }
                    left.push(Line::styled(
                        format!("{prefix}{visible:width$}]"),
                        if focus { t.field } else { t.base },
                    ));
                }
                for name in ["Review", "Suggest name", "Customize"] {
                    left.push(t.row(name, left.len() == self.focus))
                }
                details.push(("3-24 letters with internal hyphens, apostrophes or one surname space. Pronouns optional.".into(),t.muted));
                "Character identity".into()
            }
            Step::Review(_) => {
                if !self.fields[1].is_empty() {
                    details.push((self.fields[1].clone(), t.ink))
                }
                details.push((
                    "Class and background are permanent. Creation uses one slot.".into(),
                    t.warning,
                ));
                format!("Create {}?", self.fields[0])
            }
        };
        if let Some(b) = &self.build {
            summary(b, t, &mut details)
        }
        lines.push(Line::styled(heading, t.title));
        let height = room.saturating_sub(1);
        let max_left = if wide {
            height
        } else {
            height.saturating_sub(3).max(1)
        };
        let skip = self.focus.saturating_sub(max_left.saturating_sub(1));
        let mut visible: Vec<_> = left.into_iter().skip(skip).take(max_left).collect();
        if let Some((_, y)) = &mut cursor {
            *y = y.saturating_sub(skip)
        }
        let width = if wide { w - col - 3 } else { w };
        let mut wrapped = vec![];
        for (text, color) in details {
            let mut line = String::new();
            for word in text.split_whitespace() {
                if !line.is_empty() && line.width() + word.width() + 1 > width {
                    wrapped.push(Line::styled(std::mem::take(&mut line), color))
                }
                if !line.is_empty() {
                    line.push(' ')
                }
                for g in word.graphemes(true) {
                    if line.width() + g.width() > width {
                        wrapped.push(Line::styled(std::mem::take(&mut line), color))
                    }
                    line.push_str(g)
                }
            }
            wrapped.push(Line::styled(line, color))
        }
        let limit = if wide {
            height
        } else {
            height.saturating_sub(visible.len())
        };
        let start = self.scroll.min(wrapped.len().saturating_sub(limit));
        let shown = wrapped.into_iter().skip(start).take(limit);
        if wide {
            for (i, line) in shown.enumerate() {
                if i == visible.len() {
                    visible.push(Line::default())
                }
                let pad = col.saturating_sub(visible[i].width());
                visible[i].push_span(Span::styled(format!("{:pad$} {} ", "", t.bar), t.edge));
                visible[i].spans.extend(line.spans)
            }
        } else {
            visible.extend(shown)
        }
        lines.extend(visible);
        cursor
    }
}
fn summary(b: &Preview, t: &Theme, out: &mut Vec<(String, Color)>) {
    out.push((
        format!("{} / {} / {}", b.race, b.class, b.background),
        t.title,
    ));
    for i in [0, 3] {
        out.push((
            (i..i + 3)
                .map(|j| format!("{} {:2}", ATTRS[j], b.attributes[j]))
                .collect::<Vec<_>>()
                .join("  "),
            t.ink,
        ))
    }
    out.push((format!("{} points left", b.remaining), t.muted));
    for (name, list) in [
        ("Training", &b.skills),
        ("Traits", &b.traits),
        ("Proficiencies", &b.proficiencies),
        (&b.package, &b.items),
        ("Pending capabilities", &b.pending),
    ] {
        out.push((
            format!(
                "{name}  {}",
                if list.is_empty() {
                    "None".into()
                } else {
                    list.join(", ")
                }
            ),
            t.ink,
        ))
    }
}
