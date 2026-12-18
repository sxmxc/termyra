//! Map coordinates are relative to the hero. Only visited rooms and legal exits arrive.
use super::{social::meters, *};
use protocol::play::{ChoiceView, Move};
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length, Percentage},
        Layout,
    },
    widgets::Clear,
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
            let actors_height = if body.height >= 22 { 9 } else { 7 };
            let [actors, order, log, actions] = Layout::vertical([
                Length(actors_height),
                Length(1),
                Fill(1),
                Length(choices.len() as u16),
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
                Line::styled(format!("> {}  AC {}", row.name, s.armor), t.success),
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
            if s.log.is_empty() {
                f.render_widget(
                    Line::styled(
                        format!("Round {} · {} is ready.", b.round, row.name),
                        t.success,
                    ),
                    log,
                );
            }
            tavern::reading(
                f,
                log,
                s.log
                    .iter()
                    .map(|v| Line::styled(v.clone(), t.ink))
                    .collect(),
                scroll,
                t,
            );
            f.render_widget(Paragraph::new(options.collect::<Vec<_>>()), actions);
            if matches!(self.mode, ScreenMode::Ability | ScreenMode::Item) {
                let ability = self.mode == ScreenMode::Ability;
                let selected = if ability { Move::Ability } else { Move::Drink };
                let r = area.centered(Length(46), Length(11));
                f.buffer_mut().set_style(area, Style::new().fg(t.edge));
                f.render_widget(Clear, r);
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
                        b.ability, b.cost, s.resource, b.effect, b.enemy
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
            let [text, actions, events] =
                Layout::vertical([Length(4), Length(choices.len() as u16), Fill(1)]).areas(left);
            f.render_widget(
                Paragraph::new(s.description.as_str()).wrap(Wrap { trim: true }),
                text,
            );
            f.render_widget(Paragraph::new(options.collect::<Vec<_>>()), actions);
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
            let [grid, legend, bars, objective] =
                Layout::vertical([Fill(1), Length(1), Length(2), Length(5)]).areas(right);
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
