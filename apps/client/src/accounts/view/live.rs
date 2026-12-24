//! One layout for private roster and play inspection.
mod entries;
use super::*;
use crate::accounts::inspection::Live;
use entries::Entry;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout},
    widgets::{Cell, Row, Table, TableState, Tabs},
};

const TABS: [&str; 9] = [
    "Overview",
    "Attributes",
    "Skills",
    "Abilities",
    "Equipment",
    "Traits",
    "Advance",
    "Inventory",
    "Company",
];
impl Form {
    pub(super) fn live(&self, f: &mut Frame<'_>, area: Rect, t: &Theme, l: &Live) {
        let d = &l.data;
        let area = if area.width >= 70 {
            Rect::new(area.x - 1, area.y, area.width + 2, area.height)
        } else {
            area
        };
        let area = area.centered(Length(area.width.min(124)), Fill(1));
        let roomy = area.height >= 19;
        let [selector, tabs, _, body] = Layout::vertical([
            Length(u16::from(roomy || l.party.is_some())),
            Length(1),
            Length(u16::from(roomy)),
            Fill(1),
        ])
        .areas(area);
        if let Some(party) = &l.party {
            let position = party.position().unwrap_or_default() + 1;
            let total = party.members().count();
            let ready = party.growth().is_some_and(|g| g.earned > g.level);
            let keys = if total > 1 { "[Q] [E] " } else { "" };
            let flag = if ready { " [L] Ready" } else { "" };
            f.render_widget(
                Line::styled(
                    format!(
                        "{keys}{position}/{total} {}{flag} · {} Lv {}",
                        party.role(),
                        d.name,
                        d.level
                    ),
                    t.title,
                ),
                selector,
            );
        }
        let names = match tabs.width {
            0..=56 => ["Bio", "Stat", "Skl", "Act", "Kit", "Ftr", "Lv", "Bag", "Co"],
            57..=86 if l.party.is_some() || tabs.width < 64 => [
                "Info", "Stats", "Skills", "Powers", "Gear", "Traits", "Lv", "Bag", "Company",
            ],
            _ => TABS,
        };
        let gap = if tabs.width >= 120 {
            "     "
        } else if tabs.width >= 103 {
            "   "
        } else {
            " "
        };
        let tabs = tabs.centered(Length(tabs.width.saturating_sub(2)), Length(1));
        #[cfg(target_arch = "wasm32")]
        let mut x = tabs.x;
        let labels = names[..l.tabs()]
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let label = if l.tab == i {
                    format!("[{name}]")
                } else {
                    name.to_string()
                };
                #[cfg(target_arch = "wasm32")]
                {
                    if !l.popup && !l.party.as_ref().is_some_and(|p|p.ui.busy()) && !self.roster.as_ref().is_some_and(|r|matches!(&r.mode,super::super::roster::Mode::Play(p) if p.pack.as_ref().is_some_and(|u|u.dialog.is_some()))) {
                        self.tabs.borrow_mut().push((
                            Rect::new(x, tabs.y, label.len() as u16, 1),
                            i,
                            TABS[i].to_owned(),
                        ))
                    }
                    x += (label.len() + gap.len()) as u16;
                }
                label
            })
            .collect::<Vec<_>>();
        f.render_widget(
            Tabs::new(labels)
                .select(l.tab)
                .divider(gap)
                .padding("", "")
                .style(t.muted)
                .highlight_style(t.selected),
            tabs,
        );
        if (l.can_advance() || !l.summary.is_empty())
            && let Some(super::super::roster::Mode::Play(p)) = self.roster.as_ref().map(|r| &r.mode)
        {
            let lines = l.entries();
            if l.popup
                && let Some(row) = lines.get(l.selected())
            {
                inspect(f, t, l, row);
                return;
            }
            let done = !l.summary.is_empty();
            let heading = if done {
                format!("{} · LEVEL {} · TRAINING COMPLETE", d.name, d.level)
            } else if let Some(a) = &d.advancement
                && a.plan.retrain
            {
                format!("RETRAIN · {} gold", a.fee)
            } else {
                format!("ADVANCEMENT · {}", d.name)
            };
            let inner = panel(f, body, t, &heading, true);
            let [content, footer] = Layout::vertical([Fill(1), Length(2)]).areas(inner);
            let content = Art::beside(f, t, &format!("class/{}", d.class_id), content, 64);
            let mut text = vec![];
            if done {
                text.push(Line::styled(format!("{} · {}", d.class, d.name), t.success));
                text.push(t.divider(content.width.into()));
                let visible = 1 + ((l.summary.len() - 1) * p.reveal).div_ceil(3);
                for line in l.summary.iter().take(visible) {
                    text.push(Line::styled(line.clone(), t.ink));
                }
            } else if let Some(row) = lines.get(l.selected()) {
                text.push(Line::styled(
                    format!("{}   ·   {}/{}", row.source, l.selected() + 1, lines.len()),
                    t.title,
                ));
                text.push(t.divider(content.width.into()));
                if let Some(a) = &d.advancement
                    && let Some(s) = a.steps.get(l.selected())
                {
                    text.push(Line::styled(
                        format!("{} · Applied level {}", row.summary, d.level),
                        t.muted,
                    ));
                    for level in &d.replaced {
                        text.push(Line::styled(format!("Level {level} · Previous choice unavailable. Review the new default."),t.magic));
                    }
                    if p.reveal >= 1 || l.automatic() {
                        for (name, [before, after]) in [
                            ("Max HP", s.hp.map(i32::from)),
                            ("Proficiency", s.proficiency.map(i32::from)),
                            ("Capacity", s.capacity.map(i32::from)),
                        ] {
                            text.push(Line::styled(
                                format!(
                                    "{name:<16} {before:>4} → {after:>4}   {:+}",
                                    after - before
                                ),
                                t.success,
                            ));
                        }
                        for gain in &s.gains {
                            text.push(Line::styled(gain.clone(), t.ink));
                        }
                    }
                    if p.reveal >= 2 || l.automatic() {
                        let index = usize::from(a.plan.picks[usize::from(s.level - 2)]);
                        if !s.options.is_empty() {
                            text.push(Line::styled(
                                format!("YOUR CHOICE   {} / {}", index + 1, s.options.len()),
                                t.title,
                            ));
                            for (i, opt) in s.options.iter().enumerate() {
                                text.push(Line::styled(
                                    format!(
                                        "{} {}. {}{}",
                                        if i == index { ">" } else { " " },
                                        i + 1,
                                        opt,
                                        if i == 0 { " (Default)" } else { "" }
                                    ),
                                    if i == index { t.magic } else { t.ink },
                                ));
                            }
                        }
                        if p.reveal >= 3 || l.automatic() {
                            for (j, technique) in s.techniques.iter().enumerate() {
                                let title = if s.mastery {
                                    if j == 0 {
                                        "Current".into()
                                    } else {
                                        "After mastery".into()
                                    }
                                } else {
                                    format!("Lv {} {}", technique.level, technique.name)
                                };
                                text.push(Line::styled(title, t.title));
                                text.push(Line::styled(
                                    entries::technique_details(technique),
                                    t.ink,
                                ));
                            }
                        }
                    }
                }
            }
            gameplay::reading(f, content, text, &l.scroll, t);
            let help = if p.revealing {
                "[Space] Faster   [X] Reveal"
            } else if done {
                "[Enter] Continue"
            } else {
                "[Q/E] Member   [PgUp/Dn] Read   Valid later choices carry forward."
            };
            f.render_widget(
                Paragraph::new(help)
                    .style(t.muted)
                    .wrap(Wrap { trim: true }),
                footer,
            );
            return;
        }
        if l.tab == 8
            && let Some(party) = &l.party
            && let Some(r) = &self.roster
            && let super::super::roster::Mode::Play(p) = &r.mode
        {
            return self.company(f, body, t, p, &party.ui);
        }
        if l.possessions()
            && let Some(r) = &self.roster
            && let super::super::roster::Mode::Play(p) = &r.mode
            && let Some(pack) = &p.pack
            && let Some(row) = r.page.rows.get(r.selected)
        {
            return self.inventory(f, body, t, p, pack, row);
        }
        let wide = body.width >= 74 && body.height >= 16;
        let [main, side] = Layout::horizontal([
            Fill(1),
            Length(if wide { body.width * 38 / 100 + 1 } else { 0 }),
        ])
        .spacing(u16::from(wide))
        .areas(body);
        if wide {
            let inner = panel(f, side, t, "STATUS", false);
            status(f, inner, t, l)
        }
        let trained = d.skills.iter().filter(|s| s.5.is_some()).count();
        let (heading, tag, headers) = match l.tab {
            1 => (
                "ATTRIBUTES".into(),
                "Save totals".into(),
                vec!["ATTRIBUTE", "SCORE", "MOD", "SAVE"],
            ),
            2 => (
                "SKILLS".into(),
                if l.all {
                    format!("{} skills", d.skills.len())
                } else {
                    format!("{trained} trained")
                },
                vec!["SKILL", "STAT", "TOTAL", "SOURCE"],
            ),
            3 => (
                d.combat
                    .as_ref()
                    .map_or("ABILITIES".into(), |c| c.menu.to_uppercase()),
                d.class.clone(),
                vec!["ABILITY", "COST", "TURN", "STATE"],
            ),
            4 => (
                "LOADOUT".into(),
                "Read only".into(),
                vec!["ITEM", "TYPE", "STATUS"],
            ),
            6 => (
                "ADVANCEMENT".into(),
                format!("Lv {}", d.level),
                vec!["TRAINING", "LEVEL", "HP"],
            ),
            5 => (
                "TRAITS & ORIGINS".into(),
                format!("{} known", usize::from(d.knowledge.is_some())),
                vec!["FEATURE", "ORIGIN", "STATE"],
            ),
            _ => (
                d.name.to_uppercase(),
                format!("Lv {}", d.level),
                vec!["COMBAT", "VALUE", "SOURCE"],
            ),
        };
        let mut block = outline(t, &heading, true).style(t.panel);
        if heading.width() + tag.width() + 8 < main.width.into() {
            block = block.title(Line::styled(format!(" {tag}  "), t.title).right_aligned())
        }
        let inner = block.inner(main);
        f.render_widget(block, main);
        let space = inner.height;
        let [_, list, details] = Layout::vertical([
            Length(u16::from(space >= 14)),
            Fill(1),
            Length(if space >= 14 {
                7
            } else {
                space.saturating_sub(3).min(4)
            }),
        ])
        .areas(inner);
        let entries = l.entries();
        self.table(f, list, t, l, &entries, headers);
        if let Some(row) = entries.get(l.selected()) {
            let mut lines = vec![];
            if details.height >= 4 {
                lines.push(t.divider(details.width.into()))
            }
            if details.height >= 6 && row.cells[0].width() > 18 && inner.width < 52 {
                lines.push(Line::styled(&*row.cells[0], t.magic))
            }
            lines.push(Line::styled(&*row.summary, t.title));
            if details.height >= 6 && lines.len() <= 2 {
                lines.push(Line::default())
            }
            lines.push(Line::styled(&*row.body, t.ink));
            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), details);
            if l.popup {
                inspect(f, t, l, row)
            }
        }
    }
    fn table(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        l: &Live,
        entries: &[Entry],
        headers: Vec<&str>,
    ) {
        let compact = area.width < 38;
        let widths = match (compact, l.tab) {
            (true, 1..=3) => vec![Fill(1), Length(4), Length(4), Length(5)],
            (true, _) => vec![Fill(1), Length(6), Length(6)],
            (_, 1) => vec![Fill(1), Percentage(16), Percentage(13), Percentage(17)],
            (_, 2) => vec![Fill(1), Percentage(11), Percentage(15), Percentage(28)],
            (_, 3) => vec![Fill(1), Percentage(16), Percentage(13), Percentage(26)],
            (_, 5) => vec![Fill(1), Length(11), Length(8)],
            (_, 4) => vec![Fill(1), Percentage(28), Percentage(26)],
            _ => vec![Fill(1), Percentage(17), Percentage(33)],
        };
        let step = if area.height >= 13 { 2 } else { 1 };
        let rows = entries.iter().enumerate().map(|(i, e)| {
            let cells = e.cells.iter().enumerate().map(|(j, s)| {
                let display = match (l.tab, j, s.as_str()) {
                    (5, 0, name) if area.width < 48 => {
                        name.strip_prefix("Identify ").unwrap_or(name)
                    }
                    (5, 2, "Conditional") => "If met",
                    (2, 3, "Background") if compact => "Bg",
                    (2, 3, "Untrained") if compact => "-",
                    (2, 3, "Chosen") if compact => "Pick",
                    (3, 2, "Quick") if compact => "Q",
                    (3, 3, "Affordable") if compact => "OK",
                    (3, 3, "Depleted") if compact => "Empty",
                    _ => s.as_str(),
                };
                Cell::from(display).style(match (l.tab, j, s.as_str()) {
                    (_, _, "Pending" | "Depleted" | "Former") => t.warning,
                    (_, _, "Ready" | "Equipped" | "Known" | "Affordable") => t.success,
                    (3, 1, _) => t.magic,
                    (1 | 2, 2, _) => t.title,
                    _ => t.ink,
                })
            });
            Row::new(cells).bottom_margin(if i + 1 < entries.len() { step - 1 } else { 0 })
        });
        let header = Row::new(if compact {
            match l.tab {
                1 => vec!["ATTRIBUTE", "VAL", "MOD", "SAVE"],
                2 => vec!["SKILL", "STAT", "MOD", "FROM"],
                3 => vec!["ABILITY", "COST", "ACT", "STATE"],
                _ => headers,
            }
        } else {
            headers
        })
        .style(t.muted);
        let table = Table::new(rows, widths)
            .header(header)
            .column_spacing(1)
            .highlight_symbol("> ")
            .row_highlight_style(t.selected);
        let offset = &l.offsets[l.tab];
        let mut state = TableState::default()
            .with_selected(Some(l.selected()))
            .with_offset(offset.get().min(entries.len() - 1));
        f.render_stateful_widget(table, area, &mut state);
        offset.set(state.offset());
        let visible = area.height.saturating_sub(1).div_ceil(step);
        if entries.len() > usize::from(visible) * 2 {
            scrollbar(
                f,
                Rect::new(area.right(), area.y + 1, 1, area.height.saturating_sub(1)),
                entries.len() * step as usize,
                state.offset() * step as usize,
                t,
            );
        } else if entries.len() > usize::from(visible) {
            let arrow = if state.offset() + usize::from(visible) < entries.len() {
                "v"
            } else {
                "^"
            };
            f.render_widget(
                Line::styled(arrow, t.title),
                Rect::new(area.right(), area.y, 1, 1),
            );
        }
        if !l.popup && !l.party.as_ref().is_some_and(|p|p.ui.busy()) && !self.roster.as_ref().is_some_and(|r|matches!(&r.mode,super::super::roster::Mode::Play(p) if p.pack.as_ref().is_some_and(|u|u.dialog.is_some()))) {
            for (i, row) in entries
                .iter()
                .enumerate()
                .skip(state.offset())
                .take(visible.into())
            {
                self.region(
                    Rect::new(
                        area.x,
                        area.y + 1 + (i - state.offset()) as u16 * step,
                        area.width,
                        1,
                    ),
                    i,
                    &row.cells.join(" "),
                )
            }
        }
    }
}
fn status(f: &mut Frame<'_>, area: Rect, t: &Theme, l: &Live) {
    let d = &l.data;
    let Some(c) = &d.combat else { return };
    let big = area.height >= 20;
    let mut lines = vec![
        Line::default(),
        Line::styled(
            if d.name.width() + 7 < area.width as usize {
                format!(
                    "{} Lv {}",
                    sheet::fit(
                        &d.name,
                        (area.width as usize - 6).min(20.max(d.name.width()))
                    ),
                    d.level
                )
            } else {
                d.name.clone()
            },
            t.ink,
        ),
        Line::styled(format!("{} / {}", d.race, d.class), t.magic),
        Line::styled(&*d.background, t.muted),
        Line::styled(d.pronouns.as_deref().unwrap_or(""), t.muted),
    ];
    if big {
        lines.push(Line::default())
    }
    let y = area.y + lines.len() as u16;
    lines.extend([Line::default(), Line::default()]);
    if !big && let Some(&(condition, n)) = c.effects.first() {
        lines.push(Line::styled(
            format!("{condition:?} / {}", entries::duration(condition, n)),
            t.warning,
        ));
    } else {
        lines.push(Line::default());
    }
    let pair = |name: &str, value: String, color| {
        Line::from(vec![
            Span::styled(
                sheet::fit(name, (area.width as usize).saturating_sub(value.width())),
                t.muted,
            ),
            Span::styled(value, color),
        ])
    };
    lines.extend([
        pair("Armor class", c.ac.to_string(), t.ink),
        pair("Experience", format!("{} XP", c.xp), t.ink),
        pair("Saved gold", format!("{} g", c.gold), t.warning),
        pair("Tonics", c.tonics.to_string(), t.ink),
    ]);
    if let Some(ref health) = c.health {
        lines.push(Line::styled(health.clone(), t.warning))
    }
    if big {
        lines.push(pair(
            "Condition",
            c.effects.first().map_or("None".into(), |&(e, n)| {
                format!("{e:?} / {}", entries::duration(e, n))
            }),
            t.warning,
        ));
        lines.push(Line::default())
    }
    lines.extend([
        t.divider(area.width.into()),
        Line::styled(&*c.location, t.title),
        Line::styled(entries::journey(c), t.warning),
    ]);
    if big && let Some(name) = &c.dungeon {
        lines.insert(lines.len() - 2, Line::styled(name.as_str(), t.title))
    }
    let used = lines.len() as u16;
    let space = Rect::new(
        area.x,
        area.y + used,
        area.width,
        area.height.saturating_sub(used),
    );
    if let Some(art) = Art::fit(t, &format!("class/{}", d.class_id), space, 0) {
        art.draw(f, space, t);
    }
    f.render_widget(Paragraph::new(lines), area);
    gameplay::draw_meters(
        f,
        Rect::new(area.x, y, area.width, 2),
        t,
        (c.hp as u16, c.max_hp as u16),
        (
            if c.resource == "PactCharges" {
                "Pact"
            } else {
                &c.resource
            },
            c.points,
            c.capacity,
        ),
    );
}
fn inspect(f: &mut Frame<'_>, t: &Theme, l: &Live, row: &Entry) {
    let area = f.area();
    let r = modal(
        f,
        Rect {
            height: area.height.saturating_sub(u16::from(area.height > 15)),
            ..area
        },
        t,
        if area.width >= 100 { 64 } else { 56 },
        15,
    );
    if l.can_advance()
        && let Some(a) = &l.data.advancement
    {
        let title = if a.plan.retrain {
            format!("RETRAIN · {} gold", a.fee)
        } else {
            format!("ADVANCE · {}", l.data.name)
        };
        let inner = panel(f, r, t, &title, true);
        let [body, foot] = Layout::vertical([Fill(1), Length(1)]).areas(inner);
        let mut lines = vec![];
        for entry in l.entries() {
            lines.extend([
                Line::styled(entry.source, t.title),
                Line::styled(entry.body, t.ink),
                Line::styled(entry.note, t.magic),
            ])
        }
        gameplay::reading(f, body, lines, &l.scroll, t);
        f.render_widget(
            Line::styled("[Enter] Confirm all  [Esc] Edit", t.title),
            foot,
        );
        return;
    }
    let name = &row.cells[0];
    let inner = panel(f, r, t, &format!("INSPECT / {}", name.to_uppercase()), true);
    let [_, body, foot] = Layout::vertical([Length(1), Fill(1), Length(1)]).areas(inner);
    let mut lines = vec![
        Line::styled(row.summary.clone(), t.title),
        Line::styled(row.source.clone(), t.magic),
        Line::default(),
        t.divider(body.width.into()),
        Line::styled(row.body.clone(), t.ink),
        Line::default(),
        Line::styled(row.note.clone(), t.muted),
    ];
    if inner.width < 40 || name.width() + 12 > inner.width as usize {
        lines.insert(0, Line::styled(row.cells.join(" / "), t.ink))
    }
    gameplay::reading(f, body, lines, &l.scroll, t);
    f.render_widget(
        Line::styled(
            if l.can_advance() {
                "[Enter] Confirm"
            } else {
                "[Up/Down] Browse"
            },
            t.title,
        ),
        foot,
    );
    f.render_widget(Line::styled("[Esc] Back", t.title).right_aligned(), foot);
}
