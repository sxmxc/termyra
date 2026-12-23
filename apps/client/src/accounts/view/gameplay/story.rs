use super::*;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
    widgets::{List, ListState},
};
impl Play {
    pub(in crate::accounts::view) fn announcement_panel(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
    ) {
        let area = area.centered(Length(area.width.min(76)), Length(area.height.min(26)));
        let inner = panel(f, area, t, "LEVEL UP · EARNED", true);
        let [xp, list, info] = Layout::vertical([Length(3), Fill(1), Length(4)]).areas(inner);
        if let Some(start) = &self.previous_xp {
            let earned = self
                .scene
                .xp
                .parse::<u64>()
                .unwrap_or_default()
                .saturating_sub(start.parse().unwrap_or_default());
            let width = usize::from(xp.width.saturating_sub(22).min(44));
            let initial = start.parse::<u64>().unwrap_or_default();
            let step = self.reveal;
            let last = self.reveal_end();
            let crossed = self.xp_steps().count();
            let filling = step > 0 && step <= crossed;
            let floor = self.xp_steps().take(step).last().unwrap_or(initial);
            let progress = if filling {
                floor
            } else {
                floor
                    + (initial + earned - floor) * (step - crossed.min(step)) as u64
                        / (last - crossed) as u64
            };
            let bar = xp_bar(&self.scene.thresholds, progress, width, filling);
            f.render_widget(
                Paragraph::new(format!(
                    "{} XP  →  {} XP  (+{earned})\n{bar}\n{}",
                    start,
                    self.scene.xp,
                    self.scene.log.first().map_or("", String::as_str)
                ))
                .style(t.success)
                .wrap(Wrap { trim: true }),
                xp,
            )
        }
        if self.reveal < 1 {
            return;
        }
        let selected = self.announcement.unwrap_or_default();
        let rows = self.pending().iter().map(|m| {
            let name = if m.member == 0 { &self.player } else { &m.name };
            format!("{name} · {} · Lv {} → {}", m.class, m.from, m.earned)
        });
        let mut state = ListState::default().with_selected(Some(selected));
        f.render_stateful_widget(
            List::new(rows)
                .highlight_symbol("> ")
                .highlight_style(t.selected)
                .style(t.ink),
            list,
            &mut state,
        );
        if self.reveal >= 2
            && let Some(m) = self.pending().get(selected)
        {
            f.render_widget(
                Paragraph::new(format!(
                    "{} · Lv {} → {}\n{}",
                    m.class, m.from, m.earned, m.opportunities
                ))
                .wrap(Wrap { trim: true })
                .style(t.title),
                info,
            )
        }
    }

    pub(in crate::accounts::view) fn opening(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) {
        let Some(paragraphs) = &self.scene.story.prologue else {
            return;
        };
        let width = area.width.saturating_sub(4).min(72);
        let height = area.height.saturating_sub(2).min(32);
        let area = Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        );
        let [head, body, foot] = Layout::vertical([Length(3), Fill(1), Length(3)]).areas(area);
        f.render_widget(Line::styled("DUNGEON MASTER", t.title).centered(), head);
        let lines = paragraphs
            .iter()
            .take(self.reading.revealed + 1)
            .flat_map(|s| [Line::styled(s.clone(), t.ink), Line::default()])
            .collect();
        reading(f, body, lines, &self.reading.scroll, t);
        let hint = if self.reading.revealed < 2 {
            "[Enter] Next   [Space] Faster   [X] Skip"
        } else {
            "[Enter] Enter the Tin Bell"
        };
        f.render_widget(
            Paragraph::new(format!("{hint}    [PgUp/PgDn] Scroll"))
                .style(t.title)
                .wrap(Wrap { trim: true }),
            foot,
        );
    }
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
            .chain(self.scene.story.prologue.iter().flat_map(|lines| {
                std::iter::once(Line::styled("Arrival · Dungeon Master", t.title)).chain(
                    lines
                        .iter()
                        .flat_map(|s| [Line::styled(s.clone(), t.ink), Line::default()]),
                )
            }))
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
                lines.push(check_line(
                    t,
                    &protocol::play::Check {
                        skill: "Dialogue".into(),
                        die,
                        modifier: bonus,
                        skill_bonus: 0,
                        target: dc,
                        success: ok,
                    },
                    self.settings.detailed_rolls,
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

fn xp_bar(thresholds: &[u32; 20], xp: u64, width: usize, filling: bool) -> String {
    let level =
        thresholds.partition_point(|&n| u64::from(n) < xp || (!filling && u64::from(n) == xp));
    let Some(&next) = thresholds.get(level) else {
        return "Level 20 · Maximum".into();
    };
    let floor = thresholds[level.saturating_sub(1)];
    let span = u64::from(next - floor);
    let current = xp.saturating_sub(u64::from(floor));
    let filled = (current * width as u64 / span) as usize;
    format!(
        "Lv {level} [{}{}] {current}/{span} XP",
        "=".repeat(filled),
        " ".repeat(width - filled)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossed_thresholds_fill_before_the_next_span() {
        let mut levels = std::array::from_fn(|i| i as u32 * 100);
        levels[1] = 60;
        levels[2] = 145;
        for (xp, filling, expected) in [
            (50, false, "50/60"),
            (60, true, "60/60"),
            (106, false, "46/85"),
            (145, true, "85/85"),
            (1900, false, "Maximum"),
        ] {
            assert!(xp_bar(&levels, xp, 10, filling).contains(expected));
        }
    }
}
