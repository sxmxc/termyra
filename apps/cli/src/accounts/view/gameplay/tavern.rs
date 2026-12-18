//! Keep navigation pinned while longer descriptions and receipts scroll.
use super::super::super::play::service_info;
use super::*;
use protocol::play::Service;
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length, Percentage},
        Layout,
    },
    widgets::{Cell as TableCell, List, ListItem, ListState, Row, Table, TableState},
};

pub(super) fn reading(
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
    frame.render_widget(body.scroll((offset as u16, 0)), text);
    if overflow {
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
    pub(super) fn tavern(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        row: &CharacterRow,
        home: &Tavern,
        scroll: &Cell<usize>,
    ) {
        let s = &self.scene;
        let wide = area.width >= 66;
        let [main, divider, side] = Layout::horizontal([
            Fill(1),
            Length(if wide { 3 } else { 0 }),
            Percentage(if wide { 38 } else { 0 }),
        ])
        .areas(area);
        if wide {
            frame.render_widget(
                Paragraph::new(vec![
                    Line::styled(format!(" {} ", t.bar), t.edge);
                    usize::from(divider.height)
                ]),
                divider,
            );
            let mut pane = Pane::new(t, side.width.into());
            status(&mut pane, t, row, s);
            let mut lines = vec![];
            pane.spread(
                Pane::new(t, side.width.into()),
                &mut lines,
                side.height.into(),
                side.width.into(),
                &Cell::new(scroll.get()),
            );
            frame.render_widget(Paragraph::new(lines), side);
        }
        let count = home.services.len() as u16;
        let spacious = main.height >= 19 && wide;
        let step = if spacious { 2 } else { 1 };
        // On tall terminals keep services beside status and reserve room for long receipts.
        let intro_rows = (8 + 2 * s.log.len() as u16).min(18);
        let main = Rect {
            height: main.height.min(2 + intro_rows + 1 + count * step + 2),
            ..main
        };
        let [heading, description, label, choices, hint] = Layout::vertical([
            Length(2),
            Fill(1),
            Length(1),
            Length(count * step),
            Length(if main.height >= 14 { 2 } else { 1 }),
        ])
        .areas(main);
        let location = Line::styled(format!("{}  /  Tavern", s.location), t.title);
        let safe = if wide {
            "Safe location".to_string()
        } else {
            format!(
                "HP {}/{}  {} {}/{}  AC {}",
                s.hp, s.max_hp, s.resource, s.points, s.capacity, s.armor
            )
        };
        frame.render_widget(
            Paragraph::new(vec![location, Line::styled(safe, t.success)]),
            heading,
        );
        let mut intro = vec![];
        if description.height >= 6 {
            intro.push(Line::default())
        }
        if home.rested {
            intro.push(Line::styled("Rest complete. HP restored.", t.success))
        }
        intro.extend(s.log.iter().map(|event| Line::styled(event.clone(), t.ink)));
        intro.push(Line::styled(s.description.clone(), t.ink));
        if !wide {
            intro.push(Line::styled(
                format!(
                    "{}  /  Solo  /  {} gold  /  {} tonics",
                    row.name, s.gold, s.tonics
                ),
                t.muted,
            ))
        }
        reading(frame, description, intro, scroll, t);
        frame.render_widget(Line::styled("SERVICES", t.title), label);
        let services = List::new(home.services.iter().flat_map(|service| {
            let (key, name, _) = service_info(*service);
            let row = ListItem::new(Line::from(vec![
                Span::styled(format!("[{}] ", key.to_ascii_uppercase()), t.title),
                Span::styled(name, t.ink),
            ]));
            // Keep the gap outside the selected item so reverse video covers one line.
            std::iter::once(row).chain(spacious.then(|| ListItem::new("")))
        }))
        .highlight_symbol("> ")
        .highlight_style(t.selected);
        let mut state = ListState::default().with_selected(Some(self.service * usize::from(step)));
        frame.render_stateful_widget(services, choices, &mut state);
        #[cfg(target_arch = "wasm32")]
        self.targets
            .set(crate::Targets::new(choices, state.offset(), step));
        let detail = match home.services[self.service] {
            Service::Board => format!("Browse {} expeditions", home.board.contracts.len()),
            Service::Rest => format!(
                "{} hours / {} gold",
                home.rest_seconds / 3600,
                home.rest_gold
            ),
            other => service_info(other).2.into(),
        };
        frame.render_widget(
            Paragraph::new(detail)
                .style(t.muted)
                .wrap(Wrap { trim: true }),
            hint,
        );
    }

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
            .saturating_sub(10 + gap * 3)
            .max(1)
            .min(count as u16);
        let [heading, table, _, rule, _, details] = Layout::vertical([
            Length(1 + gap),
            Length(1 + gap + visible),
            Length(gap),
            Length(1),
            Length(gap),
            Fill(1),
        ])
        .areas(area);
        let table = if spacious {
            let r = Rect::new(
                table.x,
                table.y.saturating_sub(1),
                table.width,
                table.height + 1,
            );
            panel(frame, r, t, "EXPEDITIONS", true)
        } else {
            table
        };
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
                TableCell::from(c.rooms.to_string()),
                TableCell::from(tier(c.threat)).style(color),
                TableCell::from(format!("{} g", c.bounty)).style(t.warning),
            ];
            if !compact {
                cells.insert(0, TableCell::from(board.theme.as_str()))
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
        frame.render_widget(t.divider(area.width.into()), rule);
        details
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
                id,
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
