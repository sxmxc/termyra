//! Evaluation-only browser adapter. This crate root compiles the CLI's actual
//! modules without the account, terminal, keyring and networking runtimes.
use protocol::{
    play::Scene,
    roster::{CharacterRow, Sheet},
};
use ratatui::{Terminal, layout::Rect};
use ratzilla::backend::canvas::{CanvasBackend, CanvasBackendOptions};
use std::cell::Cell;
use wasm_bindgen::prelude::*;
#[derive(Clone, Copy, PartialEq)]
enum KeyCode {
    Char(char),
    Left,
    Right,
    Up,
    Down,
    Tab,
    BackTab,
    Home,
    End,
    PageUp,
    PageDown,
    Esc,
    Enter,
}
mod selection;
use selection as navigation;
use selection as creation;
mod play;
use play::{Play, ScreenMode};
#[path = "view"]
mod view {
    use ratatui::{
        prelude::*,
        widgets::{Block, Paragraph, Wrap},
    };
    use std::env;
    use unicode_segmentation::UnicodeSegmentation;
    use unicode_width::UnicodeWidthStr;
    // Account-only styles and creation helpers are unused on this target.
    #[expect(dead_code)]
    mod theme;
    use theme::Theme;
    mod gameplay;
    #[expect(dead_code)]
    mod sheet;
    pub(super) fn render(
        frame: &mut Frame<'_>,
        play: &super::Play,
        row: &super::CharacterRow,
        scroll: &std::cell::Cell<usize>,
    ) {
        let theme = Theme::detect();
        let area = frame.area();
        frame.render_widget(Block::new().style(theme.base), area);
        play.draw_game(frame, area, &theme, row, scroll);
    }
}
#[derive(Default, Clone, Copy)]
struct Targets {
    area: Rect,
    offset: usize,
    step: u16,
}
impl Targets {
    fn new(area: Rect, offset: usize, step: u16) -> Self {
        Self { area, offset, step }
    }
}
#[wasm_bindgen]
pub struct TavernView {
    play: Play,
    row: CharacterRow,
    scroll: Cell<usize>,
    terminal: Option<Terminal<CanvasBackend>>,
    text: String,
}
fn error(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}
#[wasm_bindgen]
impl TavernView {
    #[wasm_bindgen(constructor)]
    pub fn new(scene: &str, row: &str, sheet: &str) -> Result<Self, JsValue> {
        let scene: Scene = serde_json::from_str(scene).map_err(error)?;
        let row: CharacterRow = serde_json::from_str(row).map_err(error)?;
        let sheet: Sheet = serde_json::from_str(sheet).map_err(error)?;
        if !scene.valid()
            || row.id != sheet.id
            || !matches!(&scene.state, protocol::play::PlayState::Tavern(_))
        {
            return Err(error("Expected a controlled tavern character"));
        }
        Ok(Self {
            play: Play::new(Box::new(scene), sheet),
            row,
            scroll: Cell::new(0),
            terminal: None,
            text: String::new(),
        })
    }
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), JsValue> {
        if !(280..=4096).contains(&width) || !(266..=2500).contains(&height) {
            return Err(error("Unsupported canvas size"));
        }
        let opts = CanvasBackendOptions::new()
            .grid_id("tavern-canvas")
            .size((width, height));
        let mut backend = CanvasBackend::new_with_options(opts).map_err(error)?;
        backend.set_background_color(ratatui::style::Color::Rgb(16, 21, 28));
        self.terminal = Some(Terminal::new(backend).map_err(error)?);
        Ok(())
    }
    pub fn draw(&mut self) -> Result<(), JsValue> {
        let term = self
            .terminal
            .as_mut()
            .ok_or_else(|| error("Missing canvas"))?;
        self.play.targets.set(Targets::default());
        let frame = term
            .draw(|f| view::render(f, &self.play, &self.row, &self.scroll))
            .map_err(error)?;
        self.text.clear();
        for row in frame.buffer.content.chunks(usize::from(frame.area.width)) {
            let mut line = String::new();
            for cell in row {
                line.push_str(cell.symbol())
            }
            if !line.trim().is_empty() {
                self.text.push_str(line.trim_end());
                self.text.push('\n');
            }
        }
        Ok(())
    }
    pub fn transcript(&self) -> String {
        self.text.clone()
    }
    pub fn hints(&self) -> Result<String, JsValue> {
        let mut commands = Vec::new();
        self.play.hints(&mut commands);
        serde_json::to_string(&commands).map_err(error)
    }
    pub fn point(&mut self, x: u16, y: u16) -> Result<String, JsValue> {
        let t = self.play.targets.get();
        if !t.area.contains((x, y).into()) || t.step == 0 {
            return Ok(String::new());
        }
        let index = (usize::from(y - t.area.y) + t.offset) / usize::from(t.step);
        let protocol::play::PlayState::Tavern(home) = &self.play.scene.state else {
            return Ok(String::new());
        };
        match self.play.mode {
            ScreenMode::Main if index < home.services.len() => self.play.service = index,
            ScreenMode::Board if index < home.board.contracts.len() => {
                if self.play.contract != index {
                    self.play.contract = index;
                    self.scroll.set(0);
                    self.draw()?;
                    return Ok(String::new());
                }
            }
            _ => return Ok(String::new()),
        }
        self.key("Enter")
    }
    pub fn key(&mut self, key: &str) -> Result<String, JsValue> {
        use KeyCode::*;
        let code = match key {
            "Enter" => Enter,
            "Escape" | "Esc" => Esc,
            "ArrowUp" => Up,
            "ArrowDown" => Down,
            "ArrowLeft" => Left,
            "ArrowRight" => Right,
            "Tab" => Tab,
            "BackTab" => BackTab,
            "Home" => Home,
            "End" => End,
            "PageDown" => PageDown,
            "PageUp" => PageUp,
            c if c.len() == 1 => Char(c.as_bytes()[0] as char),
            _ => return Ok(String::new()),
        };
        if self.play.mode == ScreenMode::Menu && key.eq_ignore_ascii_case("l") {
            return Ok("leave".into());
        }
        if !selection::scroll(code, &self.scroll)
            && let Some(command) = self.play.input(code)
        {
            return serde_json::to_string(&command).map_err(error);
        }
        self.draw()?;
        Ok(String::new())
    }
}
