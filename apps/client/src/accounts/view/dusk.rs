//! Signed-out scene. The embedded patches always refer to the same first frame.
use super::*;
use ratatui::buffer::Buffer;
use std::sync::OnceLock;
use theme::Depth;

pub(in crate::accounts) const FRAME_MS: u64 = 125;
pub(in crate::accounts) const FRAMES: usize = 96;
const WIDTH: usize = 132;
const HEIGHT: usize = 33;
const NIGHT: Color = Color::Rgb(19, 28, 48);
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

#[derive(serde::Deserialize)]
struct Asset<'a> {
    width: usize,
    height: usize,
    frame_ms: u64,
    #[serde(borrow)]
    palette: Vec<(&'a str, &'a str, &'a str)>,
    base: Vec<u16>,
    patches: Vec<Vec<u16>>,
}

struct Art {
    palette: Vec<(&'static str, Color, Color)>,
    base: Vec<u16>,
    patches: Vec<Vec<u16>>,
}

impl Art {
    fn decode() -> Option<Self> {
        let data: Asset = serde_json::from_str(include_str!("../../../assets/dusk.json")).ok()?;
        let valid = |i: &u16| usize::from(*i) < data.palette.len();
        if (data.width, data.height, data.frame_ms) != (WIDTH, HEIGHT, FRAME_MS)
            || data.base.len() != WIDTH * HEIGHT
            || !data.base.iter().all(valid)
            || data.patches.len() != FRAMES
            || !data.patches[0].is_empty()
            || data.patches.iter().any(|p| {
                !p.len().is_multiple_of(2)
                    || p.as_chunks::<2>()
                        .0
                        .iter()
                        .any(|c| usize::from(c[0]) >= WIDTH * HEIGHT || !valid(&c[1]))
            })
        {
            return None;
        }
        let palette = data
            .palette
            .into_iter()
            .map(|(s, fg, bg)| {
                if s.width() != 1 || s.chars().any(char::is_control) {
                    return None;
                }
                Some((s, fg.parse().ok()?, bg.parse().ok()?))
            })
            .collect::<Option<_>>()?;
        Some(Self {
            palette,
            base: data.base,
            patches: data.patches,
        })
    }

    fn get() -> Option<&'static Self> {
        static ART: OnceLock<Option<Art>> = OnceLock::new();
        ART.get_or_init(Self::decode).as_ref()
    }

    fn paint(&self, buf: &mut Buffer, layout: Layout, t: &Theme, frame: usize, logo: bool) {
        let mut cells = [0u16; WIDTH * HEIGHT];
        cells.copy_from_slice(&self.base);
        for pair in self.patches[frame % FRAMES].as_chunks::<2>().0 {
            cells[usize::from(pair[0])] = pair[1];
        }
        let mut put = |x: u16, y: u16, sx: u16, sy: u16, title: bool| {
            let (mut glyph, fg, bg) =
                self.palette[usize::from(cells[usize::from(sy) * WIDTH + usize::from(sx)])];
            if !title && (38..93).contains(&sx) && (3..7).contains(&sy) {
                return;
            }
            let both = title && bg != NIGHT && fg != NIGHT;
            let background = if bg == NIGHT {
                Layout::ground(t)
            } else {
                shade(t, bg, title)
            };
            let foreground = if title && fg == NIGHT {
                Layout::ground(t)
            } else {
                shade(t, fg, title)
            };
            if both && foreground == background {
                glyph = "█"
            }
            buf[(x, y)]
                .set_symbol(glyph)
                .set_fg(foreground)
                .set_bg(background);
        };
        let w = layout.width;
        let h = layout.height;
        if layout.full() {
            let left = (w - 132) / 2;
            for y in 0..33 {
                for x in 0..132 {
                    put(left + x, layout.top + y, x, y, false)
                }
            }
        } else if layout.scenery() {
            // Anchor the bell and the crow on opposite sides of the controls.
            // Keep the gate when it fits, otherwise retain the tree and graves.
            let side = (w - 28) / 2;
            let left = side.min(52);
            let inn = (52 - left).min(17);
            let right = if side >= 46 { 66 } else { 85 };
            let first = 33u16.saturating_sub(h).min(11);
            for sy in first..(first + h).min(33) {
                let y = layout.top + sy - first;
                let sky = y < layout.logo_y() + 5;
                for x in 0..left {
                    let dest = side - left + x;
                    if !sky || dest + 1 < (w - 55) / 2 {
                        put(dest, y, inn + x, sy, false);
                    }
                    let dest = w - side + x;
                    // Take the moon from the outer sky, clear of the embedded logo.
                    let sx = if sy < 9 { 132 - left + x } else { right + x };
                    if sx < 132 && (!sky || dest > (w + 55) / 2) {
                        put(dest, y, sx, sy, false);
                    }
                }
                // Continue the hanging bell below the controls on smaller screens.
                if y > layout.row(3).y {
                    for sx in inn + left..52 {
                        put(side - left + sx - inn, y, sx, sy, false);
                    }
                }
            }
        }
        if logo {
            for y in 0..4 {
                for x in 0..55 {
                    put((w - 55) / 2 + x, layout.logo_y() + y, 38 + x, 3 + y, true)
                }
            }
        }
    }
}

