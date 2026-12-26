//! Shared pack, equipment and room loot views.
use super::*;
use crate::accounts::play::{
    Play,
    pack::{Dialog, Pack, SLOTS},
};
use protocol::{
    inventory::{Row as Item, Stats},
    roster::CharacterRow,
};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
    widgets::{LineGauge, Row, Table, TableState, Tabs},
};
fn fitting(r: &Item) -> String {
    let training = if r.requirement.is_empty() {
        "none"
    } else {
        &r.requirement
    };
    let status = if r.proposed.is_some() || r.second.is_some() {
        "Fits"
    } else {
        "Cannot equip now"
    };
    format!("{status} / Training: {training}")
}
fn state(r: &Item) -> &'static str {
    if let Some(q) = &r.quote {
        use protocol::inventory::Trade;
        if q.favorite {
            return "Favorite";
        }
        match q.kind {
            Trade::Buy => return "For sale",
            Trade::Withdraw => return "Stored",
            Trade::Buyback => return "Sold",
            Trade::Sell if q.unit == 0 => return "Personal",
            _ => {}
        }
    }
    if let Some(c) = r.custody {
        use protocol::inventory::Custody;
        return match c {
            Custody::Personal => "Personal",
            Custody::Loan => "Loan",
            Custody::Pack => "Your pack",
        };
    }
    match (r.worn, r.risk, r.category) {
        (_, _, 4) => "Run only",
        (Some(_), 0, _) => "Equipped",
        (Some(_), _, _) => "Worn / risk",
        (_, 0, _) => "Secured",
        (_, n, _) if n < r.quantity => "Mixed",
        _ => "Found",
    }
}
fn range(s: &Stats) -> String {
    format!("{} to {}", s.range[0], s.range[1])
}
fn formula(s: &Stats) -> String {
    format!("1d{} {:+}", s.die, s.bonus)
}
fn pair<'a>(label: &str, value: impl ToString, width: u16, t: &Theme, color: Color) -> Line<'a> {
    let v = value.to_string();
    Line::from(vec![
        Span::styled(
            format!(
                "{label:<w$}",
                w = usize::from(width).saturating_sub(v.width())
            ),
            t.muted,
        ),
        Span::styled(v, color),
    ])
}
impl Form {
    pub(super) fn inventory(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        p: &Play,
        ui: &Pack,
        row: &CharacterRow,
    ) {
        let area = area.centered(Length(area.width.min(124)), Fill(1));
        let [_, tabs, _, body] =
            Layout::vertical([Length(1), Length(1), Length(1), Fill(1)]).areas(area);
        let gear = ui.tab == 5;
        let loose = ui.tab == 6;
        if gear || loose {
            f.render_widget(
                Line::styled(
                    if gear {
                        " EQUIPMENT  /  Loadout".into()
                    } else {
                        format!(" EXPLORATION  /  {}", p.scene.location)
                    },
                    t.title,
                ),
                tabs,
            )
        } else {
            let names: &[&str] = if ui.data.shop.is_some() {
                &["Buy", "Sell / Store", "Buyback", "Storage"]
            } else if tabs.width < 55 {
                &["All", "Gear", "Use", "Goods", "Quest"]
            } else {
                &["All", "Equipment", "Consumables", "Materials", "Quest"]
            };
            let gap = if tabs.width >= 66 { "   " } else { " " };
            #[cfg(target_arch = "wasm32")]
            let mut x = tabs.x;
            let labels = names
                .iter()
                .enumerate()
                .map(|(n, name)| {
                    let label = if n == ui.tab {
                        format!("[{name}]")
                    } else {
                        name.to_string()
                    };
                    #[cfg(target_arch = "wasm32")]
                    {
                        if ui.dialog.is_none() {
                            self.tabs.borrow_mut().push((
                                Rect::new(x, tabs.y, label.len() as u16, 1),
                                if self.roster.as_ref().is_some_and(|r| r.live.is_some()) {
                                    n + 9
                                } else {
                                    n
                                },
                                label.clone(),
                            ))
                        }
                        x += (label.len() + gap.len()) as u16;
                    }
                    label
                })
                .collect::<Vec<_>>();
            f.render_widget(
                Tabs::new(labels)
                    .padding("", "")
                    .divider(gap)
                    .select(ui.tab)
                    .style(t.muted)
                    .highlight_style(t.selected),
                tabs,
            )
        }
        let wide = body.width >= 72;
        let [main, side] = Layout::horizontal([
            Fill(1),
            Length(if wide { body.width * 37 / 100 } else { 0 }),
        ])
        .spacing(u16::from(wide))
        .areas(body);
        if wide {
            status(f, side, t, p, ui, row)
        }
        let list = ui.list();
        let wearer;
        let title = if ui.data.shop.is_some() {
            wearer = format!(
                "{} · [W] Compare for {}",
                if ui.tab == 1 {
                    format!("{}’s pack", row.name)
                } else {
                    "Merchant".into()
                },
                ui.data.member.as_ref().map_or(&row.name, |m| &m.1)
            );
            &wearer
        } else if let Some((_, name)) = &ui.data.member {
            name.as_str()
        } else if gear {
            "EQUIPPED"
        } else if loose {
            "ROOM CACHE"
        } else {
            "BACKPACK"
        };
        let count = if gear {
            format!("{} worn", list.iter().flatten().count())
        } else {
            if loose {
                format!("{} loose", list.len())
            } else {
                stack_count(list.len())
            }
        };
        let mut block = outline(t, title, true).style(t.panel);
        if title.chars().count() + count.len() + 8 <= usize::from(main.width) {
            block = block.title(Line::styled(format!(" {count}  "), t.title).right_aligned());
        }
        let inside = block.inner(main);
        f.render_widget(block, main);
        let [_, table, details, notice] = Layout::vertical([
            Length(u16::from(inside.height >= 14 && !gear)),
            Fill(1),
            Length(if inside.height >= 18 {
                7
            } else if gear {
                4
            } else {
                5
            }),
            Length(1),
        ])
        .areas(inside);
        let table_rows = list.iter().enumerate().map(|(n, r)| {
            let name = r.map_or("--", |r| r.name.as_str());
            let status = r.map_or("", |r| if loose { &r.quality } else { state(r) });
            let fields = if gear {
                vec![SLOTS[n].to_string(), name.into(), status.into()]
            } else {
                vec![
                    name.into(),
                    r.map_or(String::new(), |x| x.quantity.to_string()),
                    r.map_or(String::new(), |x| {
                        (u16::from(x.weight) * u16::from(x.quantity)).to_string()
                    }),
                    r.and_then(|x| x.quote.as_ref())
                        .filter(|q| {
                            q.unit > 0 && !q.favorite && r.is_some_and(|x| x.worn.is_none())
                        })
                        .map_or_else(|| status.into(), |q| format!("{} g", q.unit)),
                ]
            };
            Row::new(fields).style(if r.is_some_and(|r| r.risk > 0) {
                t.warning
            } else {
                t.ink
            })
        });
        let widths = if gear {
            vec![Length(11), Fill(1), Length(11)]
        } else {
            vec![Fill(1), Length(4), Length(4), Length(11)]
        };
        let mut widget = Table::new(table_rows, widths)
            .highlight_symbol("> ")
            .row_highlight_style(t.selected);
        if !gear {
            widget = widget.header(
                Row::new([
                    "ITEM",
                    "QTY",
                    "WT",
                    if ui.data.shop.is_some() {
                        "UNIT / INFO"
                    } else if loose {
                        "QUALITY"
                    } else {
                        "STATE"
                    },
                ])
                .style(t.muted),
            )
        }
        let mut selection = TableState::default()
            .with_selected(Some(ui.rows[ui.tab]))
            .with_offset(ui.offsets[ui.tab].get());
        if list.is_empty() {
            f.render_widget(
                Paragraph::new(if loose {
                    "Nothing loose here. [I] Pack"
                } else {
                    "No items in this category.\n\nSwitch tabs to browse other items."
                })
                .style(t.muted),
                table,
            )
        } else {
            f.render_stateful_widget(widget, table, &mut selection);
            ui.offsets[ui.tab].set(selection.offset());
            let h = table.height.saturating_sub(u16::from(!gear));
            scrollbar(
                f,
                Rect::new(table.right(), table.y + u16::from(!gear), 1, h),
                list.len(),
                selection.offset(),
                t,
            );
            if ui.dialog.is_none() {
                for (j, (i, r)) in list
                    .iter()
                    .enumerate()
                    .skip(selection.offset())
                    .take(h.into())
                    .enumerate()
                {
                    self.region(
                        Rect::new(
                            table.x,
                            table.y + u16::from(!gear) + j as u16,
                            table.width,
                            1,
                        ),
                        i,
                        r.map_or("Empty", |x| &x.name),
                    )
                }
            }
        }
        if let Some(r) = ui.selected() {
            let mut lines = vec![
                t.divider(details.width.into()),
                Line::styled(
                    format!(
                        "{} / {} / {} wt each",
                        r.quality,
                        if r.two {
                            "Two hands"
                        } else if loose {
                            "Loose"
                        } else {
                            state(r)
                        },
                        r.weight
                    ),
                    t.title,
                ),
                Line::styled(&*r.description, t.ink),
            ];
            if ui.data.shop.is_some() && r.slot.is_some() {
                lines.insert(2, Line::styled(fitting(r), t.warning));
            }
            if r.name.width() > usize::from(table.width.saturating_sub(if gear { 26 } else { 24 }))
            {
                lines.insert(1, Line::styled(&*r.name, t.title));
            }
            if ui.data.shop.is_some() && ui.tab == 0 && details.height >= 6 {
                lines.push(Line::styled(
                    "Forged stock refreshes on expedition completion.",
                    t.muted,
                ));
            }
            if details.height >= 6 {
                lines.push(Line::default());
                lines.push(Line::styled(
                    if ui.data.shop.is_some() {
                        r.properties.clone()
                    } else {
                        risk(r)
                    },
                    t.warning,
                ))
            }
            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), details)
        }
        let msg = if !ui.message.is_empty() {
            ui.message.clone()
        } else if ui.data.shop.is_none()
            && let Some((_, name)) = &ui.data.member
        {
            format!("{name} / {} of {} wt", ui.data.load, ui.data.capacity)
        } else if ui.typing {
            format!("> {}", p.prompt.line())
        } else if let Some(shop) = &ui.data.shop {
            format!(
                "{} / {} g / Storage {}/{}",
                shop.name, ui.data.gold, shop.used, shop.slots
            )
        } else if !wide {
            format!("Load {} / {}", ui.data.load, ui.data.capacity)
        } else if loose {
            format!("> {}", p.prompt.line())
        } else {
            String::new()
        };
        f.render_widget(Line::styled(msg, t.warning), notice);
        if (loose && ui.data.carried.is_some() || ui.data.shop.is_some())
            && ui.dialog.is_none()
            && !ui.data.combat
        {
            let [mark, field] = Layout::horizontal([Length(2), Fill(1)]).areas(notice);
            if ui.typing {
                f.render_widget(Line::styled("> ", t.title), mark);
                let mut draft = p.prompt.draft.clone();
                draft.set_style(t.selected);
                draft.set_cursor_line_style(t.selected);
                f.render_widget(&draft, field);
            }
            p.social.targets.borrow_mut().push((
                field,
                "Command".into(),
                if ui.typing { "command" } else { ":" }.into(),
            ));
        }
        if let Some(d) = ui.dialog {
            popup::dialog(self, f, t, ui, p, d)
        }
    }
}
fn risk(r: &Item) -> String {
    if r.loose {
        "Loose / Take to carry".into()
    } else if r.risk > 0 {
        format!("{} / {} lost on rescue", state(r), r.risk)
    } else {
        state(r).into()
    }
}
fn status(f: &mut Frame<'_>, side: Rect, t: &Theme, p: &Play, ui: &Pack, row: &CharacterRow) {
    let a = panel(
        f,
        side,
        t,
        if ui.tab == 5 {
            "COMBAT VALUES"
        } else {
            "LOADOUT"
        },
        false,
    );
    let b = &ui.data;
    let [identity, meters, kit, weight, bar, gold] = Layout::vertical([
        Length(2),
        Length(2),
        Fill(1),
        Length(1),
        Length(1),
        Length(3),
    ])
    .areas(a);
    if let Some((_, name)) = &b.member {
        f.render_widget(Line::styled(name, t.title), identity);
        f.render_widget(
            Paragraph::new(if b.shop.is_some() {
                format!("Compare for {name}. Purchases go to {}’s pack.", row.name)
            } else {
                format!(
                    "{name} keeps personal kit. Loans return to {}’s pack.",
                    row.name
                )
            })
            .wrap(Wrap { trim: true })
            .style(t.muted),
            meters,
        );
    } else {
        f.render_widget(
            Paragraph::new(vec![
                pair(
                    b.acting.as_ref().map_or(&row.name, |a| &a.0),
                    format!("Lv {}", b.acting.as_ref().map_or(p.scene.level, |a| a.2)),
                    a.width,
                    t,
                    t.warning,
                ),
                Line::styled(
                    format!(
                        "{} / {}",
                        if b.acting.is_some() {
                            "Acting"
                        } else {
                            row.race.as_deref().unwrap_or("")
                        },
                        b.acting
                            .as_ref()
                            .map_or(row.class.as_deref().unwrap_or(""), |a| a.1.as_str())
                    ),
                    t.magic,
                ),
            ]),
            identity,
        );
        gameplay::draw_meters(
            f,
            meters,
            t,
            (p.scene.hp, p.scene.max_hp),
            (&p.scene.resource, p.scene.points, p.scene.capacity),
        );
    }
    let mut lines = vec![t.divider(a.width.into())];
    for n in [0, 1, 3, 7, 8]
        .into_iter()
        .filter(|_| b.shop.is_none() || b.member.is_none())
        .take(usize::from(kit.height.saturating_sub(4)))
    {
        lines.push(pair(
            ["Main", "Off", "", "Body", "", "", "", "Ring I", "Ring II"][n],
            ui.worn(n).map_or("--", |x| &x.name),
            a.width,
            t,
            t.ink,
        ))
    }
    lines.extend([
        pair("Armor class", b.current.ac, a.width, t, t.ink),
        pair(
            "Attack",
            format!("{:+}", b.current.attack),
            a.width,
            t,
            t.ink,
        ),
        pair("Damage", range(&b.current), a.width, t, t.success),
    ]);
    f.render_widget(Paragraph::new(lines), kit);
    f.render_widget(
        pair(
            if b.shop.is_some() {
                "Your load"
            } else {
                "Load"
            },
            format!("{} / {}", b.load, b.capacity),
            a.width,
            t,
            t.warning,
        ),
        weight,
    );
    let ratio = (f64::from(b.load) / f64::from(b.capacity.max(1))).min(1.);
    if t.rule == "-" {
        let n = (f64::from(bar.width) * ratio) as usize;
        f.render_widget(
            Line::styled(
                format!("{}{}", "#".repeat(n), "-".repeat(bar.width as usize - n)),
                t.title,
            ),
            bar,
        )
    } else {
        f.render_widget(
            LineGauge::default()
                .label("")
                .ratio(ratio)
                .filled_style(t.title)
                .unfilled_style(t.edge),
            bar,
        )
    }
    f.render_widget(
        Paragraph::new(vec![
            pair("Saved gold", format!("{} g", b.gold), a.width, t, t.warning),
            pair(
                "Carried",
                format!("{} g", b.carried.unwrap_or(0)),
                a.width,
                t,
                t.warning,
            ),
            pair(
                "At risk",
                stack_count(
                    b.rows
                        .iter()
                        .filter(|r| !r.receipt && !r.loose && r.risk > 0)
                        .count(),
                ),
                a.width,
                t,
                t.warning,
            ),
        ]),
        gold,
    )
}
fn stack_count(n: usize) -> String {
    format!("{n} stack{}", if n == 1 { "" } else { "s" })
}
mod popup;
