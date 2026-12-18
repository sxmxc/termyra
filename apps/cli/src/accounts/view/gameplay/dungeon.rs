//! Map coordinates are relative to the hero. Only visited rooms and legal exits arrive.
use super::{social::meters, *};
use protocol::play::{Exploration, Link, Move};
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length, Percentage},
        Layout,
    },
    widgets::{List, ListState},
};
fn map(
    f: &mut Frame<'_>,
    area: Rect,
    t: &Theme,
    seen: &[[i16; 2]],
    e: &Exploration,
    expanded: bool,
) {
    let mut points = seen.to_vec();
    for &(a, b, _) in &e.links {
        for p in [a, b] {
            if !points.contains(&p) {
                points.push(p)
            }
        }
    }
    let center = |axis: usize| {
        if !expanded {
            return 0;
        }
        let iter = points.iter().map(|p| p[axis]);
        iter.clone().min().unwrap_or(0) + iter.max().unwrap_or(0)
    };
    let (cx, cy) = (center(0), center(1));
    let cell = |x: i16, y: i16| {
        let (x, y) = (
            area.width as i16 / 2 + 2 * x - cx,
            area.height as i16 / 2 + 2 * y - cy,
        );
        (x >= 0 && y >= 0 && x < area.width as i16 && y < area.height as i16)
            .then(|| Rect::new(area.x + x as u16, area.y + y as u16, 1, 1))
    };
    for &(a, b, link) in &e.links {
        let x = area.width as i16 / 2 + a[0] + b[0] - cx;
        let y = area.height as i16 / 2 + a[1] + b[1] - cy;
        if x >= 0 && y >= 0 && x < area.width as i16 && y < area.height as i16 {
            let (glyph, color) = match link {
                Link::Secret => (":", t.magic),
                Link::Locked => ("+", t.warning),
                Link::Open => (if a[0] == b[0] { "|" } else { "-" }, t.muted),
            };
            f.render_widget(
                Line::styled(glyph, color),
                Rect::new(area.x + x as u16, area.y + y as u16, 1, 1),
            )
        }
    }
    for p in points {
        let Some(r) = cell(p[0], p[1]) else { continue };
        let c = if p == [0, 0] {
            '@'
        } else if !seen.contains(&p) {
            '?'
        } else {
            e.markers.iter().find(|m| m.0 == p).map_or('o', |m| m.1)
        };
        f.render_widget(
            Line::styled(
                c.to_string(),
                match c {
                    '@' => t.title,
                    '!' => t.danger,
                    '$' | 'B' => t.warning,
                    'E' => t.success,
                    '?' => t.muted,
                    _ => t.ink,
                },
            ),
            r,
        )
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
            exploration: e,
            choices,
            map: seen,
            battle,
            ..
        } = &s.state
        else {
            return;
        };
        if self.prompt.expanded {
            let inner = panel(f, area, t, "DUNGEON MAP    [Esc] Back", true);
            let [grid, legend] =
                Layout::vertical([Fill(1), Length(if area.width >= 66 { 2 } else { 4 })])
                    .areas(inner);
            map(f, grid, t, seen, e, true);
            let key = "@ You   E Entry   o Visited   ? Unknown   + Locked   : Secret\n$ Treasure   ! Trap   B Boss";
            f.render_widget(
                Paragraph::new(key).style(t.title).wrap(Wrap { trim: true }),
                legend,
            );
            return;
        }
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
            let [main, hint, command] =
                Layout::vertical([Fill(1), Length(1), Length(1)]).areas(area);
            let [left, right] =
                Layout::horizontal([Fill(1), Percentage(if area.width < 58 { 0 } else { 37 })])
                    .spacing(1)
                    .areas(main);
            let [room, history] =
                Layout::vertical([Length(if main.height >= 17 { 10 } else { 7 }), Fill(1)])
                    .areas(left);
            let inner = panel(f, room, t, &s.location, true);
            let mut lines = vec![
                Line::styled(e.dungeon.clone(), t.title),
                Line::styled(s.description.clone(), t.ink),
            ];
            for o in &e.objects {
                lines.push(Line::styled(
                    format!("{} · {}", o.name, o.state),
                    if o.aliases.iter().any(|v| v == "trap") {
                        t.danger
                    } else {
                        t.action
                    },
                ))
            }
            let mut exits = vec![];
            for &(a, b, kind) in &e.links {
                let delta = if a == [0, 0] {
                    b
                } else if b == [0, 0] {
                    a
                } else {
                    continue;
                };
                let dir = match delta {
                    [0, -1] => "North",
                    [0, 1] => "South",
                    [1, 0] => "East",
                    _ => "West",
                };
                exits.push(format!(
                    "{dir}{}",
                    match kind {
                        Link::Locked => "+",
                        Link::Secret => ":",
                        _ if seen.contains(&delta) => "",
                        _ => "?",
                    }
                ))
            }
            lines.push(Line::styled(
                format!("Exits   {}", exits.join("  ")),
                t.title,
            ));
            lines.push(Line::styled(e.objective.clone(), t.warning));
            if let Some(c) = choices.iter().find(|c| c.action == Move::Take) {
                lines.push(Line::styled(c.label.clone(), t.success))
            }
            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
            if right.width > 0 {
                let [chart, stats] = Layout::vertical([Fill(1), Length(6)]).areas(right);
                let inner = panel(f, chart, t, "DISCOVERED MAP", false);
                let [grid, key] = Layout::vertical([Fill(1), Length(1)]).areas(inner);
                map(f, grid, t, seen, e, false);
                f.render_widget(Line::styled("@ You  E Entry  ? Fog", t.muted), key);
                let inner = panel(f, stats, t, &row.name, false);
                let [bars, pack] = Layout::vertical([Length(2), Fill(1)]).areas(inner);
                meters(f, bars, t, s);
                f.render_widget(
                    Paragraph::new(format!(
                        "{} gold · {} tonics\n{}",
                        e.carried,
                        s.tonics,
                        e.keys.join(" / ")
                    ))
                    .style(t.warning),
                    pack,
                );
            }
            let log = panel(f, history, t, "DUNGEON MASTER", false);
            let mut lines = vec![];
            if let Some(text) = &self.prompt.feedback {
                lines.push(Line::styled(text.clone(), t.title))
            }
            if let Some(c) = e.outcome.as_ref().and_then(|o| o.check.as_ref()) {
                lines.push(Line::styled(
                    format!(
                        "{} {}{:+}{:+}={} DC {} {}",
                        c.skill,
                        c.die,
                        c.modifier,
                        c.training,
                        c.die + c.modifier + c.training,
                        c.target,
                        if c.success { "Success" } else { "Failure" }
                    ),
                    if c.success { t.success } else { t.danger },
                ))
            }
            lines.extend(s.log.iter().map(|v| {
                Line::styled(
                    v.clone(),
                    if e.outcome.as_ref().is_some_and(|o| o.damage > 0) {
                        t.danger
                    } else {
                        t.ink
                    },
                )
            }));
            lines.extend(
                self.prompt
                    .log
                    .iter()
                    .map(|v| Line::styled(v.clone(), t.muted)),
            );
            tavern::reading(f, log, lines, scroll, t);
            if s.hp == 0 {
                f.render_widget(Line::styled("[Enter] Roll death save", t.danger), command);
                if let PlayState::Expedition { details, .. } = &s.state {
                    f.render_widget(
                        Line::styled(details.last().cloned().unwrap_or_default(), t.warning),
                        hint,
                    )
                }
                return;
            }
            let candidates = self.candidates();
            let help = if self.prompt.line().is_empty() {
                if choices.iter().any(|c| c.action == Move::Extract) {
                    "return · help · map · / for chat"
                } else {
                    "help · examine <object> · map · / for chat"
                }
                .into()
            } else {
                candidates.join("   ")
            };
            f.render_widget(Line::styled(help, t.muted), hint);
            let [prefix, field] = Layout::horizontal([Length(2), Fill(1)]).areas(command);
            f.render_widget(Line::styled("> ", t.title), prefix);
            if self.prompt.confirm || self.social.focus != crate::accounts::social::Focus::Game {
                f.render_widget(
                    Line::styled(
                        if self.prompt.confirm {
                            "[Y] Confirm return    [Esc] Cancel"
                        } else {
                            self.prompt.line()
                        },
                        t.muted,
                    ),
                    field,
                );
                return;
            }
            let mut draft = self.prompt.draft.clone();
            draft.set_style(t.selected);
            draft.set_cursor_line_style(t.selected);
            f.render_widget(&draft, field);
            self.social
                .targets
                .borrow_mut()
                .push((field, "Command".into(), "command".into()))
        }
    }
}
