use super::*;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
    widgets::{List, ListState},
};
impl Play {
    pub(in crate::accounts::view) fn journal_lines(&self, t: &Theme) -> Vec<Line<'static>> {
        self.scene
            .story
            .journal
            .iter()
            .flat_map(|(status, title)| {
                [
                    Line::styled(status.clone(), t.title),
                    Line::styled(title.clone(), t.ink),
                    Line::default(),
                ]
            })
            .collect()
    }

    pub(super) fn contacts(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) {
        let people = &self.scene.story.people;
        if people.is_empty() {
            f.render_widget(Line::styled("No one is available to talk.", t.muted), area);
            return;
        }
        let depth = people.get(self.reading.person).map_or(0, |p| {
            Paragraph::new(p.2.as_str())
                .wrap(Wrap { trim: true })
                .line_count(area.width) as u16
        });
        let [list, details] =
            Layout::vertical([Fill(1), Length(depth.min(area.height.saturating_sub(1)))])
                .areas(area);
        self.choices(
            f,
            list,
            t,
            people.iter().map(|p| p.1.clone()).collect(),
            self.reading.person,
        );
        if let Some(p) = people.get(self.reading.person) {
            f.render_widget(
                Paragraph::new(p.2.as_str())
                    .style(t.ink)
                    .wrap(Wrap { trim: true }),
                details,
            );
        }
    }
    fn choices(&self, f: &mut Frame<'_>, area: Rect, t: &Theme, labels: Vec<String>, index: usize) {
        let mut state = ListState::default().with_selected(Some(index));
        f.render_stateful_widget(
            List::new(labels.clone())
                .highlight_symbol("> ")
                .highlight_style(t.selected)
                .style(t.ink),
            area,
            &mut state,
        );
        if self.social.focus == crate::accounts::social::Focus::Game {
            for (i, label) in labels
                .into_iter()
                .enumerate()
                .skip(state.offset())
                .take(area.height.into())
            {
                self.social.targets.borrow_mut().push((
                    Rect::new(area.x, area.y + (i - state.offset()) as u16, area.width, 1),
                    label,
                    format!("story:{i}"),
                ));
            }
        }
    }
    pub(super) fn story_panel(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) {
        let story = &self.scene.story;
        if let Some(d) = &story.dialogue {
            let area = panel(f, area, t, &d.speaker, true);
            let selected = d.responses.get(self.reading.reply);
            let preview = Paragraph::new(match selected {
                Some((_, text, Some(skill))) => format!("[{skill}] {text}"),
                Some((_, text, None)) => text.clone(),
                None => "[Enter] Leave".into(),
            })
            .wrap(Wrap { trim: true })
            .style(t.title);
            let depth = preview.line_count(area.width) as u16;
            let [body, options, detail] = Layout::vertical([
                Fill(1),
                Length((d.responses.len() as u16).min(area.height / 3)),
                Length(depth.max(2).min(area.height / 2)),
            ])
            .areas(area);
            let mut lines: Vec<_> = self
                .reading
                .history
                .iter()
                .map(|s| Line::styled(s.clone(), t.muted))
                .collect();
            if !lines.is_empty() {
                lines.push(Line::styled("─", t.title));
            }
            if let Some((die, bonus, dc, ok)) = d.roll {
                let outcome = if ok { "Success" } else { "Failure" };
                lines.push(Line::styled(
                    if self.settings.detailed_rolls {
                        format!("{outcome} · d20 {die} {bonus:+} vs {dc}")
                    } else {
                        outcome.into()
                    },
                    t.warning,
                ));
            }
            for line in &d.lines {
                use protocol::play::Utterance::*;
                let style = match line {
                    Speech(_) => t.ink,
                    Action(_) | Narration(_) => t.muted,
                    PlayerAction(_) | PlayerSpeech(_) => t.title,
                };
                lines.push(Line::styled(
                    match line {
                        Speech(text) => text.clone(),
                        _ => crate::accounts::play::conversation_line(line, &d.speaker),
                    },
                    style,
                ));
            }
            reading(f, body, lines, &self.reading.scroll, t);
            let choices = d
                .responses
                .iter()
                .enumerate()
                .map(|(i, (_, label, skill))| {
                    let prefix = format!("{}. ", i + 1);
                    let Some(skill) = skill else {
                        return format!("{prefix}{label}");
                    };
                    let full = format!("{prefix}[{skill}] {label}");
                    if unicode_width::UnicodeWidthStr::width(full.as_str()) + 2
                        > usize::from(options.width)
                    {
                        format!("{prefix}[*] {label}")
                    } else {
                        full
                    }
                })
                .collect();
            self.choices(f, options, t, choices, self.reading.reply);
            f.render_widget(preview, detail);
        } else if self.reading.journal {
            let area = panel(f, area, t, "JOURNAL", true);
            let lines = self.journal_lines(t);
            reading(f, area, lines, &self.reading.scroll, t);
        } else {
            let area = panel(f, area, t, "PEOPLE", true);
            self.contacts(f, area, t);
        }
    }
}
