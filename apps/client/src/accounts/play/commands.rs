//! Resolve only visible targets. The realm independently checks every slot,
//! action, condition and revision against the locked save.
use super::*;
use protocol::play::{ChoiceView, Exploration, Verb, Visible};
use ratatui_textarea::{CursorMove, TextArea};
use std::collections::VecDeque;

#[derive(Clone)]
pub enum FeedLine {
    Text(String),
    Check(protocol::play::Check),
}
impl FeedLine {
    pub fn render(&self, detailed: bool) -> String {
        match self {
            Self::Text(s) => s.clone(),
            Self::Check(c) => check_text(c, detailed),
        }
    }
}
#[derive(Clone, Default)]
pub struct Prompt {
    pub draft: TextArea<'static>,
    pub past: VecDeque<String>,
    pub log: VecDeque<FeedLine>,
    pub replies: VecDeque<String>,
    pub measured: std::cell::Cell<(u16, usize)>,
    pending: Option<String>,
    pub expanded: bool,
    pub cursor: usize,
    pub room_scroll: std::cell::Cell<usize>,
    pub confirm: Option<Move>,
    pub scout: Option<usize>,
    pub feedback: Option<String>,
    recall: Option<usize>,
    saved: String,
    cycle: Option<(Vec<String>, usize)>,
}
impl Prompt {
    pub fn line(&self) -> &str {
        &self.draft.lines()[0]
    }
    pub fn replace(&mut self, s: String) {
        self.cycle = None;
        self.draft = TextArea::from([s]);
        self.draft.move_cursor(CursorMove::End);
    }
    pub fn clear(&mut self) {
        self.replace(String::new());
        self.recall = None;
        self.confirm = None;
        self.feedback = None;
    }
    fn recall(&mut self, older: bool) {
        if self.recall.is_none() {
            self.saved = self.line().to_owned()
        }
        let i = self.recall.unwrap_or(self.past.len());
        let i = if older {
            i.saturating_sub(1)
        } else {
            (i + 1).min(self.past.len())
        };
        self.replace(self.past.get(i).unwrap_or(&self.saved).clone());
        self.recall = (i < self.past.len()).then_some(i)
    }
}
fn normalize(line: &str) -> String {
    line.to_ascii_lowercase()
        .split_whitespace()
        .filter(|s| !matches!(*s, "the" | "a" | "an"))
        .collect::<Vec<_>>()
        .join(" ")
}
fn matches_target(o: &Visible, t: &str) -> bool {
    o.name.eq_ignore_ascii_case(t)
        || o.name
            .split_whitespace()
            .last()
            .is_some_and(|n| n.eq_ignore_ascii_case(t))
        || o.aliases.iter().any(|s| s.eq_ignore_ascii_case(t))
}
fn target(objects: &[Visible], arg: &str, verb: Verb) -> Result<usize, String> {
    let (name, index) = arg
        .rsplit_once(' ')
        .and_then(|(a, b)| Some((a, Some(b.parse::<usize>().ok()?))))
        .unwrap_or((arg, None));
    let candidates: Vec<_> = objects
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            if name.is_empty() {
                o.actions.contains(&verb)
            } else {
                matches_target(o, name)
            }
        })
        .collect();
    match (index, candidates.as_slice()) {
        (None, [(i, _)]) => Ok(*i),
        (Some(i), _) if (1..=candidates.len()).contains(&i) => Ok(candidates[i - 1].0),
        (None, items) if items.len() > 1 => Err(format!(
            "Which {name}? {}",
            items
                .iter()
                .enumerate()
                .map(|(i, (_, o))| format!("{}. {}", i + 1, o.name))
                .collect::<Vec<_>>()
                .join("  ")
        )),
        _ => Err(if name.is_empty() {
            "No suitable target here.".into()
        } else {
            format!("You see no {arg} here.")
        }),
    }
}
const INFO: &[&str] = &[
    "look",
    "exits",
    "map",
    "help",
    "inventory",
    "equipment",
    "compare",
    "equip",
    "unequip",
    "drop",
    "loot",
    "wear",
    "wield",
    "remove",
    "character",
    "status",
    "effects",
    "conditions",
    "objective",
];
fn verb_name(v: Verb) -> &'static str {
    match v {
        Verb::Talk => "talk",
        Verb::Help => "help",
        Verb::Threaten => "threaten",
        Verb::Persuade => "persuade",
        Verb::Secure => "secure",
        Verb::Resolve => "resolve",
        Verb::Examine => "examine",
        Verb::Investigate => "investigate",
        Verb::Consecrate => "consecrate",
        Verb::Silence => "silence",
        Verb::Vent => "vent",
        Verb::Interpret => "interpret",
        Verb::Sneak => "sneak",
        Verb::Brace => "brace",
        Verb::Read => "read",
        Verb::Search => "search",
        Verb::Open => "open",
        Verb::Close => "close",
        Verb::Pick => "pick",
        Verb::Unlock => "unlock",
        Verb::Force => "force",
        Verb::Disarm => "disarm",
        Verb::Move => "move",
        Verb::Pull => "pull",
        Verb::Pray => "pray",
        Verb::Take => "take",
        Verb::Loot => "loot",
    }
}
fn choice_name(m: Move) -> Option<&'static str> {
    Some(match m {
        Move::North => "north",
        Move::South => "south",
        Move::East => "east",
        Move::West => "west",
        Move::Take => "take all",
        Move::TakeGold => "take gold",
        Move::Drink => "drink",
        Move::Extract => "return",
        Move::Parley => "parley",
        Move::Abandon => "abandon",
        _ => return None,
    })
}
fn interaction(o: &Visible, v: Verb) -> String {
    let noun = if v == Verb::Take { "key" } else { &o.name };
    format!("{} {}", verb_name(v), noun.to_ascii_lowercase())
}

