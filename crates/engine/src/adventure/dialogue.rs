//! Dramaturge selects lines and options. Termyra resolves mechanical effects
//! on the same transactional candidate as all other gameplay commands.
use super::*;
use dramaturge::serialization::dto::{IntoModel, TextProgressDto};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub journal: Vec<Note>,
    pub id: u32,
    pub name: String,
    pub title: Option<String>,
    pub introduction: Option<String>,
    pub description: String,
    #[serde(default)]
    pub when: Requirements,
    /// The same person can also be present at an existing world entity.
    pub entity: Option<String>,
    #[serde(default)]
    pub tavern: bool,
    pub dialogue: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    #[serde(default)]
    pub when: Requirements,

    pub source: NoteSource,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteSource {
    Discovery(u32),
    Outcome(u32, u32),
    Text(String),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Knowledge {
    pub opening: bool,
    pub tutor: bool,
    pub finished: BTreeSet<u32>,
    pub met: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub enemies: BTreeMap<String, Vec<(tactics::Element, tactics::Affinity)>>,
    pub discoveries: BTreeSet<u32>,
    /// Fixed objects are unique within an authored adventure. Reading them
    /// again can satisfy local objectives, but cannot earn discovery XP twice.
    pub(super) credits: BTreeSet<(u32, String)>,
    pub decisions: BTreeSet<String>,
    pub quests: BTreeMap<u32, Option<u32>>,
    /// Durable gameplay receipts, independent of conversational recollections.
    pub(super) claims: BTreeSet<String>,
    pub(super) attempts: BTreeMap<String, bool>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    memories: BTreeMap<u32, BTreeSet<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    progress: BTreeMap<u32, TextProgressDto>,
    pub conversation: Option<(u32, String)>,
    checks: Stream,
}
impl Knowledge {
    pub(super) fn new(seed: u64) -> Self {
        Self {
            opening: false,
            tutor: false,
            finished: BTreeSet::new(),
            met: BTreeSet::new(),
            enemies: BTreeMap::new(),
            discoveries: BTreeSet::new(),
            credits: BTreeSet::new(),
            decisions: BTreeSet::new(),
            quests: BTreeMap::new(),
            claims: BTreeSet::new(),
            memories: BTreeMap::new(),
            progress: BTreeMap::new(),
            attempts: BTreeMap::new(),
            conversation: None,
            checks: Stream::new(seed ^ 0x7734_7410_b73d_988a),
        }
    }
}
impl Game {
    pub fn present(&self, b: &Book, p: &Person) -> bool {
        self.hero.hp > 0
            && p.when.allows(self)
            && match &self.context {
                Context::Home => p.tavern,
                Context::Dungeon(r) if r.encounter.is_none() => {
                    r.spec.adventure(b).is_some_and(|a| {
                        r.rooms.get(r.position).is_some_and(|room| {
                            a.rooms
                                .iter()
                                .any(|c| c.id == room.archetype && c.people.contains(&p.id))
                        })
                    }) || p.entity.as_ref().is_some_and(|id| {
                        r.rooms.get(r.position).is_some_and(|room| {
                            room.objects
                                .iter()
                                .any(|o| o.id == *id && o.state.is_some())
                        })
                    })
                }
                _ => false,
            }
    }
}

use dramaturge::{
    self as drama, DialogCursor, DialogText, DialogWorldState, DialogueOption, DialogueRuntime,
    Outcome,
};
use tactics::Utterance;

/// Only mechanical operations and symbolic keys enter the realm catalogue.
/// Dense ids belong to this particular load of the script.
#[derive(Debug, Serialize)]
pub struct Script {
    pub id: String,
    pub operations: BTreeMap<String, (Option<String>, Vec<StoryEffect>)>,
    #[serde(skip)]
    pub graph: drama::DialogueGraph<StoryEffect>,
    #[serde(skip)]
    pub symbols: drama::SymbolTable,
}
type Choice = DialogueOption<StoryEffect>;
impl Script {
    pub(super) fn receipt(&self, option: &str) -> String {
        format!("{}.{}", self.id, option)
    }
    // Native progress is keyed by our symbolic line owner and the fragment
    // key. Reject stale references before restoring a character.
    fn valid_progress(&self, saved: &TextProgressDto) -> bool {
        let fragments = |owner: &str| {
            let (key, index) = owner.rsplit_once('.')?;
            let node = self.graph.node(self.symbols.node(key)?)?;
            let (_, DialogText::Fragments(parts)) = node.all_lines().nth(index.parse().ok()?)?
            else {
                return None;
            };
            Some(parts)
        };
        let mut owners = BTreeSet::new();
        let mut keys = BTreeSet::new();
        saved.named.is_empty()
            && !saved.owners.is_empty()
            && saved.owners.iter().all(|o| {
                o.resolutions > 0
                    && owners.insert(o.owner.as_str())
                    && fragments(&o.owner).is_some()
            })
            && saved.fragments.iter().all(|f| {
                let Some((owner, key)) = f.key.split_once('/') else {
                    return false;
                };
                owners.contains(owner)
                    && keys.insert(&f.key)
                    && fragments(owner).is_some_and(|parts| {
                        parts.iter().enumerate().any(|(i, part)| {
                            part.key
                                .as_deref()
                                .map_or_else(|| key == i.to_string(), |k| k == key)
                                && f.pick
                                    .is_none_or(|idx| (idx as usize) < part.variants.len())
                        })
                    })
            })
    }
    fn recall(&self, k: &Knowledge, id: u32) -> Option<DialogWorldState> {
        let mut state = DialogWorldState::new();
        for key in k.memories.get(&id).into_iter().flatten() {
            state.add_memory(
                self.symbols.entity(&self.id)?,
                drama::Memory::new(self.symbols.memory(key)?)
                    .with_subject(self.symbols.entity(drama::SymbolTable::PLAYER_KEY)?),
            );
        }
        Some(state)
    }
}
impl Book {
    pub fn script(&self, p: &Person) -> Option<&Script> {
        self.dialogue.iter().find(|s| s.id == p.dialogue)
    }
    pub fn options(&self) -> impl Iterator<Item = (&Script, &Choice)> {
        self.dialogue.iter().flat_map(|s| {
            s.graph
                .nodes
                .iter()
                .flat_map(|n| &n.options)
                .map(move |o| (s, o))
        })
    }

    fn claimed_option(&self, receipt: &str) -> Option<&Choice> {
        let (owner, key) = receipt.split_once('.')?;
        let s = self.dialogue.iter().find(|s| s.id == owner)?;
        s.graph
            .nodes
            .iter()
            .flat_map(|n| &n.options)
            .find(|o| s.symbols.option_key(o.id) == Some(key))
    }
}
pub fn effects(o: &Choice) -> impl Iterator<Item = &StoryEffect> {
    o.outcomes.iter().filter_map(|e| {
        if let Outcome::Host(h) = e {
            Some(h)
        } else {
            None
        }
    })
}
fn check(o: &Choice) -> Option<(&str, i16, bool)> {
    effects(o).find_map(|e| {
        if let StoryEffect::Check { skill, dc, assist } = e {
            Some((skill.as_str(), *dc, *assist))
        } else {
            None
        }
    })
}
fn grants(o: &Choice) -> bool {
    effects(o).any(|e| !matches!(e, StoryEffect::Check { .. } | StoryEffect::Service(_)))
}

/// A gameplay leaf of a native condition. Boolean composition stays in Dramaturge.
pub fn requirement(key: &str) -> Option<quest::Fact> {
    use quest::Fact::*;
    if key == "tavern" {
        return Some(Tavern(true));
    }
    let (k, v) = key.split_once('_')?;
    let id = || v.parse().ok();
    Some(match k {
        "adventure" => Adventure(id()?),
        "visited" => Visited(v.into()),
        "cleared" => Cleared(v.into()),
        "examined" => Examined(v.into()),
        "read" => Read(v.into()),
        "disabled" => Disabled(v.into()),
        "moved" => Moved(v.into()),
        "possession" => Possession(id()?),
        "completed" => Completed(id()?),
        "met" => Met(id()?),
        "discovered" => Discovered(id()?),
        "undiscovered" => Undiscovered(id()?),
        "decided" => Decided(v.into()),
        "active" => Active(id()?),
        "resolved" => Resolved(id()?),
        "outcome" => {
            let (q, n) = v.split_once('_')?;
            Outcome(q.parse().ok()?, n.parse().ok()?)
        }
        "class" => Class(v.into()),
        "race" => Race(v.into()),
        "background" => Background(v.into()),
        "trait" => Trait(v.into()),
        "path" => Path(v.into()),
        "level" => Level(v.parse().ok()?),
        "trained" => Trained(v.into()),
        "item" => Item(v.into()),
        "companion" => CompanionClass(v.into()),
        "member" => MemberClass(v.into()),
        _ => return None,
    })
}
pub fn attempt(key: &str) -> Option<&str> {
    key.strip_prefix("passed_")
}

struct Rules<'a>(&'a Game, &'a Script);
impl drama::CustomHandler<DialogWorldState> for Rules<'_> {
    fn condition(&self, key: &str, _: &[drama::FactValue], _: &DialogWorldState) -> bool {
        if let Some(node) = key.strip_prefix("leaving_") {
            return self
                .0
                .story
                .conversation
                .as_ref()
                .is_some_and(|(_, current)| current == node);
        }
        if let Some(id) = attempt(key) {
            return self.0.story.attempts.get(&self.1.receipt(id)) == Some(&true);
        }
        requirement(key).is_some_and(|f| f.holds(self.0))
    }
}
/// The host hook cannot return an error. Stage the ordered operations and
/// resolve them on Game's transactional candidate before committing memory.
#[derive(Default)]
struct Pending(Vec<StoryEffect>);
impl drama::CustomHandler<DialogWorldState> for Pending {}
impl drama::HostHandler<StoryEffect, DialogWorldState> for Pending {
    fn host_outcome(&mut self, h: &StoryEffect, _: &mut DialogWorldState) {
        self.0.push(h.clone())
    }
}

