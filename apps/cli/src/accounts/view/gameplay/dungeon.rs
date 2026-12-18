//! Map coordinates are relative to the hero. Only visited rooms and legal exits arrive.
use super::{social::meters, *};
use protocol::play::{ChoiceView, Move};
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length, Percentage},
        Layout,
    },
    widgets::{List, ListState},
};
fn map(f: &mut Frame<'_>, area: Rect, t: &Theme, seen: &[[i16; 2]], choices: &[ChoiceView]) {
    let mut rooms = seen.to_vec();
    for c in choices {
        let delta = match c.action {
            Move::North => [0, -1],
            Move::South => [0, 1],
            Move::East => [1, 0],
            Move::West => [-1, 0],
            _ => continue,
        };
        if !rooms.contains(&delta) {
            rooms.push(delta)
        }
    }
    for (i, &[x, y]) in rooms.iter().enumerate() {
        let col = i32::from(area.width) / 2 + i32::from(x) * 5 - 1;
        let row = i32::from(area.height) / 2 + i32::from(y) * 2;
        if col < 0 || col + 3 > area.width.into() || row < 0 || row >= area.height.into() {
            continue;
        }
        let r = Rect::new(area.x + col as u16, area.y + row as u16, 3, 1);
        let (glyph, color) = if [x, y] == [0, 0] {
            ("[@]", t.title)
        } else if i == 0 {
            ("[E]", t.success)
        } else if i >= seen.len() {
            ("[?]", t.muted)
        } else {
            ("[o]", t.ink)
        };
        f.render_widget(Line::styled(glyph, color), r);
        let linked = |other| {
            rooms.contains(&other)
                && (seen.contains(&[x, y]) && seen.contains(&other)
                    || [x, y] == [0, 0]
                    || other == [0, 0])
        };
        if r.right() + 2 <= area.right() && linked([x + 1, y]) {
            f.render_widget(Line::styled("--", t.muted), Rect::new(r.right(), r.y, 2, 1))
        }
        if r.bottom() < area.bottom() && linked([x, y + 1]) {
            f.render_widget(
                Line::styled("|", t.muted),
                Rect::new(r.x + 1, r.bottom(), 1, 1),
            )
        }
    }
}
impl Play {
    pub(super) fn dungeon(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        row: &CharacterRow,
        scroll: &Cell<usize>,
    ) {
        let s = &self.scene;
        let PlayState::Expedition {
            details,
            choices,
            map: seen,
            battle,
        } = &s.state
        else {
            return;
        };
        let [heading, body] = Layout::vertical([Length(2), Fill(1)]).areas(area);
        let options = choices
            .iter()
            .enumerate()
            .map(|(i, c)| Line::styled(format!("[{}] {}", i + 1, c.label), t.action));
        if let Some(b) = battle {
            f.render_widget(
                Line::styled(
                    format!("COMBAT   /   Round {} · Your turn", b.round),
                    t.title,
                ),
                heading,
            );
            let actors_height = if body.height >= 22 { 8 } else { 6 };
            let [actors, order, log, actions] = Layout::vertical([
                Length(actors_height),
                Length(1),
                Fill(1),
                Length(choices.len() as u16 + 2),
            ])
            .areas(body);
            let [enemy, hero] = Layout::horizontal([Fill(1), Percentage(38)])
                .spacing(1)
                .areas(actors);
            let left = panel(f, enemy, t, "ENEMIES", true);
            let intent = if b.charged {
                "Charged blow · Defend to block"
            } else {
                "Attack"
            };
            f.render_widget(
                Paragraph::new(vec![
                    Line::styled("TARGET          HP       DEFENSE", t.muted),
                    Line::styled(
                        format!("> {}   {}/{}    AC {}", b.enemy, b.hp, b.maximum, b.defense),
                        t.selected,
                    ),
                    Line::styled(format!("Intent   {intent}"), t.warning),
                ]),
                left,
            );
            let right = panel(f, hero, t, "HERO", false);
            let [who, hp] = Layout::vertical([Length(1), Fill(1)]).areas(right);
            f.render_widget(
                Line::styled(format!("{}  AC {}", row.name, s.armor), t.success),
                who,
            );
            meters(f, hp, t, s);
            let mut turns = [
                format!("You ({})", b.initiative[0]),
                format!("{} ({})", b.enemy, b.initiative[1]),
            ];
            if b.enemy_first {
                turns.reverse()
            }
            f.render_widget(
                Line::styled(
                    format!(
                        "Initiative   {}    /   {} tonics",
                        turns.join(" > "),
                        s.tonics
                    ),
                    t.muted,
                ),
                order,
            );
            let log = panel(f, log, t, "COMBAT LOG", false);
            let mut events = s
                .log
                .iter()
                .map(|v| {
                    let style = if v.contains("miss") {
                        t.muted
                    } else if v.contains("damage") || v.contains("hit") {
                        t.danger
                    } else if v.contains("heal") {
                        t.success
                    } else {
                        t.ink
                    };
                    Line::styled(v.clone(), style)
                })
                .collect::<Vec<_>>();
            if events.is_empty() {
                events.push(Line::styled(
                    format!("Round {} · {} is ready.", b.round, row.name),
                    t.success,
                ))
            }
            tavern::reading(f, log, events, scroll, t);
            let [list, context] = Layout::horizontal([Percentage(50), Fill(1)])
                .spacing(1)
                .areas(actions);
            let list = panel(f, list, t, "ACTIONS", true);
            let mut state = ListState::default().with_selected(Some(self.action));
            f.render_stateful_widget(
                List::new(options)
                    .highlight_symbol("> ")
                    .highlight_style(t.selected),
                list,
                &mut state,
            );
            let detail = choices
                .get(self.action)
                .map(|choice| match choice.action {
                    Move::Ability => format!(
                        "{} · {} {}\n{}\nTarget   {}",
                        b.ability,
                        b.cost,
                        social::resource(&s.resource),
                        b.effect,
                        b.enemy
                    ),
                    Move::Drink => format!("{} tonics   /   Target   {}", s.tonics, row.name),
                    Move::Defend => "Defend against the next attack".into(),
                    Move::Attack => format!("Attack {}   /   AC {}", b.enemy, b.defense),
                    _ => choice.label.clone(),
                })
                .unwrap_or_default();
            let context = panel(f, context, t, "DETAIL", false);
            f.render_widget(Paragraph::new(detail).wrap(Wrap { trim: true }), context);
            if matches!(self.mode, ScreenMode::Ability | ScreenMode::Item) {
                let ability = self.mode == ScreenMode::Ability;
                let selected = if ability { Move::Ability } else { Move::Drink };
                let r = modal(f, area, t, 46, 11);
                let inner = panel(
                    f,
                    r,
                    t,
                    if ability { "CLASS ABILITY" } else { "ITEMS" },
                    true,
                );
                let label = choices
                    .iter()
                    .find(|c| c.action == selected)
                    .map(|c| c.label.clone())
                    .unwrap_or_else(|| "Unavailable this turn".into());
                let description = if ability {
                    format!(
                        "{} · {} {}\n{}\nTarget   {}",
                        b.ability,
                        b.cost,
                        social::resource(&s.resource),
                        b.effect,
                        b.enemy
                    )
                } else {
                    format!("{} tonics   /   Target   {}", s.tonics, row.name)
                };
                f.render_widget(
                    Paragraph::new(
                        vec![
                            Line::styled(format!("> {label}"), t.selected),
                            Line::default(),
                        ]
                        .into_iter()
                        .chain(description.lines().map(|l| Line::styled(l, t.ink)))
                        .collect::<Vec<_>>(),
                    )
                    .wrap(Wrap { trim: true }),
                    inner,
                )
            }
        } else {
            f.render_widget(Line::styled("EXPLORATION", t.title), heading);
            let [room, side] = Layout::horizontal([Fill(1), Percentage(39)])
                .spacing(1)
                .areas(body);
            let left = panel(f, room, t, &s.location, true);
            let [text, objective, actions, events, bars] = Layout::vertical([
                Length(3),
                Length(4),
                Length(choices.len() as u16),
                Fill(1),
                Length(2),
            ])
            .areas(left);
            f.render_widget(
                Paragraph::new(s.description.as_str()).wrap(Wrap { trim: true }),
                text,
            );
            for (i, c) in choices.iter().take(actions.height as usize).enumerate() {
                let movement = matches!(
                    c.action,
                    Move::North | Move::South | Move::East | Move::West
                );
                f.render_widget(
                    Line::styled(
                        format!("[{}] {}", i + 1, c.label),
                        if movement { t.title } else { t.warning },
                    ),
                    Rect::new(actions.x, actions.y + i as u16, actions.width, 1),
                );
            }
            tavern::reading(
                f,
                events,
                s.log
                    .iter()
                    .map(|v| Line::styled(v.clone(), t.ink))
                    .collect(),
                scroll,
                t,
            );
            let right = panel(f, side, t, "DISCOVERED MAP", false);
            let [grid, legend] = Layout::vertical([Fill(1), Length(1)]).areas(right);
            map(f, grid, t, seen, choices);
            f.render_widget(Line::styled("@ You  E Entry  ? Fog", t.muted), legend);
            meters(f, bars, t, s);
            f.render_widget(
                Paragraph::new(details.join("\n"))
                    .style(t.warning)
                    .wrap(Wrap { trim: true }),
                objective,
            )
        }
    }
}
