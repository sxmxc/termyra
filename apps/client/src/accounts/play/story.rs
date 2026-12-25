use super::*;

#[derive(Default, Clone)]
pub struct Reading {
    pub revealed: usize,
    pub fast: bool,
    pub people: bool,
    pub journal: bool,
    pub section: usize,
    pub entries: [usize; 5],
    pub detail: bool,
    pub compact: std::cell::Cell<bool>,
    pub offsets: [std::cell::Cell<usize>; 5],
    pub person: usize,
    pub reply: usize,
    pub history: Vec<String>,
    pub scroll: std::cell::Cell<usize>,
}
pub struct Page<'a> {
    pub art: Option<String>,
    pub facts: Vec<String>,
    pub title: &'a str,
    pub group: &'a str,
    pub chapter: Option<&'a str>,
    pub body: Vec<(&'static str, &'a str)>,
}

impl Play {
    pub fn pages(&self, section: usize) -> Vec<Page<'_>> {
        use protocol::play::JournalEntry::*;
        let story = &self.scene.story;
        let mut pages = vec![];
        if section == 0
            && let PlayState::Expedition { exploration, .. } = &self.scene.state
        {
            pages.push(Page {
                art: None,
                facts: vec![],
                title: &exploration.dungeon,
                group: "Expedition",
                chapter: None,
                body: vec![("Current objective", &exploration.objective)],
            });
        }
        for entry in &story.journal {
            match entry {
                Person {
                    id,
                    name,
                    description,
                    notes,
                } if section == 3 => {
                    let mut body = vec![("First impressions", description.as_str())];
                    body.extend(
                        notes.iter().enumerate().map(|(i, n)| {
                            (if i == 0 { "What you learned" } else { "" }, n.as_str())
                        }),
                    );
                    pages.push(Page {
                        art: Some(format!("npc/{id}")),
                        facts: vec![],
                        title: name,
                        group: "People met",
                        chapter: None,
                        body,
                    });
                }
                Creature {
                    species,
                    name,
                    role,
                    ranged,
                    known,
                } if section == 4 => {
                    let mut facts = vec![
                        format!("Battle role · {role:?}"),
                        if *ranged {
                            "Can reach your back rank even with someone in front."
                        } else {
                            "Targets the front rank."
                        }
                        .into(),
                    ];
                    if known.is_empty() {
                        facts.push(
                            "You haven’t seen a weakness, resistance or immunity yet.".into(),
                        );
                    }
                    for (element, affinity) in known {
                        use protocol::play::Affinity;
                        let response = match affinity {
                            Affinity::Weak => "Weak to",
                            Affinity::Resist => "Resists",
                            Affinity::Immune => "Immune to",
                        };
                        facts.push(format!("{response} {element:?} damage."));
                    }
                    pages.push(Page {
                        art: Some(format!("enemy/{species}")),
                        facts,
                        title: name,
                        group: "Encountered",
                        chapter: None,
                        body: vec![],
                    });
                }

                Quest {
                    title,
                    chapter,
                    purpose,
                    resolution,
                    discoveries,
                } => {
                    let (group, chapter) =
                        chapter.as_ref().map_or(("Side quests", None), |(c, ch)| {
                            (c.as_str(), Some(ch.as_str()))
                        });
                    if section == 2 && !discoveries.is_empty()
                        || section == usize::from(resolution.is_some())
                    {
                        let mut body = vec![];
                        if section != 2 {
                            if let Some(text) = purpose {
                                body.push((
                                    if section == 0 {
                                        "Objective"
                                    } else {
                                        "Original task"
                                    },
                                    text.as_str(),
                                ));
                            }
                            if let Some(text) = resolution {
                                body.push(("Outcome", text.as_str()));
                            }
                        }
                        body.extend(discoveries.iter().enumerate().map(|(i, s)| {
                            (if i == 0 { "What you learned" } else { "" }, s.as_str())
                        }));
                        pages.push(Page {
                            art: None,
                            facts: vec![],
                            title,
                            group,
                            chapter,
                            body,
                        });
                    }
                }
                Discovery(text) if section == 2 => pages.push(Page {
                    art: None,
                    facts: vec![],
                    title: text,
                    group: "Discoveries",
                    chapter: None,
                    body: vec![],
                }),
                Memorial(text) if section == 1 => pages.push(Page {
                    art: None,
                    facts: vec![],
                    title: text,
                    group: "In memoriam",
                    chapter: None,
                    body: vec![],
                }),
                Expedition(text) if section == 1 => pages.push(Page {
                    art: None,
                    facts: vec![],
                    title: text,
                    group: "Expeditions",
                    chapter: None,
                    body: vec![],
                }),
                _ => {}
            }
        }
        if section == 2
            && let Some(lines) = &story.prologue
        {
            pages.push(Page {
                art: None,
                facts: vec![],
                title: "Arrival",
                group: "Dungeon Master",
                chapter: None,
                body: lines.iter().map(|s| ("", s.as_str())).collect(),
            });
        }
        pages
    }
    pub fn open_journal(&mut self) {
        self.reading.journal = true;
        if self.pages(self.reading.section).is_empty() {
            self.reading.section = (0..5)
                .find(|i| !self.pages(*i).is_empty())
                .unwrap_or_default();
        }
    }

    pub fn reading_story(&self) -> bool {
        self.scene.story.dialogue.is_some()
            || self.reading.journal
            || self.reading.people && matches!(self.scene.state, PlayState::Expedition { .. })
    }
    pub fn continue_reading(&mut self, old: &Play, action: Option<&Move>) {
        self.reading.section = old.reading.section;
        for i in 0..5 {
            let before = old.pages(i);
            let after = self.pages(i);
            if let Some(index) = before.get(old.reading.entries[i]).and_then(|p| {
                after
                    .iter()
                    .position(|a| a.title == p.title && a.group == p.group)
            }) {
                self.reading.entries[i] = index;
                self.reading.offsets[i].set(old.reading.offsets[i].get());
            }
        }
        if let Some(d) = &old.scene.story.dialogue
            && self.scene.story.dialogue.is_some()
        {
            let h = &mut self.reading.history;
            h.clone_from(&old.reading.history);
            h.extend(d.lines.iter().map(|l| conversation_line(l, &d.speaker)));
            self.reading.scroll.set(usize::MAX);
            if let Some(Move::Reply(key)) = action
                && let Some(r) = d.responses.iter().find(|r| &r.0 == key)
            {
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
        if self.reading.journal {
            let section = self.reading.section;
            let count = self.pages(section).len();
            let r = &mut self.reading;
            match key {
                Esc if r.detail && r.compact.get() => r.detail = false,
                Esc => {
                    r.journal = false;
                    r.detail = false;
                }
                Enter if count > 0 => r.detail = true,
                Left | Right | Tab | BackTab => {
                    selection::navigate(key, &mut r.section, 5);
                    r.detail = false;
                }
                PageUp | PageDown => {
                    selection::scroll(key, &r.offsets[section]);
                    r.detail = true;
                }
                _ => {
                    let old = r.entries[section];
                    selection::navigate(key, &mut r.entries[section], count.max(1));
                    if old != r.entries[section] {
                        r.offsets[section].set(0);
                    }
                }
            }
            return None;
        }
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
                    Move::Reply(d.responses.get(self.reading.reply)?.0.clone())
                }
            }
        } else {
            if key == Esc {
                self.reading.people = false;
                return None;
            }
            if key != Enter {
                let prior = self.reading.person;
                selection::navigate(key, &mut self.reading.person, view.people.len().max(1));
                if prior != self.reading.person {
                    self.reading.scroll.set(0);
                }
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
        Guest { speaker, text } => format!("{speaker} · {text}"),
        Speech(s) => format!("{speaker} · {s}"),
        Action(s) => format!("* {s}"),
        Narration(s) => format!("— {s}"),
        PlayerSpeech(s) => format!("You · {s}"),
        PlayerAction(s) => format!("> {s}"),
    }
}
