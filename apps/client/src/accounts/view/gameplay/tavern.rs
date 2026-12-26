//! Keep navigation pinned while longer descriptions and receipts scroll.
use super::*;
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length},
        Layout,
    },
    widgets::{Cell as TableCell, Row, Table, TableState},
};
use unicode_segmentation::UnicodeSegmentation;

// A posting can share its opening words with a job at another destination.
// The detail pane always retains the complete description.
fn listing(title: &str, limit: usize) -> String {
    if title.width() <= limit {
        return title.to_owned();
    }
    let mut tail = "";
    for (index, _) in title.grapheme_indices(true).rev() {
        if title[index..].width() > limit / 3 {
            break;
        }
        tail = &title[index..];
    }
    format!(
        "{}…{tail}",
        sheet::fit(title, limit.saturating_sub(tail.width() + 1))
    )
}

pub(in crate::accounts::view) fn reading(
    frame: &mut Frame<'_>,
    area: Rect,
    lines: Lines,
    scroll: &Cell<usize>,
    t: &Theme,
) {
    let body = Paragraph::new(lines).wrap(Wrap { trim: true });
    let total = body.line_count(area.width);
    let overflow = total > usize::from(area.height) && area.height > 1;
    let [text, hint] = Layout::vertical([Fill(1), Length(u16::from(overflow))]).areas(area);
    let offset = scroll
        .get()
        .min(total.saturating_sub(usize::from(text.height)));
    scroll.set(offset);
    frame.render_widget(body.scroll((offset as u16, 0)), text);
    if overflow {
        scrollbar(
            frame,
            Rect::new(area.right(), area.y, 1, text.height).intersection(frame.area()),
            total,
            offset,
            t,
        );
        frame.render_widget(
            Line::styled(
                format!(
                    "PgUp/Dn  {}-{}/{total}",
                    offset + 1,
                    offset + usize::from(text.height)
                ),
                t.muted,
            ),
            hint,
        );
    }
}

impl Play {
    pub(super) fn journeys(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        home: &Tavern,
    ) -> Rect {
        let board = &home.board;
        let count = board.journeys.len();
        let spacious = area.height >= 18 && area.width >= 66;
        let gap = u16::from(spacious);
        let visible = area
            .height
            .saturating_sub(11 + gap)
            .max(1)
            .min(count as u16);
        let [heading, table, details] =
            Layout::vertical([Length(1 + gap), Length(3 + visible), Fill(1)]).areas(area);
        let table = panel(frame, table, t, "EXPEDITIONS", true);
        let [title, position] = Layout::horizontal([Fill(1), Length(16)]).areas(heading);
        frame.render_widget(
            Line::styled(
                if area.width >= 54 {
                    "ADVENTURE BOARD  /  Available expeditions"
                } else {
                    "Adventure board"
                },
                t.title,
            ),
            title,
        );
        let progress = if count > usize::from(visible) {
            format!("{} / {count}", self.journey + 1)
        } else {
            format!("{count} journeys")
        };
        frame.render_widget(Line::styled(progress, t.muted).right_aligned(), position);
        let compact = area.width < 58;
        let show_reward = area.width >= 40;
        let mut widths = vec![Fill(1), Length(3), Length(8)];
        let mut labels = vec!["Adventure", "Lv", "Threat"];
        if !compact {
            widths.insert(2, Length(5));
            labels.insert(2, "Rooms");
        }
        if show_reward {
            widths.push(Length(6));
            labels.push("Reward");
        }
        let spacing = if compact { 1 } else { 2 };
        let reserved = widths.iter().skip(1).fold(2, |sum, col| match col {
            Length(n) => sum + n + spacing,
            _ => sum,
        });
        let limit = usize::from(table.width.saturating_sub(reserved));
        let header = Row::new(labels).style(t.muted);
        let rows = board.journeys.iter().map(|c| {
            let color = match c.threat {
                0 => t.success,
                1 => t.title,
                2 => t.warning,
                _ => t.danger,
            };
            let title = if c.explore && !compact {
                format!("Explore · {}", c.name)
            } else {
                c.name.clone()
            };
            let mut cells = vec![
                TableCell::from(listing(&title, limit)),
                TableCell::from(if c.story {
                    format!("S{}", c.level)
                } else if c.explore && compact {
                    format!("E{}", c.level)
                } else {
                    c.level.to_string()
                }),
            ];
            if !compact {
                cells.push(TableCell::from(if c.story {
                    c.rooms.to_string()
                } else {
                    format!("~{}", c.rooms)
                }));
            }
            cells.push(TableCell::from(tier(c.threat)).style(color));
            if show_reward {
                cells.push(
                    TableCell::from(if c.bounty == 0 {
                        "—".to_string()
                    } else {
                        format!("{} g", c.bounty)
                    })
                    .style(t.warning),
                );
            }
            Row::new(cells).style(t.ink)
        });
        let table_widget = Table::new(rows, widths)
            .header(header)
            .column_spacing(spacing)
            .highlight_symbol("> ")
            .row_highlight_style(t.selected);
        let mut state = TableState::default().with_selected((count > 0).then_some(self.journey));
        frame.render_stateful_widget(table_widget, table, &mut state);
        #[cfg(target_arch = "wasm32")]
        self.targets.set(crate::Targets::new(
            Rect {
                y: table.y + 1,
                height: visible,
                ..table
            },
            state.offset(),
            1,
        ));

        details
    }
}

