#![cfg(target_arch = "wasm32")]
use anyhow::Result;
use protocol::LIMIT;
use ratatui::{
    style::Stylize,
    text::Line,
    widgets::{Paragraph, Wrap},
};
type DefaultTerminal = ratatui::Terminal<ratzilla::backend::canvas::CanvasBackend>;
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
    Delete,
    Backspace,
}
mod accounts;
use ratatui::layout::Rect;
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

mod diagnostic;
