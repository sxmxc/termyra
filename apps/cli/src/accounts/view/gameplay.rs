use super::super::play::{Play, ScreenMode, service_info};
use super::{
    sheet::{Lines, Pane, fit},
    *,
};
use protocol::{
    play::{PlayState, Scene, Tavern},
    roster::CharacterRow,
};
use std::cell::Cell;

fn gauge(label: &str, value: u16, total: u16) -> String {
    let fill = usize::from(value) * 10 / usize::from(total);
    format!(
        "{label} [{}{}] {value}/{total}",
        "#".repeat(fill),
        "-".repeat(10 - fill)
    )
}
fn status(p: &mut Pane<'_>, t: &Theme, row: &CharacterRow, s: &Scene) {
    p.text("CHARACTER", t.muted);
    p.text(&row.name, t.title);
    p.text(
        format!(
            "{} {}  Lv {}",
            row.race.as_deref().unwrap_or(""),
            row.class.as_deref().unwrap_or(""),
            row.level.map_or("?".into(), |v| v.to_string())
        ),
        t.muted,
    );
    p.text("", t.ink);
    p.text(gauge("HP", s.hp, s.max_hp), t.success);
    p.text(
        gauge(&s.resource, s.points.into(), s.capacity.into()),
        t.magic,
    );
    p.text(format!("AC {}    {} gold", s.armor, s.gold), t.warning);
    p.title("Party");
    p.text(format!("Solo    {} tonics", s.tonics), t.ink);
    p.title("Recovery");
    p.text(
        if s.hp == s.max_hp && matches!(&s.state,PlayState::Tavern(t) if s.points==t.rest_points) {
            "Fully rested"
        } else {
            "Review recovery upstairs"
        },
        t.ink,
    )
}
fn tier(n: u8) -> &'static str {
    match n {
        0 => "Low",
        1 => "Standard",
        2 => "Hard",
        _ => "Deadly",
    }
}
impl Play {
    pub(super) fn render(
        &self,
        t: &Theme,
        row: &CharacterRow,
        w: usize,
        height: usize,
        out: &mut Lines,
        scroll: &Cell<usize>,
    ) {
        use ScreenMode::*;
        let s = &self.scene;
        let left = if w >= 66 {
            (w * 60 / 100).min(w - 32)
        } else {
            w
        };
        let mut a = Pane::new(t, left);
        let mut b = Pane::new(t, if w == left { w } else { w - left - 3 });
        match (self.mode, &s.state) {
            (Menu, _) => {
                a.text("Game menu", t.title);
                a.title("[L] Return to character roster");
                a.text("Release control and keep the saved adventure.", t.ink);
                a.title("[Esc] Resume");
                status(&mut b, t, row, s);
            }
            (Sheet, _) => {
                a.text("Character sheet", t.title);
                if let Some(name) = &self.sheet.pronouns {
                    a.pair("Pronouns", name)
                }
                a.stats(&self.sheet.attributes);
                a.text(format!("{} trained skills", self.sheet.trained), t.muted);
                if let Some(p) = self.sheet.profile.as_deref() {
                    a.origin(p);
                    b.features(p, true)
                }
                a.pair("XP", &s.xp);
                status(&mut a, t, row, s);
            }
            (Inventory, _) => {
                a.text("Inventory", t.title);
                a.pair("Tonics", s.tonics);
                a.pair("Gold", &s.gold);
                if let Some(d) = self.sheet.profile.as_ref().and_then(|p| p.details.as_ref()) {
                    a.title("Current inventory");
                    if d.inventory.is_empty() {
                        a.text("Empty", t.muted)
                    }
                    for item in &d.inventory {
                        a.text(item, t.ink)
                    }
                } else {
                    a.pair("Items", self.sheet.items)
                }
                status(&mut b, t, row, s)
            }
            (Board | Prepare, PlayState::Tavern(home)) => {
                self.board(t, home, w, height, out);
                let board = &home.board;
                if let Some(c) = board.contracts.get(self.contract) {
                    a.text(format!("{}  /  {}", board.theme, tier(c.threat)), t.title);
                    a.text(format!("Objective   Defeat {}", board.boss), t.ink);
                    a.text(
                        format!("Possible    {}", board.inhabitants.join(", ")),
                        t.muted,
                    );
                    a.text(format!("Scope       {} rooms", c.rooms), t.muted);
                    a.text(format!("Bounty      {} gold", c.bounty), t.warning);
                    if home.hardcore {
                        a.text("Hardcore: death is permanent.", t.danger)
                    }
                    if self.mode == Prepare {
                        a.title("[D] Depart on this contract")
                    }
                    b.text("Readiness", t.title);
                    b.text(format!("{}  /  Solo", row.name), t.ink);
                    b.text(gauge("HP", s.hp, s.max_hp), t.success);
                    b.text(
                        gauge(&s.resource, s.points.into(), s.capacity.into()),
                        t.magic,
                    );
                    b.text(format!("{} tonics", s.tonics), t.ink);
                    if s.hp < s.max_hp || s.points < home.rest_points {
                        b.text("Rest available upstairs", t.warning)
                    }
                } else {
                    a.text("No contracts available.", t.muted)
                }
            }
            (Rest, PlayState::Tavern(home)) => {
                a.text("Rest upstairs", t.title);
                a.title(format!(
                    "{} hours  /  {} gold",
                    home.rest_seconds / 3600,
                    home.rest_gold
                ));
                a.text(
                    format!(
                        "Restore full HP. {} becomes {}/{}. Your contracts stay on the board.",
                        s.resource, home.rest_points, s.capacity
                    ),
                    t.ink,
                );
                a.title("[R] Confirm rest");
                status(&mut b, t, row, s)
            }
            (_, PlayState::Tavern(home)) => {
                a.text(format!("{}  /  Tavern", s.location), t.title);
                a.text("Safe location", t.success);
                a.text("", t.ink);
                a.text(&s.description, t.ink);
                a.title("SERVICES");
                for (i, service) in home.services.iter().enumerate() {
                    if height >= 20 && w >= 66 {
                        a.text("", t.ink)
                    }
                    let (key, name, _) = service_info(*service);
                    a.option(
                        &format!("[{}] {name}", key.to_ascii_uppercase()),
                        self.service == i,
                    )
                }
                a.text("", t.ink);
                match home.services[self.service] {
                    protocol::play::Service::Board => a.text(
                        format!("Browse {} expeditions", home.board.contracts.len()),
                        t.muted,
                    ),
                    protocol::play::Service::Rest => a.text(
                        format!(
                            "{} hours / {} gold",
                            home.rest_seconds / 3600,
                            home.rest_gold
                        ),
                        t.muted,
                    ),
                    other => a.text(service_info(other).2, t.muted),
                }
                if home.rested {
                    a.title("Rest complete. HP restored.")
                }
                for event in &s.log {
                    a.text(event, t.success)
                }
                status(&mut b, t, row, s)
            }
            (_, state) => {
                a.text(format!("{} / {}", row.name, s.location), t.title);
                a.text(
                    format!(
                        "HP {}/{}  AC {}  {} {}/{}",
                        s.hp, s.max_hp, s.armor, s.resource, s.points, s.capacity
                    ),
                    t.ink,
                );
                a.text(format!("{} gold   {} XP", s.gold, s.xp), t.muted);
                a.text(&s.description, t.ink);
                if let PlayState::Expedition { details, choices } = state {
                    for v in details {
                        a.text(v, t.title)
                    }
                    for (i, c) in choices.iter().enumerate() {
                        b.text(format!("[{}] {}", i + 1, c.label), t.action)
                    }
                }
                for event in &s.log {
                    a.text(event, t.ink)
                }
            }
        }
        a.spread(b, out, height.saturating_sub(out.len()), w, scroll)
    }
    fn board(&self, t: &Theme, home: &Tavern, w: usize, height: usize, out: &mut Lines) {
        let board = &home.board;
        let count = board.contracts.len();
        let spacious = height >= 20 && w >= 66;
        let visible = height.saturating_sub(if spacious { 15 } else { 11 }).max(1);
        let start = (self.contract + 1).saturating_sub(visible);
        let width = w.saturating_sub(31);
        let compact = w < 49;
        out.push(Line::styled(
            format!(
                "{}  /  {} contracts",
                if self.mode == ScreenMode::Prepare {
                    "Prepare expedition"
                } else {
                    "Dungeon board"
                },
                count
            ),
            t.title,
        ));
        if self.mode == ScreenMode::Board {
            if spacious {
                out.push(Line::default());
            }
            out.push(Line::styled(
                if compact {
                    "  Rooms   Threat     Bounty".into()
                } else {
                    format!("  {}Rooms    Threat     Bounty", fit("Dungeon", width))
                },
                t.muted,
            ));
            if spacious {
                out.push(Line::default());
            }
            for (i, c) in board.contracts.iter().enumerate().skip(start).take(visible) {
                let name = if compact {
                    String::new()
                } else {
                    fit(&board.theme, width)
                };
                out.push(t.row(
                    format!("{name}{:<9}{:<11}{} g", c.rooms, tier(c.threat), c.bounty),
                    self.contract == i,
                ))
            }
        }
        if spacious {
            out.push(Line::default());
        }
        out.push(t.divider(w));
        if spacious {
            out.push(Line::default());
        }
    }
}
