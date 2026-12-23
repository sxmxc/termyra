use super::*;
#[derive(Clone, Copy)]
pub(super) enum Depth {
    Mono,
    Basic,
    Indexed,
    Rgb,
}
pub(super) struct Theme {
    pub(super) artwork: bool,
    #[cfg(target_arch = "wasm32")]
    pub(super) illustration: std::cell::Cell<Option<(Rect, &'static Art)>>,
    pub(super) depth: Depth,
    pub(super) light: bool,
    pub(super) danger: Color,
    pub(super) magic: Color,
    pub(super) ink: Color,
    pub(super) title: Color,
    pub(super) action: Color,
    pub(super) muted: Color,
    pub(super) warning: Color,
    pub(super) selected: Style,
    pub(super) panel: Style,
    pub(super) strip: Style,
    pub(super) base: Style,
    pub(super) field: Style,
    pub(super) success: Color,
    pub(super) edge: Color,
    pub(super) bar: &'static str,
    pub(super) rule: &'static str,
}
impl Theme {
    #[cfg(any(test, not(target_arch = "wasm32")))]
    pub(super) fn detect() -> Self {
        Self::configured(Default::default())
    }
    pub(super) fn configured(settings: settings::Settings) -> Self {
        use settings::{ColorDepth, Palette};
        let settings = settings.effective();
        let term = env::var("TERM").unwrap_or_default();
        let depth = if settings.theme == Palette::Monochrome {
            Depth::Mono
        } else if cfg!(target_arch = "wasm32") {
            Depth::Rgb
        } else {
            match settings.color_depth {
                ColorDepth::Ansi => Depth::Basic,
                ColorDepth::Indexed => Depth::Indexed,
                ColorDepth::TrueColor => Depth::Rgb,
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
        let dark = settings.theme == Palette::Termyra && !matches!(depth, Depth::Mono);
        let base = if dark {
            Style::new()
                .fg(color(0xe3edf7, 253, Color::White))
                .bg(color(0x0c1521, 233, Color::Black))
        } else {
            Style::new().bg(Color::Reset)
        };

        let selected = if matches!(depth, Depth::Mono) {
            Style::new().reversed()
        } else {
            Style::new()
                .fg(color(0xe3edf7, 255, Color::White))
                .bg(color(0x155571, 24, Color::Blue))
        };
        let ascii = env::var_os("TERMYRA_ASCII").is_some() || term == "dumb";
        // Keep the player's foreground on a light default background.
        let light = !dark && env::var("TERMYRA_BACKGROUND").as_deref() == Ok("light");
        let accent = if light {
            color(0x005877, 24, Color::Blue)
        } else {
            color(0x6be9e6, 81, Color::Cyan)
        };
        Self {
            artwork: settings.artwork,
            #[cfg(target_arch = "wasm32")]
            illustration: Default::default(),
            depth,
            light,
            panel: if dark {
                base.bg(color(0x111f2e, 234, Color::Black))
            } else {
                base
            },
            strip: if dark {
                base.bg(color(0x192d41, 236, Color::Black))
            } else {
                base
            },
            base,
            selected,
            ink: if dark {
                color(0xe3edf7, 253, Color::White)
            } else {
                Color::Reset
            },
            magic: color(0xbcacff, 141, Color::Magenta),
            danger: if light {
                color(0x9d2222, 124, Color::Red)
            } else {
                color(0xff8985, 210, Color::Red)
            },
            title: accent,
            action: if dark {
                color(0x6be9e6, 111, Color::Cyan)
            } else {
                Color::Reset
            },
            muted: if dark {
                color(0x94acbf, 146, Color::White)
            } else {
                Color::Reset
            },
            warning: if light {
                color(0x92330d, 124, Color::Red)
            } else {
                color(0xfbc378, 215, Color::Yellow)
            },
            success: if light {
                color(0x116738, 22, Color::Green)
            } else {
                color(0x84e3ae, 114, Color::Green)
            },
            edge: if light {
                color(0xb0bcc5, 249, Color::DarkGray)
            } else {
                color(0x38546a, 238, Color::DarkGray)
            },
            field: if dark {
                base.bg(color(0x192d41, 236, Color::Black))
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