pub(in crate::accounts) fn prompts_for(o: &Visible) -> String {
    let mut actions = o.actions.clone();
    actions.retain(|v| *v != Verb::Examine);
    actions.sort_by_key(|v| {
        !matches!(
            v,
            Verb::Vent
                | Verb::Interpret
                | Verb::Consecrate
                | Verb::Silence
                | Verb::Sneak
                | Verb::Brace
                | Verb::Disarm
                | Verb::Take
                | Verb::Read
        )
    });
    if actions.is_empty() {
        return String::new();
    }
    format!(
        "Try: {}",
        actions
            .into_iter()
            .map(|v| interaction(o, v))
            .collect::<Vec<_>>()
            .join(" / ")
    )
}
fn suggestions(e: &Exploration, choices: &[ChoiceView], line: &str) -> Vec<String> {
    let prefix = line.trim_start().to_ascii_lowercase();
    if prefix.is_empty() {
        let mut words = Vec::new();
        for o in &e.objects {
            for &v in &o.actions {
                words.push(interaction(o, v));
            }
        }
        words.extend(
            choices
                .iter()
                .filter_map(|c| choice_name(c.action))
                .filter(|s| !matches!(*s, "abandon" | "return"))
                .map(str::to_owned),
        );
        words.extend(INFO.iter().map(|s| s.to_string()));
        return words;
    }
    let mut words: Vec<_> = INFO
        .iter()
        .map(|s| s.to_string())
        .chain(
            choices
                .iter()
                .filter_map(|c| choice_name(c.action).map(str::to_owned)),
        )
        .collect();
    for member in &e.party {
        for verb in ["lead", "effects", "conditions"] {
            words.push(format!("{verb} {}", member.1.to_lowercase()))
        }
    }
    if choices.iter().any(|c| c.action == Move::Take) {
        words.push("take".into())
    }
    if choices.iter().any(|c| {
        matches!(
            c.action,
            Move::North | Move::South | Move::East | Move::West
        )
    }) {
        words.push("go".into())
    }
    for o in &e.objects {
        for v in o.actions.iter().chain([&Verb::Examine]) {
            let verb = verb_name(*v);
            words.push(verb.into());
            if *v == Verb::Unlock
                && let Some(key) = &o.key
            {
                words.push("use".into());
                words.push(format!("use {key} on {}", o.name).to_ascii_lowercase());
                words.push(format!("unlock {} with {key}", o.name).to_ascii_lowercase());
            }
            words.push(format!(
                "{verb} {}",
                if *v == Verb::Take {
                    "key".into()
                } else {
                    o.name.to_ascii_lowercase()
                }
            ));
        }
    }
    if prefix == "go" || prefix.starts_with("go ") {
        for c in choices {
            if let Some(dir @ ("north" | "south" | "east" | "west")) = choice_name(c.action) {
                words.push(format!("go {dir}"))
            }
        }
    }
    let exact = words.iter().any(|word| {
        word.strip_prefix(&prefix)
            .is_some_and(|tail| tail.starts_with(' '))
    });
    words.retain(|s| {
        s.starts_with(&prefix)
            && if exact {
                s != &prefix
            } else {
                prefix.contains(' ') || !s.contains(' ')
            }
    });
    words.sort();
    words.dedup();
    words
}
impl Play {
    pub fn exploring(&self) -> bool {
        self.battle.previous.is_none()
            && self.mode == ScreenMode::Main
            && self.scene.hp > 0
            && matches!(self.scene.state, PlayState::Expedition { .. })
    }
    pub fn archive(&mut self, old: &Scene) {
        if matches!(old.state, PlayState::Tavern(_)) {
            self.prompt = Default::default();
            return;
        }
        if old.revision == self.scene.revision {
            return;
        }
        if old.location != self.scene.location {
            self.prompt.room_scroll.set(0)
        }

        if let PlayState::Expedition { exploration, .. } = &old.state {
            self.prompt
                .log
                .extend(exploration.recent.iter().cloned().map(FeedLine::Text));
        }
        if let PlayState::Expedition { exploration, .. } = &old.state
            && let Some(c) = exploration.outcome.as_ref().and_then(|o| o.check.as_ref())
        {
            self.prompt.log.push_back(FeedLine::Check(c.clone()))
        }
        self.prompt
            .log
            .extend(old.log.iter().cloned().map(FeedLine::Text));
        self.prompt
            .log
            .extend(self.prompt.replies.drain(..).map(FeedLine::Text));
        if let Some(line) = self.prompt.pending.take() {
            self.prompt
                .log
                .push_back(FeedLine::Text(format!("> {line}")))
        }
        while self.prompt.log.len() > 48 {
            self.prompt.log.pop_front();
        }
    }
    pub fn candidates(&self) -> Vec<String> {
        if let Some(ui) = self.pack.as_ref().filter(|u| u.data.shop.is_some()) {
            if let Some((items, _)) = &self.prompt.cycle {
                return items.clone();
            }
            return ui.trade_words(self.prompt.line());
        }
        if let PlayState::Expedition {
            exploration,
            choices,
            ..
        } = &self.scene.state
        {
            if let Some((items, _)) = &self.prompt.cycle {
                return items.clone();
            }
            let mut words = suggestions(exploration, choices, self.prompt.line());
            let prefix = self.prompt.line().trim_start().to_ascii_lowercase();
            if let Some(ui) = &self.pack
                && let Some((verb, arg)) = prefix.split_once(' ')
            {
                let q = arg
                    .split_once(' ')
                    .filter(|(q, _)| q.parse::<u8>().is_ok())
                    .map_or(String::new(), |(n, _)| format!("{n} "));
                for r in ui.data.rows.iter().filter(|r| {
                    !r.receipt
                        && match verb {
                            "take" | "get" => r.loose,
                            "inspect" | "examine" | "compare" => true,
                            "equip" | "wear" | "wield" | "drop" | "drink" | "use" => !r.loose,
                            "remove" | "unequip" => r.worn.is_some(),
                            _ => false,
                        }
                }) {
                    let candidate = format!("{verb} {q}{}", r.name.to_ascii_lowercase());
                    if candidate.starts_with(&prefix) {
                        words.push(candidate)
                    }
                }
                words.sort();
                words.dedup();
            }
            return words;
        }
        vec![]
    }
    fn subject(&self, arg: &str) -> Result<Option<u64>, String> {
        if arg.is_empty() || matches!(arg, "founder" | "player" | "me") {
            return Ok(None);
        }
        let PlayState::Expedition { exploration: e, .. } = &self.scene.state else {
            return Err("No expedition.".into());
        };
        let mut matching = e
            .party
            .iter()
            .enumerate()
            .filter(|(_, m)| normalize(&m.1).starts_with(arg));
        match (matching.next(), matching.next()) {
            (Some((0, _)), None) => Ok(None),
            (Some((i, _)), None) => e
                .members
                .get(i - 1)
                .copied()
                .map(Some)
                .ok_or_else(|| "Member unavailable.".into()),
            _ => Err("Which character? Tab lists your company.".into()),
        }
    }
    pub(super) fn sheet_command(&self, key: KeyCode) -> Option<CharacterCommand> {
        if key != KeyCode::Enter
            || self.prompt.expanded
            || self.prompt.confirm.is_some()
            || self.prompt.scout.is_some()
        {
            return None;
        }
        let line = normalize(self.prompt.line());
        if !is_sheet(&line) {
            return None;
        }
        let mut cmd = self.inspect();
        if let Some((_, arg)) = line.split_once(' ')
            && let CharacterCommand::Character { member, .. } = &mut cmd
        {
            *member = self.subject(arg).ok()?;
        }
        Some(cmd)
    }
    pub(super) fn command(&mut self, key: KeyCode) -> Option<Move> {
        use KeyCode::*;
        if let Some(mut n) = self.prompt.scout
            && let PlayState::Expedition { exploration: e, .. } = &self.scene.state
        {
            if key == Esc {
                self.prompt.scout = None
            } else if key == Enter {
                let m = e.party.get(n)?;
                self.prompt.scout = None;
                if e.lead != m.0 && m.4 > 0 {
                    return Some(Move::Lead(m.0));
                }
            } else {
                navigation::navigate(key, &mut n, e.party.len());
                self.prompt.scout = Some(n)
            }
            return None;
        }
        if self.prompt.expanded {
            if let PlayState::Expedition { map, .. } = &self.scene.state {
                let n = map.len().max(1);
                let i = self.prompt.cursor;
                match key {
                    Enter | Esc | Char('m' | 'M' | '~') => self.prompt.expanded = false,
                    Up | Left | BackTab => self.prompt.cursor = (i + n - 1) % n,
                    Down | Right | Tab => self.prompt.cursor = (i + 1) % n,
                    Home => self.prompt.cursor = 0,
                    End => self.prompt.cursor = n - 1,
                    _ => {}
                }
            }
            return None;
        }
        if let Some(action) = self.prompt.confirm {
            self.prompt.clear();
            return matches!(key, Char('y' | 'Y')).then_some(action);
        }
        if !self.typing() && key == Char('~') {
            self.open_map();
            return None;
        }
        if !self.typing() && matches!(key, Char('[' | ']')) {
            let i = self.prompt.room_scroll.get();
            self.prompt.room_scroll.set(if key == Char('[') {
                i.saturating_sub(2)
            } else {
                i.saturating_add(2)
            });
            return None;
        }
        if matches!(key, Tab | BackTab) {
            let words = self.candidates();
            if words.is_empty() {
                self.prompt.feedback = Some("No completion here. Try help.".into())
            } else {
                let n = words.len();
                let i = match self.prompt.cycle.as_ref() {
                    Some((_, i)) => (*i + if key == Tab { 1 } else { n - 1 }) % n,
                    None if key == BackTab => n - 1,
                    None => 0,
                };
                self.prompt.replace(words[i].clone());
                self.prompt.cycle = Some((words, i))
            }
            return None;
        }
        let p = &mut self.prompt;
        p.cycle = None;
        match key {
            Esc if !p.line().is_empty() || p.feedback.is_some() => p.clear(),
            Esc => self.mode = ScreenMode::Menu,
            Up | Down => p.recall(key == Up),
            Left => p.draft.move_cursor(CursorMove::Back),
            Right => p.draft.move_cursor(CursorMove::Forward),
            Home => p.draft.move_cursor(CursorMove::Head),
            End => p.draft.move_cursor(CursorMove::End),
            Delete => {
                p.draft.delete_next_char();
            }
            Backspace => {
                p.draft.delete_char();
            }
            Char(c) if !c.is_control() && p.line().len() + c.len_utf8() <= 320 => {
                p.draft.insert_char(c)
            }
            Enter => {
                let line = normalize(p.line());
                if let Some(text) = p.feedback.take() {
                    p.replies.push_back(text)
                }
                if p.replies.len() > 16 {
                    p.replies.pop_front();
                }
                p.clear();
                if line.is_empty() {
                    return None;
                }
                let result = self.parse(&line);
                if matches!(result, Ok(Some(_))) {
                    self.prompt.pending = Some(line.clone())
                }
                if result.is_ok() && self.prompt.past.back() != Some(&line) {
                    self.prompt.past.push_back(line);
                    if self.prompt.past.len() > 40 {
                        self.prompt.past.pop_front();
                    }
                }
                return match result {
                    Ok(m) => m,
                    Err(message) => {
                        self.prompt.feedback = Some(message);
                        None
                    }
                };
            }
            _ => {}
        }
        None
    }
    fn open_map(&mut self) {
        if let PlayState::Expedition { map, .. } = &self.scene.state {
            self.prompt.cursor = map.iter().position(|p| *p == [0, 0]).unwrap_or_default();
            self.prompt.expanded = true;
        }
    }
    fn parse(&mut self, line: &str) -> Result<Option<Move>, String> {
        if self.company.is_some() {
            self.query = line.into();
            return Ok(None);
        }
        if self.pack.as_ref().is_some_and(|u| u.data.shop.is_some()) {
            self.query = line.into();
            return Ok(None);
        }
        let PlayState::Expedition {
            exploration: e,
            choices,
            ..
        } = &self.scene.state
        else {
            return Err("Outside dungeon".into());
        };
        let (verb, arg) = line.split_once(' ').unwrap_or((line, ""));
        if verb == "lead" && arg.is_empty() && !e.party.is_empty() {
            self.prompt.scout = e.party.iter().position(|m| m.0 == e.lead);
            return Ok(None);
        }
        if verb == "lead" && !e.party.is_empty() {
            let eligible = e
                .party
                .iter()
                .filter(|m| {
                    m.4 > 0
                        && (if matches!(arg, "founder" | "player") {
                            m.0 == 0
                        } else {
                            normalize(&m.1).starts_with(arg)
                        })
                })
                .collect::<Vec<_>>();
            let [m] = eligible.as_slice() else {
                return Err(format!(
                    "Lead who? {}",
                    e.party
                        .iter()
                        .map(|m| m.1.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            };
            if m.0 == e.lead {
                return Err("Already leading.".into());
            }
            return Ok(Some(Move::Lead(m.0)));
        }
        let mut arg = if matches!(verb, "look" | "l" | "pray") {
            arg.strip_prefix("at ").unwrap_or(arg)
        } else {
            arg
        };
        let noun = arg
            .rsplit_once(' ')
            .filter(|(_, n)| n.parse::<usize>().is_ok())
            .map_or(arg, |(name, _)| name);
        let environmental = e.objects.iter().any(|o| matches_target(o, noun));
        if verb == "sneak" && matches!(arg, "west" | "north" | "east" | "south") {
            return Err(format!(
                "You can’t sneak through an exit. Check exits, then type {arg} to move."
            ));
        }
        let subject = noun.rsplit_once(" on ").map_or(noun, |(_, target)| target);
        if matches!(
            verb,
            "use" | "pay" | "open" | "look" | "examine" | "inspect" | "x" | "read"
        ) && !subject.is_empty()
            && !e.objects.iter().any(|o| matches_target(o, subject))
        {
            let mentioned = |text: &str| {
                text.split(|c: char| !c.is_alphanumeric()).any(|word| {
                    word.eq_ignore_ascii_case(subject)
                        || word.trim_end_matches('s').eq_ignore_ascii_case(subject)
                })
            };
            if mentioned(&self.scene.description) || mentioned(&self.scene.location) {
                return Err(format!(
                    "The {subject} is scenery. Tab lists available actions."
                ));
            }
        }
        if matches!(verb, "help" | "?")
            && !arg.is_empty()
            && let Some(o) = e.objects.iter().find(|o| {
                o.actions.iter().any(|v| verb_name(*v) == arg)
                    || matches_target(o, arg) && (verb == "?" || !o.actions.contains(&Verb::Help))
            })
        {
            self.prompt.feedback = Some(format!(
                "{} · {}. {} {}",
                o.name,
                o.state,
                prompts_for(o),
                o.detail.as_deref().unwrap_or("")
            ));
            return Ok(None);
        }
        if arg.is_empty()
            && !matches!(line, "map" | "loot" | "i" | "return" | "drink")
            && e.objects.iter().any(|o| matches_target(o, line))
        {
            let o = &e.objects[target(&e.objects, line, Verb::Examine)?];
            self.prompt.feedback = Some(format!("{} · {}. {}", o.name, o.state, prompts_for(o)));
            return Ok(None);
        }
        if verb == "use" && environmental {
            let o = &e.objects[target(&e.objects, arg, Verb::Examine)?];
            self.prompt.feedback = Some(format!("{} · {}. {}", o.name, o.state, prompts_for(o)));
            return Ok(None);
        }
        if matches!(
            line,
            "inventory" | "i" | "equipment" | "eq" | "loot" | "cache"
        ) || matches!(
            verb,
            "compare" | "wear" | "wield" | "equip" | "remove" | "unequip" | "drop"
        ) || verb == "use" && !arg.contains("key")
            || matches!(verb, "get" | "take" | "inspect" | "examine" | "drink")
                && !arg.is_empty()
                && !matches!(arg, "gold" | "all" | "key")
                && !arg.ends_with(" key")
                && !environmental
        {
            self.query = line.into();
            return Ok(None);
        }
        let info = match line {
            "map" => {
                self.open_map();
                return Ok(None);
            }
            s if is_sheet(s) => {
                self.subject(arg)?;
                return Ok(None);
            }
            "look" | "l" => {
                let mut text = self.scene.description.clone();
                for o in &e.objects {
                    if o.aliases
                        .iter()
                        .any(|a| matches!(a.as_str(), "witness" | "job" | "danger"))
                    {
                        text.push_str(&format!(" {} · {}. {}", o.name, o.state, prompts_for(o)));
                    }
                }
                Some(text)
            }
            "objective" | "objectives" | "help objective" | "? objective" => {
                Some(if let Some(terms) = &e.terms {
                    format!("{} · {terms}", e.objective)
                } else {
                    e.objective.clone()
                })
            }
            "exits" => Some(
                choices
                    .iter()
                    .filter(|c| {
                        matches!(
                            c.action,
                            Move::North | Move::South | Move::East | Move::West
                        )
                    })
                    .map(|c| c.label.as_str())
                    .collect::<Vec<_>>()
                    .join(" / "),
            ),
            "help" | "?" => {
                let mut actions = e
                    .objects
                    .iter()
                    .flat_map(|o| o.actions.iter().map(|v| verb_name(*v)))
                    .collect::<Vec<_>>();
                actions.sort_unstable();
                actions.dedup();
                Some(format!(
                    "N S E W · look · map · i · score · objective · / chat · help <verb>  {}",
                    actions.join(" · ")
                ))
            }
            _ if verb == "help" && !environmental || verb == "?" => Some(help(arg).into()),
            _ => None,
        };
        if let Some(text) = info {
            self.prompt.feedback = Some(text);
            return Ok(None);
        }
        let travel = match (verb, arg) {
            ("go", dir @ ("north" | "south" | "east" | "west" | "n" | "e" | "w" | "s")) => dir,
            _ => line,
        };
        let movement = match travel {
            "n" | "north" => Some(Move::North),
            "e" | "east" => Some(Move::East),
            "w" | "west" => Some(Move::West),
            "s" | "south" => Some(Move::South),
            "drink" | "drink tonic" => Some(Move::Drink),
            "take gold" | "get gold" => Some(Move::TakeGold),
            "take all" | "get all" if !choices.iter().any(|c| c.action == Move::Take) => {
                if let Some(i) = e
                    .objects
                    .iter()
                    .position(|o| o.actions.contains(&Verb::Take))
                {
                    return Ok(Some(Move::Interact(i as u8, Verb::Take)));
                }
                Some(Move::Take)
            }
            "take all" | "get all" => Some(Move::Take),
            "return" | "extract" => Some(Move::Extract),
            "parley" => Some(Move::Parley),
            "abandon" => Some(Move::Abandon),
            _ => None,
        };
        if let Some(m) = movement {
            let delta = match m {
                Move::North => [0, -1],
                Move::East => [1, 0],
                Move::South => [0, 1],
                Move::West => [-1, 0],
                _ => [0, 0],
            };
            if e.links.iter().any(|&(a, b, link)| {
                link == protocol::play::Link::Locked
                    && ((a == [0, 0] && b == delta) || (a == delta && b == [0, 0]))
            }) {
                return Err(format!("{m:?} is locked. Examine the gate."));
            }
            let c = choices
                .iter()
                .find(|c| c.action == m)
                .ok_or_else(|| match m {
                    Move::Extract if e.markers.contains(&([0, 0], 'E')) => {
                        "Explore beyond the entrance before withdrawing."
                    }
                    Move::Extract => &e.objective,
                    Move::Parley if !e.withdrawal => "Contract complete. Type return for payment.",
                    Move::Parley => &e.objective,
                    Move::Take => {
                        "Nothing accessible fits. Check loot, pack space and closed containers."
                    }
                    _ => "Unavailable here. Check exits and supplies.",
                })?;
            if matches!(m, Move::Extract | Move::Abandon | Move::Parley) {
                self.prompt.confirm = Some(m);
                self.prompt.feedback = Some(format!("{}? [Y] Yes  [Esc] Cancel", c.label));
                return Ok(None);
            }
            return Ok(Some(m));
        }
        let mut key = None;
        let v = match verb {
            "talk" | "ask" => {
                arg = arg
                    .strip_prefix("to ")
                    .unwrap_or(arg)
                    .split(" about ")
                    .next()
                    .unwrap_or(arg);
                Verb::Talk
            }
            "help" | "aid" => Verb::Help,
            "persuade" | "negotiate" => Verb::Persuade,
            "threaten" => Verb::Threaten,
            "secure" => Verb::Secure,
            "resolve" => Verb::Resolve,
            "look" | "l" | "examine" | "x" | "inspect" => Verb::Examine,
            "investigate" => Verb::Investigate,
            "consecrate" => Verb::Consecrate,
            "silence" => Verb::Silence,
            "vent" => Verb::Vent,
            "interpret" => Verb::Interpret,
            "sneak" => Verb::Sneak,
            "brace" => Verb::Brace,
            "search" => Verb::Search,
            "read" => Verb::Read,
            "open" => Verb::Open,
            "close" => Verb::Close,
            "pick" => Verb::Pick,
            "force" => Verb::Force,
            "disarm" => Verb::Disarm,
            "move" => Verb::Move,
            "pray" => Verb::Pray,
            "pull" | "push" => Verb::Pull,
            "take" | "get" => Verb::Take,
            "loot" => Verb::Loot,
            "unlock" => {
                if let Some((name, k)) = arg.split_once(" with ") {
                    arg = name;
                    key = Some(k)
                }
                Verb::Unlock
            }
            "use" => {
                let (k, name) = arg.split_once(" on ").ok_or("Use <key> on <target>.")?;
                key = Some(k);
                arg = name;
                Verb::Unlock
            }
            _ => {
                let guess = suggestions(e, choices, "")
                    .into_iter()
                    .flat_map(|s| s.split_whitespace().next().map(str::to_owned))
                    .find(|s| similar(verb, s));
                return Err(guess.map_or_else(
                    || "Unknown command. Type help or use Tab.".into(),
                    |word| format!("Did you mean {word}? Tab lists actions."),
                ));
            }
        };
        if arg.is_empty()
            && (key.is_some()
                || !matches!(
                    verb,
                    "search" | "investigate" | "disarm" | "pray" | "take" | "get"
                ))
        {
            return Err(format!("{} what? Use Tab for targets.", verb_name(v)));
        }
        let i = target(&e.objects, arg, v)?;
        let o = &e.objects[i];
        if let Some(k) = key
            && k != "key"
            && !o
                .key
                .as_ref()
                .is_some_and(|name| name.eq_ignore_ascii_case(k) && e.keys.contains(name))
        {
            return Err("No matching key for that target.".into());
        }
        if v == Verb::Unlock && !o.actions.contains(&v) {
            return Err(o.key.as_ref().map_or_else(
                || "That isn't locked.".into(),
                |name| format!("Requires a {name}."),
            ));
        }
        if v == Verb::Pray && !o.actions.contains(&v) && self.scene.hp == self.scene.max_hp {
            return Err("Already at full health.".into());
        }
        if !o.actions.contains(&v) {
            let actions = prompts_for(o);
            self.prompt.feedback = Some(format!(
                "{} · {}. {} {}",
                o.name,
                o.state,
                o.detail.as_deref().unwrap_or(""),
                actions
            ));
            return Ok(None);
        }
        if v == Verb::Force
            && o.aliases
                .iter()
                .any(|a| matches!(a.as_str(), "job" | "danger"))
        {
            let preview = e
                .force
                .as_ref()
                .filter(|p| usize::from(p.slot) == i)
                .ok_or("Force unavailable. Refresh the scene.")?;
            self.prompt.confirm = Some(Move::Interact(preview.slot, v));
            return Ok(None);
        }
        Ok(Some(Move::Interact(i as u8, v)))
    }
}

// One edit or adjacent transposition. A hint never executes a command.
fn similar(input: &str, word: &str) -> bool {
    if input.len() < 2 || !input.is_ascii() || input.len().abs_diff(word.len()) > 1 {
        return false;
    }
    let (a, b) = if input.len() >= word.len() {
        (input.as_bytes(), word.as_bytes())
    } else {
        (word.as_bytes(), input.as_bytes())
    };
    let n = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    if a.len() != b.len() {
        return a[n + 1..] == b[n..];
    }
    n < a.len()
        && (a[n + 1..] == b[n + 1..] || n + 1 < a.len() && a[n] == b[n + 1] && a[n + 1] == b[n])
}
fn help(arg: &str) -> &'static str {
    match arg {
        "abandon" => "Leave now. Lose field loot and bounty. Keep earned XP.",
        "return" | "extract" => {
            "Return to settle a completed route. Withdraw at the entrance without a bounty if incomplete."
        }
        "unlock" | "pick" | "use" => {
            "Use key on gate, pick lock or force chest. Force can set off a trap."
        }
        "search" => "Search for hidden features with Perception. Each approach gets one attempt.",
        "investigate" => "Check objective for proof options. Examine a mechanism for clues.",
        "consecrate" | "silence" | "vent" => {
            "Use this site's mechanism to neutralize related hazards."
        }
        "interpret" | "sneak" | "brace" => {
            "Try a safer way into the cache. On failure you can still move debris."
        }
        "open" | "close" | "loot" => {
            "Open chest, loot chest or close chest. Use open chest 2 if needed."
        }
        "take" | "get" => {
            "Take all collects loose items and safe open containers. Loot chest takes only its contents."
        }
        "go" | "exits" | "map" => {
            "Type north, south, east or west. + locked, ? unexplored, : secret. Type map for more."
        }
        "x" | "look" | "examine" | "inspect" => {
            "Examine a visible object for clues. Examine it again to review available actions."
        }
        "read" => "Read a journal or inscription to uncover what it hides.",
        "disarm" => "Disarm trap uses Sleight of Hand. Failure triggers the hazard.",
        "pull" | "push" => "Pull lever to operate a mechanism.",
        "move" => "Move debris with Athletics. Check for traps first.",
        "pray" => "Pray at an altar when hurt. One Religion check may restore 2 HP.",
        "drink" => {
            "Drink the last packed tonic if useful. Type use pearl brine on <name> to cure Fever even at full HP."
        }
        "effects" | "conditions" => {
            "Inspect conditions with effects or effects <name>. Enter for treatment."
        }
        "inventory" | "i" | "eq" | "equipment" | "character" | "score" | "status" => {
            "Use i for equipment and supplies or score for your character sheet."
        }
        "resolve" | "job" => {
            "Check objective and examine the job. Available approaches appear under Tab."
        }
        "secure" | "danger" => {
            "Check objective for danger. Where available, Force costs 1 HP and fever."
        }
        "persuade" | "witness" => {
            "Examine the witness for remaining options. Threats close off cooperation."
        }
        "force" => {
            "With force job or force danger, the lead loses 1 HP and contracts Fever. Forcing a chest can trigger traps."
        }
        _ => {
            "N S E W · look · examine <object> · search · map · take all · drink · i · score · effects · objective · return · / for chat. Tab lists actions."
        }
    }
}

pub fn check_text(c: &protocol::play::Check, detailed: bool) -> String {
    if !detailed {
        return format!(
            "{} · {}",
            c.skill,
            if c.success { "Success" } else { "Failure" }
        );
    }
    format!(
        "{} · d20 {} {:+} = {} vs DC {} · {} (incl. skill/gear/path {:+})",
        c.skill,
        c.die,
        c.modifier,
        c.die + c.modifier,
        c.target,
        if c.success { "Success" } else { "Failure" },
        c.skill_bonus
    )
}

fn is_sheet(line: &str) -> bool {
    matches!(
        line,
        "character" | "score" | "status" | "effects" | "conditions"
    ) || line.starts_with("effects ")
        || line.starts_with("conditions ")
}
