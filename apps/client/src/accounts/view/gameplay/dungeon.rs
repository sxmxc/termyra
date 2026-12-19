//! Map coordinates are relative to the hero. Only visited rooms and legal exits arrive.
use super::chart::Chart;
use super::{social::meters, *};
use protocol::play::{Link, Move};
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length, Percentage},
        Layout,
    },
    widgets::{List, ListState},
};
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
            let inner = panel(
                f,
                area,
                t,
                "DUNGEON MAP   Arrows / Tab inspect   [Esc] Back",
                true,
            );
            let [grid, legend] =
                Layout::vertical([Fill(1), Length(if area.width >= 76 { 3 } else { 5 })])
                    .areas(inner);
            let chart = Chart {
                seen,
                facts: e,
                selected: Some(self.prompt.cursor),
                theme: t,
            };
            f.render_widget(
                Paragraph::new(chart.caption()).wrap(Wrap { trim: true }),
                legend,
            );
            f.render_widget(chart, grid);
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
            let narrow = right.width == 0;
            let supplies = if narrow { 2 } else { 0 };
            let [summary, left] = Layout::vertical([Length(supplies), Fill(1)]).areas(left);
            if narrow {
                f.render_widget(
                    Paragraph::new(format!(
                        "HP {}/{}  {} {}/{}\n{} g  {} tonics +{} XP  {}",
                        s.hp,
                        s.max_hp,
                        s.resource,
                        s.points,
                        s.capacity,
                        e.carried,
                        s.tonics,
                        s.earned,
                        e.keys.join(" / ")
                    ))
                    .style(t.warning),
                    summary,
                );
            }
            let mut lines = vec![
                Line::styled(e.dungeon.clone(), t.title),
                Line::styled(s.description.clone(), t.ink),
            ];
            if let Some(m) = e.party.iter().find(|m| m.0 == e.lead) {
                lines.push(Line::styled(
                    format!("Lead: {} / type lead <name>", m.1),
                    t.title,
                ))
            }
            for issue in &s.ailments {
                lines.push(Line::styled(issue, t.warning))
            }
            for o in &e.objects {
                let example = if o
                    .aliases
                    .iter()
                    .any(|a| matches!(a.as_str(), "job" | "danger" | "witness"))
                {
                    o.actions
                        .first()
                        .map_or_else(String::new, |v| format!(" / {v:?} {}", o.aliases[0]))
                } else {
                    String::new()
                };
                lines.push(Line::styled(
                    format!("{} · {}{example}", o.name, o.state),
                    if o.aliases.iter().any(|v| v == "trap") {
                        t.danger
                    } else {
                        t.action
                    },
                ))
            }
            let mut exits = vec![Span::styled("Exits   ", t.muted)];
            for &(a, b, kind) in &e.links {
                let d = if a == [0, 0] {
                    b
                } else if b == [0, 0] {
                    a
                } else {
                    continue;
                };
                let dir = match d {
                    [0, -1] => "North",
                    [0, 1] => "South",
                    [1, 0] => "East",
                    _ => "West",
                };
                let (suffix, color) = match kind {
                    Link::Locked => ("+", t.warning),
                    Link::Secret => (":", t.magic),
                    _ if seen.contains(&d) => ("", t.ink),
                    _ => ("?", t.title),
                };
                exits.push(Span::styled(format!("{dir}{suffix}  "), color))
            }
            let mut pinned = vec![
                Line::from(exits),
                Line::styled(e.objective.clone(), t.warning),
            ];
            if let Some(c) = choices.iter().find(|c| c.action == Move::Take) {
                pinned.push(Line::styled(c.label.clone(), t.success))
            }
            let body = Paragraph::new(lines).wrap(Wrap { trim: true });
            let footer = Paragraph::new(pinned).wrap(Wrap { trim: true });
            let width = left.width.saturating_sub(4);
            let needed = body.line_count(width) as u16;
            let fixed = footer.line_count(width) as u16;
            let height = (needed + fixed + 2)
                .min(left.height.saturating_sub(6))
                .max((fixed + 3).min(left.height.saturating_sub(3)));
            let [room, history] = Layout::vertical([Length(height), Fill(1)]).areas(left);
            let overflow = needed + fixed + 2 > height;
            let title = if overflow {
                format!("{}   [ ] scroll", s.location)
            } else {
                s.location.clone()
            };
            let inner = panel(f, room, t, &title, true);
            let [narrative, base] = Layout::vertical([Fill(1), Length(fixed)]).areas(inner);
            let offset = self
                .prompt
                .room_scroll
                .get()
                .min(usize::from(needed.saturating_sub(narrative.height)));
            self.prompt.room_scroll.set(offset);
            f.render_widget(body.scroll((offset as u16, 0)), narrative);
            f.render_widget(footer, base);
            if right.width > 0 {
                let allies = e.party.iter().filter(|m| m.0 != 0).count() as u16;
                let [chart, stats] = Layout::vertical([Fill(1), Length(6 + allies)]).areas(right);
                let inner = panel(f, chart, t, "DISCOVERED MAP", false);
                let [grid, key] = Layout::vertical([Fill(1), Length(1)]).areas(inner);
                f.render_widget(
                    Chart {
                        seen,
                        facts: e,
                        selected: None,
                        theme: t,
                    },
                    grid,
                );
                f.render_widget(Line::styled("@ You  E Entry  ? Fog", t.muted), key);
                let inner = panel(f, stats, t, &row.name, false);
                let [bars, team, pack] =
                    Layout::vertical([Length(2), Length(allies), Fill(1)]).areas(inner);
                let rows = e
                    .party
                    .iter()
                    .filter(|m| m.0 != 0)
                    .map(|m| {
                        Line::styled(
                            format!(
                                "{} {:10.10} {}/{}  {}p",
                                if m.3 { "B" } else { "F" },
                                m.1.split_whitespace().next().unwrap_or(&m.1),
                                m.4,
                                m.5,
                                m.6
                            ),
                            if m.0 == e.lead { t.title } else { t.ink },
                        )
                    })
                    .collect::<Vec<_>>();
                f.render_widget(Paragraph::new(rows), team);
                meters(f, bars, t, s);
                f.render_widget(
                    Paragraph::new(format!(
                        "{} g · {} tonics · +{} XP\n{}",
                        e.carried,
                        s.tonics,
                        s.earned,
                        e.keys.join(" / ")
                    ))
                    .style(t.warning),
                    pack,
                );
            }
            let log = panel(f, history, t, "DUNGEON MASTER", false);
            let mut lines = vec![];
            lines.extend(self.prompt.log.iter().map(|v| {
                Line::styled(
                    v.clone(),
                    if v.starts_with("> ") {
                        t.action
                    } else {
                        t.muted
                    },
                )
            }));
            lines.extend(e.recent.iter().map(|s| Line::styled(s.clone(), t.muted)));
            if let Some(c) = e.outcome.as_ref().and_then(|o| o.check.as_ref()) {
                lines.push(Line::styled(
                    crate::accounts::play::check_text(c),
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
            if e.outcome
                .as_ref()
                .is_some_and(|r| r.verb == protocol::play::Verb::Examine)
                && let Some(o) = e
                    .objects
                    .iter()
                    .find(|o| o.detail.as_ref().is_some_and(|d| s.log.contains(d)))
            {
                lines.push(Line::styled(
                    crate::accounts::play::prompts_for(o),
                    t.action,
                ));
            }
            lines.extend(
                self.prompt
                    .replies
                    .iter()
                    .map(|v| Line::styled(v.clone(), t.muted)),
            );
            if let Some(text) = &self.prompt.feedback {
                lines.push(Line::styled(text.clone(), t.title))
            }
            let body = Paragraph::new(lines).wrap(Wrap { trim: true });
            let total = body.line_count(log.width);
            let (width, old) = self.prompt.measured.replace((log.width, total));
            let added = if width == log.width && scroll.get() > 0 {
                total.saturating_sub(old)
            } else {
                0
            };
            let overflow = total > usize::from(log.height) && log.height > 1;
            let [feed, status] =
                Layout::vertical([Fill(1), Length(u16::from(overflow))]).areas(log);
            let max = total.saturating_sub(usize::from(feed.height));
            let offset = scroll.get().saturating_add(added).min(max);
            scroll.set(offset);
            f.render_widget(body.scroll(((max - offset) as u16, 0)), feed);
            if overflow {
                let msg = if offset == 0 {
                    "PgUp · earlier events".into()
                } else {
                    format!("{offset} newer · End latest")
                };
                f.render_widget(Line::styled(msg, t.muted), status);
            }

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
            if let Some(selected) = self.prompt.scout {
                let r = modal(f, area, t, 69, 14);
                let inner = panel(f, r, t, "CHOOSE A LEAD", true);
                let mut lines = vec![Line::styled(
                    "Member             Search  Study  Force  Pick",
                    t.muted,
                )];
                for (n, (m, stats)) in e.party.iter().zip(&e.scouts).enumerate() {
                    let [notice, study, force, pick] = stats;
                    lines.push(Line::styled(
                        format!(
                            "{} {:16.16} {notice:+5} {study:+6} {force:+6} {pick:+5} {}",
                            if selected == n { ">" } else { " " },
                            m.1,
                            if e.lead == m.0 { "Lead" } else { "" }
                        ),
                        if n == selected {
                            t.selected
                        } else {
                            t.ink.into()
                        },
                    ));
                }
                lines.push(Line::styled(
                    "Other trained members can grant advantage.",
                    t.muted,
                ));
                lines.push(Line::styled(
                    "[Up/Dn] Select   [Enter] Lead   [Esc] Cancel",
                    t.title,
                ));
                f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
                return;
            }
            let candidates = self.candidates();
            let help = if self.prompt.line().is_empty() {
                if choices.iter().any(|c| c.action == Move::Extract) {
                    "return · help · ~ map · / chat"
                } else {
                    "help · examine <object> · ~ map · / chat"
                }
                .into()
            } else {
                candidates.join("   ")
            };
            f.render_widget(Line::styled(help, t.muted), hint);
            let [prefix, field] = Layout::horizontal([Length(2), Fill(1)]).areas(command);
            f.render_widget(Line::styled("> ", t.title), prefix);
            if let Some(action) = self.prompt.confirm {
                if let Move::Interact(slot, protocol::play::Verb::Force) = action {
                    let Some(p) = e.force.as_ref().filter(|p| p.slot == slot) else {
                        return;
                    };
                    let o = &e.objects[usize::from(slot)];
                    let (name, hp) = e
                        .party
                        .iter()
                        .find(|m| m.0 == e.lead)
                        .map_or((row.name.as_str(), s.hp), |m| {
                            (m.1.as_str(), m.4.unsigned_abs())
                        });
                    let r = modal(f, area, t, 70, 13);
                    let inner = panel(
                        f,
                        r,
                        t,
                        if o.aliases.iter().any(|a| a == "job") {
                            "FORCE JOB"
                        } else {
                            "FORCE DANGER"
                        },
                        true,
                    );
                    let risk = if p.hp == 0 {
                        "DOWNED · Death saves can be fatal."
                    } else {
                        "Survives this action."
                    };
                    let text = format!(
                        "Target: {}\nLead: {name} · HP {hp} → {}\n{risk}\n{}\n\n[Y] Force   [Esc] Cancel",
                        o.name, p.hp, p.effect
                    );
                    f.render_widget(
                        Paragraph::new(text)
                            .style(t.warning)
                            .wrap(Wrap { trim: true }),
                        inner,
                    );
                    return;
                }
                let r = modal(f, area, t, 68, 16);
                let inner = panel(
                    f,
                    r,
                    t,
                    match action {
                        Move::Parley => "OFFER AN ACCORD",
                        Move::Abandon => "ABANDON EXPEDITION",
                        Move::Extract if e.withdrawal => "WITHDRAW",
                        _ => "RETURN",
                    },
                    true,
                );
                let warning = s.ailments.join(", ");
                let text = format!(
                    "{warning}\n{} / {} rooms explored\n{}\n{} XP earned / {} gold carried / {} keys expire\n{}\n\n{}",
                    e.dungeon,
                    e.rooms.len(),
                    e.objective,
                    s.earned,
                    e.carried,
                    e.keys.len(),
                    if action == Move::Parley {
                        "The keeper leaves with its treasure. Explore or return later."
                    } else if action == Move::Abandon {
                        "Lose field loot and bounty. Keep earned XP."
                    } else {
                        "Secure collected loot. Leave anything still on the floor."
                    },
                    self.prompt.feedback.as_deref().unwrap_or("")
                );
                f.render_widget(
                    Paragraph::new(text)
                        .wrap(Wrap { trim: true })
                        .style(t.warning),
                    inner,
                );
                return;
            }
            if self.social.focus != crate::accounts::social::Focus::Game {
                f.render_widget(Line::styled(self.prompt.line(), t.muted), field);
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
