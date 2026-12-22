use super::*;

#[derive(Default, Clone)]
pub struct Reading {
    pub revealed: usize,
    pub fast: bool,
    pub people: bool,
    pub journal: bool,
    pub person: usize,
    pub reply: usize,
    pub history: Vec<String>,
    pub scroll: std::cell::Cell<usize>,
}
impl Play {
    pub fn reading_story(&self) -> bool {
        self.scene.story.dialogue.is_some()
            || self.reading.journal
            || self.reading.people && matches!(self.scene.state, PlayState::Expedition { .. })
    }
    pub fn continue_reading(&mut self, old: &Play) {
        if let Some(d) = &old.scene.story.dialogue
            && self.scene.story.dialogue.is_some()
        {
            let h = &mut self.reading.history;
            h.clone_from(&old.reading.history);
            h.extend(d.lines.iter().map(|l| conversation_line(l, &d.speaker)));
            self.reading.scroll.set(usize::MAX);
            if let Some(r) = d.responses.get(old.reading.reply) {
                h.push(format!("> {}", r.1));
            }
            h.drain(..h.len().saturating_sub(60));
        }
        if self.scene.story.dialogue.is_some() || old.scene.story.dialogue.is_some() {
            self.reading.people = true;
            self.service = old.service;
            self.reading.person = old
                .scene
                .story
                .people
                .get(old.reading.person)
                .and_then(|p| self.scene.story.people.iter().position(|v| v.0 == p.0))
                .unwrap_or_default();
        }
    }
    pub fn read_input(&mut self, key: KeyCode) -> Option<CharacterCommand> {
        use KeyCode::*;
        let view = &self.scene.story;
        if matches!(key, PageUp | PageDown) {
            selection::scroll(key, &self.reading.scroll);
            return None;
        }
        let action = if let Some(d) = &view.dialogue {
            match key {
                Esc => Move::Leave,
                Enter if d.responses.is_empty() => Move::Leave,
                _ => {
                    if let Char(n @ '1'..='9') = key {
                        let i = n.to_digit(10)? as usize - 1;
                        d.responses.get(i)?;
                        self.reading.reply = i;
                    } else if key != Enter {
                        selection::navigate(key, &mut self.reading.reply, d.responses.len().max(1));
                        return None;
                    }
                    Move::Reply(d.responses.get(self.reading.reply)?.0)
                }
            }
        } else if self.reading.journal {
            if key == Esc {
                self.reading.journal = false;
                self.reading.scroll.set(0);
            }
            return None;
        } else {
            if key == Esc {
                self.reading.people = false;
                return None;
            }
            if key != Enter {
                selection::navigate(key, &mut self.reading.person, view.people.len().max(1));
                return None;
            }
            Move::Talk(view.people.get(self.reading.person)?.0)
        };
        Some(CharacterCommand::Play {
            id: self.sheet.id.clone(),
            revision: Some(self.scene.revision.clone()),
            action: Some(action),
        })
    }
}

pub(crate) fn conversation_line(line: &protocol::play::Utterance, speaker: &str) -> String {
    use protocol::play::Utterance::*;
    match line {
        Speech(s) => format!("{speaker} · {s}"),
        Action(s) => format!("* {s}"),
        Narration(s) => format!("— {s}"),
        PlayerSpeech(s) => format!("You · {s}"),
        PlayerAction(s) => format!("> {s}"),
    }
}
