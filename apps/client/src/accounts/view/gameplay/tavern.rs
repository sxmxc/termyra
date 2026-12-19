//! Keep navigation pinned while longer descriptions and receipts scroll.
use super::*;
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length, Percentage},
        Layout,
    },
    widgets::{Cell as TableCell, Row, Table, TableState},
};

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
    pub(super) fn contracts(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        home: &Tavern,
    ) -> Rect {
        let board = &home.board;
        let count = board.contracts.len();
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
                    "DUNGEON BOARD  /  Available expeditions"
                } else {
                    "Dungeon board"
                },
                t.title,
            ),
            title,
        );
        let progress = if count > usize::from(visible) {
            format!("{} / {count}", self.contract + 1)
        } else {
            format!("{count} contracts")
        };
        frame.render_widget(Line::styled(progress, t.muted).right_aligned(), position);
        let compact = area.width < 49;
        let mut widths = vec![Length(6), Fill(1), Length(9)];
        let mut labels = vec!["Rooms", "Threat", "Bounty"];
        if !compact {
            widths.insert(0, Percentage(43));
            labels.insert(0, "Dungeon")
        }
        let header = Row::new(labels).style(t.muted);
        let rows = board.contracts.iter().map(|c| {
            let color = match c.threat {
                0 => t.success,
                1 => t.title,
                2 => t.warning,
                _ => t.danger,
            };
            let mut cells = vec![
                TableCell::from(if c.destination.is_some() {
                    format!("~{}", c.rooms)
                } else {
                    c.rooms.to_string()
                }),
                TableCell::from(tier(c.threat)).style(color),
                TableCell::from(format!("{} g", c.bounty)).style(t.warning),
            ];
            if !compact {
                cells.insert(
                    0,
                    TableCell::from(if c.destination.is_some() {
                        c.name.as_str()
                    } else {
                        board.theme.as_str()
                    }),
                )
            }
            Row::new(cells).style(t.ink)
        });
        let table_widget = Table::new(rows, widths)
            .header(header)
            .column_spacing(if compact { 1 } else { 3 })
            .highlight_symbol("> ")
            .row_highlight_style(t.selected);
        let mut state = TableState::default().with_selected((count > 0).then_some(self.contract));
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
    ) {
        let board = &home.board;
        let s = &self.scene;
        let details = self.contracts(f, area, t, home);
        let Some(c) = board.contracts.get(self.contract) else {
            f.render_widget("No contracts available.", details);
            return;
        };
        let wide = details.width >= 62;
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
        let info = if let Some(d) = c
            .destination
            .and_then(|idx| board.destinations.get(usize::from(idx)))
        {
            vec![
                Line::styled(format!("{} / {}", c.name, tier(c.threat)), t.title),
                Line::styled(
                    format!("{} · ~{} rooms · {} gold", d.family, c.rooms, c.bounty),
                    t.warning,
                ),
                Line::styled(
                    if c.referral {
                        "Ally referral · job only / no keeper / easier terms".into()
                    } else {
                        format!("{} {}", d.objective, d.boss)
                    },
                    t.ink,
                ),
                Line::styled(d.warning.clone(), t.muted),
            ]
        } else {
            vec![
                Line::styled(format!("{} / {}", board.theme, tier(c.threat)), t.title),
                Line::styled(format!("Objective   Defeat {}", board.boss), t.ink),
                Line::styled(
                    format!("{} rooms   /   {} gold", c.rooms, c.bounty),
                    t.warning,
                ),
                Line::styled(
                    format!("Known foes   {}", board.inhabitants.join(", ")),
                    t.muted,
                ),
            ]
        };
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
        let band = match c.threat.cmp(&home.suggested_tier) {
            std::cmp::Ordering::Less => "Easier",
            std::cmp::Ordering::Equal => "Matched",
            std::cmp::Ordering::Greater => "Stretch",
        };
        let mut readiness = vec![
            Line::styled(
                format!(
                    "{} tonics AC {}  {}/{} wt",
                    s.tonics, s.armor, home.load[0], home.load[1]
                ),
                t.ink,
            ),
            Line::styled(format!("Lv {} / {band}", s.level), t.title),
            Line::styled(warning, t.warning),
        ];
        for m in &home.party {
            let hp = format!("{}/{}", m.4, m.5);
            let width = if self.mode == ScreenMode::Prepare {
                area.width.min(58)
            } else {
                right.width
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
            panel(f, left, t, "CONTRACT", false)
        } else {
            left
        };
        f.render_widget(
            Paragraph::new(info.clone()).wrap(Wrap { trim: true }),
            inner,
        );
        if wide {
            let inner = panel(f, right, t, "READINESS", false);
            let [bars, text] = Layout::vertical([Length(2), Fill(1)]).areas(inner);
            social::meters(f, bars, t, s);
            f.render_widget(Paragraph::new(readiness.clone()), text);
        }
        if self.mode == ScreenMode::Prepare {
            let extra = home.party.len() as u16 + u16::from(s.fatal.is_some());
            let r = modal(f, area, t, 68, 17 + extra);
            let inner = panel(f, r, t, "PREPARE EXPEDITION", true);
            let [body, bars, notes, keys] =
                Layout::vertical([Fill(1), Length(2), Length(4 + extra), Length(1)]).areas(inner);
            f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }), body);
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
            f.render_widget(Paragraph::new(notes_text), notes);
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
        play::Contract,
        roster::{CharacterState, Sheet},
    };
    use ratatui::{Terminal, backend::TestBackend};
    #[test]
    fn selected_contract_survives_resize_and_scroll() {
        let mut scene: Scene =
            serde_json::from_str(include_str!("../../../../../../tests/support/tavern.json"))
                .unwrap();
        let PlayState::Tavern(t) = &mut scene.state else {
            panic!()
        };
        t.board.contracts = (0..24)
            .map(|id| Contract {
                referral: false,
                id,
                destination: None,
                name: String::new(),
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
                        && r.contains("123 g")),
                "{rows:?}"
            );
            assert!(rows.iter().any(|r| r.contains("Objective")));
        }
        assert_eq!(play.contract, 23);
    }
}