pub(super) fn shade(t: &Theme, c: Color, title: bool) -> Color {
    let Color::Rgb(r, g, b) = c else { return c };
    if t.light && title {
        return t.title;
    }
    match t.depth {
        Depth::Mono => Color::Reset,
        Depth::Rgb => c,
        Depth::Basic if title => {
            if g > 220 {
                Color::White
            } else {
                Color::Cyan
            }
        }
        Depth::Basic if r > b => Color::Yellow,
        Depth::Basic if g > 115 => Color::Blue,
        Depth::Basic => Color::DarkGray,
        Depth::Indexed => {
            let level = |v: u8| match v {
                0..=47 => 0,
                48..=114 => 1,
                115..=154 => 2,
                155..=194 => 3,
                195..=234 => 4,
                _ => 5,
            };
            if !title && g < 90 && b > r {
                Color::Indexed(234 + g / 10)
            } else {
                Color::Indexed(16 + 36 * level(r) + 6 * level(g) + level(b))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::accounts) struct Layout {
    width: u16,
    height: u16,
    top: u16,
}
impl Layout {
    pub(in crate::accounts) fn new(w: u16, h: u16) -> Self {
        let height = h.saturating_sub(4);
        Self {
            width: w,
            height,
            top: height.saturating_sub(33) / 2,
        }
    }
    fn full(self) -> bool {
        self.width >= 132 && self.height >= 33
    }
    fn scenery(self) -> bool {
        self.width >= 80 && self.height >= 20
    }
    fn logo_y(self) -> u16 {
        self.top
            + if self.height >= 28 {
                3
            } else if self.height >= 21 {
                1
            } else {
                0
            }
    }
    pub(in crate::accounts) fn row(self, i: usize) -> Rect {
        let (first, step) = match self.height {
            28..=u16::MAX => (10, 3),
            21..=27 => (6, 2),
            17..=20 => (5, 2),
            _ => (5, 1),
        };
        Rect::new(
            (self.width - 28) / 2,
            self.top + first + i as u16 * step,
            28,
            1,
        )
    }
    pub(in crate::accounts) fn footer(self) -> u16 {
        self.height.min(33) + self.top
    }
    pub(in crate::accounts) fn version(self) -> Rect {
        Rect::new(
            self.width - 2 - VERSION.len() as u16,
            self.footer() + 1,
            VERSION.len() as u16,
            1,
        )
    }
    fn original_colors(t: &Theme) -> bool {
        t.rule != "-" && Self::ground(t) == NIGHT
    }
    fn ground(t: &Theme) -> Color {
        match (t.depth, t.base.bg) {
            (Depth::Rgb, Some(Color::Rgb(..))) => NIGHT,
            (Depth::Indexed, Some(Color::Indexed(_))) => Color::Indexed(234),
            _ => t.base.bg.unwrap_or(Color::Reset),
        }
    }
}

impl Form {
    pub(in crate::accounts) fn menu_items(
        &self,
    ) -> [(&'static str, &'static str); if cfg!(target_arch = "wasm32") { 3 } else { 4 }] {
        [
            ("L", "Log in"),
            (
                "C",
                match self.registration {
                    Registration::Open => "Create account",
                    Registration::Closed => "Registration closed",
                    Registration::Invite => "Create with invite",
                },
            ),
            ("P", "Settings"),
            #[cfg(not(target_arch = "wasm32"))]
            ("Q", "Quit"),
        ]
    }

    pub(in crate::accounts) fn animate_dusk(&self, system_reduce: bool, w: u16, h: u16) -> bool {
        if self.screen != Screen::Menu
            || self.info.is_some()
            || self.preferences.draft.is_some()
            || !Layout::new(w, h).scenery()
        {
            return false;
        }
        let t = Theme::configured(self.preferences.saved);
        t.artwork
            && t.rule != "-"
            && match self.preferences.saved.effective().reduced_motion {
                settings::Motion::Off => true,
                settings::Motion::On => false,
                settings::Motion::Auto => !system_reduce,
            }
    }

    pub(super) fn dusk(&self, f: &mut ratatui::Frame<'_>, title: &str, busy: bool, t: &Theme) {
        let area = f.area();
        let l = Layout::new(area.width, area.height);
        let themed = Layout::original_colors(t);
        let ink = if themed {
            Color::Rgb(237, 243, 245)
        } else {
            t.ink
        };
        let key = if themed {
            Color::Rgb(131, 220, 243)
        } else {
            t.title
        };
        let base = t.base.bg(Layout::ground(t)).fg(ink);
        let buf = f.buffer_mut();
        buf.set_style(area, base);
        let branded = title == "Termyra" && matches!(self.abbreviation.as_str(), "" | "T");
        let art = (t.artwork && t.rule != "-" && area.width >= 55)
            .then(Art::get)
            .flatten();
        if let Some(art) = art {
            art.paint(buf, l, t, self.dusk_frame, branded);
        }
        if !branded || art.is_none() {
            let label = if branded {
                "TERMYRA".to_owned()
            } else if self.abbreviation.is_empty() {
                title.to_owned()
            } else {
                format!("{} / {title}", self.abbreviation)
            };
            let w = area.width.min(label.len() as u16);
            buf.set_stringn(
                (area.width - w) / 2,
                l.logo_y() + 1,
                label,
                w.into(),
                base.fg(key).bold(),
            );
        }
        for (i, (shortcut, label)) in self.menu_items().into_iter().enumerate() {
            let row = l.row(i);
            let selected = self.field == i;
            let style = if !selected {
                base
            } else if themed {
                base.bg(Color::Rgb(8, 83, 114))
            } else {
                t.selected
            };
            let accent = if selected && !themed {
                style
            } else {
                style.fg(key)
            };
            buf.set_style(row, style);
            if selected {
                buf.set_string(row.x + 1, row.y, if themed { "›" } else { ">" }, style);
                if label.len() <= 14 {
                    buf.set_string(row.x + 22, row.y, "Enter", accent);
                }
            }
            buf.set_string(row.x + 3, row.y, format!("[{shortcut}]"), accent);
            buf.set_string(row.x + 7, row.y, label, style);
        }
        self.menu_footer(f, t, l, base, base.fg(key), busy);
    }

    fn menu_footer(
        &self,
        f: &mut ratatui::Frame<'_>,
        t: &Theme,
        l: Layout,
        base: Style,
        accent: Style,
        busy: bool,
    ) {
        let themed = Layout::original_colors(t);
        let buf = f.buffer_mut();
        let y = l.footer();
        let w = l.width;
        let v = l.version();
        let muted = base.fg(if themed {
            Color::Rgb(143, 172, 195)
        } else {
            t.muted
        });
        let inset = if w >= 50 { 2 } else { 0 };
        buf.set_string(
            inset,
            y,
            t.rule.repeat(usize::from(w - 2 * inset)),
            base.fg(t.edge),
        );
        buf.set_string(v.x, v.y, VERSION, muted);
        if !self.server.is_empty() {
            let prefix = if cfg!(target_arch = "wasm32") {
                ""
            } else if w >= 50 {
                "[S] Change server   "
            } else {
                "[S] "
            };
            buf.set_string(2, y + 1, prefix, accent);
            let x = 2 + prefix.len() as u16;
            let space = usize::from(v.x - x - 1);
            if self.server.width() > space {
                buf.set_stringn(x, y + 1, &self.server, space - 3, base);
                buf.set_string(v.x - 4, y + 1, "...", muted);
            } else {
                buf.set_string(x, y + 1, &self.server, base);
            }
        }
        let (state, color) = match self.online {
            Some(true) => ("Account online", t.success),
            Some(false) => ("Account offline", t.danger),
            None => ("Connecting...", t.muted),
        };
        let state = if busy { "Connecting..." } else { state };
        let identity = self.username.as_deref().unwrap_or("Signed out");
        let x = w - 2 - state.len() as u16;
        buf.set_string(x, y + 2, state, base.fg(color));
        let marker = themed && w >= 50 && !busy && self.online.is_some();
        if marker {
            buf.set_string(x - 2, y + 2, "●", base.fg(color));
        }
        let start = x.saturating_sub(identity.len() as u16 + if marker { 4 } else { 2 });
        buf.set_stringn(start, y + 2, identity, usize::from(x - 1 - start), muted);
        let hints = if t.rule == "-" {
            "[Up/Down] Navigate   [Enter] Select"
        } else {
            "[↑/↓] Navigate   [Enter] Select"
        };
        if start >= hints.width() as u16 + 4 {
            buf.set_string(2, y + 2, hints, accent);
        } else {
            let compact = if w >= 39 {
                "[Up/Down] Navigate   [Enter] Select"
            } else {
                "[Up/Down] Move [Enter] Select"
            };
            buf.set_string(1, y + 3, compact, accent);
        }
        if !self.status.is_empty() && self.status != "Connecting..." {
            let message = Paragraph::new(self.status)
                .style(base.fg(t.feedback(self.status)))
                .wrap(Wrap { trim: true });
            let rows = message.line_count(w) as u16;
            let rect = if rows > 1 || start < hints.width() as u16 + 4 {
                Rect::new(0, y + 1 - rows, w, rows)
            } else {
                Rect::new(0, y + 3, w, 1)
            };
            if rect.y <= y {
                f.render_widget(ratatui::widgets::Clear, rect);
            }
            f.render_widget(message, rect);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    use sha2::{Digest, Sha256};

    #[test]
    fn approved_frames_and_wraparound() {
        let source = include_str!("../../../assets/dusk.json");
        assert_eq!(
            Sha256::digest(source)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "738c23ef89f5a8c67d015816aa75bf7473435d385e2b0de38b9006d871cb9068"
        );
        let data: Asset = serde_json::from_str(source).unwrap();
        let mut term = Terminal::new(TestBackend::new(132, 37)).unwrap();
        let mut t = Theme::detect();
        t.depth = Depth::Rgb;
        t.light = false;
        t.rule = "─";
        t.base = Style::new().bg(NIGHT);
        let mut form = Form::default();
        for n in 0..=96 {
            form.dusk_frame = n;
            let frame = term.draw(|f| form.dusk(f, "Termyra", false, &t)).unwrap();
            let mut expected = data.base.clone();
            for (&index, &replacement) in data.patches[n % 96]
                .iter()
                .step_by(2)
                .zip(data.patches[n % 96].iter().skip(1).step_by(2))
            {
                expected[index as usize] = replacement;
            }
            for (i, index) in expected.into_iter().enumerate() {
                let (x, y) = (i % 132, i / 132);
                if (52..80).contains(&x) && (10..20).contains(&y) {
                    continue;
                }
                let (glyph, fg, bg) = data.palette[index as usize];
                let c = &frame.buffer.content[i];
                assert_eq!(
                    (c.symbol(), c.fg, c.bg),
                    (glyph, fg.parse().unwrap(), bg.parse().unwrap()),
                    "frame {n} at {x},{y}"
                );
            }
        }
    }

    #[test]
    fn ascii_override_also_covers_themed_selection_and_status() {
        let form = Form {
            online: Some(true),
            ..Form::default()
        };
        let mut t = Theme::detect();
        t.depth = Depth::Rgb;
        t.rule = "-";
        t.base = Style::new().bg(NIGHT);
        let mut term = Terminal::new(TestBackend::new(100, 26)).unwrap();
        let frame = term.draw(|f| form.dusk(f, "Termyra", false, &t)).unwrap();
        assert!(
            frame
                .buffer
                .content
                .iter()
                .all(|cell| cell.symbol().is_ascii())
        );
    }

    #[test]
    fn settings_and_overlays_suspend_the_menu() {
        let mut form = Form::default();
        form.dispatch(KeyCode::Down);
        form.dispatch(KeyCode::Down);
        form.dispatch(KeyCode::Enter);
        assert!(form.preferences.draft.is_some());
        assert!(!form.animate_dusk(false, 132, 37));
        form.dispatch(KeyCode::Esc);
        assert_eq!(form.field, 2);
        assert!(!form.animate_dusk(true, 132, 37));
        form.dispatch(KeyCode::Char('v'));
        assert!(!form.animate_dusk(false, 132, 37));
        form.dispatch(KeyCode::Esc);
        form.dispatch(KeyCode::Char('l'));
        assert!(form.screen == Screen::Login);
        assert!(!form.animate_dusk(false, 132, 37));
    }
    #[test]
    fn compact_scenery_keeps_one_complete_logo_and_attaches_the_bell() {
        let mut t = Theme::detect();
        t.rule = "─";
        t.depth = Depth::Rgb;
        t.light = false;
        let form = Form::default();
        for (w, h) in [
            (55, 14),
            (80, 24),
            (100, 26),
            (120, 40),
            (131, 37),
            (160, 48),
        ] {
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            let frame = term.draw(|f| form.dusk(f, "Termyra", false, &t)).unwrap();
            let l = Layout::new(w, h);
            let logo = Rect::new((w - 55) / 2, l.logo_y(), 55, 4);
            for (i, cell) in frame.buffer.content.iter().enumerate() {
                if matches!(cell.symbol(), "▀" | "▄") {
                    assert!(
                        logo.contains((i as u16 % w, i as u16 / w).into()),
                        "{w}x{h}"
                    );
                }
            }
            assert_eq!(frame.buffer[(logo.x, logo.y)].symbol(), "▀");
            if l.scenery() {
                let text = frame
                    .buffer
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect::<String>();
                assert!(text.contains("══╗"), "{w}x{h}");
                assert!(text.contains("╭┬╮") && text.contains("╘═╤═╛"));
                assert!(text.contains("‹●╮"));
            }
        }
    }

    #[test]
    fn narrow_menu_preserves_feedback_and_registration_policy() {
        let mut form = Form {
            server: format!(
                "{}  Custom CA  https://{}.test",
                "N".repeat(32),
                "x".repeat(200)
            ),
            online: Some(false),
            registration: Registration::Closed,
            ..Form::default()
        };
        form.dispatch(KeyCode::Down);
        form.dispatch(KeyCode::Enter);
        assert!(form.screen == Screen::Menu);
        for (w, h) in [(32, 14), (38, 18), (80, 24)] {
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            let frame = term
                .draw(|f| form.render(f, "Custom title", false))
                .unwrap();
            let text = frame
                .buffer
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            for marker in [
                "Custom title",
                "[C] Registration closed",
                "[S]",
                "...",
                "Account offline",
                "Signed out",
                "[Enter] Select",
                "Existing accounts",
                "log in.",
                VERSION,
            ] {
                assert!(text.contains(marker), "{w}x{h} missing {marker}: {text}");
            }
        }
        form.registration = Registration::Invite;
        assert_eq!(form.menu_items()[1].1, "Create with invite");
        form.dispatch(KeyCode::Enter);
        assert!(form.screen == Screen::Register);
        assert_eq!(form.range(), 0..4);
    }
}
