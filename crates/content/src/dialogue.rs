//! Dramaturge owns the syntax, symbols, graph and traversal. Bind only game
//! predicates and typed operations at the catalogue boundary.
use super::*;
use dramaturge::{
    self as d, Condition, DialogText, Outcome,
    syntax::{self, Cx, ParseError, Text},
};
use dramaturge_authoring::{GraphValidator, ValidationIssueKind, ValidationSeverity};
use engine::adventure::{dialogue::*, quest::StoryEffect};

struct Host;
impl syntax::Lower<String, Text, StoryEffect> for Host {
    type Host = StoryEffect;
    type Text = ();
    type Error = ParseError;
    fn condition(&mut self, cx: &mut Cx<'_>, source: &String) -> Result<Condition, ParseError> {
        condition(cx, source)
    }
    fn text(&mut self, cx: &mut Cx<'_>, text: &Text) -> Result<DialogText, ParseError> {
        syntax::Plain::text_with(cx, text, &mut condition)
    }
    fn effects(
        &mut self,
        _: &mut Cx<'_>,
        effects: &[StoryEffect],
    ) -> Result<Vec<Outcome<StoryEffect>>, ParseError> {
        Ok(effects.iter().cloned().map(Outcome::Host).collect())
    }
}
fn condition(cx: &mut Cx<'_>, source: &str) -> Result<Condition, ParseError> {
    fn bind(c: &mut Condition) -> bool {
        match c {
            Condition::All(v) | Condition::Any(v) => v.iter_mut().all(bind),
            Condition::Not(v) => bind(v),
            Condition::HasMemory { .. } => true,
            Condition::FactEquals {
                scope: d::FactScope::World,
                fact_id,
                value: d::FactValue::Bool(true),
            } => {
                *c = Condition::Custom {
                    key: fact_id.0.to_string(),
                    args: vec![],
                };
                true
            }
            _ => false,
        }
    }
    let mut c = syntax::condition::lower_str(source, cx)?;
    if !bind(&mut c) {
        return Err(ParseError {
            message: format!("unsupported condition {source}"),
            range: 0..source.len(),
        });
    }
    Ok(c)
}

fn mask_text(value: &mut serde_json::Value) {
    if let Some(parts) = value.as_array_mut() {
        for part in parts {
            if let Some(fields) = part.as_object_mut() {
                fields.remove("text");
                if let Some(v) = fields.get_mut("variants").and_then(|v| v.as_array_mut()) {
                    v.fill(serde_json::Value::Null);
                }
            } else {
                *part = serde_json::Value::Null;
            }
        }
    } else {
        *value = serde_json::Value::Null;
    }
}

/// Load one native YAML resource. Catalogue references are checked by load_play.
pub fn load_dialogue(source: &str) -> Result<Script, String> {
    let ast: syntax::Dialogue<String, Text, StoryEffect> =
        d::serialization::loader::from_yaml(source).map_err(|e| e.to_string())?;
    if !valid_key(&ast.with)
        || ast.id.is_some()
        || !(1..=16).contains(&ast.start.len())
        || !(1..=2048).contains(&ast.nodes.len())
    {
        return Err("expected a speaker, 1–16 entries and 1–2048 nodes".into());
    }
    let mut symbols = d::SymbolTable::new();
    let lowered = syntax::lower(&ast, &mut symbols, &mut Host).map_err(|e| e.to_string())?;
    if let Some(w) = lowered.warnings.first() {
        return Err(w.to_string());
    }
    let graph = lowered.graph;
    for issue in GraphValidator::new().validate_with_symbols(&graph, &symbols) {
        if issue.severity == ValidationSeverity::Error
            || matches!(
                issue.kind,
                ValidationIssueKind::Unreachable
                    | ValidationIssueKind::AlwaysFalse
                    | ValidationIssueKind::UnkeyedProgress
            )
        {
            return Err(issue.message);
        }
    }
    for (i, n) in graph.entries().enumerate() {
        if n.conditions.is_empty() != (i + 1 == ast.start.len()) {
            return Err("end start with one unconditional greeting".into());
        }
    }
    // Pin native mechanical fields by author key. The runtime graph has dense,
    // load-local ids and must never be used to compare releases.
    let mut pins = BTreeMap::new();
    let mut raw = serde_json::to_value(&ast).map_err(|e| e.to_string())?;
    for (key, node) in raw["nodes"].as_object_mut().ok_or("missing nodes")? {
        let obj = node.as_object_mut().ok_or("invalid node")?;
        // Keep disclosure gates on conditional passages, independent of prose.
        for line in obj
            .get_mut("lines")
            .and_then(|v| v.as_array_mut())
            .into_iter()
            .flatten()
        {
            mask_text(&mut line["say"]);
        }
        if let Some(text) = obj.get_mut("say") {
            mask_text(text)
        }
        obj.remove("notes");
        let mut options = vec![];
        if let Some(mut choices) = obj.remove("options") {
            for choice in choices.as_array_mut().ok_or("invalid options")? {
                let fields = choice.as_object_mut().ok_or("invalid option")?;
                for field in ["say", "notes"] {
                    fields.remove(field);
                }
                options.push(crate::catalogue::fingerprint(choice).ok_or("invalid option")?);
            }
        }
        pins.insert(
            key.clone(),
            (
                crate::catalogue::fingerprint(node).ok_or("invalid node")?,
                options,
            ),
        );
    }
    Ok(Script {
        id: ast.with,
        entries: ast.start,
        pins,
        graph,
        symbols,
    })
}
use engine::adventure::{Book, quest::Fact};

