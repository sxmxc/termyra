use super::super::creation::ATTRS;
use super::*;
use protocol::creation::{Choice, Context, Preview};
use std::cell::Cell;
pub(super) type Lines = Vec<Line<'static>>;
pub(super) fn fit(text: &str, width: usize) -> String {
    let mut s = String::new();
    for g in text.graphemes(true) {
        if s.width() + g.width() > width {
            break;
        }
        s.push_str(g)
    }
    s.push_str(&" ".repeat(width - s.width()));
    s
}
pub(super) struct Pane<'a> {
    t: &'a Theme,
    width: usize,
    pub(super) lines: Lines,
}
impl<'a> Pane<'a> {
    pub fn new(t: &'a Theme, width: usize) -> Self {
        Self {
            t,
            width,
            lines: vec![],
        }
    }
    pub fn text(&mut self, text: impl AsRef<str>, color: Color) {
        let mut line = String::new();
        for word in text.as_ref().split_inclusive(' ') {
            if !line.trim().is_empty() && line.width() + word.trim_end().width() > self.width {
                self.lines
                    .push(Line::styled(line.trim_end().to_owned(), color));
                line.clear()
            }
            for g in word.graphemes(true) {
                if line.width() + g.width() > self.width {
                    self.lines
                        .push(Line::styled(std::mem::take(&mut line), color));
                    if g == " " {
                        continue;
                    }
                }
                line.push_str(g)
            }
        }
        self.lines
            .push(Line::styled(line.trim_end().to_owned(), color))
    }
    pub fn title(&mut self, s: impl AsRef<str>) {
        if !self.lines.is_empty() {
            self.lines.push(Line::default())
        }
        self.text(s, self.t.title)
    }
    pub fn pair(&mut self, k: &str, v: impl ToString) {
        let v = v.to_string();
        if k.width() <= 11 && v.width() + 12 <= self.width {
            self.lines.push(Line::from(vec![
                Span::styled(fit(k, 12), self.t.muted),
                Span::styled(v, self.t.ink),
            ]))
        } else {
            self.text(k, self.t.muted);
            self.text(v, self.t.ink)
        }
    }
    fn group(&mut self, label: &str, items: &[String]) {
        if !items.is_empty() {
            self.title(label);
            self.text(items.join(", "), self.t.ink)
        }
    }
    pub fn stats(&mut self, a: &[u8; 6]) {
        for i in [0, 3] {
            self.text(
                (i..i + 3)
                    .map(|j| format!("{} {:2}", ATTRS[j], a[j]))
                    .collect::<Vec<_>>()
                    .join("  "),
                self.t.ink,
            )
        }
    }
    pub fn allocation(&mut self, b: &Preview) {
        self.text("Stat Base Add Total Mod Cost", self.t.muted);
        for (i, a) in ATTRS.iter().enumerate() {
            self.text(
                format!(
                    "{a:<4} {:>4} {:+3} {:>5} {:+3} {:>4}",
                    b.purchased[i], b.bonuses[i], b.attributes[i], b.modifiers[i], b.costs[i]
                ),
                self.t.ink,
            )
        }
        if b.remaining > 0 {
            self.text(format!("{} points unspent", b.remaining), self.t.warning)
        }
    }
    pub fn origin(&mut self, b: &Preview) {
        self.pair("Race", &b.race);
        self.pair("Class", &b.class);
        self.pair("Background", &b.background)
    }
    fn items(&mut self, heading: &str, values: &[String]) {
        if values.is_empty() {
            return;
        }
        self.title(heading);
        let mut counts = std::collections::BTreeMap::new();
        for name in values {
            *counts.entry(name).or_insert(0) += 1
        }
        for (name, count) in counts {
            self.text(format!("{count:2} x {name}"), self.t.ink)
        }
    }
    fn lesson(&mut self, lesson: &protocol::creation::Lesson) {
        let name = format!("{} ({})", lesson.skill, lesson.attribute);
        let grant = format!(
            "{} {}",
            match lesson.source {
                protocol::creation::Origin::Class => "Class",
                protocol::creation::Origin::Race => "Race",
                protocol::creation::Origin::Background => "Background",
            },
            if lesson.chosen { "choice" } else { "grant" }
        );
        let source_width = "Background choice".width().max(grant.width());
        if name.width() + 2 + source_width <= self.width {
            self.lines.push(Line::from(vec![
                Span::styled(fit(&name, self.width - source_width), self.t.ink),
                Span::styled(grant, self.t.muted),
            ]))
        } else {
            self.text(name, self.t.ink);
            self.text(format!("  {grant}"), self.t.muted)
        }
    }
    pub fn training(&mut self, b: &Preview) {
        if let Some(d) = &b.details {
            self.title(format!("{} trained skills", d.training.len()));
            for lesson in &d.training {
                self.lesson(lesson);
            }
        } else {
            self.title(format!("{} trained skills", b.skills.len()));
            for skill in &b.skills {
                self.text(skill, self.t.ink);
            }
        }
        self.group("Proficiencies", &b.proficiencies);
    }
    pub fn features(&mut self, b: &Preview) {
        self.training(b);
        self.equipment(b);
        self.traits(b);
    }
    pub fn equipment(&mut self, b: &Preview) {
        self.title("Starting package");
        self.text(&b.package, self.t.ink);
        if let Some(d) = &b.details {
            self.items("Equipment", &d.equipment);
            self.items("Background possessions", &d.possessions);

            self.title("Starting knowledge");
            self.text(&d.knowledge, self.t.ink);
        } else {
            self.items("Items", &b.items)
        }
    }
    pub fn traits(&mut self, b: &Preview) {
        if let Some(d) = &b.details {
            self.title("Traits");
            if d.tradeoffs.is_empty() {
                self.text("None", self.t.muted)
            }
            for x in &d.tradeoffs {
                self.text(&x.name, self.t.ink);
                self.text("Active skill checks and initiative", self.t.muted);
                self.text(format!("Benefit   {}", x.benefit), self.t.muted);
                self.text(format!("Drawback  {}", x.drawback), self.t.muted)
            }
        } else {
            self.group("Traits", &b.traits)
        }
        if !b.pending.is_empty() {
            self.title("Race and background together give at most +2 per check");
            self.text(
                "Field skills help with checks. A witness account can guide an investigation.",
                self.t.muted,
            );
            for v in &b.pending {
                self.text(v, self.t.muted)
            }
        }
    }
    pub fn choice(&mut self, c: &Choice, b: Option<&Preview>, slot: usize, tab: usize) {
        let t = self.t;
        self.title(&c.name);
        match &c.context {
            Some(Context::Race {
                lore,
                training,
                extra,
            }) => {
                self.text(&c.description, t.ink);
                self.text(lore, t.muted);
                self.group("Trained skills", training);
                if *extra > 0 {
                    self.pair("Extra skill", extra)
                }
                if !c.effects.is_empty() {
                    self.title("Active skill checks and initiative");
                    for v in &c.effects {
                        self.text(v, t.muted)
                    }
                }
            }
            Some(Context::Class {
                class_id: _,
                ability,
                training,
                options,
                proficiencies,
                packages,
                recommended,
                specialization_level,
            }) => match tab {
                1 => {
                    self.group("Trained skills", training);
                    self.group("Training options", options);
                    self.group("Proficiencies", proficiencies)
                }
                2 => self.group("Starting packages", packages),
                3 => self.group(
                    &format!("Specializations · level {specialization_level}"),
                    &c.effects,
                ),
                _ => {
                    self.text(&c.description, t.ink);
                    if let Some(a) = ability {
                        self.title(&a.name);
                        self.text(
                            format!(
                                "{} {}   /   {}",
                                a.cost,
                                super::gameplay::resource(&a.resource),
                                a.damage
                            ),
                            t.magic,
                        );
                        if a.healing > 0 {
                            self.text(format!("Heal {} HP", a.healing), t.success)
                        }
                    }
                    self.title("Recommended scores");
                    self.stats(recommended);
                    self.pair("Specialize", format!("Level {specialization_level}"))
                }
            },
            Some(Context::Background {
                training,
                possessions,
            }) => {
                self.text(&c.description, t.ink);
                self.group("Trained skills", training);
                self.items("Possessions", possessions);
                if let Some(s) = c.effects.get(1) {
                    self.title("Knowledge");
                    self.text(s, t.ink)
                }
                if let Some(s) = c.effects.first() {
                    self.title("Active skill checks and initiative");
                    self.text(s, t.muted)
                }
            }
            Some(Context::Trait { conflicts }) => {
                self.text("Active skill checks and initiative", t.muted);
                self.pair("Benefit", &c.description);
                self.pair("Drawback", c.effects.join(", "));
                self.group("Incompatible with", conflicts);
                self.title("Choose up to two · repeat to remove");
                if let Some(b) = b {
                    self.text(
                        if b.traits.is_empty() {
                            "None".into()
                        } else {
                            b.traits.join(", ")
                        },
                        t.ink,
                    )
                }
            }
            Some(Context::Purchase { affordable }) => {
                self.pair("Point cost", &c.description);
                if let Some(b) = b {
                    if let Some(a) = ATTRS.get(slot) {
                        self.pair("Editing", a)
                    }
                    self.pair("Remaining", b.remaining);
                    if !affordable {
                        self.text("Over budget. Lower another score first.", t.warning)
                    }
                    self.allocation(b)
                }
            }
            Some(Context::Skill { eligible }) => {
                self.pair("Attribute", &c.description);
                if *eligible {
                    self.text("Available for this slot", t.success)
                }
                if !eligible {
                    self.text(
                        "Already granted or outside this slot's training options.",
                        t.warning,
                    )
                }
                if let Some(b) = b {
                    if let Some(s) = b.choices.get(slot) {
                        self.pair("Replacing", s)
                    }
                    self.training(b)
                }
            }
            None => {
                if c.effects.is_empty() {
                    self.text("Choosing the other bonus swaps them.", t.muted);
                    if let Some(b) = b {
                        self.allocation(b)
                    }
                } else {
                    self.pair("Class", &c.description);
                    self.items("Package contents", &c.effects)
                }
            }
        }
    }
    // A fixed list tracks focus. The adjacent reading pane has its own bounded offset.
    pub fn draw(
        self,
        out: &mut Lines,
        mut left: Lines,
        focus: usize,
        height: usize,
        w: usize,
        scroll: &Cell<usize>,
    ) -> usize {
        let wide = w != self.width;
        let cap = if wide {
            height
        } else {
            height.saturating_sub(4).min(6)
        }
        .max(1);
        let overflow = left.len() > cap;
        let take = cap.saturating_sub(usize::from(overflow && cap > 1));
        let skip = (focus + 1).saturating_sub(take);
        let len = left.len();
        left = left.into_iter().skip(skip).take(take).collect();
        if overflow && cap > 1 {
            left.push(Line::styled(
                format!("{}-{} of {len}", skip + 1, skip + take),
                self.t.muted,
            ))
        }
        let room = if wide {
            height
        } else {
            height.saturating_sub(left.len())
        };
        let total = self.lines.len();
        let hint = total > room && room > 1;
        let count = room.saturating_sub(usize::from(hint));
        let start = scroll.get().min(total.saturating_sub(count));
        scroll.set(start);
        let mut right: Lines = self.lines.into_iter().skip(start).take(count).collect();
        if hint {
            right.push(Line::styled(
                format!("PgUp/Dn  {}-{}/{total}", start + 1, start + count),
                self.t.action,
            ))
        }
        if wide {
            left.resize(left.len().max(right.len()), Line::default());
            for (l, r) in left.iter_mut().zip(right) {
                let pad = (w - self.width - 3).saturating_sub(l.width());
                l.push_span(Span::styled(
                    format!("{:pad$} {} ", "", self.t.bar),
                    self.t.edge,
                ));
                // A line style belongs to its pane, even after the two rows merge.
                for span in &mut l.spans {
                    span.style = l.style.patch(span.style)
                }
                l.style = Style::default();
                l.spans.extend(r.spans.into_iter().map(|mut span| {
                    span.style = r.style.patch(span.style);
                    span
                }))
            }
        } else {
            left.extend(right)
        }
        out.extend(left);
        skip
    }
    pub fn spread(
        mut self,
        mut right: Self,
        out: &mut Lines,
        height: usize,
        w: usize,
        scroll: &Cell<usize>,
    ) {
        if w == self.width {
            self.lines.append(&mut right.lines);
            self.draw(out, vec![], 0, height, w, scroll);
            return;
        }
        let len = self.lines.len().max(right.lines.len());
        let hint = len > height && height > 1;
        let n = height - usize::from(hint);
        let skip = scroll.get().min(len.saturating_sub(n));
        scroll.set(skip);
        self.lines = self.lines.into_iter().skip(skip).take(n).collect();
        right.lines = right.lines.into_iter().skip(skip).take(n).collect();
        right.draw(out, self.lines, 0, n, w, &Cell::new(0));
        if hint {
            out.push(Line::styled(
                format!("PgUp/Dn  {}-{}/{len}", skip + 1, skip + n),
                self.t.action,
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_choice_stays_in_the_training_pane() {
        let theme = Theme::detect();
        let lesson = protocol::creation::Lesson {
            skill: "Athletics".into(),
            attribute: "Strength".into(),
            source: protocol::creation::Origin::Background,
            chosen: true,
        };
        for width in [31, 38, 39, 43, 47] {
            let mut pane = Pane::new(&theme, width);
            pane.lesson(&lesson);
            assert!(pane.lines.iter().all(|line| line.width() <= width));
            assert_eq!(pane.lines.len(), if width < 39 { 2 } else { 1 });
            assert!(
                pane.lines
                    .last()
                    .unwrap()
                    .to_string()
                    .ends_with("Background choice")
            );
        }
    }

    #[test]
    fn bounded_panes_preserve_graphemes_and_expose_only_real_overflow() {
        let theme = Theme::detect();
        assert_eq!(fit("a界", 2), "a ");
        assert_eq!(fit("e\u{301}界", 3), "e\u{301}界");
        let offset = Cell::new(usize::MAX);
        for (width, height) in [(32, 7), (76, 16), (96, 20), (110, 42)] {
            let right = if width == 32 { width } else { width - 34 };
            let mut pane = Pane::new(&theme, right);
            pane.text("界".repeat(180), theme.ink);
            pane.text("Final item", theme.ink);
            let list = (0..8)
                .map(|i| theme.row(fit(&format!("Choice {i}"), 28), i == 7))
                .collect();
            let mut lines = vec![];
            offset.set(usize::MAX);
            pane.draw(&mut lines, list, 7, height, width, &offset);
            assert!(lines.len() <= height);
            assert!(lines.iter().all(|line| line.width() <= width));
            let text = lines.iter().map(ToString::to_string).collect::<String>();
            assert!(text.contains("> Choice 7") && text.contains("Final item"));
            assert_eq!(text.contains("PgUp/Dn"), offset.get() > 0);
        }
    }
}
