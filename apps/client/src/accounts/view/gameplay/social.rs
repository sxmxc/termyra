use super::super::super::{play::service_info, social::Focus};
use super::*;
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length},
        Layout,
    },
    widgets::{LineGauge, List, ListState, Tabs},
};
fn regions(area: Rect, contacts: bool) -> [Rect; 4] {
    let side = 29 + area.width.saturating_sub(76).saturating_mul(9) / 32;
    let illustrated = area.width >= 128 && area.height >= 31;
    let side = if illustrated { side.min(36) } else { side };
    let [left, right] = Layout::horizontal([Fill(1), Length(side)])
        .spacing(1)
        .areas(area);
    let split = Layout::vertical([
        if illustrated {
            Length(19.max(area.height / 2))
        } else if contacts && area.height < 26 {
            // Keep six names beside a four-line portrait on the compact grid.
            Length(13)
        } else {
            Fill(1)
        },
        Fill(1),
    ]);
    let [a, c] = split.areas(left);
    let [b, d] = split.areas(right);
    [a, b, c, d]
}
pub(in crate::accounts::view) fn resource(s: &str) -> &str {
    match s {
        "PactCharges" | "pact_charges" => "Pact Charges",
        other => other,
    }
}
pub(in crate::accounts::view) fn meters(f: &mut Frame<'_>, area: Rect, t: &Theme, s: &Scene) {
    draw_meters(
        f,
        area,
        t,
        (s.hp, s.max_hp),
        (&s.resource, s.points, s.capacity),
    )
}
pub(in crate::accounts::view) fn draw_meters(
    f: &mut Frame<'_>,
    area: Rect,
    t: &Theme,
    hp: (u16, u16),
    pool: (&str, u8, u8),
) {
    let label = resource(pool.0);
    let label = match (label, area.width) {
        ("Pact Charges", 0..=21) => "Pact",
        ("Inspiration", 0..=21) => "Insp.",
        _ => label,
    };
    let width = label.width().max(4) as u16 + 1;
    for (i, (name, value, max, color)) in [
        ("HP", hp.0, hp.1, t.success),
        (label, pool.1.into(), pool.2.into(), t.magic),
    ]
    .into_iter()
    .enumerate()
    .take(area.height.into())
    {
        let r = Rect::new(area.x, area.y + i as u16, area.width, 1);
        let count = format!("{value}/{max}");
        let [key, bar, total] = Layout::horizontal([
            Length(width.min(r.width.saturating_sub(count.len() as u16))),
            Fill(1),
            Length(count.len() as u16 + 1),
        ])
        .areas(r);
        f.render_widget(Line::styled(name, t.muted), key);
        if t.rule == "-" {
            let filled = usize::from(value) * usize::from(bar.width) / usize::from(max.max(1));
            f.render_widget(
                Line::styled(
                    format!(
                        "{}{}",
                        "#".repeat(filled),
                        "-".repeat(usize::from(bar.width) - filled)
                    ),
                    color,
                ),
                bar,
            );
        } else if bar.width > 1 {
            f.render_widget(
                LineGauge::default()
                    .ratio(f64::from(value) / f64::from(max.max(1)))
                    .label("")
                    .filled_style(color)
                    .unfilled_style(t.edge),
                bar,
            );
        }
        f.render_widget(Line::styled(count, color).right_aligned(), total);
    }
}
impl Play {
    pub(in crate::accounts::view) fn lobby(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        row: &CharacterRow,
        home: &Tavern,
        scroll: &Cell<usize>,
    ) {
        let s = &self.scene;
        let ready = !home.pending.is_empty()
            || s.next
                .is_some_and(|n| s.xp.parse::<u64>().is_ok_and(|x| x >= u64::from(n)));
        let chat = &self.social;
        let full = area.width >= 76 && area.height >= 20;
        let [services, hero, history, people] = if full {
            regions(area, self.reading.people)
        } else if area.width >= 60 {
            let [a, b] = Layout::horizontal([Fill(1), Length(25)])
                .spacing(1)
                .areas(area);
            [a, b, Rect::default(), Rect::default()]
        } else {
            let [a, b] = Layout::vertical([Fill(1), Length(if area.height >= 15 { 6 } else { 0 })])
                .areas(area);
            [a, b, Rect::default(), Rect::default()]
        };
        let title = format!("TAVERN · {}", s.location);
        let safety = if services.width as usize >= title.width() + 22 {
            " * Safe location "
        } else {
            " * Safe "
        };
        let block = outline(t, &title, chat.focus == Focus::Game)
            .style(t.panel)
            .title(Line::styled(safety, t.success).right_aligned());
        let main = block.inner(services);
        f.render_widget(block, services);
        let [label, content] = Layout::vertical([Length(1), Fill(1)]).areas(main);
        let content = Art::beside(f, t, "tavern", content, 31);
        let mut log = Vec::new();
        if home.rested {
            log.push(Line::styled("Rest complete. HP restored.", t.success))
        }
        log.extend(s.log.iter().map(|v| Line::styled(v.clone(), t.warning)));
        if !s.ailments.is_empty() {
            log.push(Line::styled(
                format!("Rest [R] / {}", s.ailments.join(", ")),
                t.warning,
            ))
        }
        let capacity = content.height.saturating_sub(1);
        let feedback = !log.is_empty();
        if !feedback || content.height > home.services.len() as u16 + 3 {
            log.push(Line::styled(s.description.clone(), t.muted));
        }
        let desired = Paragraph::new(log.clone())
            .wrap(Wrap { trim: true })
            .line_count(content.width) as u16;
        let depth = if self.reading.people {
            0
        } else if feedback {
            desired.min(capacity.min((content.height / 2).max(2)))
        } else {
            desired.min(content.height.saturating_sub(home.services.len() as u16))
        };
        let [intro, choices] = Layout::vertical([Length(depth), Fill(1)]).areas(content);
        if depth > 0 {
            tavern::reading(f, intro, log, scroll, t);
        }
        let text = if self.reading.people {
            " Services   [People]"
        } else {
            "[Services]   People "
        };
        let hint = if s.story.visitors.is_empty() {
            format!("  ({})", s.story.people.len())
        } else if label.width >= 51 {
            format!("  {} visiting · may leave", s.story.visitors.len())
        } else {
            format!("  {} visiting", s.story.visitors.len())
        };
        f.render_widget(
            Line::from(vec![
                Span::styled(text, t.title),
                Span::styled(hint, t.title),
            ]),
            label,
        );
        if chat.focus == Focus::Game {
            let (offset, name, key) = if self.reading.people {
                (0, "Services", "ArrowLeft")
            } else {
                (12, "People", "ArrowRight")
            };
            chat.targets.borrow_mut().push((
                Rect::new(label.x + offset, label.y, 8, 1),
                name.into(),
                key.into(),
            ));
        }
        if self.reading.people {
            self.contacts(f, choices, t);
        } else {
            let list = List::new(home.services.iter().map(|s| {
                let (key, name, _) = service_info(*s);
                let note = match s {
                    protocol::play::Service::Board => {
                        let stories = home.board.contracts.iter().filter(|c| c.story).count();
                        if stories == 0 {
                            format!("{} contracts", home.board.contracts.len())
                        } else {
                            format!("{stories} story")
                        }
                    }
                    protocol::play::Service::Rest => rest_cost(home),
                    protocol::play::Service::Sheet if ready => "Level up [L]".into(),
                    _ => String::new(),
                };
                Line::from(vec![
                    Span::raw(format!("[{}] {name}", key.to_ascii_uppercase())),
                    Span::styled(
                        format!(
                            "{note:>width$}",
                            width = (choices.width as usize).saturating_sub(6 + name.len())
                        ),
                        t.muted,
                    ),
                ])
            }))
            .highlight_symbol("> ")
            .highlight_style(t.selected);
            let mut state = ListState::default()
                .with_selected((chat.focus == Focus::Game).then_some(self.service));
            f.render_stateful_widget(list, choices, &mut state);
            #[cfg(target_arch = "wasm32")]
            self.targets
                .set(crate::Targets::new(choices, state.offset(), 1));
        }
        if !home.party.is_empty() {
            let info = panel(
                f,
                hero,
                t,
                if ready {
                    "COMPANY · LEVEL UP [L]"
                } else {
                    "COMPANY"
                },
                false,
            );
            let mut lines = vec![Line::styled(
                format!(
                    "{} gold  /  {}",
                    s.gold,
                    crate::accounts::view::tonics(s.tonics)
                ),
                t.warning,
            )];
            lines.push(Line::styled(
                format!(
                    "Lv {}   {}/{} XP",
                    s.level,
                    s.xp,
                    s.next.map_or("cap".into(), |n| n.to_string())
                ),
                t.title,
            ));
            for m in &home.party {
                let name = if m.0 == 0 { row.name.as_str() } else { &m.1 };
                lines.push(Line::styled(
                    format!(
                        "{} {:<10.10} {}/{}",
                        if m.3 { "Back " } else { "Front" },
                        name.split_whitespace().next().unwrap_or(name),
                        m.4,
                        m.5
                    ),
                    if m.4 < m.5 { t.warning } else { t.success },
                ))
            }
            f.render_widget(Paragraph::new(lines), info);
        } else {
            let info = panel(
                f,
                hero,
                t,
                if ready {
                    "CHARACTER · LEVEL UP [L]"
                } else {
                    "CHARACTER"
                },
                false,
            );
            let [name, _, bars, _, stats] =
                Layout::vertical([Length(1), Length(1), Length(2), Length(1), Fill(1)]).areas(info);
            let class = format!("Lv {} {}", s.level, row.class.as_deref().unwrap_or(""));
            let [who, role] = Layout::horizontal([Fill(1), Length(class.len() as u16)]).areas(name);
            f.render_widget(Line::styled(&*row.name, t.ink), who);
            f.render_widget(Line::styled(class, t.magic), role);
            meters(f, bars, t, s);
            f.render_widget(
                Paragraph::new(vec![
                    Line::styled(format!("AC {}     {} gold", s.armor, s.gold), t.warning),
                    Line::styled(
                        format!(
                            "{}   {}",
                            deployment(s),
                            crate::accounts::view::tonics(s.tonics)
                        ),
                        t.muted,
                    ),
                ]),
                stats,
            );
        }
        if !full {
            return;
        }
        self.chat_panel(f, history, t, true);
        self.people(f, people, t);
    }
    fn people(&self, f: &mut Frame<'_>, area: Rect, t: &Theme) {
        let c = &self.social;
        let r = panel(
            f,
            area,
            t,
            &format!("ADVENTURERS  {}", c.players.len()),
            c.focus == Focus::Players,
        );
        let players: Vec<_> = c
            .players
            .iter()
            .chain(
                c.blocked
                    .values()
                    .filter(|p| !c.players.iter().any(|q| q.id == p.id)),
            )
            .collect();
        let mut state = ListState::default().with_selected(if c.focus == Focus::Players {
            players.iter().position(|p| p.id == c.selected)
        } else {
            None
        });
        let list = List::new(players.iter().map(|p| {
            let me = p.id == self.sheet.id;
            let role = if me {
                "You".into()
            } else if c.blocked.contains_key(&p.id) {
                "Blocked".into()
            } else if r.width >= 30 {
                format!("{} {}", p.level, p.class)
            } else {
                p.class.clone()
            };
            let badge = if p.role != protocol::social::Role::Player {
                p.role.badge()
            } else if me {
                "@ "
            } else {
                "* "
            };
            let w = usize::from(r.width).saturating_sub(role.len() + badge.len() + 2);
            Line::from(vec![
                Span::styled(badge, t.success),
                Span::raw(format!("{:<w$.w$}", c.display_name(p, self.settings))),
                Span::styled(role, t.muted),
            ])
        }))
        .highlight_symbol("> ")
        .highlight_style(t.selected);
        f.render_stateful_widget(list, r, &mut state);
        for (i, p) in players
            .iter()
            .skip(state.offset())
            .take(r.height as usize)
            .enumerate()
        {
            c.targets.borrow_mut().push((
                Rect::new(r.x, r.y + i as u16, r.width, 1),
                p.name.clone(),
                format!("player:{}", p.id),
            ));
        }
    }
    fn chat_panel(&self, f: &mut Frame<'_>, area: Rect, t: &Theme, home: bool) {
        let c = &self.social;
        let focused = matches!(c.focus, Focus::Edit | Focus::Tabs);
        let r = panel(f, area, t, "CHAT", focused);
        let [tabs, messages, input] = Layout::vertical([Length(1), Fill(1), Length(1)]).areas(r);
        let start = usize::from(!home);
        let mut x = tabs.x;
        let titles = ["Tavern", "Realm", "Whisper", "System"]
            .iter()
            .enumerate()
            .skip(start)
            .map(|(i, name)| {
                let unread = if i == 2 {
                    c.histories
                        .iter()
                        .any(|(k, h)| k.starts_with('@') && h.unread)
                } else {
                    c.histories.get(&c.key(i)).is_some_and(|h| h.unread)
                };
                let text = if tabs.width < 34 { &name[..2] } else { name };
                let mut label = if i == c.tab {
                    format!("[{text}]")
                } else {
                    text.to_string()
                };
                if unread {
                    label.push('*')
                }
                let width = label.len() as u16;
                c.targets.borrow_mut().push((
                    Rect::new(x, tabs.y, width, 1),
                    name.to_string(),
                    format!("channel:{i}"),
                ));
                x += width + 1;
                Line::styled(label, if unread { t.warning } else { t.muted })
            })
            .collect::<Vec<_>>();
        f.render_widget(
            Tabs::new(titles)
                .select(c.tab.saturating_sub(start))
                .divider(" ")
                .padding("", "")
                .highlight_style(t.title),
            tabs,
        );
        if let Some(h) = c.history() {
            let lines = h
                .lines
                .iter()
                .map(|line| {
                    let text = line.show(c, self.settings, f.area().width < 100);
                    if let Some((who, msg)) = text.split_once("  ") {
                        Line::from(vec![
                            Span::styled(format!("{who}  "), t.magic),
                            Span::styled(msg.to_owned(), t.ink),
                        ])
                    } else {
                        Line::styled(text, t.muted)
                    }
                })
                .collect::<Vec<_>>();
            let body = Paragraph::new(lines).wrap(Wrap { trim: false });
            h.width.set(messages.width);
            h.compact.set(f.area().width < 100 && c.tab != 3);
            let skip = body
                .line_count(messages.width)
                .saturating_sub(messages.height.into());
            let offset = h.offset.get().min(skip);
            h.offset.set(offset);
            f.render_widget(body.scroll(((skip - offset) as u16, 0)), messages);
            scrollbar(
                f,
                Rect::new(messages.right(), messages.y, 1, messages.height),
                skip + usize::from(messages.height),
                skip - offset,
                t,
            );
            if offset > 0 {
                f.render_widget(
                    Line::styled(format!(" {offset} newer · Tabs End "), t.warning).right_aligned(),
                    Rect::new(r.x, area.y, r.width, 1),
                );
            }
        }
        let prompt = match c.tab {
            3 => "System · read only".to_string(),
            2 => c
                .contacts
                .get(&c.peer)
                .map(|p| format!("{} ", c.display_name(p, self.settings)))
                .unwrap_or_else(|| "Select a player to whisper".into()),
            _ if c.focus == Focus::Edit => "> ".into(),
            0 => "[/] Message tavern".into(),
            _ => "[/] Message realm".into(),
        };
        f.render_widget(
            Paragraph::new(prompt.clone()).style(if focused { t.selected } else { t.strip }),
            input,
        );
        if c.focus == Focus::Edit && c.tab != 3 && (c.tab != 2 || !c.peer.is_empty()) {
            let [_, field] = Layout::horizontal([
                Length(unicode_width::UnicodeWidthStr::width(prompt.as_str()) as u16),
                Fill(1),
            ])
            .areas(input);
            let mut draft = c.history().map(|h| h.draft.clone()).unwrap_or_default();
            draft.set_cursor_line_style(t.selected);
            draft.set_style(t.selected);
            f.render_widget(&draft, field);
            c.targets
                .borrow_mut()
                .push((field, "Message".into(), "input".into()));
        } else {
            c.targets
                .borrow_mut()
                .push((input, "Compose".into(), "/".into()));
        }
    }
    pub(in crate::accounts::view) fn overlay(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        full: bool,
    ) {
        let c = &self.social;
        let home = matches!(self.scene.state, PlayState::Tavern(_));
        if let Some(d) = &c.report {
            let r = modal(f, area, t, 68, 20);
            let body = panel(
                f,
                r,
                t,
                if d.confirm {
                    "SUBMIT REPORT?"
                } else {
                    "REPORT PLAYER"
                },
                true,
            );
            let mut lines = vec![Line::styled(
                format!("{} (@{})", d.target.name, d.target.username),
                t.title,
            )];
            lines.push(Line::styled(
                if d.message.is_some() {
                    "Selected message subject to verification"
                } else {
                    "Player report without a message"
                },
                t.muted,
            ));
            for (i, s) in protocol::social::REASONS.iter().enumerate() {
                if !d.confirm || d.reason == i {
                    lines.push(t.row(
                        format!("{} {s}", if i == d.reason { ">" } else { " " }),
                        i == d.reason,
                    ));
                }
            }
            lines.push(Line::styled(
                format!("Also block   {}", if d.block { "Yes" } else { "No" }),
                t.title,
            ));
            lines.push(Line::styled(
                format!("Explanation (optional)   {}", d.text),
                t.ink,
            ));
            let [text, help] = Layout::vertical([Fill(1), Length(2)]).areas(body);
            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), text);
            f.render_widget(
                Paragraph::new(if d.confirm {
                    "[Enter] Submit   [Esc] Edit"
                } else {
                    "[Up/Down] Reason   [Tab] Block   [Enter] Review   [Esc] Cancel"
                })
                .wrap(Wrap { trim: true })
                .style(t.title),
                help,
            );
            return;
        }
        if let Some(line) = c.selected_message() {
            let r = modal(f, area, t, 64, 15);
            let body = panel(f, r, t, "MESSAGE HISTORY", true);
            f.render_widget(
                Paragraph::new(format!(
                    "[Up/Down] Select  [Enter] Report  [B] Block  [Esc] Back{}\n\n{}",
                    if c.role == protocol::social::Role::Player {
                        ""
                    } else {
                        "\n[M] Moderate sender"
                    },
                    line.show(c, self.settings, false)
                ))
                .wrap(Wrap { trim: true }),
                body,
            );
            return;
        }
        let actions = matches!(c.focus, Focus::Actions | Focus::Inspect);
        let rest = self.mode == ScreenMode::Rest && c.focus == Focus::Game;
        if !actions && !rest && (full || c.focus == Focus::Game) {
            return;
        }
        let width = if actions {
            38
        } else if rest {
            46
        } else {
            54
        };
        let r = modal(f, area, t, width, 13);
        c.targets.borrow_mut().clear();
        if rest && let PlayState::Tavern(h) = &self.scene.state {
            let s = &self.scene;
            let inner = panel(f, r, t, "REST UPSTAIRS", true);
            f.render_widget(Paragraph::new(format!("{}   /   {}\n\nHP   {} -> {}\n{}   {} -> {}\nRestore full HP. Treat all wounds, illness and exhaustion. Contracts stay.\n\n[R] Rest     [Esc] Cancel",s.location,rest_cost(h),s.hp,s.max_hp,resource(&s.resource),s.points,h.rest_points)).wrap(Wrap{trim:true}),inner);
        } else if actions {
            let Some(p) = c.chosen() else {
                f.render_widget("Player left. Esc to close", r);
                return;
            };
            let inner = panel(f, r, t, &p.name.to_uppercase(), true);
            let [info, list] = Layout::vertical([Length(3), Fill(1)]).areas(inner);
            f.render_widget(
                Paragraph::new(format!(
                    "@{}\nLevel {}   /   {}\n{}",
                    p.username,
                    p.level,
                    p.class,
                    if c.players.iter().any(|x| x.id == p.id) {
                        &self.scene.location
                    } else {
                        "Away"
                    }
                )),
                info,
            );
            if c.focus == Focus::Actions {
                let mut labels = vec![
                    "Whisper",
                    "Inspect character",
                    if c.blocked.contains_key(&p.id) {
                        "Unblock"
                    } else {
                        "Block"
                    },
                    "Report player",
                ];
                if c.role != protocol::social::Role::Player {
                    labels.push("Moderate");
                }
                let mut state = ListState::default().with_selected(Some(c.action));
                f.render_stateful_widget(
                    List::new(labels.iter().copied())
                        .highlight_symbol("> ")
                        .highlight_style(t.selected),
                    list,
                    &mut state,
                );
                for (i, name) in labels.iter().enumerate() {
                    c.targets.borrow_mut().push((
                        Rect::new(list.x, list.y + i as u16, list.width, 1),
                        name.to_string(),
                        format!("action:{i}"),
                    ))
                }
            }
        } else if c.focus == Focus::Players {
            self.people(f, r, t)
        } else {
            self.chat_panel(f, r, t, home)
        }
    }
}
#[test]
fn reference_panels() {
    let [contacts, _, chat, _] = regions(Rect::new(2, 1, 76, 20), true);
    assert_eq!((contacts.height, chat.height), (13, 7));
    assert_eq!(
        regions(Rect::new(2, 1, 76, 20), false),
        [
            Rect::new(2, 1, 46, 10),
            Rect::new(49, 1, 29, 10),
            Rect::new(2, 11, 46, 10),
            Rect::new(49, 11, 29, 10)
        ]
    );
    assert_eq!(
        regions(Rect::new(2, 1, 108, 26), false),
        [
            Rect::new(2, 1, 69, 13),
            Rect::new(72, 1, 38, 13),
            Rect::new(2, 14, 69, 13),
            Rect::new(72, 14, 38, 13)
        ]
    );
}

fn rest_cost(h: &Tavern) -> String {
    let price = if h.rest_gold == 0 {
        "Free".into()
    } else {
        format!("{} gold", h.rest_gold)
    };
    format!("{price} / {}h", h.rest_seconds / 3600)
}