fn verify_condition(
    c: &Condition,
    s: &Script,
    fact: &impl Fn(&Fact) -> bool,
) -> Result<(), String> {
    match c {
        Condition::All(children) | Condition::Any(children) => {
            for child in children {
                verify_condition(child, s, fact)?
            }
        }
        Condition::Not(child) => verify_condition(child, s, fact)?,
        Condition::Custom { key, .. } => {
            if !requirement(key).as_ref().is_some_and(fact)
                && !attempt(key).is_some_and(|id| {
                    s.graph.nodes.iter().flat_map(|n| &n.options).any(|o| {
                        s.command(o) == Some(id)
                            && effects(o).any(|e| matches!(e, StoryEffect::Check { .. }))
                    })
                })
            {
                return Err(format!("unknown requirement {key}"));
            }
        }
        Condition::HasMemory { owner, query }
            if s.symbols.entity(&s.id) == Some(*owner)
                && s.graph
                    .nodes
                    .iter()
                    .flat_map(|n| &n.options)
                    .flat_map(|o| &o.outcomes)
                    .any(
                        |e| matches!(e,Outcome::AddMemory{memory,..} if Some(memory.id)==query.id),
                    ) => {}
        _ => return Err(format!("invalid condition {c:?}")),
    }
    Ok(())
}

fn requires(c: &Condition, key: &str) -> bool {
    match c {
        Condition::Custom { key: k, .. } => k == key,
        Condition::All(v) => v.iter().any(|c| requires(c, key)),
        _ => false,
    }
}

// Bound one visible exchange, including automatic continuations. Loops
// through a player choice are intentional and begin a fresh exchange.
fn validate_exchange(s: &Script, start: &d::DialogueNode<StoryEffect>) -> Result<(), &'static str> {
    let mut current = start;
    let (mut count, mut bytes) = (0, 0);
    for _ in 0..=12 {
        for (_, text) in current.all_lines() {
            match text {
                DialogText::Inline(v) if !v.is_empty() => {
                    count += 1;
                    bytes += v.len();
                }
                DialogText::Fragments(parts) => {
                    let mut longest = 0;
                    let mut pieces = 0;
                    for part in parts {
                        let size = part
                            .variants
                            .iter()
                            .filter_map(|v| match v {
                                DialogText::Inline(t) => Some(t.len()),
                                _ => None,
                            })
                            .max()
                            .unwrap_or(0);
                        if part.replaces {
                            longest = longest.max(size);
                            pieces = pieces.max(1);
                        } else {
                            longest += size;
                            pieces += 1;
                        }
                    }
                    count += pieces;
                    bytes += longest;
                }
                _ => {}
            }
        }
        if count > 12 || bytes > 8192 {
            return Err("exchange exceeds 12 parts or 8192 bytes");
        }
        let Some(d::DialogTarget::Node(id)) = current.next else {
            if count == 0
                && (current.options.is_empty() || s.graph.entries().any(|n| n.id == start.id))
            {
                return Err("empty exchange");
            }
            return Ok(());
        };
        current = s.graph.node(id).ok_or("missing next")?;
        if !current.conditions.is_empty() {
            return Err("gated automatic target");
        }
    }
    Err("automatic cycle or exchange too long")
}

