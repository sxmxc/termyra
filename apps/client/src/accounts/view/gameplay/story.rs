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
        let area = Art::beside(f, t, "lastbridge", area, 74);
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
    fn journal(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) {
        let r = &self.reading;
        let section = r.section;
        let pages = self.pages(section);
        let selected = r.entries[section];
        let [tabs, body] = Layout::vertical([Length(2), Fill(1)]).areas(area);
        let labels = ["Active", "Completed", "Discoveries", "People", "Bestiary"];
        let tabs_line = labels
            .iter()
            .enumerate()
            .map(|(i, label)| {
                if section == i {
                    Span::styled(format!("[{label}] "), t.selected)
                } else {
                    Span::styled(format!(" {label}  "), t.muted)
                }
            })
            .collect::<Vec<_>>();
        let line = Line::from(tabs_line);
        if line.width() > usize::from(tabs.width) {
            f.render_widget(
                Line::styled(
                    format!("< {} / 5  [{}] >", section + 1, labels[section]),
                    t.selected,
                ),
                tabs,
            );
        } else {
            f.render_widget(line, tabs);
        }
        let compact = r.compact.get();
        let Some(page) = pages.get(selected) else {
            f.render_widget(
                Line::styled(
                    [
                        "No current undertakings.",
                        "No completed work yet.",
                        "No discoveries yet.",
                        "You have not met anyone yet.",
                        "You have not encountered any creatures yet.",
                    ][section],
                    t.muted,
                ),
                body,
            );
            return;
        };
        let [list, detail] = if compact {
            [body, body]
        } else {
            Layout::horizontal([
                Percentage(if page.art.is_some() { 29 } else { 38 }),
                Fill(1),
            ])
            .spacing(2)
            .areas(body)
        };
        if !compact || !r.detail {
            let rows = pages.iter().enumerate().map(|(i, page)| {
                let mut lines = vec![];
                if i == 0 || pages[i - 1].group != page.group {
                    lines.push(Line::styled(page.group, t.title));
                }
                let width = usize::from(list.width.saturating_sub(2));
                let mut label = Pane::new(t, width);
                label.text(page.title, t.ink);
                let more = label.lines.len() > 2;
                for (n, line) in label.lines.into_iter().take(2).enumerate() {
                    let mut text = line.to_string();
                    if n == 1 && more {
                        let prefix = sheet::fit(&text, width.saturating_sub(1));
                        text = format!("{}…", prefix.trim_end());
                    }
                    let marker = if i == selected && n == 0 { ">" } else { " " };
                    lines.push(Line::styled(
                        format!("{marker} {text}"),
                        if i == selected {
                            t.selected
                        } else {
                            t.ink.into()
                        },
                    ));
                }
                ratatui::widgets::ListItem::new(lines)
            });
            let mut state = ListState::default().with_selected(Some(selected));
            f.render_stateful_widget(List::new(rows), list, &mut state);
            if compact {
                return;
            }
        }
        let detail = if let Some(id) = &page.art {
            Art::beside(f, t, id, detail, 40)
        } else {
            detail
        };
        let mut lines = vec![Line::styled(page.group.to_owned(), t.muted)];
        if let Some(ch) = page.chapter {
            lines.push(Line::styled(ch.to_owned(), t.title));
        }
        lines.push(Line::styled(
            page.title.to_owned(),
            if section == 0 { t.warning } else { t.ink },
        ));
        for fact in &page.facts {
            lines.push(Line::styled(fact.clone(), t.ink));
        }
        for (label, text) in &page.body {
            lines.push(Line::default());
            if !label.is_empty() {
                lines.push(Line::styled(*label, t.title));
            }
            lines.extend(paragraphs(text, t.ink));
        }
        reading(f, detail, lines, &r.offsets[section], t);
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
        let [list, details] = Layout::vertical([
            Fill(1),
            Length(if depth < area.height.saturating_sub(2) {
                depth
            } else {
                area.height / 2
            }),
        ])
        .areas(area);
        self.choices(
            f,
            list,
            t,
            people
                .iter()
                .map(|p| {
                    if self.scene.story.visitors.contains(&p.0) {
                        format!("{} · Visiting", p.1)
                    } else {
                        p.1.clone()
                    }
                })
                .collect(),
            self.reading.person,
        );
        if let Some(p) = people.get(self.reading.person) {
            reading(f, details, paragraphs(&p.2, t.ink), &self.reading.scroll, t);
        }
    }
    fn choices(&self, f: &mut Frame<'_>, area: Rect, t: &Theme, labels: Vec<String>, index: usize) {
        let heights = labels
            .iter()
            .map(|s| choice_height(s, area.width))
            .collect::<Vec<_>>();
        let mut first = 0;
        let mut used = heights.iter().take(index + 1).sum::<u16>();
        while used > area.height && first < index && first < heights.len() {
            used -= heights[first];
            first += 1;
        }
        let mut y = area.y;
        for (i, (label, height)) in labels.into_iter().zip(heights).enumerate().skip(first) {
            if y + height > area.bottom() {
                break;
            }
            let row = Rect::new(area.x, y, area.width, height);
            let style = if i == index { t.selected } else { t.ink.into() };
            let [marker, body] = Layout::horizontal([Length(2), Fill(1)]).areas(row);
            f.render_widget(
                Paragraph::new(if i == index { "> " } else { "" }).style(style),
                marker,
            );
            f.render_widget(
                Paragraph::new(label.as_str())
                    .wrap(Wrap { trim: true })
                    .style(style),
                body,
            );
            if self.social.focus == crate::accounts::social::Focus::Game {
                self.social
                    .targets
                    .borrow_mut()
                    .push((row, label, format!("story:{i}")));
            }
            y += height;
        }
    }
    pub(super) fn story_panel(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) {
        let story = &self.scene.story;
        if let Some(d) = &story.dialogue {
            let area = panel(f, area, t, &d.speaker, true);
            let area = Art::beside(f, t, &format!("npc/{}", d.person), area, 68);
            let choices: Vec<_> = d
                .responses
                .iter()
                .enumerate()
                .map(|(i, (_, label, skill))| match skill {
                    Some(skill) => format!("{}. [{skill}] {label}", i + 1),
                    None => format!("{}. {label}", i + 1),
                })
                .collect();
            // The numbered row includes the skill and wraps inside its marker.
            // Always give the selected reply enough room to be read in place.
            let option_rows = if choices.is_empty() {
                1
            } else {
                let selected = choices
                    .get(self.reading.reply)
                    .map_or(0, |label| choice_height(label, area.width));
                let rows = choices
                    .iter()
                    .map(|label| choice_height(label, area.width))
                    .sum::<u16>();
                rows.min((area.height / 3).max(selected))
            };
            let [body, options] = Layout::vertical([Fill(1), Length(option_rows)]).areas(area);
            let mut lines: Vec<_> = self
                .reading
                .history
                .iter()
                .flat_map(|s| paragraphs(s, t.muted))
                .collect();
            if !lines.is_empty() {
                lines.push(Line::styled("─", t.title));
            }
            // Begin at the first line of a long answer. Short replies still
            // leave the selected question and earlier context in view.
            if self.reading.scroll.get() == usize::MAX {
                let rows = lines
                    .iter()
                    .map(|line| {
                        Paragraph::new(line.clone())
                            .wrap(Wrap { trim: true })
                            .line_count(body.width)
                    })
                    .sum();
                self.reading.scroll.set(rows);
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
                    Speech(_) | Guest { .. } => t.ink,
                    Action(_) | Narration(_) => t.muted,
                    PlayerAction(_) | PlayerSpeech(_) => t.title,
                };
                lines.extend(paragraphs(
                    &match line {
                        Guest { speaker, text } => format!("{speaker} · “{text}”"),
                        Speech(text) => format!("“{text}”"),
                        _ => crate::accounts::play::conversation_line(line, &d.speaker),
                    },
                    style,
                ));
            }
            reading(f, body, lines, &self.reading.scroll, t);
            if choices.is_empty() {
                f.render_widget(Line::styled("[Enter] Leave", t.title), options);
            } else {
                self.choices(f, options, t, choices, self.reading.reply);
            }
        } else if self.reading.journal {
            let area = panel(f, area, t, "JOURNAL", true);
            self.journal(f, area, t);
        } else {
            let area = panel(f, area, t, "PEOPLE", true);
            self.contacts(f, area, t);
        }
    }
}

