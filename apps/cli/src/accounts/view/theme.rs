use super::*;
#[derive(Clone, Copy)]
enum Depth {
    Mono,
    Basic,
    Indexed,
    Rgb,
}
pub(super) struct Theme {
    pub(super) danger: Color,
    pub(super) magic: Color,
    pub(super) ink: Color,
    pub(super) title: Color,
    pub(super) action: Color,
    pub(super) muted: Color,
    pub(super) warning: Color,
    pub(super) selected: Style,
    pub(super) base: Style,
    pub(super) field: Style,
    pub(super) success: Color,
    pub(super) edge: Color,
    pub(super) bar: &'static str,
    pub(super) rule: &'static str,
}
impl Theme {
    pub(super) fn detect() -> Self {
        let term = env::var("TERM").unwrap_or_default();
        let depth = if cfg!(target_arch = "wasm32") {
            Depth::Rgb
        } else if env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty()) {
            Depth::Mono
        } else {
            match env::var("SUD_COLOR").as_deref() {
                Ok("mono") => Depth::Mono,
                Ok("ansi") => Depth::Basic,
                Ok("256") => Depth::Indexed,
                Ok("truecolor") => Depth::Rgb,
                _ if term == "dumb" => Depth::Mono,
                _ if matches!(env::var("COLORTERM").as_deref(), Ok("truecolor" | "24bit")) => {
                    Depth::Rgb
                }
                _ if term.contains("256color") => Depth::Indexed,
                _ => Depth::Basic,
            }
        };
        let color = |rgb: u32, index, basic| match depth {
            Depth::Mono => Color::Reset,
            Depth::Basic => basic,
            Depth::Indexed => Color::Indexed(index),
            Depth::Rgb => Color::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
        };
        let dark = (cfg!(target_arch = "wasm32")
            || env::var("SUD_BACKGROUND").as_deref() == Ok("dark"))
            && !matches!(depth, Depth::Mono);
        let base = if dark {
            Style::new()
                .fg(color(0xd5dfe9, 253, Color::White))
                .bg(color(0x10151c, 233, Color::Black))
        } else {
            Style::new()
        };

        let selected = if matches!(depth, Depth::Mono) {
            Style::new().reversed()
        } else {
            Style::new()
                .fg(color(0xdff5fc, 255, Color::White))
                .bg(color(0x204353, 24, Color::Blue))
        };
        let ascii = env::var_os("SUD_ASCII").is_some() || term == "dumb";
        // Keep the player's foreground on a light default background.
        let light = env::var("SUD_BACKGROUND").as_deref() == Ok("light");
        let accent = if light {
            color(0x005877, 24, Color::Blue)
        } else {
            color(0x70c5e8, 81, Color::Cyan)
        };
        Self {
            base,
            selected,
            ink: if dark {
                color(0xd5dfe9, 253, Color::White)
            } else {
                Color::Reset
            },
            magic: color(0xbca2ff, 141, Color::Magenta),
            danger: if light {
                color(0x9d2222, 124, Color::Red)
            } else {
                color(0xfa9191, 210, Color::Red)
            },
            title: accent,
            action: if dark {
                color(0x91a7ff, 111, Color::Cyan)
            } else {
                Color::Reset
            },
            muted: if dark {
                color(0x9eb0c4, 146, Color::White)
            } else {
                Color::Reset
            },
            warning: if light {
                color(0x92330d, 124, Color::Red)
            } else {
                color(0xe5b86b, 215, Color::Yellow)
            },
            success: if light {
                color(0x116738, 22, Color::Green)
            } else {
                color(0x82c99b, 114, Color::Green)
            },
            edge: if light {
                color(0xb0bcc5, 249, Color::DarkGray)
            } else {
                color(0x354658, 238, Color::DarkGray)
            },
            field: if dark {
                base.bg(color(0x202a36, 236, Color::Black))
            } else {
                base
            },
            bar: if ascii { "|" } else { "│" },
            rule: if ascii { "-" } else { "─" },
        }
    }
    pub(super) fn feedback(&self, message: &str) -> Color {
        match message {
            "Character saved."
            | "Signed out."
            | "Email verified."
            | "Password changed. Log in again." => self.success,
            s if s.starts_with("Connecting")
                || s.starts_with("Check your inbox")
                || s.starts_with("If eligible") =>
            {
                self.muted
            }
            s if s.contains("adjusted")
                || s.starts_with("Package replaced")
                || s.starts_with("Wait a moment")
                || s.starts_with("Cancelled")
                || s.starts_with("Secure storage") =>
            {
                self.warning
            }
            _ => self.danger,
        }
    }
    pub(super) fn row(&self, text: impl Into<String>, focus: bool) -> Line<'static> {
        let marker = if focus { ">" } else { " " };
        Line::from(Span::styled(
            format!("{marker} {} ", text.into()),
            if focus {
                self.selected
            } else {
                Style::new().fg(self.action)
            },
        ))
    }
    pub(super) fn divider(&self, w: usize) -> Line<'static> {
        Line::styled(self.rule.repeat(w), self.edge)
    }
}