pub(super) fn validate(
    b: &Book,
    p: &Person,
    s: &Script,
    ids: &mut BTreeSet<u32>,
    fact: &impl Fn(&Fact) -> bool,
    skill: &impl Fn(&String) -> bool,
    placed: bool,
) -> Result<(), String> {
    let verify = |c: &Condition| verify_condition(c, s, fact);
    for n in &s.graph.nodes {
        let key = s.symbols.node_key(n.id).ok_or("unknown node")?;
        if !valid_key(key)
            || !n.outcomes_on_enter.is_empty()
            || n.options.len() > 12
            || (!n.options.is_empty() && n.next.is_some())
            || matches!(n.next, Some(d::DialogTarget::Return))
        {
            return Err(format!("invalid node {key}"));
        }
        for c in &n.conditions {
            verify(c).map_err(|e| format!("{key}: {e}"))?
        }
        validate_exchange(s, n).map_err(|e| format!("{key}: {e}"))?;
        for (speaker, t) in n.all_lines() {
            let who = s.symbols.entity_key(speaker.0).ok_or("missing speaker")?;
            if !matches!(
                who,
                "action" | "narration" | "player_action" | d::SymbolTable::PLAYER_KEY
            ) && !b.npcs.iter().any(|p| p.dialogue == who)
            {
                return Err(format!("{key}: unknown speaker {who}"));
            }
            let prose =
                |t: &DialogText| matches!(t,DialogText::Inline(v) if engine::combat::prose(v,4096));
            match t {
                DialogText::Inline(v)
                    if v.is_empty() && (n.next.is_some() || !n.options.is_empty()) => {}
                DialogText::Fragments(parts) if (1..=17).contains(&parts.len()) => {
                    for part in parts {
                        if !matches!(part.mode, d::FragmentMode::Always)
                            && !part.key.as_deref().is_some_and(valid_key)
                            || !(1..=16).contains(&part.variants.len())
                            || !part.variants.iter().all(prose)
                        {
                            return Err(format!("{key}: invalid text variant"));
                        }
                        if let Some(c) = &part.condition {
                            verify(c).map_err(|e| format!("{key}: {e}"))?
                        }
                    }
                }
                _ if prose(t) => (),
                _ => return Err(format!("{key}: invalid text")),
            }
        }
        for o in &n.options {
            let id = s
                .command(o)
                .ok_or_else(|| format!("{key}: option needs stable command suffix"))?;
            let error = || format!("{key}: invalid response {id}");
            if id == 0
                || !ids.insert(id)
                || !s.symbols.option_key(o.id).is_some_and(valid_key)
                || !matches!(&o.text,DialogText::Inline(label) if engine::combat::prose(label,120)&&!label.contains('\n'))
                || effects(o)
                    .filter(|e| !matches!(e, StoryEffect::Check { .. }))
                    .count()
                    > 8
                || o.outcomes.len() > 12
                || matches!(o.target, d::DialogTarget::Return)
                || !o.tags.is_empty()
            {
                return Err(error());
            }
            if let d::DialogTarget::Node(dest) = o.target {
                let target = s.graph.node(dest).ok_or_else(error)?;
                if matches!(&target.text, DialogText::Inline(t) if t.is_empty())
                    && target.lines.is_empty()
                {
                    return Err(format!("{}: point go at a spoken exchange", error()));
                }
            }
            for c in &o.conditions {
                verify(c).map_err(|e| format!("{key}/{id}: {e}"))?
            }
            let gate = |k: &str| o.conditions.iter().any(|c| requires(c, k));
            let home = p.tavern && (!placed || gate("tavern"));
            let mut updates = BTreeSet::new();
            for (index, e) in o.outcomes.iter().enumerate() {
                use StoryEffect::*;
                let valid = match e {
                    Outcome::AddMemory { owner, memory } => {
                        s.symbols.entity_key(*owner) == Some(&s.id)
                            && s.symbols.memory_key(memory.id).is_some_and(valid_key)
                    }
                    Outcome::Host(op) => match op {
                        Service(_) => {
                            home && o.outcomes.len() == 1 && o.target == d::DialogTarget::End
                        }
                        Check { skill: k, dc, .. } => {
                            index == 0
                                && skill(k)
                                && (1..=30).contains(dc)
                                && matches!(o.target, d::DialogTarget::Node(_))
                        }
                        Accept(q) => fact(&Fact::Active(*q)) && updates.insert(*q),
                        Finish(q, v) => fact(&Fact::Outcome(*q, *v)) && updates.insert(*q),
                        Discover(d) => fact(&Fact::Discovered(*d)),
                        Decide(k) => valid_key(k),
                        Deliver(i) => {
                            home && b.adventures.iter().any(|a| {
                                a.rooms.iter().any(|r| r.unique == Some(*i))
                                    && gate(&format!("completed_{}", a.id))
                            })
                        }
                        Take(k) | Give(k) => {
                            home && b.good(k).is_ok() && !b.tonics.iter().any(|t| t.id == *k)
                        }
                        Gold(n) | Xp(n) => home && *n > 0,
                    },
                    _ => false,
                };
                if !valid {
                    return Err(format!("{}: {e:?}", error()));
                }
            }
        }
    }
    Ok(())
}