fn choice_height(label: &str, width: u16) -> u16 {
    Paragraph::new(label)
        .wrap(Wrap { trim: true })
        .line_count(width.saturating_sub(2)) as u16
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
    fn tavern() -> Play {
        Play::new(
            serde_json::from_str(include_str!("../../../../../../tests/support/tavern.json"))
                .unwrap(),
            protocol::roster::Sheet {
                profile: None,
                id: "1".into(),
                attributes: [10; 6],
                pronouns: None,
                items: 0,
                trained: 0,
            },
        )
    }

    #[test]
    fn bestiary_distinguishes_unknown_traits_from_observed_damage() {
        use protocol::play::{Affinity, Element, JournalEntry, Role};
        let mut p = tavern();
        p.scene.story.journal = vec![JournalEntry::Creature {
            species: "moth".into(),
            name: "Shroud Moth".into(),
            role: Role::Controller,
            ranged: false,
            known: vec![],
        }];
        let facts = p.pages(4)[0].facts.join(" ");
        assert!(facts.contains("haven’t seen") && !facts.contains("Sonic"));
        let JournalEntry::Creature { known, .. } = &mut p.scene.story.journal[0] else {
            unreachable!()
        };
        known.push((Element::Sonic, Affinity::Weak));
        let facts = p.pages(4)[0].facts.join(" ");
        assert!(facts.contains("Weak to Sonic damage.") && !facts.contains("haven’t seen"));
    }

    #[test]
    fn selected_reply_wraps_once_with_its_skill_and_pointer_target() {
        use protocol::play::{Dialogue, Utterance};
        use ratatui::{Terminal, backend::TestBackend};
        let mut p = tavern();
        p.scene.story.dialogue = Some(Dialogue {
            person: 1,
            speaker: "Guide".into(),
            roll: None,
            lines: vec![Utterance::Speech("Ready?".into())],
            responses: vec![
                ("yes".into(), "Yes.".into(), None),
                ("wait".into(), "Wait until the water falls low enough to see the stone steps on the other side of the channel.".into(), Some("Survival".into())),
            ],
        });
        assert!(p.read_input(crate::accounts::KeyCode::Down).is_none());
        let theme = Theme::detect();
        for (width, height) in [(36, 14), (80, 24), (120, 32)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            p.social.targets.borrow_mut().clear();
            let frame = terminal
                .draw(|f| p.story_panel(f, f.area(), &theme))
                .unwrap();
            let grid = frame
                .buffer
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            for text in ["Ready?", "> 2. [Survival]", "Wait", "channel."] {
                assert_eq!(grid.matches(text).count(), 1, "{grid}");
            }
            assert!(
                p.social
                    .targets
                    .borrow()
                    .iter()
                    .any(|(row, label, action)| {
                        action == "story:1"
                            && label.ends_with("channel.")
                            && row.height == choice_height(label, row.width)
                    })
            );
        }
    }

    #[test]
    fn every_opening_can_be_read_on_a_compact_grid() {
        use ratatui::{Terminal, backend::TestBackend};
        let story = |directory: &str| {
            std::fs::read_dir(format!("../../content/{directory}"))
                .unwrap()
                .map(|entry| {
                    let mut path = entry.unwrap().path();
                    if directory == "classes" {
                        path.push("class.json");
                    }
                    let v: serde_json::Value =
                        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
                    v["opening"].as_str().unwrap().to_owned()
                })
                .collect::<Vec<_>>()
        };
        let (races, jobs, classes) = (story("races"), story("backgrounds"), story("classes"));
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let theme = Theme::detect();
        let mut p = tavern();
        p.reading.revealed = 2;
        p.scene.story.opening = true;
        let mut count = 0;
        for race in &races {
            for job in &jobs {
                for class in &classes {
                    p.scene.story.prologue = Some([race.clone(), job.clone(), class.clone()]);
                    assert!(p.scene.valid());
                    p.reading.scroll.set(usize::MAX);
                    let frame = terminal.draw(|f| p.opening(f, f.area(), &theme)).unwrap();
                    let grid = frame
                        .buffer
                        .content
                        .chunks(80)
                        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                        .collect::<Vec<_>>()
                        .join(" ");
                    let tail = class.split_whitespace().last().unwrap();
                    assert!(
                        grid.contains(tail) && grid.contains("Enter the Tin Bell"),
                        "{grid}"
                    );
                    count += 1;
                }
            }
        }
        assert_eq!(count, 864);
    }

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
