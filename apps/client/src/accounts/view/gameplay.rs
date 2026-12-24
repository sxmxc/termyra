pub(super) use social::{draw_meters, resource};
pub(super) use tavern::reading;
pub(super) mod battle;
mod chart;
mod dungeon;
mod social;
use super::super::play::{Play, ScreenMode};
use super::{
    sheet::{Lines, Pane},
    *,
};
use protocol::{
    play::{PlayState, Scene, Tavern},
    roster::CharacterRow,
};
use std::cell::Cell;
mod story;
mod tavern;

fn deployment(s: &Scene) -> String {
    let count = match &s.state {
        PlayState::Tavern(t) => t.party.len(),
        PlayState::Expedition { exploration, .. } => exploration.party.len(),
        PlayState::Combat(b) => b.party.len(),
        PlayState::Memorial => 0,
    };
    if count > 1 {
        format!("Company {count}")
    } else {
        "Solo".into()
    }
}
fn status(p: &mut Pane<'_>, t: &Theme, row: &CharacterRow, s: &Scene) {
    p.text("CHARACTER", t.muted);
    p.text(&row.name, t.title);
    p.text(
        format!(
            "{} {}  Lv {}",
            row.race.as_deref().unwrap_or(""),
            row.class.as_deref().unwrap_or(""),
            s.level
        ),
        t.muted,
    );
    p.text("", t.ink);
    p.text(format!("HP {}/{}", s.hp, s.max_hp), t.success);
    p.text(
        format!(
            "{} {}/{}",
            social::resource(&s.resource),
            s.points,
            s.capacity
        ),
        t.magic,
    );
    p.text(format!("AC {}    {} gold", s.armor, s.gold), t.warning);

    p.text(
        format!(
            "{}   {}",
            deployment(s),
            crate::accounts::view::tonics(s.tonics)
        ),
        t.ink,
    );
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
        3 => "Deadly",
        4 => "Dire",
        _ => "Mythic",
    }
}
impl Play {
    pub(super) fn draw_game(
        &self,
        frame: &mut ratatui::Frame<'_>,
        area: Rect,
        t: &Theme,
        row: &CharacterRow,
        scroll: &Cell<usize>,
    ) {
        if self.reading_story() {
            return self.story_panel(frame, area, t);
        }
        if matches!(self.mode, ScreenMode::Main)
            && matches!(self.scene.state, PlayState::Expedition { .. })
            && (self.exploring() || area.width >= 64 && area.height >= 17)
        {
            return self.dungeon(frame, area, t, row, scroll);
        }
        if let PlayState::Tavern(home) = &self.scene.state {
            match self.mode {
                ScreenMode::Main | ScreenMode::Rest => {
                    return self.lobby(frame, area, t, row, home, scroll);
                }
                ScreenMode::Board | ScreenMode::Prepare => {
                    return self.board(frame, area, t, row, home, scroll);
                }
                _ => {}
            }
        }
        let mut lines = vec![];
        self.render(
            t,
            row,
            usize::from(area.width),
            usize::from(area.height),
            &mut lines,
            scroll,
        );
        frame.render_widget(Paragraph::new(lines), area);
    }
    fn render(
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
                a.title("[P] Settings");
                if self.social.role != protocol::social::Role::Player {
                    a.title("[M] Moderation");
                }
                if self.social.role == protocol::social::Role::Administrator {
                    a.title("[A] Administration");
                }
                a.title("[L] Return to character roster");
                a.text("Release control and keep the saved adventure.", t.ink);
                #[cfg(not(target_arch = "wasm32"))]
                a.title("[Q] Quit game");
                a.title("[Esc] Resume");
                status(&mut b, t, row, s);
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
                if let PlayState::Expedition {
                    details, choices, ..
                } = state
                {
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
}

/// A die face is distinct from an initiative total or a derived modifier.
fn paragraphs(text: &str, style: ratatui::style::Color) -> Vec<Line<'static>> {
    text.split('\n')
        .map(|s| Line::styled(s.to_owned(), style))
        .collect()
}

fn die(t: &Theme, face: i16) -> Span<'static> {
    use ratatui::style::Modifier;
    use theme::Depth;
    let (rgb, index, basic) = match face {
        20 => (Color::Rgb(121, 80, 12), 94, Color::Yellow),
        1 => (Color::Rgb(135, 40, 57), 88, Color::Red),
        _ => (Color::Rgb(72, 58, 108), 60, Color::Magenta),
    };
    let style = match t.depth {
        Depth::Mono => Style::new().add_modifier(Modifier::REVERSED),
        Depth::Basic => Style::new().bg(basic).fg(Color::Black),
        Depth::Indexed => Style::new()
            .bg(Color::Indexed(index))
            .fg(Color::Indexed(231)),
        Depth::Rgb => Style::new().bg(rgb).fg(Color::Rgb(255, 255, 255)),
    };
    Span::styled(format!(" d20 {face} "), style.add_modifier(Modifier::BOLD))
}

fn check_line(t: &Theme, c: &protocol::play::Check, detailed: bool) -> Line<'static> {
    let mut spans = vec![Span::styled(format!("{} · ", c.skill), t.ink)];
    if detailed {
        spans.push(die(t, c.die));
        spans.push(Span::styled(
            format!(
                " {:+} = {} vs DC {} · ",
                c.modifier,
                i32::from(c.die) + i32::from(c.modifier),
                c.target
            ),
            t.ink,
        ));
    }
    spans.push(if c.success {
        Span::styled("Success", t.success)
    } else {
        Span::styled("Failure", t.danger)
    });
    if detailed && c.skill_bonus != 0 {
        spans.push(Span::styled(
            format!(" (includes skill bonus {:+})", c.skill_bonus),
            t.muted,
        ));
    }
    Line::from(spans)
}

#[cfg(test)]
mod dice_tests {
    use super::*;
    #[test]
    fn only_faces_receive_roll_emphasis() {
        let mut t = Theme::detect();
        t.depth = theme::Depth::Rgb;
        let check = protocol::play::Check {
            skill: "Insight".into(),
            die: 16,
            modifier: 4,
            target: 13,
            skill_bonus: 2,
            success: true,
        };
        let line = check_line(&t, &check, true);
        assert_eq!(line.spans[1].content, " d20 16 ");
        assert!(line.spans[2].content.contains("+4 = 20 vs DC 13"));
        assert_eq!(line.spans[2].style.bg, None);
        assert_ne!(line.spans[1].style.bg, die(&t, 20).style.bg);
        assert_ne!(die(&t, 1).style.bg, die(&t, 20).style.bg);
        assert_eq!(
            check_line(&t, &check, false).to_string(),
            "Insight · Success"
        );
        t.depth = theme::Depth::Mono;
        assert_eq!(check_line(&t, &check, true).to_string(), line.to_string());
    }
}
