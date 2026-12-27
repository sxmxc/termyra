use super::*;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    pub feature: String,
    pub group: String,
    pub bonus: u16,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family<T = FeatureDefinition> {
    #[serde(default)]
    pub populations: Vec<Population>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parley: Option<Parley>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief: Option<Relief>,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub passage: String,
    #[serde(default)]
    pub lower_floor: bool,
    pub names: Vec<String>,
    pub entry: String,
    pub rooms: Vec<Location>,
    pub inhabitants: Vec<String>,
    pub exploration: Environment,
    pub objects: Vec<T>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureDefinition {
    #[serde(default)]
    pub noise: u8,
    #[serde(default)]
    pub reveal: bool,
    pub id: String,
    /// Access to contents, by opening a container or moving a cover.
    pub cache: Option<Verb>,
    /// A controller for a locked or hidden edge, linked when placed.
    pub passage: Option<Barrier>,
    /// Eligible to hold a matching key. Without a cache this is the loose key itself.
    #[serde(default)]
    pub key_source: bool,
    #[serde(default)]
    pub gold: bool,
    #[serde(default)]
    pub salvage: bool,
    pub name: String,
    pub aliases: Vec<String>,
    pub observation: String,
    pub detail: String,
    pub technique: Option<Technique>,
    pub inscription: Option<String>,
}
impl FeatureDefinition {
    /// Edge controllers and loose keys are placed only when needed.
    pub fn freestanding(&self) -> bool {
        self.passage.is_none() && !(self.key_source && self.cache.is_none())
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Environment {
    pub loops: u8,
    pub secret: u8,
    pub gate: u8,
    #[serde(default)]
    pub key: Key,
    #[serde(default)]
    pub cache_gold: [u8; 2],
    #[serde(default)]
    pub stock_inhabited: bool,
    pub traps: Vec<Hazard>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Consequence {
    Damage(u8),
    Condition(u8),
    Drain(u8),
    Exhaustion,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hazard {
    pub id: String,
    pub save: crate::Attribute,
    pub consequence: Consequence,
    pub name: String,
    pub notice: i16,
    pub disarm: i16,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Technique {
    pub verb: Verb,
    pub check: Attempt,
    pub neutralizes: Option<String>,
    #[serde(default)]
    pub healing: u8,
    pub treats: Option<u8>,
    /// Resource points spent on the attempt, including a failed check.
    #[serde(default)]
    pub cost: u8,
}
impl Technique {
    fn cures(&self, hero: &Hero) -> bool {
        self.treats
            .is_some_and(|id| hero.health.condition.is_some_and(|c| c.0 == id))
    }

    /// Read the acting character for both the preview and the accepted command.
    pub fn unavailable(&self, hero: &Hero) -> Option<&'static str> {
        if hero.points < self.cost {
            Some("Not enough resource points.")
        } else if (self.healing > 0 || self.treats.is_some())
            && !self.cures(hero)
            && (self.healing == 0 || hero.hp >= hero.max_hp)
        {
            Some("No treatment needed.")
        } else {
            None
        }
    }
}
impl Family {
    pub fn warnings(&self) -> String {
        if self.exploration.traps.is_empty() {
            return "No known hazards".into();
        }
        self.exploration
            .traps
            .iter()
            .map(|h| h.name.as_str())
            .collect::<Vec<_>>()
            .join(" / ")
    }
    fn hazard(&self, obj: &Object) -> Option<&Hazard> {
        self.exploration
            .traps
            .iter()
            .find(|h| Some(&h.id) == obj.hazard.as_ref())
    }
}
impl Offer {
    pub fn definition<'a>(&self, book: &'a Book) -> Option<&'a Family> {
        book.families.iter().find(|f| f.id == self.family)
    }
}

/// Expedition-local matching key supplied by the family.
pub type Key = String;
pub use tactics::Verb;
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passage_to: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    pub id: String,
    pub examined: bool,
    pub lock: Gate<Verb>,
    pub open: bool,

    pub key: Option<Key>,
    pub requires: Option<Key>,
    #[serde(default)]
    pub reward: u8,
    pub hazard: Option<String>,
    pub detected: bool,
    pub tried: Vec<Verb>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub participants: Option<(String, Option<String>)>,
    pub verb: Verb,
    pub text: String,
    /// Subsequent observations in order, including saves and consequences.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub followup: Vec<String>,
    /// Keep the failed roll when luck replaces it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rerolled: Option<Roll>,
    /// Preserve the secondary save separately from the interaction check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trap_save: Option<Roll>,
    pub check: Option<(String, i16, Roll)>,
    pub damage: u8,
    pub gold: u8,
    pub discovery: bool,
}
impl Outcome {
    pub(super) fn new(verb: Verb) -> Self {
        Outcome {
            rerolled: None,
            trap_save: None,
            followup: vec![],
            verb,
            text: String::new(),
            participants: None,
            check: None,
            damage: 0,
            gold: 0,
            discovery: false,
        }
    }
}
impl Object {
    pub fn locked(&self) -> bool {
        self.requires.is_some() && !self.lock.resolved()
    }
    pub fn collected(&self) -> bool {
        self.state.as_ref().map_or_else(
            || {
                self.tried
                    .iter()
                    .any(|v| matches!(v, Verb::Loot | Verb::Take))
            },
            |s| s.custody == Custody::Held(()),
        )
    }

    /// Match the current lock, including when several instances share one feature.
    pub fn detail(&self, def: &FeatureDefinition) -> String {
        if self.locked()
            && let Some(key) = &self.requires
        {
            format!("{} The {key} key fits.", def.detail)
        } else {
            def.detail.clone()
        }
    }

    /// Only loose keys and exposed, safe contents qualify for bulk collection.
    /// A Take action on an entity or authored decision is never sufficient.
    pub fn safe_loot(&self, def: &FeatureDefinition) -> Option<Verb> {
        if self.state.is_some() || self.hazard.is_some() || self.locked() || self.collected() {
            return None;
        }
        if self.open && def.cache.is_some() && (self.reward > 0 || self.key.is_some()) {
            Some(Verb::Loot)
        } else if def.key_source && def.cache.is_none() && self.key.is_some() {
            Some(Verb::Take)
        } else {
            None
        }
    }

    /// Intrinsic actions only. A technique may also require an eligible actor.
    pub fn available(&self, def: &FeatureDefinition, keys: &[Key]) -> Vec<Verb> {
        use Verb::*;
        let mut actions = vec![];
        if !self.examined && !self.open && !self.collected() {
            actions.push(Examine)
        }
        if def.inscription.is_some() {
            actions.push(Read)
        }
        if self.detected && self.hazard.is_some() {
            actions.push(Disarm)
        }
        if self.locked() {
            actions.extend([Pick, Force]);
            if self.requires.as_ref().is_some_and(|k| keys.contains(k)) {
                actions.push(Unlock)
            }
        } else {
            if def.cache == Some(Open) || def.passage == Some(Barrier::Locked) {
                actions.push(if self.open { Close } else { Open })
            }
            if !self.open && def.cache == Some(Move) {
                actions.push(Move)
            }
            if !self.open && def.passage == Some(Barrier::Hidden) {
                actions.push(Pull)
            }
            actions.extend(self.safe_loot(def));
        }
        // The presence of an undetected hazard must not change the menu.
        if !self.open
            && !self.detected
            && !self.collected()
            && (def.cache.is_some() || def.passage == Some(Barrier::Hidden))
        {
            actions.extend([Search, Investigate])
        }
        if let Some(t) = &def.technique
            && !self.open
            && !self.locked()
        {
            actions.push(t.verb)
        }
        actions.retain(|v| !self.tried.contains(v) || matches!(v, Open | Close));
        actions
    }

    pub fn contents(&self) -> Option<String> {
        if !self.open || self.collected() {
            return None;
        }
        match (self.reward, &self.key) {
            (0, None) => None,
            (0, Some(k)) => Some(format!("the {k} key")),
            (n, None) => Some(format!("{n} gold")),
            (n, Some(k)) => Some(format!("{n} gold and the {k} key")),
        }
    }
}
impl Room {
    pub(super) fn observe(&mut self, perception: i16, family: Option<&Family>) {
        let score = perception.saturating_add(10);
        for obj in &mut self.objects {
            obj.detected = obj.hazard.is_some()
                && score >= family.and_then(|f| f.hazard(obj)).map_or(12, |h| h.notice);
            self.clue |= obj.detected;
        }
    }
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parley {
    pub lead: String,
    pub place: String,
    pub accepts: Vec<(String, Verb)>,
    pub hint: String,
    pub ready: String,
    pub result: String,
}

impl Parley {
    pub fn action(&self, id: &str) -> Option<Verb> {
        self.accepts
            .iter()
            .find_map(|(feature, v)| (feature == id).then_some(*v))
    }
}
impl Expedition {
    pub fn helped(&self, f: &Family) -> bool {
        f.relief.as_ref().is_some_and(|side| {
            self.rooms
                .iter()
                .flat_map(|r| &r.objects)
                .any(|o| o.open && o.id == side.feature)
        })
    }
    pub fn relief_failed(&self, f: &Family) -> bool {
        let Some(side) = &f.relief else {
            return false;
        };
        self.rooms.iter().flat_map(|r| &r.objects).any(|o| {
            !o.open
                && f.objects.iter().any(|d| {
                    d.id == o.id
                        && d.id == side.feature
                        && d.technique
                            .as_ref()
                            .is_some_and(|t| o.tried.contains(&t.verb))
                })
        })
    }

    pub fn accord(&self) -> bool {
        self.groups
            .iter()
            .any(|g| g.resolution == GroupResolution::Peace)
    }
    pub fn has_support(&self, rule: &Parley) -> bool {
        rule.accepts.is_empty()
            || self.rooms.iter().flat_map(|r| &r.objects).any(|o| {
                rule.action(&o.id).is_some_and(|v| match v {
                    Verb::Read => o.tried.contains(&v),
                    Verb::Open => o.open,
                    _ => o.open && o.tried.contains(&v),
                })
            })
    }
    pub fn parley_hint(&self, book: &Book) -> Option<String> {
        let f = self.spec.definition(book)?;
        let rule = f.parley.as_ref()?;
        if !self
            .spec
            .generated()?
            .quest
            .as_ref()?
            .conditions()
            .any(|c| matches!(c,Condition::Peace(id) if id==&rule.lead))
            || self.quest_complete()
            || !self.focus_group(&rule.lead).is_some_and(Group::present)
        {
            return None;
        }
        if self.has_support(rule) {
            return Some(rule.ready.clone());
        }
        if self.relief_failed(f) {
            let remaining = f
                .objects
                .iter()
                .filter(|d| matches!(rule.action(&d.id), Some(Verb::Read | Verb::Open)))
                .map(|d| d.name.as_str())
                .collect::<Vec<_>>();
            if !remaining.is_empty() {
                return Some(format!(
                    "Other support for parley · {}",
                    remaining.join(" / ")
                ));
            }
        }
        Some(rule.hint.clone())
    }
    pub fn can_parley(&self, book: &Book) -> bool {
        self.encounter.is_none()
            && self.spec.generated().is_some()
            && self
                .spec
                .definition(book)
                .and_then(|f| f.parley.as_ref())
                .is_some_and(|rule| {
                    self.focus_group(&rule.lead).is_some_and(Group::present)
                        && self.has_support(rule)
                        && self
                            .rooms
                            .get(self.position)
                            .is_some_and(|r| r.objects.iter().any(|o| o.id == rule.place))
                })
    }
    pub(super) fn roll_check(
        &mut self,
        hero: &Hero,
        origin: &Background,
        help: &std::collections::BTreeMap<String, String>,
        (skill, index, dc): (&str, usize, i16),
        out: &mut Outcome,
    ) {
        let bonus = origin.check(hero, skill, hero.attributes[index], self.trail.len());
        let edge = Edge {
            advantage: help.contains_key(skill),
            disadvantage: false,
        };
        let mut roll = edge.check(&mut self.checks, bonus, dc);
        if origin.luck && !self.luck_used && roll.kept + bonus < dc {
            self.luck_used = true;
            out.rerolled = Some(roll);
            roll = edge.check(&mut self.checks, bonus, dc);
        }
        out.check = Some((
            skill.into(),
            hero.skills.get(skill).copied().unwrap_or_default(),
            roll,
        ));
    }
    pub(super) fn interact(
        &mut self,
        book: FieldRules<'_>,
        hero: &mut Hero,
        slot: u8,
        verb: Verb,
        help: &std::collections::BTreeMap<String, String>,
        origin: &Background,
    ) -> Result<Outcome, Error> {
        use Verb::*;

        let mut out = Outcome::new(verb);

        let slot = usize::from(slot);
        if !self
            .actions_in(book, slot)
            .is_some_and(|a| a.contains(&verb))
        {
            return Err(Error::Unavailable);
        }
        let obj = &self.rooms[self.position].objects[slot];
        if obj.state.is_some() {
            self.act_on_entity(book, hero, slot, help, origin, &mut out)?;
            return Ok(out);
        }
        let f = book.family.ok_or(Error::Unavailable)?;
        let def = f
            .objects
            .iter()
            .find(|o| o.id == obj.id)
            .ok_or(Error::InvalidDefinition)?;
        let technique = def.technique.as_ref().filter(|t| t.verb == verb);
        let trap = f.hazard(obj);
        let skill = match verb {
            _ if let Some(t) = technique => {
                if t.unavailable(hero).is_some() {
                    return Err(Error::Unavailable);
                }
                let check = &t.check;
                let index = *book
                    .guide
                    .attributes
                    .get(&check.skill)
                    .ok_or(Error::InvalidDefinition)?;
                hero.points -= t.cost;
                if t.cost > 0 {
                    let unit = if t.cost == 1 { "point" } else { "points" };
                    out.followup
                        .push(format!("Spent {} resource {unit}.", t.cost));
                }
                Some((check.skill.as_str(), index, check.dc))
            }
            Investigate | Search | Disarm | Pick | Force | Move => {
                let (id, index) = book
                    .guide
                    .field_skill(verb)
                    .ok_or(Error::InvalidDefinition)?;
                let dc = match verb {
                    Disarm => trap.ok_or(Error::InvalidDefinition)?.disarm,
                    Investigate if !obj.examined => 15,
                    Force | Move => 15,
                    _ => 10,
                };
                Some((id, index, dc))
            }
            _ => None,
        };
        if let Some(test) = skill {
            self.roll_check(hero, origin, help, test, &mut out)
        }
        let success = out
            .check
            .as_ref()
            .is_none_or(|(_, _, r)| r.kept + r.bonus >= r.target);
        let obj = &mut self.rooms[self.position].objects[slot];
        let mut neutralize = None;
        let mut reveal = None;
        out.text = if !success {
            technique.map_or_else(
                || {
                    match verb {
                        Pick => "The pick slips out of the lock.",
                        Disarm => "The catch slips.",
                        Force | Move => "It holds fast.",
                        Investigate | Search => "You find no further clues.",
                        _ => "Your attempt fails.",
                    }
                    .into()
                },
                |t| t.check.failure.clone(),
            )
        } else {
            match verb {
                Examine => {
                    obj.examined = true;
                    obj.detail(def)
                }
                Read => {
                    out.discovery = true;
                    def.inscription.clone().ok_or(Error::InvalidDefinition)?
                }
                _ if let Some(t) = technique => {
                    obj.open = true;
                    out.discovery = true;
                    neutralize = t.neutralizes.as_deref();
                    if def.cache == Some(Move) {
                        obj.hazard = None;
                        obj.detected = true
                    }
                    if t.cures(hero) {
                        hero.health.condition = None;
                    }
                    let healed = hero.heal(t.healing);
                    if healed > 0 {
                        out.followup.push(format!("Recovered {healed} HP."));
                    }
                    t.check.success.clone()
                }
                Take => {
                    let key = obj.key.take().ok_or(Error::InvalidDefinition)?;
                    self.keys.push(key.clone());
                    format!("You pocket the {key} key.")
                }
                Search | Investigate if obj.hazard.is_some() => {
                    obj.detected = true;
                    out.discovery = true;
                    "You trace a trigger.".into()
                }
                Search | Investigate if def.cache.is_some() => {
                    obj.detected = true;
                    "You find no trap.".into()
                }
                Pull | Search | Investigate if def.passage == Some(Barrier::Hidden) => {
                    obj.open = true;
                    reveal = Some(Barrier::Hidden);
                    out.discovery = true;
                    format!("{} A secret passage opens.", f.passage)
                }
                Move => {
                    obj.open = true;
                    out.discovery = true;
                    format!("You move the {}.", def.name.to_lowercase())
                }
                Disarm => {
                    obj.hazard = None;
                    "The trigger comes free.".into()
                }
                Unlock | Pick | Force => {
                    if !obj.lock.resolve(verb) {
                        return Err(Error::Unavailable);
                    }
                    if obj.passage_to.is_some() {
                        obj.open = true;
                        reveal = Some(Barrier::Locked)
                    }
                    format!("{} is unlocked.", def.name)
                }
                Open | Close if obj.passage_to.is_some() => {
                    obj.open = verb == Open;
                    reveal = Some(if obj.open {
                        Barrier::Closed
                    } else {
                        Barrier::Open
                    });
                    if obj.open {
                        "You open the way.".into()
                    } else {
                        "You shut the passage.".into()
                    }
                }
                Open | Close => {
                    obj.open = verb == Open;
                    let action = if obj.open { "open" } else { "close" };
                    format!("You {action} the {}.", def.name.to_lowercase())
                }
                Loot => {
                    let contents = obj.contents().ok_or(Error::Unavailable)?;

                    out.gold = obj.reward;
                    if let Some(key) = obj.key.take() {
                        self.keys.push(key);
                    }
                    format!("Packed {contents}.")
                }
                _ => return Err(Error::Unavailable),
            }
        };
        if !matches!(verb, Open | Close) {
            obj.tried.push(verb)
        }
        if success
            && (matches!(verb, Open | Move) || technique.is_some())
            && let Some(contents) = obj.contents()
        {
            out.text.push_str(&format!(" You find {contents}."));
        }
        if (matches!(verb, Open | Force | Move) || verb == Disarm && !success)
            && obj.hazard.take().is_some()
        {
            let h = trap.ok_or(Error::InvalidDefinition)?;
            let trap = &h.name;
            let stat = h.save;
            let class = book
                .classes
                .iter()
                .find(|c| c.id == hero.class)
                .ok_or(Error::InvalidDefinition)?;
            let bonus = hero.save_bonus(class, stat, hero.attributes[stat as usize]);
            let roll = Edge::default().check(&mut self.checks, bonus, 10);
            let resisted = roll.kept + bonus >= 10;
            let health = hero.health;
            let effect = match h.consequence {
                Consequence::Damage(_) if resisted => "Damage avoided".into(),
                Consequence::Damage(amount) => {
                    out.damage = amount.min(u8::try_from(hero.hp).unwrap_or(u8::MAX));
                    hero.hp -= i16::from(out.damage);
                    format!("-{} HP", out.damage)
                }
                Consequence::Condition(id) if resisted => format!(
                    "{} resisted",
                    book.guide
                        .condition(id)
                        .ok_or(Error::InvalidDefinition)?
                        .name
                ),
                Consequence::Condition(id) => {
                    hero.health.contract(book.guide, id)?;
                    format!(
                        "{} persists",
                        book.guide
                            .condition(id)
                            .ok_or(Error::InvalidDefinition)?
                            .name
                    )
                }
                Consequence::Drain(_) if resisted => "Drain resisted".into(),
                Consequence::Drain(amount) => {
                    let loss = amount.min(hero.points);
                    hero.points -= loss;
                    format!("-{loss} {}", class.resource)
                }
                Consequence::Exhaustion if resisted => "Exhaustion resisted".into(),
                Consequence::Exhaustion => {
                    hero.health.exhausted = true;
                    "Exhaustion persists".into()
                }
            };
            out.trap_save = Some(roll);
            out.followup.push(format!("Trap sprung: {trap}."));
            out.followup.push(format!(
                "{stat:?} save · {}",
                if resisted { "Success" } else { "Failure" }
            ));
            // A changed condition gets a separate, named HealthChanged event.
            if health == hero.health {
                out.followup.push(format!("{effect}."));
            }
        }
        self.gold = self
            .gold
            .checked_add(u32::from(out.gold))
            .ok_or(Error::Limit)?;
        if let Some(id) = neutralize {
            let mut area = self.neighbors(self.position);
            area.push(self.position);
            for item in self
                .rooms
                .iter_mut()
                .enumerate()
                .filter(|(i, _)| area.contains(i))
                .flat_map(|(_, r)| &mut r.objects)
            {
                if item.hazard.as_deref() == Some(id) {
                    item.hazard = None
                }
            }
        }
        if let Some(b) = reveal {
            self.reveal(slot, b)?
        }
        Ok(out)
    }
}

impl Game {
    /// Resolve against live custody and facts before moving the expedition into settlement.
    pub fn complete(&self, book: &Book) -> bool {
        let Context::Dungeon(run) = &self.context else {
            return false;
        };
        match &run.spec {
            Destination::Generated(_) => run.quest_complete(),
            Destination::Authored { .. } => {
                let Some(a) = run.spec.adventure(book) else {
                    return false;
                };
                run.rooms
                    .iter()
                    .enumerate()
                    .any(|(i, r)| r.archetype == a.destination && r.visited && run.secured(i))
                    && a.requires.allows(self)
            }
        }
    }
}
