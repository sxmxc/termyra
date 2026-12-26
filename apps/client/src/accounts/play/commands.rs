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
#[derive(Clone, Default)]
pub struct Prompt {
    pub draft: TextArea<'static>,
    pub past: VecDeque<String>,
    pub log: VecDeque<FeedLine>,
    pub replies: VecDeque<String>,
    pub measured: std::cell::Cell<(u16, usize)>,
    // The entry marker gives a stable room key even when two rooms share a name.
    descriptions: std::collections::BTreeMap<[i16; 2], std::sync::Arc<str>>,
    pending: Option<String>,
    pub expanded: bool,
    pub cursor: usize,
    pub room_scroll: std::cell::Cell<usize>,
    pub confirm: Option<Move>,
    pub confirmation_scroll: std::cell::Cell<usize>,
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
        self.confirmation_scroll.set(0);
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
        .collect::<Vec<_>>()
        .join(" ")
}
pub(super) fn noun_phrase(s: &str) -> &str {
    match s.split_once(' ') {
        Some(("a" | "an" | "the", rest)) => rest,
        _ => s,
    }
}
fn matches_name(name: &str, t: &str) -> bool {
    name.eq_ignore_ascii_case(t)
        || noun_phrase(&normalize(name)) == t
        || t.len() >= 3
            && name
                .split_whitespace()
                .any(|word| word.to_ascii_lowercase().starts_with(t))
}
fn matches_target(o: &Visible, t: &str) -> bool {
    std::iter::once(&o.name)
        .chain(&o.aliases)
        .any(|name| matches_name(name, noun_phrase(t)))
}
/// An inhabitant may be a combat target without being a room object. Prose
/// alone never grants an action or establishes that something is still here.
pub(super) fn mentioned_target(e: &Exploration, scene: &Scene, subject: &str) -> Option<String> {
    let subject = noun_phrase(subject);
    if subject.is_empty() {
        return None;
    }
    if let Some((_, name)) = e
        .engage
        .iter()
        .find(|(_, name)| matches_name(name, subject))
    {
        return Some(format!(
            "{name} · Type attack to see the groups you can fight."
        ));
    }
    let mentioned = |text: &str| {
        let text = text.to_ascii_lowercase();
        text.match_indices(subject).any(|(start, phrase)| {
            let after = &text[start + phrase.len()..];
            !text[..start].ends_with(char::is_alphanumeric)
                && !after
                    .strip_prefix('s')
                    .unwrap_or(after)
                    .starts_with(char::is_alphanumeric)
        })
    };
    (mentioned(&scene.description)
        || mentioned(&scene.location)
        || e.objects
            .iter()
            .any(|o| mentioned(&o.state) || o.detail.as_deref().is_some_and(mentioned)))
    .then(|| format!("You can’t interact with {subject} separately. Tab lists targets."))
}
fn target(e: &Exploration, scene: &Scene, arg: &str, verb: Verb) -> Result<usize, String> {
    let (name, index) = arg
        .rsplit_once(' ')
        .and_then(|(a, b)| Some((a, Some(b.parse::<usize>().ok()?))))
        .unwrap_or((arg, None));
    let candidates: Vec<_> = e
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            if name.is_empty() {
                o.actions.iter().any(|v| verb_name(*v) == verb_name(verb))
            } else {
                matches_target(o, name)
            }
        })
        .collect();
    match (index, candidates.as_slice()) {
        (None, [(i, _)]) => Ok(*i),
        (Some(i), _) if (1..=candidates.len()).contains(&i) => Ok(candidates[i - 1].0),
        (None, items) if items.len() > 1 => Err(format!(
            "{}? {}",
            if name.is_empty() {
                format!("{} what", verb_name(verb))
            } else {
                format!("Which {name}")
            },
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
            mentioned_target(e, scene, name)
                .unwrap_or_else(|| format!("No matching target for {arg} here. Tab lists targets."))
        }),
    }
}
const INFO: &[&str] = &[
    "look",
    "exits",
    "actions",
    "map",
    "help",
    "company",
    "people",
    "journal",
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
        Verb::Calm => "calm",
        Verb::Free => "free",
        Verb::Present => "present",
        Verb::Examine => "examine",
        Verb::Investigate => "investigate",
        Verb::Sound => "sound",
        Verb::Consecrate => "pray",
        Verb::Silence => "disarm",
        Verb::Vent => "turn",
        Verb::Interpret => "read",
        Verb::Sneak => "sneak",
        Verb::Brace => "repair",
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
fn choice_name(m: &Move) -> Option<&'static str> {
    Some(match m {
        Move::North => "north",
        Move::South => "south",
        Move::East => "east",
        Move::West => "west",
        Move::Wait => "wait",
        Move::Take => "take all",
        Move::TakeGold => "take gold",
        Move::Drink => "drink",
        Move::Extract => "return",
        Move::Parley => "parley",
        Move::Abandon => "abandon",
        _ => return None,
    })
}
fn observation(o: &Visible) -> String {
    match &o.detail {
        Some(detail) if *detail != o.state => format!("{} {detail}", o.state),
        _ => o.state.clone(),
    }
}
fn canonical(word: &str) -> &str {
    match word {
        "intimidate" => "threaten",
        "withdraw" => "return",
        "seal" | "contain" | "disable" => "secure",
        _ => word,
    }
}
fn can_ask(choices: &[ChoiceView], slot: usize) -> bool {
    choices
        .iter()
        .any(|c| c.action == Move::Interact(slot as u8, Verb::Talk))
}
fn approaches(e: &Exploration, choices: &[ChoiceView], i: usize) -> String {
    let o = &e.objects[i];
    let mut available = vec![];
    for &v in &o.actions {
        let label = verb_name(v);
        if v != Verb::Examine && !available.contains(&label) {
            available.push(label)
        }
    }
    if can_ask(choices, i) {
        available.push("ask");
    }
    let mut text = format!(
        "{} · {}",
        o.name,
        if available.is_empty() {
            "examine".into()
        } else {
            available.join(", ")
        }
    );
    if let Some(p) = e.risks.iter().find(|p| usize::from(p.slot) == i) {
        text.push_str(&format!(" · Force leaves {} HP. {}", p.hp, p.effect))
    }
    if o.actions.contains(&Verb::Threaten) {
        text.push_str(" · Threats may alert foes.")
    }
    if o.actions.contains(&Verb::Disarm) && o.aliases.iter().any(|s| s == "trap") {
        text.push_str(" · Failure can spring the trap.")
    }
    if let Some(key) = &o.key {
        if o.actions.contains(&Verb::Unlock) {
            text.push_str(&format!(" · You have the {key}."));
        } else {
            text.push_str(&format!(" · Unlock requires the {key}."));
        }
    }
    for (v, why) in &o.unavailable {
        let also = |other| {
            o.unavailable
                .iter()
                .any(|(verb, reason)| *verb == other && reason == why)
        };
        let label = match v {
            Verb::Calm if also(Verb::Help) => "calm/help",
            Verb::Disarm if also(Verb::Secure) => "disarm/secure",
            Verb::Help if also(Verb::Calm) => continue,
            Verb::Secure if also(Verb::Disarm) => continue,
            Verb::Talk if why == &o.state => continue,
            Verb::Read if o.detail.as_ref() == Some(why) => continue,
            _ => verb_name(*v),
        };
        text.push_str(&format!(" · {label} — {why}"));
    }
    text
}
fn suggestions(e: &Exploration, choices: &[ChoiceView], line: &str) -> Vec<String> {
    let prefix = line.trim_start().to_ascii_lowercase();
    if prefix.is_empty() {
        let mut words = Vec::new();
        for o in &e.objects {
            words.push(format!("examine {}", o.name.to_ascii_lowercase()))
        }
        words.extend(
            choices
                .iter()
                .filter_map(|c| choice_name(&c.action))
                .filter(|s| !matches!(*s, "abandon" | "return"))
                .map(str::to_owned),
        );
        for (slot, o) in e.objects.iter().enumerate() {
            if can_ask(choices, slot) {
                words.push(format!("ask {}", o.name.to_ascii_lowercase()));
            }
            words.push(format!("actions {}", o.name.to_ascii_lowercase()));
            for v in &o.actions {
                if *v != Verb::Examine {
                    words.push(format!("{} {}", verb_name(*v), o.name.to_ascii_lowercase()))
                }
            }
        }
        words.extend(
            e.engage
                .iter()
                .map(|(_, name)| format!("attack {}", normalize(name))),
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
                .filter_map(|c| choice_name(&c.action).map(str::to_owned)),
        )
        .collect();
    if choices
        .iter()
        .any(|c| matches!(c.action, Move::Interact(_, Verb::Talk)))
    {
        words.push("ask".into());
    }
    if !e.engage.is_empty() {
        words.push("attack".into());
        words.extend(
            e.engage
                .iter()
                .map(|(_, name)| format!("attack {}", normalize(name))),
        );
    }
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
        words.extend(o.actions.iter().map(|v| verb_name(*v).to_owned()));
    }
    for alias in ["intimidate", "seal", "contain", "disable", "withdraw"] {
        if words.iter().any(|w| w == canonical(alias)) {
            words.push(alias.into());
        }
    }
    words.push("examine".into());
    let (typed, rest) = prefix.split_once(' ').unwrap_or((&prefix, ""));
    let stem = match (typed, rest.split_whitespace().next()) {
        ("talk", Some("to")) => "talk to",
        ("pray", Some("at")) => "pray at",
        ("look", Some("at")) => "look at",
        ("sneak", Some("past")) => "sneak past",
        _ => typed,
    };
    let action = match stem {
        "look at" | "x" | "inspect" => "examine",
        "talk to" | "ask" => "talk",
        "pray at" => "pray",
        "sneak past" => "sneak",
        _ => canonical(typed),
    };
    let fragment = prefix.strip_prefix(stem).unwrap_or_default().trim_start();
    let article = if fragment.starts_with("the ") {
        "the "
    } else {
        ""
    };
    for o in &e.objects {
        if !matches!(action, "examine" | "actions")
            && !o.actions.iter().any(|v| verb_name(*v) == action)
        {
            continue;
        }
        let noun = if action == "take" && o.aliases.iter().any(|a| a == "key") {
            "key"
        } else {
            &o.name
        };
        let noun = normalize(noun);
        if o.person.is_some() && noun_phrase(&noun) != noun {
            words.push(format!("{stem} {article}{}", noun_phrase(&noun)));
        }
        words.push(format!("{stem} {article}{noun}"));
        if !noun_phrase(fragment).is_empty() {
            for alias in &o.aliases {
                words.push(format!("{stem} {article}{}", alias.to_ascii_lowercase()))
            }
        }
    }
    if prefix == "go" || prefix.starts_with("go ") {
        for c in choices {
            if let Some(dir @ ("north" | "south" | "east" | "west")) = choice_name(&c.action) {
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
    /// On roster entry, restore the room even if the recent turns were all
    /// dialogue. Keep the realm's last action and any pending choice intact.
    pub fn resume_exploration(&mut self) {
        let PlayState::Expedition {
            exploration,
            choices,
            ..
        } = &self.scene.state
        else {
            return;
        };
        let log = &mut self.scene.log;
        if !log
            .iter()
            .any(|line| line.contains(&self.scene.description))
        {
            log.insert(0, format!("Resumed at {}.", self.scene.location));
            log.insert(1, self.scene.description.clone());
        }
        if let Some(next) = choices
            .iter()
            .find(|c| matches!(c.action, Move::Extract | Move::DeathSave))
        {
            log.push(next.label.clone());
        } else if self.scene.story.dialogue.is_none() {
            log.push(exploration.objective.clone());
        }
    }

    pub fn exploring(&self) -> bool {
        !self.reading_story()
            && self.battle.previous.is_none()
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
        if let PlayState::Expedition {
            exploration, map, ..
        } = &old.state
            && let Some(&(from, _)) = exploration.markers.iter().find(|(_, m)| *m == 'E')
            && let PlayState::Expedition {
                exploration: current,
                map: visited,
                ..
            } = &self.scene.state
            && let Some(&(to, _)) = current.markers.iter().find(|(_, m)| *m == 'E')
            && from != to
        {
            self.prompt.room_scroll.set(0);
            // A first visit already includes the description. On a revisit the
            // realm sends a short arrival plus the current room separately.
            // Bound the cache by the public map, including across expeditions.
            if self.prompt.descriptions.len() > visited.len() {
                self.prompt.descriptions.clear();
            }
            self.prompt
                .descriptions
                .entry(from)
                .or_insert_with(|| old.description.as_str().into());
            if map.len() == visited.len()
                && self.prompt.descriptions.get(&to).map(AsRef::as_ref)
                    != Some(self.scene.description.as_str())
            {
                self.scene
                    .log
                    .insert(self.scene.log.len().min(1), self.scene.description.clone());
            }
            self.prompt
                .descriptions
                .insert(to, self.scene.description.as_str().into());
        } else if old.location != self.scene.location {
            self.prompt.room_scroll.set(0);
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
    pub(super) fn sheet_command(&mut self, key: KeyCode) -> Option<CharacterCommand> {
        if key != KeyCode::Enter
            || self.prompt.expanded
            || self.prompt.confirm.is_some()
            || self.prompt.scout.is_some()
        {
            return None;
        }
        let line = normalize(self.prompt.line());
        if line == "company" {
            self.sheet_tab = 8;
            return Some(self.inspect());
        }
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
        if let Some(action) = self.prompt.confirm.clone() {
            if selection::scroll(key, &self.prompt.confirmation_scroll) {
                return None;
            }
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
        if line == "people" {
            self.reading.people = true;
            return Ok(None);
        }
        if line == "journal" {
            self.open_journal();
            return Ok(None);
        }
        let (verb, arg) = line.split_once(' ').unwrap_or((line, ""));
        let verb = canonical(verb);
        if verb == "attack" {
            let number = arg.parse::<usize>().ok();
            let matches = e
                .engage
                .iter()
                .enumerate()
                .filter(|(i, (_, name))| {
                    number.map_or_else(
                        || !arg.is_empty() && normalize(name).starts_with(noun_phrase(arg)),
                        |n| n == i + 1,
                    )
                })
                .collect::<Vec<_>>();
            let [(_, (id, name))] = matches.as_slice() else {
                return Err(if e.engage.is_empty() {
                    "No group here to attack. You must be in the same room.".into()
                } else {
                    format!(
                        "Attack whom? {}",
                        e.engage
                            .iter()
                            .enumerate()
                            .map(|(i, (_, name))| format!("{}. {name}", i + 1))
                            .collect::<Vec<_>>()
                            .join("  ")
                    )
                });
            };
            let action = Move::Engage(*id);
            if !choices.iter().any(|c| c.action == action) {
                return Err("You can’t attack that group now.".into());
            }
            self.prompt.confirm = Some(action);
            self.prompt.feedback = Some(format!(
                "Attack {name}? Their group will fight you. [Y] Attack   [Esc] Cancel"
            ));
            return Ok(None);
        }
        if line == "company" {
            return Ok(None);
        }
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
        let arg = if matches!(verb, "look" | "l" | "pray") {
            arg.strip_prefix("at ").unwrap_or(arg)
        } else {
            arg
        };
        let arg = if verb == "sneak" {
            arg.strip_prefix("past ").unwrap_or(arg)
        } else {
            arg
        };
        let mut arg = noun_phrase(arg);
        let noun = arg
            .rsplit_once(' ')
            .filter(|(_, n)| n.parse::<usize>().is_ok())
            .map_or(arg, |(name, _)| name);
        let environmental = e.objects.iter().any(|o| matches_target(o, noun));
        if !environmental
            && matches!(noun, "belongings" | "ground" | "loose loot" | "loot")
            && matches!(
                verb,
                "actions"
                    | "search"
                    | "look"
                    | "examine"
                    | "inspect"
                    | "x"
                    | "take"
                    | "get"
                    | "loot"
            )
        {
            self.query = "loot".into();
            return Ok(None);
        }
        if verb == "actions" || verb == "?" && environmental {
            if arg.is_empty() {
                self.prompt.feedback = Some("Actions <target> · Tab lists visible targets.".into())
            } else {
                self.prompt.feedback = Some(approaches(
                    e,
                    choices,
                    target(e, &self.scene, arg, Verb::Examine)?,
                ))
            }
            return Ok(None);
        }
        if verb == "bid" {
            return Err("You can’t place bids here.".into());
        }
        if verb == "sneak" && matches!(arg, "west" | "north" | "east" | "south") {
            return Err(format!(
                "You can’t sneak through an exit. Check exits, then type {arg} to move."
            ));
        }
        if arg.is_empty()
            && !matches!(line, "map" | "loot" | "i" | "return" | "drink")
            && e.objects.iter().any(|o| matches_target(o, line))
        {
            let o = &e.objects[target(e, &self.scene, line, Verb::Examine)?];
            self.prompt.feedback = Some(observation(o));
            return Ok(None);
        }
        if verb == "use" && environmental {
            let o = &e.objects[target(e, &self.scene, arg, Verb::Examine)?];
            self.prompt.feedback = Some(observation(o));
            return Ok(None);
        }
        if verb == "pay"
            && let Some(reason) = mentioned_target(e, &self.scene, noun)
        {
            return Err(reason);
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
                let mut text=self.scene.description.clone();
                for o in &e.objects{text.push(' ');text.push_str(&o.state)}
                let exits=choices.iter().filter(|c|matches!(c.action,Move::North|Move::East|Move::South|Move::West)).map(|c|format!("{:?}",c.action)).collect::<Vec<_>>();
                if !exits.is_empty(){text.push_str(&format!(" Exits · {}.",exits.join(", ")))}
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
                Some(concat!("N S E W · look · exits · wait · attack <name> · map · objective · actions <target> · people · journal · company · i · score · / chat · help <verb>. ",
                  "Examine, search, investigate, read, open, close, pull, move, turn, repair, brace, sound, sneak, pray, ",
                  "disarm, pick, unlock, use, talk, help, persuade, threaten, secure, calm, free, present, force, loot, take, drink, return.").into())
            }
            _ if verb == "help" && !environmental || verb == "?" => Some(help(canonical(arg)).into()),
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
            "wait" => Some(Move::Wait),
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
            "return" | "extract" | "withdraw" => Some(Move::Extract),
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
            if let Some((_, _, link)) = e
                .links
                .iter()
                .find(|&&(a, b, _)| (a == [0, 0] && b == delta) || (a == delta && b == [0, 0]))
            {
                match link {
                    protocol::play::Link::Closed => return Err(format!("{m:?} is closed.")),
                    protocol::play::Link::Locked => return Err(format!("{m:?} is locked.")),
                    protocol::play::Link::Open | protocol::play::Link::Secret => {}
                }
            }
            let c = choices
                .iter()
                .find(|c| c.action == m)
                .ok_or_else(|| match m {
                    Move::Extract if e.markers.contains(&([0, 0], 'E')) => {
                        "Explore beyond the entrance before returning."
                    }
                    Move::Extract => "Go back to the entrance (E) to return with your finds.",
                    Move::Parley if e.explore => "There is no accord to offer here.",
                    Move::Parley if !e.withdrawal => "Objective complete. Type return to go home.",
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
        let mut document_slot = None;
        let mut key = None;
        let v = match verb {
            "talk" | "ask" => {
                arg = arg.strip_prefix("to ").unwrap_or(arg);
                if arg.contains(" about ") {
                    return Err("Ask a person directly. Topics are unavailable.".into());
                }
                Verb::Talk
            }
            "help" | "aid" => Verb::Help,
            "persuade" | "negotiate" => Verb::Persuade,
            "threaten" => Verb::Threaten,
            "secure" => Verb::Secure,
            "calm" | "soothe" => Verb::Calm,
            "free" | "release" | "rescue" => Verb::Free,
            "present" | "show" => {
                if let Some((document, person)) = arg.split_once(" to ") {
                    let slot = target(e, &self.scene, noun_phrase(document), Verb::Read)?;
                    let item = &e.objects[slot];
                    if !item.read
                        && (item.actions.contains(&Verb::Read)
                            || item.unavailable.iter().any(|(v, _)| *v == Verb::Read))
                    {
                        return Err("You haven’t read that yet.".into());
                    }
                    if !item.read {
                        return Err("That isn’t a document.".into());
                    }
                    document_slot = Some(slot);
                    arg = person;
                }
                Verb::Present
            }
            "look" | "l" | "examine" | "x" | "inspect" => Verb::Examine,
            "investigate" => Verb::Investigate,
            "sound" => Verb::Sound,
            "turn" => Verb::Vent,
            "sneak" => Verb::Sneak,
            "repair" | "reinforce" | "brace" => Verb::Brace,
            "search" => Verb::Search,
            "read" => Verb::Read,
            "open" => Verb::Open,
            "close" => Verb::Close,
            "pick" => Verb::Pick,
            "force" | "break" => Verb::Force,
            "disarm" => Verb::Disarm,
            "move" | "clear" => Verb::Move,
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
                    |word| format!("Did you mean {word}? Tab completes commands."),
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
        let i = target(e, &self.scene, noun_phrase(arg), v)?;
        let o = &e.objects[i];
        if let Some(id) = o.person {
            let index = self
                .scene
                .story
                .people
                .iter()
                .position(|p| p.0 == id)
                .ok_or("That person is no longer here.")?;
            if v == Verb::Talk && !(verb == "ask" && can_ask(choices, i)) {
                self.reading.person = index;
                return Ok(Some(Move::Talk(id)));
            }
            if v == Verb::Examine && !o.actions.contains(&v) {
                self.prompt.feedback = Some(self.scene.story.people[index].2.clone());
                return Ok(None);
            }
        }
        if document_slot.is_some_and(|n| o.document.map(usize::from) != Some(n)) {
            return Err("That document does not concern this person.".into());
        }
        let v = o
            .actions
            .iter()
            .copied()
            .find(|a| verb_name(*a) == verb_name(v))
            .unwrap_or(v);
        if v == Verb::Unlock {
            let name = o.key.as_ref().ok_or("That isn't locked.")?;
            if let Some(k) = key.map(noun_phrase)
                && k != "key"
                && !name.eq_ignore_ascii_case(k)
            {
                return Err(format!("That key doesn't fit. Requires the {name}."));
            }
            if !o.actions.contains(&v) {
                return Err(format!("Requires the {name}."));
            }
        }
        if !o.actions.contains(&v) {
            self.prompt.feedback = Some(
                if let Some((_, why)) = o
                    .unavailable
                    .iter()
                    .find(|(a, _)| verb_name(*a) == verb_name(v))
                {
                    format!("{} · {} · {why}", o.name, verb_name(v))
                } else if v == Verb::Examine
                    || matches!(v, Verb::Talk | Verb::Read) && o.detail.is_some()
                {
                    format!("{} {}", observation(o), approaches(e, choices, i))
                } else {
                    format!("Cannot {}. {}", verb_name(v), approaches(e, choices, i))
                },
            );
            return Ok(None);
        }
        if v == Verb::Force && e.risks.iter().any(|p| usize::from(p.slot) == i) {
            self.prompt.confirm = Some(Move::Interact(i as u8, v));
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
        "attack" => {
            "Attack <name> or attack <number> starts a fight with a group here. Type attack for a list."
        }
        "wait" => "Wait one turn. Nearby groups may move or attack. Looking around costs no time.",
        "abandon" => "Leave now. Lose field loot and unpaid rewards. Keep earned XP.",
        "return" | "extract" | "withdraw" => {
            "Return at the entrance to keep your finds. Completing a quest may let you return earlier."
        }
        "unlock" | "pick" | "use" => {
            "Unlock <target> with <key>, use <key> on <target>, or pick <lock>."
        }
        "actions" => "Actions <target> lists available approaches, risks and requirements.",
        "search" => "Search for hidden features with Perception. Each approach gets one attempt.",
        "investigate" => "Investigate <target> to study evidence or mechanisms. A check may fail.",
        "turn" => "Turn <object> to operate it.",
        "sound" => "Sound <object> to make a noise. Nearby creatures may come looking.",
        "repair" | "reinforce" | "brace" => "Repair or brace <object> to stabilize it.",
        "sneak" => "Sneak past <obstacle> to avoid disturbing it.",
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
            "Examine a visible object for clues. Repeat to review what you know."
        }
        "read" => "Read a journal or inscription to uncover what it hides.",
        "disarm" => "Disarm <target> attempts to make it safe. A failed trap check can trigger it.",
        "pull" | "push" => "Pull lever to operate a mechanism.",
        "move" => "Move <obstacle> to try to clear it.",
        "pray" => "Pray at <target> to attempt a religious rite.",
        "drink" => {
            "Drink the last packed tonic if useful. Use a matching treatment even at full HP."
        }
        "effects" | "conditions" => {
            "Inspect conditions with effects or effects <name>. Enter for treatment."
        }
        "inventory" | "i" | "eq" | "equipment" | "character" | "score" | "status" => {
            "Use i for equipment and supplies or score for your character sheet."
        }
        "talk" | "ask" => "Talk to <actor> for conversation. Ask <actor> for testimony.",
        "people" => "List people available for conversation in this room.",
        "journal" => "Review your undertakings and discoveries.",
        "company" => "Company opens field ranks and equipment for deployed companions.",
        "help" | "aid" => "Help <actor> when they are in distress.",
        "persuade" | "negotiate" => "Persuade <actor> to seek their cooperation.",
        "threaten" => "Threaten <actor> to demand compliance. This can alert guards.",
        "secure" => "Secure <danger> to make the site safer.",
        "free" => "Free <actor> to clear a restraint.",
        "calm" => "Calm <actor> to settle a frightened creature.",
        "present" => "Present <participant> to show a document you have read.",
        "force" => {
            "Force <target> risks traps or injury. Check the consequences before forcing a site."
        }
        _ => {
            "N S E W · look · examine <object> · search · map · take all · drink · i · score · effects · objective · return · / for chat. Tab completes commands."
        }
    }
}

fn is_sheet(line: &str) -> bool {
    matches!(
        line,
        "character" | "score" | "status" | "effects" | "conditions"
    ) || line.starts_with("effects ")
        || line.starts_with("conditions ")
}
