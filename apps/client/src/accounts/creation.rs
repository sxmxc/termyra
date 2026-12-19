use super::*;
use Category::*;
use protocol::{
    creation::*,
    roster::{CharacterCommand as Cmd, CharacterError, CharacterReply as Reply},
};

pub(super) use super::selection::ATTRS;
pub(super) const EDITS: [Category; 7] = [
    Background, Purchase, PlusTwo, PlusOne, Skill, Trait, Package,
];
pub(super) fn label(c: Category) -> &'static str {
    match c {
        Race => "Race",
        Class => "Class",
        Background => "Background",
        Purchase => "Attributes",
        PlusTwo => "+2 bonus",
        PlusOne => "+1 bonus",
        Skill => "Training",
        Trait => "Traits",
        Package => "Equipment",
    }
}
#[derive(Clone, Default)]
pub(super) enum Step {
    #[default]
    Identity,
    Options(Category, Vec<Choice>, bool),
    Customize,
    Slot(Category),
    Review(String),
}
#[derive(Clone, Default)]
pub(super) struct Editor {
    pub custom: bool,
    pub customized: bool,
    customize_position: (usize, usize),
    pub step: Step,
    pub build: Option<Box<Preview>>,
    pub fields: [String; 2],
    pub focus: usize,
    pub scroll: std::cell::Cell<usize>,
    pub cursor: usize,
    race: u16,
    pub slot: u16,
}
fn options(category: Category, slot: u16) -> Cmd {
    Cmd::Explore {
        category,
        slot,
        offset: 0,
    }
}
fn exit() -> Cmd {
    Cmd::List {
        archive: false,
        after: String::new(),
    }
}
impl Editor {
    fn show(&mut self, step: Step) {
        if matches!(self.step, Step::Customize) {
            self.customize_position = (self.focus, self.scroll.get());
        }
        let (focus, scroll) = if matches!(step, Step::Customize) {
            self.customized = true;
            self.customize_position
        } else {
            (0, 0)
        };
        self.step = step;
        self.focus = focus;
        self.scroll.set(scroll);
        self.cursor = self.fields[0].len()
    }
    pub fn receive(
        &mut self,
        command: Cmd,
        reply: Reply,
        serial: u32,
    ) -> Result<&'static str, Failure> {
        let mut note = "";
        match (command, reply) {
            (
                Cmd::Explore {
                    category, offset, ..
                },
                Reply::Options {
                    request,
                    choices,
                    more,
                },
            ) if request == serial
                && choices.len() <= 8
                && (!more || !choices.is_empty())
                && choices
                    .iter()
                    .enumerate()
                    .all(|(i, c)| c.valid() && usize::from(c.index) == usize::from(offset) + i) =>
            {
                // Each reply is independently bounded by the wire limit. Keep adjacent
                // class pages together so arrows can move in either direction.
                if category == Class
                    && offset > 0
                    && let Step::Options(Class, rows, has_more) = &mut self.step
                    && rows.last().and_then(|r| r.index.checked_add(1)) == Some(offset)
                    && rows.len() + choices.len() <= 32
                    && !choices.is_empty()
                {
                    self.focus = rows.len();
                    self.scroll.set(0);
                    rows.extend(choices);
                    *has_more = more;
                } else {
                    self.show(Step::Options(category, choices, more));
                }
            }
            (q @ (Cmd::Recommend { .. } | Cmd::Edit { .. }), Reply::Preview { request, build })
                if request == serial && build.valid() =>
            {
                let editing = self.build.is_some();
                if let Some(old) = &self.build
                    && matches!(
                        q,
                        Cmd::Recommend { .. }
                            | Cmd::Edit {
                                category: Background,
                                ..
                            }
                    )
                {
                    note = match (old.choices != build.choices, old.package != build.package) {
                        (true, true) => "Training and package adjusted to fit the new choices.",
                        (true, false) => "Training adjusted to fit the new grants.",
                        (false, true) => "Package replaced to match the new class.",
                        _ => "",
                    };
                }
                self.build = Some(build);
                self.show(if self.custom || editing {
                    Step::Customize
                } else {
                    Step::Identity
                })
            }
            (Cmd::Review { .. }, Reply::Prepared { request, token })
                if request == serial && protocol::valid_secret(&token) =>
            {
                self.show(Step::Review(token))
            }
            (Cmd::Suggest, Reply::Suggestion { request, name }) if request == serial => {
                match name {
                    Some(name)
                        if (3..=24).contains(&name.len()) && protocol::valid_label(&name) =>
                    {
                        self.fields[0] = name
                    }
                    None => note = "No names available. Enter your own.",
                    _ => return Err(Failure::Rejected),
                }
                self.show(Step::Identity)
            }
            (_, Reply::Failed { request, code }) if request == serial => {
                if matches!(self.step, Step::Review(_)) {
                    self.show(Step::Identity)
                }
                note = match code {
                    CharacterError::InvalidName => {
                        "Use 3-24 characters. Check separators and reserved names."
                    }
                    CharacterError::InvalidPronouns => "Check pronouns for outer spaces.",
                    CharacterError::Conflict => {
                        "Choose up to two compatible traits. Select again to remove."
                    }
                    CharacterError::InvalidSkill => {
                        "Already trained or outside class options. Pick another skill."
                    }
                    CharacterError::OverBudget => "Over 27 points. Lower another purchase first.",
                    CharacterError::NameTaken => "Name taken. Choose another name.",
                    CharacterError::RateLimited => "Wait a moment and retry.",
                    CharacterError::NoSlot => "No free slot. Return to the roster.",
                    _ => "Request failed. Try again.",
                }
            }
            _ => return Err(Failure::Rejected),
        }
        Ok(note)
    }
    pub fn input(&mut self, key: KeyCode) -> Option<Cmd> {
        if key == KeyCode::PageDown {
            self.scroll.set(self.scroll.get().saturating_add(3));
            return None;
        }
        if key == KeyCode::PageUp {
            self.scroll.set(self.scroll.get().saturating_sub(3));
            return None;
        }
        match &self.step {
            Step::Options(category, rows, more) => match key {
                KeyCode::Esc if matches!(category, Skill | Purchase) => {
                    let c = *category;
                    self.show(Step::Slot(c));
                    self.focus = self.slot.into()
                }
                KeyCode::Esc if *category == Class => return Some(options(Race, 0)),
                KeyCode::Esc if self.build.is_none() => return Some(exit()),
                KeyCode::Esc => self.show(Step::Customize),
                KeyCode::Down if *category == Class && *more && self.focus + 1 == rows.len() => {
                    return Some(Cmd::Explore {
                        category: Class,
                        slot: self.slot,
                        offset: rows.last()?.index.checked_add(1)?,
                    });
                }
                KeyCode::Up if *category == Class && self.focus == 0 && rows.first()?.index > 0 => {
                    return Some(options(Class, self.slot));
                }
                KeyCode::Char('n' | 'N') if *more => {
                    return Some(Cmd::Explore {
                        category: *category,
                        slot: self.slot,
                        offset: rows.last()?.index.checked_add(1)?,
                    });
                }
                KeyCode::Char('f' | 'F')
                    if rows.first()?.index > 0 || (*category == Class && self.focus > 0) =>
                {
                    return Some(options(*category, self.slot));
                }
                KeyCode::Enter => {
                    let index = rows.get(self.focus)?.index;
                    return Some(match category {
                        Race => {
                            self.race = index;
                            options(Class, 0)
                        }
                        Class => Cmd::Recommend {
                            race: self.race,
                            class: index,
                        },
                        _ => Cmd::Edit {
                            category: *category,
                            index,
                            slot: self.slot,
                        },
                    });
                }
                _ if !rows.is_empty() => {
                    navigation::navigate(key, &mut self.focus, rows.len());
                    self.scroll.set(0);
                }
                _ => {}
            },
            Step::Customize => match key {
                KeyCode::Esc => return Some(exit()),
                KeyCode::Enter if self.focus == 0 => self.show(Step::Identity),
                KeyCode::Enter => match EDITS.get(self.focus - 1) {
                    Some(c @ (Skill | Purchase)) => self.show(Step::Slot(*c)),
                    Some(c) => return Some(options(*c, self.slot)),
                    None => return Some(options(Race, 0)),
                },
                _ => {
                    navigation::navigate(key, &mut self.focus, EDITS.len() + 2);
                }
            },
            Step::Slot(c) => match key {
                KeyCode::Esc => self.show(Step::Customize),
                KeyCode::Enter => {
                    self.slot = u16::try_from(self.focus).ok()?;
                    return Some(options(*c, self.slot));
                }
                _ => {
                    let count = if *c == Purchase {
                        6
                    } else {
                        self.build.as_ref()?.choices.len()
                    };
                    if count > 0 {
                        navigation::navigate(key, &mut self.focus, count);
                    }
                }
            },
            Step::Identity => return self.identity(key),
            Step::Review(token) => match key {
                KeyCode::Esc => self.show(Step::Identity),
                KeyCode::Char('x' | 'X') => return Some(exit()),
                KeyCode::Char('y' | 'Y') => {
                    return Some(Cmd::Confirm {
                        token: token.clone(),
                    });
                }
                _ => {}
            },
        }
        None
    }
    fn identity(&mut self, key: KeyCode) -> Option<Cmd> {
        match key {
            KeyCode::Esc => self.show(Step::Customize),
            KeyCode::Enter if self.focus == 3 => return Some(Cmd::Suggest),
            KeyCode::Enter if self.focus == 4 => self.show(Step::Customize),
            KeyCode::Enter if self.focus == 2 => {
                return Some(Cmd::Review {
                    name: self.fields[0].clone(),
                    pronouns: (!self.fields[1].is_empty()).then(|| self.fields[1].clone()),
                });
            }
            KeyCode::Enter | KeyCode::Up | KeyCode::Down | KeyCode::Tab | KeyCode::BackTab => {
                navigation::navigate(
                    if key == KeyCode::Enter {
                        KeyCode::Tab
                    } else {
                        key
                    },
                    &mut self.focus,
                    5,
                );
                self.cursor = self.fields.get(self.focus).map_or(0, String::len)
            }
            _ => {
                let field = self.fields.get_mut(self.focus)?;
                let pos = &mut self.cursor;
                match key {
                    KeyCode::Left => *pos = pos.saturating_sub(1),
                    KeyCode::Right => *pos = (*pos + 1).min(field.len()),
                    KeyCode::Home => *pos = 0,
                    KeyCode::End => *pos = field.len(),
                    KeyCode::Backspace if *pos > 0 => {
                        *pos -= 1;
                        field.remove(*pos);
                    }
                    KeyCode::Delete if *pos < field.len() => {
                        field.remove(*pos);
                    }
                    KeyCode::Char(c)
                        if (c.is_ascii_graphic() || c == ' ')
                            && field.len() < [24, 48][self.focus] =>
                    {
                        field.insert(*pos, c);
                        *pos += 1
                    }
                    _ => {}
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returning_from_an_edit_restores_the_custom_row() {
        let mut editor = Editor::default();
        editor.show(Step::Customize);
        editor.focus = 6;
        editor.scroll.set(3);
        editor.show(Step::Options(Trait, vec![], false));
        editor.show(Step::Customize);
        assert_eq!((editor.focus, editor.scroll.get()), (6, 3));
    }
    #[test]
    fn typing_cannot_trigger_shortcuts_or_commit() {
        let mut editor = Editor::default();
        for c in "Qrctdal".chars() {
            assert!(editor.input(KeyCode::Char(c)).is_none())
        }
        editor.input(KeyCode::Left);
        editor.input(KeyCode::Delete);
        editor.input(KeyCode::End);
        editor.input(KeyCode::Char('e'));
        assert_eq!(editor.fields[0], "Qrctdae");
        editor.input(KeyCode::Tab);
        editor.input(KeyCode::Char('I'));
        editor.input(KeyCode::Tab);
        let Some(cmd @ Cmd::Review { .. }) = editor.input(KeyCode::Enter) else {
            panic!("expected review")
        };
        assert!(
            editor
                .receive(
                    cmd,
                    Reply::Prepared {
                        request: 1,
                        token: "0".repeat(32)
                    },
                    2
                )
                .is_err()
        );
        assert!(matches!(editor.step, Step::Identity));
        editor.show(Step::Review("1".repeat(32)));
        assert!(editor.input(KeyCode::Enter).is_none());
        assert!(editor.input(KeyCode::Esc).is_none());
        assert_eq!(editor.fields, ["Qrctdae", "I"]);
        assert_eq!(editor.cursor, 7);
    }
    #[test]
    fn option_cursors_and_text_are_checked_before_display() {
        for (index, name) in [(0, "Elf"), (8, "Bad\x1b")] {
            let mut editor = Editor::default();
            let choices = vec![Choice {
                index,
                name: name.into(),
                description: "Race".into(),
                effects: vec![],
                context: None,
            }];
            assert!(
                editor
                    .receive(
                        Cmd::Explore {
                            category: Race,
                            slot: 0,
                            offset: 8
                        },
                        Reply::Options {
                            request: 1,
                            choices,
                            more: false
                        },
                        1
                    )
                    .is_err()
            );
        }
    }
}
