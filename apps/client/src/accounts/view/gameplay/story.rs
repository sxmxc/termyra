use super::*;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
    widgets::{List, ListState},
};
impl Play {
    pub(super) fn contacts(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) {
        let people = &self.scene.story.people;
        if people.is_empty() {
            f.render_widget(Line::styled("No one is available to talk.", t.muted), area);
            return;
        }
        let [list, details] = Layout::vertical([Fill(1), Length(2)]).areas(area);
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
            let [body, options, detail] = Layout::vertical([
                Fill(1),
                Length((d.responses.len() as u16).min(area.height / 3)),
                Length(3),
            ])
            .areas(area);
            let mut lines = vec![];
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
            if let Some(n) = &d.narration {
                lines.push(Line::styled(n.clone(), t.muted));
            }
            lines.push(Line::styled(d.speech.clone(), t.ink));
            if !self.reading.history.is_empty() {
                lines.push(Line::styled("Earlier conversation", t.title));
                for line in self.reading.history.iter().rev() {
                    lines.push(Line::styled(line.clone(), t.muted));
                }
            }
            reading(f, body, lines, &self.reading.scroll, t);
            let choices = d
                .responses
                .iter()
                .enumerate()
                .map(|(i, (_, label, skill))| {
                    format!(
                        "{}. {}{label}",
                        i + 1,
                        skill.as_ref().map_or(String::new(), |s| format!("[{s}] "))
                    )
                })
                .collect();
            self.choices(f, options, t, choices, self.reading.reply);
            f.render_widget(
                Paragraph::new(
                    d.responses
                        .get(self.reading.reply)
                        .map_or("[Enter] Leave", |r| r.1.as_str()),
                )
                .wrap(Wrap { trim: true })
                .style(t.title),
                detail,
            );
        } else if self.reading.journal {
            let area = panel(f, area, t, "JOURNAL", true);
            let lines = story
                .journal
                .iter()
                .flat_map(|(status, title)| {
                    [
                        Line::styled(status.clone(), t.title),
                        Line::styled(title.clone(), t.ink),
                        Line::default(),
                    ]
                })
                .collect();
            reading(f, area, lines, &self.reading.scroll, t);
        } else {
            let area = panel(f, area, t, "PEOPLE", true);
            self.contacts(f, area, t);
        }
    }
}