impl Play {
    pub(super) fn board(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        row: &CharacterRow,
        home: &Tavern,
        scroll: &Cell<usize>,
    ) {
        let board = &home.board;
        let s = &self.scene;
        let details = self.journeys(f, area, t, home);
        let Some(c) = board.journeys.get(self.journey) else {
            f.render_widget("No journeys available.", details);
            return;
        };
        let wide = details.width >= 62 && details.height >= 8 + home.party.len() as u16;
        let [left, right] = Layout::horizontal([
            Fill(1),
            Length(if wide {
                (details.width * 2 / 5).max(27)
            } else {
                0
            }),
        ])
        .spacing(1)
        .areas(details);
        let d = &board.destinations[usize::from(c.destination)];
        let mut info = vec![
            Line::styled(
                format!(
                    "Lv {} · {} opposition / {}",
                    c.level,
                    tier(c.threat),
                    c.name
                ),
                t.title,
            ),
            Line::styled(
                format!(
                    "{} · {}{} rooms{}",
                    d.family,
                    if c.story { "" } else { "~" },
                    c.rooms,
                    if c.explore {
                        " · Explore freely".into()
                    } else if c.bounty > 0 {
                        format!(" · {} gold", c.bounty)
                    } else {
                        String::new()
                    }
                ),
                t.warning,
            ),
        ];
        info.extend(paragraphs(&d.objective, t.ink));
        info.push(Line::styled(d.warning.clone(), t.muted));
        let warning = if !s.ailments.is_empty() {
            "Untreated conditions / rest [R]"
        } else if home.party.iter().any(|m| m.4 < m.5)
            || s.hp < s.max_hp
            || s.points < home.rest_points
        {
            "Rest available upstairs"
        } else {
            "Fully rested"
        };
        let mut readiness = vec![
            Line::styled(
                format!(
                    "{} AC {}  {}/{} wt",
                    crate::accounts::view::tonics(s.tonics),
                    s.armor,
                    home.load[0],
                    home.load[1]
                ),
                t.ink,
            ),
            Line::styled(
                format!(
                    "Lv {} / {} {}",
                    s.level,
                    if c.story {
                        "Story"
                    } else if c.explore {
                        "Explore"
                    } else {
                        "Quest"
                    },
                    c.level
                ),
                t.title,
            ),
            Line::styled(format!("Suggested {}", tier(home.suggested_tier)), t.title),
            Line::styled(warning, t.warning),
        ];
        for m in &home.party {
            let hp = format!("{}/{}", m.4, m.5);
            let width = if self.mode == ScreenMode::Prepare {
                area.width.min(58)
            } else {
                if wide { right.width } else { left.width }
            };
            let space = usize::from(width).saturating_sub(hp.len() + 7);
            let name = m.1.split_whitespace().next().unwrap_or(&m.1);
            let label = if space > m.2.len() + 4 {
                format!("{:.limit$} {}", name, m.2, limit = space - m.2.len() - 1)
            } else {
                format!("{name:.space$}")
            };
            readiness.push(Line::styled(
                format!("{} {label:<space$} {hp}", if m.3 { "B" } else { "F" }),
                t.ink,
            ));
        }
        let inner = if wide {
            panel(
                f,
                left,
                t,
                if c.story {
                    "STORY"
                } else if c.explore {
                    "EXPLORE"
                } else {
                    "QUEST"
                },
                false,
            )
        } else {
            left
        };
        let mut details_text = info.clone();
        if !wide {
            details_text.extend(readiness.iter().cloned());
        }
        let background = Cell::new(0);
        reading(
            f,
            inner,
            details_text,
            if self.mode == ScreenMode::Prepare {
                &background
            } else {
                scroll
            },
            t,
        );
        if wide {
            let inner = panel(f, right, t, "READINESS", false);
            let [bars, text] = Layout::vertical([Length(2), Fill(1)]).areas(inner);
            social::meters(f, bars, t, s);
            f.render_widget(Paragraph::new(readiness.clone()), text);
        }
        if self.mode == ScreenMode::Prepare {
            let extra = home.party.len() as u16 + u16::from(s.fatal.is_some());
            let picture = d
                .family_id
                .as_ref()
                .and_then(|id| Art::fit(t, &format!("family/{id}"), area, 70));
            let r = modal(
                f,
                area,
                t,
                if picture.is_some() { 130 } else { 68 },
                if picture.is_some() {
                    (18 + extra).max(23)
                } else {
                    18 + extra
                },
            );
            let inner = panel(f, r, t, "PREPARE EXPEDITION", true);
            let inner = if let Some(art) = picture {
                let [text, image] = Layout::horizontal([Fill(1), Length(60)])
                    .spacing(1)
                    .areas(inner);
                art.draw(f, image, t);
                text
            } else {
                inner
            };
            let compact = inner.height < 15 + extra || inner.width < 48;
            let [body, bars, notes, keys] = Layout::vertical([
                Fill(1),
                Length(2),
                Length(if compact { 0 } else { 5 + extra }),
                Length(1),
            ])
            .areas(inner);
            social::meters(f, bars, t, s);
            let mut notes_text = readiness;
            if let Some(limit) = s.fatal {
                notes_text.push(Line::styled(
                    format!("At {limit} wounds a companion dies on return."),
                    t.danger,
                ))
            }
            notes_text.push(if home.hardcore {
                Line::styled("Hardcore: death is permanent.", t.danger)
            } else {
                Line::styled(
                    if extra == 0 {
                        format!("{}  /  Solo", row.name)
                    } else {
                        format!("{} adventurers / Normal", home.party.len().max(1))
                    },
                    t.muted,
                )
            });
            let mut text = info;
            if compact {
                text.extend(notes_text);
            } else {
                f.render_widget(Paragraph::new(notes_text), notes);
            }
            reading(f, body, text, scroll, t);
            f.render_widget(
                Line::styled(
                    if keys.width >= 36 {
                        "[D] Depart   [C] Sheet   [Esc] Board"
                    } else {
                        "[D] Depart    [Esc] Cancel"
                    },
                    t.title,
                ),
                keys,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use protocol::{
        play::Journey,
        roster::{CharacterState, Sheet},
    };
    use ratatui::{Terminal, backend::TestBackend};
    #[test]
    fn repeated_job_titles_keep_the_destination_visible() {
        let a = listing("Find the lost cargo · Copper quay", 18);
        let b = listing("Find the lost cargo · Red mine", 18);
        assert!(a.starts_with("Find") && a.ends_with("quay"));
        assert!(b.starts_with("Find") && b.ends_with("mine"));
        assert_eq!(a.width(), 18);
        assert_eq!(b.width(), 18);
    }
    #[test]
    fn selected_journey_survives_resize_and_scroll() {
        let mut scene: Scene =
            serde_json::from_str(include_str!("../../../../../../tests/support/tavern.json"))
                .unwrap();
        let PlayState::Tavern(t) = &mut scene.state else {
            panic!()
        };
        t.board.destinations[0].objective = "Bring back evidence of the theft.".into();
        t.board.journeys = (0..24)
            .map(|id| Journey {
                story: id == 20,
                explore: id == 13,
                level: 10,
                referral: false,
                id,
                destination: 0,
                name: format!("Journey {id}"),
                rooms: 7,
                threat: 1,
                bounty: 100 + id as u16,
            })
            .collect();
        let sheet = Sheet {
            profile: None,
            id: "1".into(),
            attributes: [10; 6],
            pronouns: None,
            trained: 0,
            items: 0,
        };
        let row = CharacterRow {
            summary: None,
            id: sheet.id.clone(),
            name: "Tal".into(),
            race: None,
            class: None,
            level: Some(1),
            state: CharacterState::Active,
        };
        let mut play = Play::new(Box::new(scene), sheet);
        play.input(KeyCode::Char('b'));
        for (shortcut, expected) in [('e', 13), ('q', 0), ('s', 20)] {
            play.input(KeyCode::Char(shortcut));
            let PlayState::Tavern(t) = &play.scene.state else {
                panic!()
            };
            assert_eq!(t.board.journeys[play.journey].id, expected);
            assert_eq!(t.board.journeys[0].id, 13);
        }
        play.input(KeyCode::End);
        let theme = Theme::detect();
        let mut terminal = Terminal::new(TestBackend::new(76, 20)).unwrap();
        for (width, height) in [(76, 20), (42, 13), (156, 46), (76, 20)] {
            terminal.backend_mut().resize(width, height);
            terminal
                .draw(|f| play.draw_game(f, f.area(), &theme, &row, &Cell::new(0)))
                .unwrap();
            let buf = terminal.backend().buffer();
            let rows = buf
                .content
                .chunks(width.into())
                .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
                .collect::<Vec<_>>();
            assert!(
                rows.iter()
                    .any(|r| r.trim_start_matches(['│', '|', ' ']).starts_with("> ")
                        && r.contains("123 g")
                        && r.contains("Journey 23")),
                "{rows:?}"
            );
            assert!(rows.iter().any(|r| r.contains("Bring back evidence")));
        }
        assert_eq!(play.journey, 23);
        let PlayState::Tavern(t) = &mut play.scene.state else {
            panic!()
        };
        t.board.destinations[0].objective =
            "Families are stranded at a closed crossing. Establish a cordon to keep people out."
                .into();
        t.board.destinations[0].warning =
            "Hooks / Falling shale / Gardeners favor 10 / aid +50 XP".into();
        t.board.journeys[play.journey].name =
            "A Cordon for the Flooded Crossing · Blackwater Wharf".into();
        for mode in [ScreenMode::Board, ScreenMode::Prepare] {
            play.mode = mode;
            for (width, height) in [(80, 24), (42, 13), (120, 32)] {
                terminal.backend_mut().resize(width, height);
                let mut visible = String::new();
                for offset in (0..24).step_by(3) {
                    let scroll = Cell::new(offset);
                    terminal
                        .draw(|f| play.draw_game(f, f.area(), &theme, &row, &scroll))
                        .unwrap();
                    for cell in &terminal.backend().buffer().content {
                        visible.push_str(cell.symbol());
                    }
                    if scroll.get() < offset {
                        break;
                    }
                }
                for word in [
                    "Cordon",
                    "Blackwater",
                    "Wharf",
                    "Families",
                    "crossing.",
                    "cordon",
                    "out.",
                    "XP",
                    "Suggested",
                ] {
                    assert!(
                        visible.contains(word),
                        "{width}x{height} missing {word} in {visible}"
                    );
                }
            }
        }
    }
}