pub struct Exchange<'a> {
    pub person: &'a Person,
    pub lines: Vec<Utterance>,
    pub choices: Vec<(String, String, Option<String>)>,
}
impl Game {
    fn runtime<'a>(
        &'a self,
        s: &'a Script,
    ) -> drama::DefaultRuntime<
        drama::DefaultConditionEvaluator<Rules<'a>>,
        drama::DefaultOutcomeApplier<Pending>,
    > {
        drama::DefaultRuntime::with_parts(
            drama::DefaultConditionEvaluator::with_custom(Rules(self, s)),
            drama::DefaultOutcomeApplier::with_custom(Pending::default()),
        )
    }
    // The save points to the first line of the exchange. Automatic steps
    // are pure, so a restored screen can resolve them without repeating effects.
    fn exchange<'a>(
        &self,
        b: &'a Book,
    ) -> Option<(&'a Person, &'a Script, drama::Advance, DialogWorldState)> {
        let (id, key) = self.story.conversation.as_ref()?;
        let p = b.npcs.iter().find(|p| p.id == *id)?;
        let s = b.script(p)?;
        let mut state = s.recall(&self.story, *id)?;
        let mut cursor = DialogCursor::new(s.symbols.node(key)?);
        let a = self.runtime(s).advance(&s.graph, &mut cursor, &mut state);
        matches!(a.stop, drama::AdvanceStop::Choice | drama::AdvanceStop::End)
            .then_some((p, s, a, state))
    }
    /// Campaign business available in this person's opening exchange.
    /// Inspect only the entry choices, without visiting, drawing prose or
    /// following a reply into undisclosed branches.
    pub fn campaign_business(&self, b: &Book, p: &Person) -> Vec<u32> {
        if self.context != Context::Home || !self.present(b, p) {
            return Vec::new();
        }
        let Some(s) = b.script(p) else {
            return Vec::new();
        };
        let Some(mut state) = s.recall(&self.story, p.id) else {
            return Vec::new();
        };
        let mut runtime = self.runtime(s);
        let Some(first) = runtime.select_entry(&s.graph, &state) else {
            return Vec::new();
        };
        let a = runtime.advance(&s.graph, &mut DialogCursor::new(first), &mut state);
        let Some(node) = a.entered.last().and_then(|id| s.graph.node(*id)) else {
            return Vec::new();
        };
        let mut quests = Vec::new();
        for option in runtime.available_options(node, &state) {
            let Some(id) = effects(option).find_map(|effect| match effect {
                StoryEffect::Accept(q) | StoryEffect::Finish(q, _) if b.chapter(*q).is_some() => {
                    Some(*q)
                }
                _ => None,
            }) else {
                continue;
            };
            if !quests.contains(&id)
                && let Some(key) = s.symbols.option_key(option.id)
                && self.eligible(b, &s.receipt(key), option)
            {
                quests.push(id);
            }
        }
        quests
    }

    pub fn conversation<'a>(&self, b: &'a Book) -> Option<Exchange<'a>> {
        let (p, s, a, state) = self.exchange(b)?;
        let runtime = self.runtime(s);
        let lines = self.lines(b, p, s, &a, &state)?.0;
        if !Utterance::valid(&lines) {
            return None;
        }
        let mut choices = vec![];
        if self.present(b, p) {
            let node = s.graph.node(*a.entered.last()?)?;
            for o in runtime.available_options(node, &state) {
                let id = s.symbols.option_key(o.id)?;
                if !self.eligible(b, &s.receipt(id), o) {
                    continue;
                }
                let DialogText::Inline(label) = &o.text else {
                    return None;
                };
                choices.push((
                    id.to_owned(),
                    label.clone(),
                    check(o).map(|v| v.0.to_owned()),
                ));
            }
        }
        Some(Exchange {
            person: p,
            lines,
            choices,
        })
    }
    // Resolve a preview. Progress is committed only on an accepted choice
    // or departure, never on redraw, reconnect or a rejected command.
    fn lines(
        &self,
        b: &Book,
        p: &Person,
        s: &Script,
        a: &drama::Advance,
        state: &DialogWorldState,
    ) -> Option<(Vec<Utterance>, drama::TextProgress)> {
        let runtime = self.runtime(s);
        let mut progress = self
            .story
            .progress
            .get(&p.id)
            .cloned()
            .unwrap_or_default()
            .into_model();
        let mut lines = vec![];
        for id in &a.entered {
            let n = s.graph.node(*id)?;
            for (index, (speaker, text)) in n.all_lines().enumerate() {
                let role = s.symbols.entity_key(speaker.0)?;
                let owner = format!("{}.{index}", s.symbols.node_key(*id)?);
                let track = matches!(text,DialogText::Fragments(v) if v.iter().any(|f|!matches!(f.mode,drama::FragmentMode::Always)));
                let mut transient = drama::TextProgress::new();
                let record = if track { &mut progress } else { &mut transient };
                let mut cosmetic = drama::SplitMix64::new(u64::from(record.resolutions(&owner)));
                for piece in drama::resolve_text(
                    text,
                    &owner,
                    state,
                    &runtime.evaluator,
                    record,
                    &mut cosmetic,
                ) {
                    let t = piece.text.as_str()?;
                    if t.is_empty() {
                        continue;
                    }
                    lines.push(match role {
                        "action" => Utterance::Action(t.into()),
                        "narration" => Utterance::Narration(t.into()),
                        "player_action" => Utterance::PlayerAction(t.into()),
                        drama::SymbolTable::PLAYER_KEY => Utterance::PlayerSpeech(t.into()),
                        who if who == s.id => Utterance::Speech(t.into()),
                        who => Utterance::Guest {
                            speaker: b.npcs.iter().find(|p| p.dialogue == who)?.name.clone(),
                            text: t.into(),
                        },
                    });
                }
            }
        }
        Some((lines, progress))
    }
    fn record_reading<'a>(
        &mut self,
        b: &'a Book,
    ) -> Result<(&'a Person, &'a Script, DialogWorldState), Error> {
        let (p, s, a, state) = self.exchange(b).ok_or(Error::InvalidDefinition)?;
        let (_, progress) = self
            .lines(b, p, s, &a, &state)
            .ok_or(Error::InvalidDefinition)?;
        if progress.owners().next().is_some() {
            self.story
                .progress
                .insert(p.id, TextProgressDto::from(&progress));
        }
        Ok((p, s, state))
    }
    fn eligible(&self, b: &Book, id: &str, o: &Choice) -> bool {
        if self.story.claims.contains(id) {
            return false;
        }
        use StoryEffect::*;
        let mut exchange = false;
        for e in effects(o) {
            match e {
                Service(service) => {
                    return *service == tactics::Service::Retrain && self.context == Context::Home
                        || self.services().contains(service);
                }
                Accept(id) => {
                    if self.story.quests.contains_key(id)
                        || !b.quests.iter().any(|q| q.id == *id && q.when.allows(self))
                        || b.chapter(*id).is_some_and(|(c, _)| !c.when.allows(self))
                    {
                        return false;
                    }
                }
                Finish(id, _) if self.story.quests.get(id) != Some(&None) => return false,
                Take(_) | Deliver(_) | Give(_) | Gold(_) | Xp(_) => exchange = true,
                Finish(..) | Discover(_) | Decide(_) | Check { .. } => (),
            }
        }
        !exchange
            || self.context == Context::Home && self.clone().apply_effects(b, effects(o)).is_ok()
    }
    fn dialogue_check(
        &mut self,
        b: &Book,
        id: &str,
        o: &Choice,
    ) -> Result<(bool, Option<Roll>), Error> {
        let Some((skill, dc, assist)) = check(o) else {
            return Ok((true, None));
        };
        if let Some(previous) = self.story.attempts.get(id) {
            return Ok((*previous, None));
        }
        let index = *b
            .guide
            .attributes
            .get(skill)
            .ok_or(Error::InvalidDefinition)?;
        let score = |h: &Hero| {
            h.origin.check(
                h,
                skill,
                h.attributes[index],
                match &self.context {
                    Context::Dungeon(r) => r.trail.len(),
                    _ => 0,
                },
            )
        };
        let mut bonus = score(&self.hero);
        if assist && let Some(t) = &self.company {
            for m in t.active().filter(|m| m.hero.hp > 0) {
                bonus = bonus.max(score(&m.hero));
            }
        }
        let roll = Edge::default().check(&mut self.story.checks, bonus, dc);
        let success = roll.kept + roll.bonus >= roll.target;
        self.story.attempts.insert(id.to_owned(), success);

        Ok((success, Some(roll)))
    }
    pub(super) fn speak(&mut self, b: &Book, cmd: Command) -> Result<Event, Error> {
        let mut result = None;
        match cmd {
            Command::Talk(id) if self.story.conversation.is_none() => {
                let p = b
                    .npcs
                    .iter()
                    .find(|p| p.id == id && self.present(b, p))
                    .ok_or(Error::Unavailable)?;
                let s = b.script(p).ok_or(Error::InvalidDefinition)?;
                let mut state = s.recall(&self.story, id).ok_or(Error::InvalidDefinition)?;
                let first = self
                    .runtime(s)
                    .select_entry(&s.graph, &state)
                    .ok_or(Error::InvalidDefinition)?;
                // Entry predicates see the previous visit. Resume at the first
                // spoken node, after any silent entry guard, once met is true.
                let a =
                    self.runtime(s)
                        .advance(&s.graph, &mut DialogCursor::new(first), &mut state);
                let first = a
                    .entered
                    .into_iter()
                    .find(|id| {
                        s.graph.node(*id).is_some_and(|n| {
                            !matches!(&n.text,DialogText::Inline(v) if v.is_empty())
                                || !n.lines.is_empty()
                        })
                    })
                    .ok_or(Error::InvalidDefinition)?;
                self.story.conversation = Some((
                    id,
                    s.symbols
                        .node_key(first)
                        .ok_or(Error::InvalidDefinition)?
                        .to_owned(),
                ));
                self.story.met.insert(id);
            }
            Command::Leave if self.story.conversation.is_some() => {
                let (person, script, state) = self.record_reading(b)?;
                // Only an entry selected specifically by the outgoing cursor
                // can keep a committed scene in progress. Never choose a reply.
                let entry = self.runtime(script).select_entry(&script.graph, &state);
                self.story.conversation = None;
                if entry != self.runtime(script).select_entry(&script.graph, &state) {
                    let node = entry
                        .and_then(|id| script.graph.node(id))
                        .ok_or(Error::InvalidDefinition)?;
                    let Some(drama::DialogTarget::Node(next)) = node.next else {
                        return Err(Error::InvalidDefinition);
                    };
                    let key = script
                        .symbols
                        .node_key(next)
                        .ok_or(Error::InvalidDefinition)?;
                    self.story.conversation = Some((person.id, key.into()));
                }
            }
            Command::Reply(id) => {
                let (p, s, a, mut state) = self.exchange(b).ok_or(Error::Unavailable)?;
                if !self.present(b, p) {
                    return Err(Error::Unavailable);
                }
                let mut cursor =
                    DialogCursor::new(*a.entered.last().ok_or(Error::InvalidDefinition)?);
                let node = s
                    .graph
                    .node(cursor.current)
                    .ok_or(Error::InvalidDefinition)?;
                let mut runtime = self.runtime(s);
                let receipt = s.receipt(&id);
                let o = runtime
                    .available_options(node, &state)
                    .find(|o| {
                        s.symbols.option_key(o.id) == Some(&id) && self.eligible(b, &receipt, o)
                    })
                    .cloned()
                    .ok_or(Error::Unavailable)?;
                let target = runtime.choose_option(&o, &mut state);
                let pending = runtime.applier.custom.0;
                self.record_reading(b)?;
                if let [StoryEffect::Service(service)] = pending.as_slice() {
                    self.story.conversation = None;
                    self.story.tutor = *service == tactics::Service::Retrain;
                    return Ok(Event::Open(*service));
                }
                let success;
                (success, result) = self.dialogue_check(b, &receipt, &o)?;
                if grants(&o) {
                    self.story.claims.insert(receipt);
                }
                if success {
                    self.apply_effects(b, pending.iter())?;
                }
                for (_, m) in state.memories() {
                    self.story.memories.entry(p.id).or_default().insert(
                        s.symbols
                            .memory_key(m.id)
                            .ok_or(Error::InvalidDefinition)?
                            .to_owned(),
                    );
                }
                self.story.conversation = match cursor.follow(&target) {
                    Some(node) => Some((
                        p.id,
                        s.symbols
                            .node_key(node)
                            .ok_or(Error::InvalidDefinition)?
                            .to_owned(),
                    )),
                    None => None,
                };
            }
            _ => return Err(Error::Unavailable),
        }
        if self.story.conversation.is_some() && self.conversation(b).is_none() {
            return Err(Error::InvalidDefinition);
        }
        Ok(Event::Dialogue(result))
    }
    fn apply_effects<'a>(
        &mut self,
        b: &Book,
        ops: impl Iterator<Item = &'a StoryEffect>,
    ) -> Result<(), Error> {
        let mut inventory = false;
        for e in ops {
            inventory |= matches!(
                e,
                StoryEffect::Take(_) | StoryEffect::Deliver(_) | StoryEffect::Give(_)
            );
            self.story_effect(b, e)?;
        }
        if inventory {
            self.inventory.apply(b, &mut self.hero)?;
        }
        Ok(())
    }
    fn story_effect(&mut self, b: &Book, e: &StoryEffect) -> Result<(), Error> {
        match e {
            StoryEffect::Check { .. } => (),
            StoryEffect::Service(_) => return Err(Error::InvalidDefinition),
            StoryEffect::Discover(id) => {
                if self.story.discoveries.insert(*id)
                    && let Context::Dungeon(run) = &mut self.context
                {
                    run.findings.push(b.discovery_text(*id)?);
                }
            }
            StoryEffect::Decide(id) => {
                self.story.decisions.insert(id.clone());
            }
            StoryEffect::Accept(id) => {
                self.story.quests.insert(*id, None);
            }
            StoryEffect::Finish(id, n) => {
                self.story.finish(*id, *n)?;
                if let Context::Dungeon(run) = &mut self.context {
                    let ending = b
                        .quests
                        .iter()
                        .find(|q| q.id == *id)
                        .and_then(|q| q.outcomes.iter().find(|o| o.id == *n))
                        .ok_or(Error::InvalidDefinition)?;
                    run.findings.push(ending.text.clone());
                }
            }
            StoryEffect::Xp(n) => {
                self.xp = self.xp.checked_add(u64::from(*n)).ok_or(Error::Limit)?
            }
            StoryEffect::Gold(n) => {
                self.gold = self.gold.checked_add(u64::from(*n)).ok_or(Error::Limit)?
            }
            StoryEffect::Take(_) | StoryEffect::Deliver(_) => {
                let key = match e {
                    StoryEffect::Take(item) => self
                        .inventory
                        .exchange_key(|s| s.unique.is_none() && &s.item == item),
                    StoryEffect::Deliver(id) => {
                        self.inventory.exchange_key(|s| s.unique == Some(*id))
                    }
                    _ => None,
                }
                .ok_or(Error::Unavailable)?;
                self.inventory.remove_for_exchange(key, 1)?;
            }
            StoryEffect::Give(id) => {
                self.inventory.insert(
                    b,
                    Stack {
                        unique: None,
                        item: id.clone(),
                        count: 1,
                        roll: None,
                        key: 0,
                        worn: None,
                        room: None,
                        found: false,
                    },
                )?;
                if self.load(b)? > self.capacity() {
                    return Err(Error::Limit);
                }
            }
        }
        Ok(())
    }
}

