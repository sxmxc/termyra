//! The caller stays mounted and retains focus, drafts, scroll and selections.
use super::KeyCode;
use protocol::inspection::Report;
use std::cell::Cell;
#[derive(Clone)]
pub(super) struct Live {
    pub data: Report,
    pub tab: usize,
    pub rows: [usize; 6],
    pub offsets: [Cell<usize>; 6],
    pub all: bool,
    pub popup: bool,
    pub scroll: Cell<usize>,
}
impl Live {
    pub fn new(data: Report) -> Self {
        Self {
            data,
            tab: 0,
            rows: [0; 6],
            offsets: Default::default(),
            all: false,
            popup: false,
            scroll: Default::default(),
        }
    }
    pub fn selected(&self) -> usize {
        self.rows[self.tab]
    }
    #[cfg(target_arch = "wasm32")]
    pub fn select(&mut self, i: usize) {
        if !self.popup && i < self.entries().len() {
            self.rows[self.tab] = i
        }
    }
    pub fn input(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        if key == Esc && !self.popup {
            return true;
        }
        let n = self.entries().len().max(1);
        let i = &mut self.rows[self.tab];
        match key {
            Esc => self.popup = false,
            Enter => self.popup = true,
            Up => *i = (*i + n - 1) % n,
            Down => *i = (*i + 1) % n,
            PageDown | PageUp if self.popup => {
                super::selection::scroll(key, &self.scroll);
                return false;
            }
            _ if self.popup => return false,
            Left | Right => self.tab = (self.tab + if key == Left { 5 } else { 1 }) % 6,
            PageUp => *i = i.saturating_sub(4),
            PageDown => *i = (*i + 4).min(n - 1),
            Home => *i = 0,
            End => *i = n - 1,
            Char('f' | 'F') if self.tab == 2 => {
                let old = self
                    .data
                    .skills
                    .iter()
                    .filter(|s| self.all || s.5.is_some())
                    .nth(*i);
                self.all = !self.all;
                *i = self
                    .data
                    .skills
                    .iter()
                    .filter(|s| self.all || s.5.is_some())
                    .position(|s| old.is_some_and(|o| o.0 == s.0))
                    .unwrap_or(0);
            }
            _ => {}
        }
        self.scroll.set(0);
        false
    }
}
