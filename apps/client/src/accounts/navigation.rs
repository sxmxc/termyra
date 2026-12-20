use super::*;
use unicode_segmentation::UnicodeSegmentation;

pub(super) use super::selection::navigate;

impl Form {
    pub(super) fn links(&self) -> &'static [Screen] {
        match self.screen {
            Screen::Login => &[Screen::Forgot, Screen::Verify],
            Screen::Verify | Screen::Register => &[Screen::Resend],
            Screen::Forgot => &[Screen::Reset],
            _ => &[],
        }
    }
    pub(super) fn submit_index(&self) -> usize {
        self.range().end + usize::from(self.screen == Screen::Login)
    }
    fn back(&mut self) {
        let next = match self.screen {
            Screen::Forgot | Screen::Verify => Screen::Login,
            Screen::Reset => Screen::Forgot,
            Screen::Resend => Screen::Verify,
            _ => Screen::Menu,
        };
        self.open(next);
    }
    pub(super) fn toggle_remember(&mut self) {
        if self.local && self.available && !self.remember {
            self.consent = Some(false);
        } else {
            self.remember = self.available && !self.remember;
        }
    }
    pub(super) fn edit(&mut self, key: KeyCode) -> bool {
        if let Some(save) = self.consent {
            match key {
                KeyCode::Left
                | KeyCode::Right
                | KeyCode::Tab
                | KeyCode::BackTab
                | KeyCode::Up
                | KeyCode::Down => self.consent = Some(!save),
                KeyCode::Esc => self.consent = None,
                KeyCode::Enter => {
                    self.remember = save;
                    self.consent = None;
                }
                _ => {}
            }
            return false;
        }
        if key == KeyCode::Esc {
            self.back();
            return false;
        }
        if self.screen == Screen::Menu {
            if navigate(
                key,
                &mut self.field,
                if cfg!(target_arch = "wasm32") { 2 } else { 3 },
            ) {
                return false;
            }
            match key {
                KeyCode::Char('l' | 'L') => self.open(Screen::Login),
                KeyCode::Char('c' | 'C') => self.open(Screen::Register),
                KeyCode::Enter if self.field == 0 => self.open(Screen::Login),
                KeyCode::Enter if self.field == 1 => self.open(Screen::Register),
                _ => {}
            }
            return false;
        }
        let range = self.range();
        let submit = self.submit_index();
        let input = range.contains(&self.field);
        if input {
            let value = &mut self.values[self.field];
            let pos = self.cursor.min(value.len());
            let prev = || {
                value[..pos]
                    .grapheme_indices(true)
                    .next_back()
                    .map_or(0, |(i, _)| i)
            };
            let next = || {
                value[pos..]
                    .graphemes(true)
                    .next()
                    .map_or(pos, |g| pos + g.len())
            };
            match key {
                KeyCode::Home => self.cursor = 0,
                KeyCode::End => self.cursor = value.len(),
                KeyCode::Left => self.cursor = prev(),
                KeyCode::Right => self.cursor = next(),
                KeyCode::Backspace => {
                    self.cursor = prev();
                    value.replace_range(self.cursor..pos, "");
                }
                KeyCode::Delete => {
                    let end = next();
                    value.replace_range(pos..end, "");
                }
                KeyCode::Char(c) if !c.is_control() && value.len() + c.len_utf8() <= 1024 => {
                    value.insert(pos, c);
                    self.cursor = pos + c.len_utf8();
                }
                KeyCode::Enter if self.field + 1 == range.end => return true,
                KeyCode::Enter => {
                    self.field += 1;
                    self.cursor = self.values[self.field].len();
                }
                _ => return self.focus(key),
            }
            return false;
        }
        if matches!(key, KeyCode::Char(' ') | KeyCode::Enter) {
            if self.field < submit {
                self.toggle_remember();
            } else if self.field == submit {
                return true;
            } else if self.field == submit + 1 {
                self.back()
            } else if let Some(screen) = self.links().get(self.field - submit - 2) {
                self.open(*screen)
            }
            return false;
        }
        self.focus(key)
    }
    fn focus(&mut self, key: KeyCode) -> bool {
        let start = self.range().start;
        let count = self.submit_index() + 2 + self.links().len() - start;
        let mut i = self.field - start;
        if navigate(key, &mut i, count) {
            if self.screen == Screen::Login && !self.available && i + start == 3 {
                navigate(key, &mut i, count);
            }
            self.field = start + i;
            self.cursor = self.values.get(self.field).map_or(0, String::len);
        }
        false
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum RealmAction {
    Stay,
    Refresh,
    Join(usize),
    Submit,
}

impl Form {
    pub(super) fn realm_key(&mut self, key: KeyCode) -> RealmAction {
        use RealmAction::*;
        if matches!(key, KeyCode::Char('l' | 'L')) {
            self.operation = Operation::Logout;
            return Submit;
        }
        if self.account {
            if navigate(
                key,
                &mut self.field,
                if cfg!(target_arch = "wasm32") { 3 } else { 4 },
            ) {
                return Stay;
            }
            if key == KeyCode::Esc || key == KeyCode::Enter && self.field == 0 {
                self.account = false;
                self.field = self.selected;
                self.status = "";
            } else if key == KeyCode::Enter && matches!(self.field, 1 | 2) {
                self.operation = if self.field == 1 {
                    Operation::Logout
                } else {
                    Operation::Revoke
                };
                return Submit;
            }
            return Stay;
        }
        let list = self.list.as_deref().unwrap_or_default();
        let count = list.len();
        if navigate(key, &mut self.field, count + 2) {
            if self.field < count {
                self.selected = self.field;
            }
            self.status = "";
            return Stay;
        }
        let index = match key {
            KeyCode::Esc | KeyCode::Char('a' | 'A') => count + 1,
            KeyCode::Char('r' | 'R') => count,
            KeyCode::Char(c @ '1'..='9') if (c as usize - '1' as usize) < count => {
                c as usize - '1' as usize
            }
            KeyCode::Enter => self.field,
            _ => return Stay,
        };
        if index == count {
            return Refresh;
        }
        if let Some(entry) = list.get(index) {
            self.field = index;
            self.selected = index;
            if entry.available {
                return Join(index);
            }
            self.status = "Realm offline. Refresh to try again.";
        } else {
            self.account = true;
            self.field = 0;
            self.status = "";
        }
        Stay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grapheme_edits_and_checkbox() {
        let mut f = Form {
            available: true,
            ..Form::default()
        };
        f.edit(KeyCode::Enter);
        for c in "e\u{301}界".chars() {
            f.edit(KeyCode::Char(c));
        }
        f.edit(KeyCode::Left);
        f.edit(KeyCode::Backspace);
        assert_eq!(f.values[1], "界");
        f.edit(KeyCode::Tab);
        f.edit(KeyCode::Tab);
        f.edit(KeyCode::Char(' '));
        assert!(f.remember);
        f.edit(KeyCode::BackTab);
        assert!(f.edit(KeyCode::Enter));
        f.edit(KeyCode::Esc);
        assert!(!f.remember);
        assert!(f.values.iter().all(String::is_empty));
    }
    #[test]
    fn consent_defaults_to_cancel() {
        let mut f = Form {
            local: true,
            available: true,
            ..Default::default()
        };
        f.open(Screen::Login);
        f.field = 3;
        for key in [
            KeyCode::Enter,
            KeyCode::Enter,
            KeyCode::Enter,
            KeyCode::Left,
            KeyCode::Esc,
        ] {
            assert!(!f.edit(key));
        }
        assert!(!f.remember && f.field == 3);
        for key in [KeyCode::Enter, KeyCode::Tab, KeyCode::Enter] {
            assert!(!f.edit(key));
        }
        assert!(f.remember && f.field == 3);
    }
    #[test]
    fn empty_directory_keeps_refresh_and_account_access() {
        let mut f = Form {
            screen: Screen::SignedIn,
            list: Some(Vec::new()),
            ..Form::default()
        };
        assert_eq!(f.realm_key(KeyCode::Enter), RealmAction::Refresh);
        assert_eq!(f.realm_key(KeyCode::Char('1')), RealmAction::Stay);
        f.realm_key(KeyCode::Down);
        f.realm_key(KeyCode::Enter);
        assert!(f.account);
        f.realm_key(KeyCode::End);
        assert_eq!(f.field, 3);
        assert_eq!(f.realm_key(KeyCode::Enter), RealmAction::Stay);
        f.realm_key(KeyCode::Up);
        assert_eq!(f.realm_key(KeyCode::Enter), RealmAction::Submit);
        assert!(f.operation == Operation::Revoke);
    }
}
