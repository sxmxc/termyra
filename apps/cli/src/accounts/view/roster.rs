use super::super::roster::{Mode, Roster};
use super::sheet::{Pane, fit};
use super::*;
use protocol::roster::{CharacterState, Lifecycle};
fn status(state: CharacterState) -> &'static str {
    match state {
        CharacterState::Active => "Active",
        CharacterState::Expired => "Expired",
        CharacterState::Recoverable => "Recoverable",
        CharacterState::Retired => "Retired",
        CharacterState::Deceased => "Deceased",
    }
}
impl Roster {
    pub(super) fn render(&self, t: &Theme, w: usize, room: usize, lines: &mut Vec<Line<'static>>) {
        let page = &self.page;
        let heading = if page.archive {
            "Archives"
        } else {
            "Characters"
        };
        lines.push(Line::styled(
            format!("{heading}   {}/{} active", page.used, page.slots),
            t.title,
        ));
        let wide = w >= 66;
        let col = if wide { (w * 55 / 100).min(w - 31) } else { w };
        let mut pane = Pane::new(t, if wide { w - col - 3 } else { w });
        let Some(selected) = page.rows.get(self.selected) else {
            lines.push(Line::styled(
                if !self.after.is_empty() {
                    "No further characters."
                } else if page.archive {
                    "No archived characters."
                } else {
                    "No active characters."
                },
                t.muted,
            ));
            if !page.archive && page.used < u32::from(page.slots) {
                let choices = ["[Q] Quick create", "[C] Custom create", "[A] Archives"];
                let help = [
                    "Choose race and class, then edit a recommended build.",
                    "Choose your background, scores, training, traits and equipment.",
                    "Inspect past characters or restore a recent deletion.",
                ];
                if room >= 11 {
                    lines.push(Line::default())
                }
                for (i, s) in choices.iter().enumerate() {
                    lines.push(t.row(fit(s, 20), self.selected == i));
                    if room >= 12 && w >= 66 || i == self.selected {
                        lines.push(Line::styled(format!("  {}", help[i]), t.muted))
                    }
                    if room >= 12 {
                        lines.push(Line::default())
                    }
                }
            }
            return;
        };
        let summary = selected.summary.as_deref();
        let state = status(selected.state);
        let level = selected
            .level
            .map_or_else(|| "--".to_owned(), |n| n.to_string());
        match &self.mode {
            Mode::Play(scene, _, false) => {
                lines.pop();
                lines.push(Line::styled(
                    format!("{} · {}", selected.name, scene.location),
                    t.title,
                ));
                let mut info = Pane::new(t, col);
                info.text(
                    format!(
                        "HP {}/{}  AC {}  {} {}/{}",
                        scene.hp,
                        scene.max_hp,
                        scene.armor,
                        scene.resource,
                        scene.points,
                        scene.capacity
                    ),
                    t.ink,
                );
                info.text(format!("{} gold   {} XP", scene.gold, scene.xp), t.muted);
                info.text(&scene.description, t.ink);
                for detail in &scene.details {
                    info.text(detail, t.title)
                }
                for entry in &scene.log {
                    info.text(entry, t.ink)
                }
                for (i, c) in scene.choices.iter().enumerate() {
                    pane.text(format!("[{}] {}", i + 1, c.label), t.action)
                }
                info.spread(pane, lines, room.saturating_sub(1), w, &self.scroll);
                return;
            }
            Mode::Sheet(sheet, _) | Mode::Play(_, sheet, true) => {
                let mut info = Pane::new(t, col);
                let title = if matches!(self.mode, Mode::Sheet(_, true) | Mode::Play(..)) {
                    "Selected"
                } else {
                    "Inspection"
                };
                lines.push(Line::styled(format!("{title}  {}", selected.name), t.title));
                info.pair("Status", state);
                info.pair("Level", level);
                if let Some(pronouns) = &sheet.pronouns {
                    info.pair("Pronouns", pronouns)
                }
                if let Some(b) = sheet.profile.as_deref() {
                    info.origin(b);
                    info.allocation(b);
                    pane.features(b, true)
                } else {
                    info.pair("Race", selected.race.as_deref().unwrap_or("Unknown"));
                    info.pair("Class", selected.class.as_deref().unwrap_or("Unknown"));
                    info.stats(&sheet.attributes);
                    pane.text(
                        format!("{} trained skills   {} items", sheet.trained, sheet.items),
                        t.ink,
                    );
                    pane.text("Detailed grants unavailable.", t.muted)
                }
                info.spread(pane, lines, room.saturating_sub(2), w, &self.scroll);
                return;
            }
            Mode::Manage => {
                lines.push(Line::styled(format!("Manage {}", selected.name), t.title));
                if page.archive {
                    lines.push(Line::raw("[U] Restore to a free slot"));
                    if let Some(s) = summary.and_then(|s| s.recover_until.as_ref()) {
                        lines.push(Line::raw(format!("Recover until {s}")))
                    }
                } else {
                    lines.push(Line::styled("[D] Delete   Recover for 7 days", t.warning));
                    lines.push(Line::styled("[T] Retire   Permanent", t.danger))
                }
                return;
            }
            Mode::Confirm(change, _) => {
                let (verb, detail, color) = match change {
                    Lifecycle::Delete => (
                        "Delete",
                        "Free this slot. Recover within 7 days while the name is reserved.",
                        t.warning,
                    ),
                    Lifecycle::Retire => (
                        "Retire",
                        "Permanent. Free this slot and reserve the name for 30 days.",
                        t.danger,
                    ),
                    Lifecycle::Restore => (
                        "Restore",
                        "Use one free slot to return to the active roster.",
                        t.title,
                    ),
                };
                lines.push(Line::styled(format!("{verb} {}?", selected.name), color));
                lines.push(Line::raw(detail));
                return;
            }
            Mode::Create(_) => return,
            Mode::List => {}
        }
        pane.title(&selected.name);
        pane.pair("Race", selected.race.as_deref().unwrap_or("Unknown"));
        pane.pair("Class", selected.class.as_deref().unwrap_or("Unknown"));
        pane.pair("Status", state);
        if let Some(s) = summary {
            if let Some(bg) = &s.background {
                pane.pair("Background", bg)
            }
            if let Some(a) = &s.attributes {
                pane.title("Attributes");
                pane.stats(a)
            }
            if let Some(n) = s.trained {
                pane.pair("Trained", format!("{n} skills"))
            }
            if let Some(p) = &s.package {
                pane.pair("Package", p)
            }
            pane.pair("Inventory", format!("{} items", s.items));
            if let Some(d) = &s.recover_until {
                pane.pair("Until", d)
            }
        }
        let status_width = if page.archive { 11 } else { 6 };
        let name = (col - status_width - 16).clamp(8, 24);
        let class = col - name - status_width - 8;
        let format_row = |n: &str, lv: &str, c: &str, state: &str| {
            format!(
                "{} {lv:>2} {} {}",
                fit(n, name),
                fit(c, class),
                fit(state, status_width)
            )
        };
        lines.push(Line::styled(
            format!("  {}", format_row("NAME", "LV", "CLASS", "STATUS")),
            t.muted,
        ));
        let left = page
            .rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                t.row(
                    format_row(
                        &r.name,
                        &r.level.map_or_else(|| "--".into(), |n| n.to_string()),
                        r.class.as_deref().unwrap_or("Unknown"),
                        status(r.state),
                    ),
                    i == self.selected,
                )
            })
            .collect();
        pane.draw(
            lines,
            left,
            self.selected,
            room.saturating_sub(2),
            w,
            &self.scroll,
        );
    }
}