impl Game {
    /// On re-entry, retire obsolete presentation references only. Never
    /// reinterpret a choice, select a new greeting or spend a check here.
    pub fn refresh_dialogue(&mut self, b: &Book) {
        let script = |id: &u32| {
            b.npcs
                .iter()
                .find(|p| p.id == *id)
                .and_then(|p| b.script(p))
        };
        let k = &mut self.story;
        k.progress
            .retain(|id, saved| script(id).is_none_or(|s| s.valid_progress(saved)));
        for (id, keys) in &mut k.memories {
            if let Some(s) = script(id) {
                keys.retain(|key| s.symbols.memory(key).is_some());
            }
        }
        if let Some((id, _)) = &k.conversation
            && k.met.contains(id)
            && script(id).is_some()
            && self.conversation(b).is_none()
        {
            self.story.conversation = None;
        }
    }

    pub(super) fn valid_story(&self, b: &Book) -> bool {
        let k = &self.story;
        let mut unique = BTreeSet::new();
        if !self.owned_stacks().all(|stack| {
            stack.unique.is_none_or(|id| {
                stack.count == 1
                    && unique.insert(id)
                    && b.adventures
                        .iter()
                        .flat_map(|a| &a.rooms)
                        .any(|r| r.unique == Some(id) && r.item.as_ref() == Some(&stack.item))
            })
        }) {
            return false;
        }
        k.finished
            .iter()
            .all(|id| b.adventures.iter().any(|a| a.id == *id))
            && k.credits.iter().all(|(adventure, object)| {
                b.adventures.iter().any(|a| {
                    a.id == *adventure
                        && a.rooms.iter().any(|room| {
                            room.entities.contains(object)
                                || room.objects.iter().any(|o| o.feature == *object)
                        })
                })
            })
            && k.enemies.iter().all(|(id, facts)| {
                b.enemies.iter().any(|e| {
                    e.id == *id
                        && facts.iter().enumerate().all(|(i, &(el, a))| {
                            !facts[..i].contains(&(el, a))
                                && Some(el)
                                    == match a {
                                        tactics::Affinity::Weak => e.weak,
                                        tactics::Affinity::Resist => e.resist,
                                        tactics::Affinity::Immune => e.immune,
                                    }
                        })
                })
            })
            && k.met.iter().all(|id| b.npcs.iter().any(|p| p.id == *id))
            && k.decisions
                .iter()
                .all(|id| b.decision_keys().any(|key| key == id))
            && k.discoveries
                .iter()
                .all(|id| b.discoveries().any(|d| d.id == *id))
            && k.quests.iter().all(|(id, end)| {
                b.quests.iter().any(|q| {
                    q.id == *id && end.is_none_or(|n| q.outcomes.iter().any(|e| e.id == n))
                })
            })
            && k.attempts.keys().all(|id| {
                b.claimed_option(id)
                    .is_some_and(|o| check(o).is_some() && grants(o) == k.claims.contains(id))
            })
            && k.claims.iter().all(|id| {
                b.claimed_option(id).is_some_and(|o| {
                    grants(o) && (check(o).is_none() || k.attempts.contains_key(id))
                })
            })
            && k.progress.iter().all(|(id, progress)| {
                k.met.contains(id)
                    && b.npcs
                        .iter()
                        .find(|p| p.id == *id)
                        .and_then(|p| b.script(p))
                        .is_some_and(|s| s.valid_progress(progress))
            })
            && k.memories.keys().all(|id| {
                k.met.contains(id)
                    && b.npcs
                        .iter()
                        .find(|p| p.id == *id)
                        .and_then(|p| b.script(p))
                        .and_then(|s| s.recall(k, *id))
                        .is_some()
            })
            && k.conversation.as_ref().is_none_or(|(id, _)| {
                k.met.contains(id)
                    && self.conversation(b).is_some()
                    && (self.context == Context::Home || self.field_management())
            })
    }
}
