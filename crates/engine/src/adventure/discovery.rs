use super::*;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    pub group: String,
    pub bonus: u16,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family<T = FeatureDefinition> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative: Option<Alternative>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief: Option<Relief>,
    pub id: String,
    pub title: String,
    pub passage: String,
    pub objective: String,
    #[serde(default)]
    pub lower_floor: bool,
    /// Two-floor contracts allow a documented accord at the lower shrine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accord: Option<String>,
    pub names: Vec<String>,
    pub entry: String,
    pub lair: String,
    pub rooms: Vec<Location>,
    pub inhabitants: Vec<String>,
    pub boss: String,
    pub exploration: Environment,
    pub objects: Vec<T>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureDefinition {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub aliases: Vec<String>,
    pub observation: String,
    pub detail: String,
    pub technique: Option<Technique>,
    pub inscription: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    #[serde(rename = "Book")]
    BookPage,
    Lever,
    Gate,
    Chest,
    Shrine,
    Rubble,
    Clue,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Environment {
    pub loops: u8,
    pub secret: u8,
    pub gate: u8,
    pub key: Key,
    pub cache_gold: [u8; 2],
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
    pub save: crate::Attribute,
    pub consequence: Consequence,
    pub name: String,
    pub notice: i16,
    pub disarm: i16,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Technique {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<crate::Attribute>,
    pub verb: Verb,
    pub skill: String,
    pub dc: i16,
    pub success: String,
    pub failure: String,
    pub neutralizes: Option<String>,
}
impl Family {
    pub fn warnings(&self) -> String {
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
            .find(|h| Some(&h.name) == obj.hazard.as_ref())
    }
}
impl Offer {
    pub fn definition<'a>(&self, book: &'a Book) -> Option<&'a Family> {
        book.families.iter().find(|f| f.id == self.family)
    }
    pub fn boss<'a>(&self, book: &'a Book) -> Option<&'a str> {
        self.definition(book).map(|f| f.boss.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Key {
    Brass,
    Iron,
}
pub use tactics::Verb;
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    pub id: String,
    pub examined: bool,
    pub locked: bool,
    pub open: bool,
    pub collected: bool,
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
    pub fn actions(&self, kind: Kind, keys: &[Key]) -> Vec<Verb> {
        use Verb::*;
        let mut actions = vec![];
        if !self.examined {
            actions.push(Examine)
        }
        if self.detected && self.hazard.is_some() {
            actions.push(Disarm)
        }
        if self.locked {
            actions.extend([Pick, Force]);
            if keys.contains(&self.requires.unwrap_or(if kind == Kind::Gate {
                Key::Brass
            } else {
                Key::Iron
            })) {
                actions.push(Unlock)
            }
        }
        match kind {
            Kind::BookPage if !self.open => actions.push(Read),
            Kind::BookPage if !self.collected => actions.push(Take),
            Kind::Lever if !self.open => actions.extend([Pull, Search]),
            Kind::Shrine if !self.open => actions.push(Pray),
            Kind::Rubble if !self.open => actions.push(Move),
            Kind::Clue if !self.open => actions.push(Search),
            Kind::Chest if !self.locked => actions.push(if self.open { Close } else { Open }),
            _ => {}
        }
        // Searching must be offered identically for safe and trapped objects.
        if matches!(kind, Kind::Chest | Kind::Rubble)
            && !self.detected
            && !self.examined
            && !self.open
        {
            actions.push(Search)
        }
        if self.open
            && !self.collected
            && (kind != Kind::Chest || self.reward > 0)
            && matches!(kind, Kind::Chest | Kind::Rubble | Kind::Clue)
        {
            actions.push(Loot)
        }
        actions.retain(|v| !self.tried.contains(v) || matches!(v, Open | Close));
        actions
    }
}

impl Object {
    pub fn safe_loot(&self, def: &FeatureDefinition, keys: &[Key]) -> bool {
        self.open
            && !self.locked
            && !self.collected
            && self.hazard.is_none()
            && self.available(def, keys).contains(&Verb::Loot)
    }
    pub fn available(&self, def: &FeatureDefinition, keys: &[Key]) -> Vec<Verb> {
        use Verb::*;
        let mut actions = self.actions(def.kind, keys);
        if def.inscription.is_some() && !self.tried.contains(&Read) {
            actions.push(Read)
        }

        if self.open
            || self.collected
            || def
                .technique
                .as_ref()
                .is_some_and(|t| self.tried.contains(&t.verb))
        {
            actions.retain(|v| *v != Examine);
        }
        if def.kind == Kind::Clue {
            actions.retain(|v| !matches!(v, Search | Loot))
        }
        if matches!(def.kind, Kind::Rubble | Kind::Chest)
            && !self.detected
            && !self.open
            && !self.collected
            && !self.tried.contains(&Search)
            && !actions.contains(&Search)
        {
            actions.push(Search)
        }
        if matches!(
            def.kind,
            Kind::Rubble | Kind::Chest | Kind::BookPage | Kind::Lever
        ) && !self.open
            && !self.detected
            && !self.collected
            && !self.tried.contains(&Investigate)
        {
            actions.push(Investigate)
        }
        if let Some(t) = &def.technique
            && !self.open
            && !self.tried.contains(&t.verb)
        {
            actions.push(t.verb)
        }
        actions
    }
}
impl Room {
    pub(super) fn observe(&mut self, hero: &Hero, family: Option<&Family>) {
        let score = 10 + hero.check_bonus("perception", hero.attributes[4]);
        for obj in &mut self.objects {
            obj.detected = obj.hazard.is_some()
                && score >= family.and_then(|f| f.hazard(obj)).map_or(12, |h| h.notice);
            self.clue |= obj.detected;
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alternative {
    Survey,
    Patrol,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Assignment,
    Keeper,
    Accord,
    Survey,
    Patrol,
}
impl Route {
    pub fn label(self) -> &'static str {
        match self {
            Self::Assignment => "Assignment complete",
            Self::Keeper => "Keeper defeated",
            Self::Accord => "Accord signed",
            Self::Survey => "Survey delivered",
            Self::Patrol => "All patrols cleared",
        }
    }
}
impl Expedition {
    pub fn helped(&self, f: &Family) -> bool {
        f.relief.is_some()
            && self.rooms.iter().any(|room| {
                room.objects.iter().any(|o| {
                    o.open
                        && f.objects
                            .iter()
                            .any(|d| d.id == o.id && d.kind == Kind::Clue)
                })
            })
    }
    pub fn relief_failed(&self, f: &Family) -> bool {
        f.relief.is_some()
            && self.rooms.iter().flat_map(|r| &r.objects).any(|o| {
                !o.open
                    && f.objects.iter().any(|d| {
                        d.id == o.id
                            && d.kind == Kind::Clue
                            && d.technique
                                .as_ref()
                                .is_some_and(|t| o.tried.contains(&t.verb))
                    })
            })
    }

    /// Follow only public passages. Reveal one local sign, never the destination
    /// coordinates, hidden links, guards or intervening room identities.
    pub fn signpost(&self, f: &Family, kind: Kind) -> Option<Direction> {
        let mut queue = std::collections::VecDeque::from([(self.position, None)]);
        let mut seen = vec![false; self.rooms.len()];
        seen[self.position] = true;
        while let Some((i, first)) = queue.pop_front() {
            let room = &self.rooms[i];
            if room
                .objects
                .iter()
                .any(|o| f.objects.iter().any(|d| d.id == o.id && d.kind == kind))
            {
                return first;
            }
            for link in self.passages(i) {
                if link.barrier != Barrier::Open {
                    continue;
                }
                let Some(j) = self
                    .rooms
                    .iter()
                    .position(|r| r.at == room.at.step(link.dir))
                else {
                    continue;
                };
                if !seen[j] && self.rooms[j].archetype != f.lair {
                    seen[j] = true;
                    queue.push_back((j, first.or(Some(link.dir))));
                }
            }
        }
        None
    }
    pub fn contract_complete(&self) -> bool {
        self.contract_route().is_some()
    }
    pub fn contract_route(&self) -> Option<Route> {
        if self.spec.contract()?.goal != Goal::Explore {
            self.fulfilled().then_some(Route::Assignment)
        } else if self.boss_defeated {
            Some(Route::Keeper)
        } else if self.accord {
            Some(Route::Accord)
        } else {
            match self.alternative {
                Some(Alternative::Survey)
                    if self.position == 0
                        && self.rooms.iter().filter(|r| !r.visited).count() <= 1 =>
                {
                    Some(Route::Survey)
                }
                Some(Alternative::Patrol)
                    if self.battles > 0
                        && self.rooms.iter().filter(|r| r.enemy.is_some()).count() == 1 =>
                {
                    Some(Route::Patrol)
                }
                _ => None,
            }
        }
    }
    pub fn writ_read(&self, f: &Family) -> bool {
        self.rooms.iter().flat_map(|r| &r.objects).any(|o| {
            o.open
                && f.objects
                    .iter()
                    .any(|d| d.id == o.id && d.kind == Kind::BookPage)
        })
    }
    pub fn can_parley(&self, book: &Book) -> bool {
        self.spec.contract().is_some_and(|c| !c.followup)
            && !self.accord
            && !self.boss_defeated
            && !self.contract_complete()
            && self.encounter.is_none()
            && self.spec.definition(book).is_some_and(|f| {
                f.accord.is_some()
                    && (self.writ_read(f) || self.helped(f))
                    && self.rooms.get(self.position).is_some_and(|r| {
                        r.lower
                            && r.objects.iter().any(|o| {
                                f.objects
                                    .iter()
                                    .any(|d| d.id == o.id && d.kind == Kind::Shrine)
                            })
                    })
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
        book: &Book,
        hero: &mut Hero,
        slot: u8,
        verb: Verb,
        help: &std::collections::BTreeMap<String, String>,
        origin: &Background,
    ) -> Result<Outcome, Error> {
        use Verb::*;

        let mut out = Outcome::new(verb);

        let slot = usize::from(slot);
        if !self.actions(book, slot).is_some_and(|a| a.contains(&verb))
            || verb == Pray && hero.hp >= hero.max_hp
        {
            return Err(Error::Unavailable);
        }
        let obj = &self.rooms[self.position].objects[slot];
        if obj.state.is_some() {
            self.act_on_entity(book, hero, slot, help, origin, &mut out)?;
            return Ok(out);
        }
        let f = self.spec.definition(book).ok_or(Error::Unavailable)?;
        let def = f
            .objects
            .iter()
            .find(|o| o.id == obj.id)
            .ok_or(Error::InvalidDefinition)?;
        let kind = def.kind;
        let technique = def.technique.as_ref().filter(|t| t.verb == verb);
        let trap = f.hazard(obj);
        let skill = match verb {
            Consecrate | Silence | Vent | Interpret | Sneak | Brace => {
                let t = technique.ok_or(Error::InvalidDefinition)?;
                Some((
                    t.skill.as_str(),
                    t.attribute.ok_or(Error::InvalidDefinition)? as usize,
                    t.dc,
                ))
            }
            Investigate => Some(("investigation", 3, if obj.examined { 10 } else { 15 })),
            Search => Some(("perception", 4, 10)),
            Disarm => Some((
                "sleight_of_hand",
                1,
                trap.ok_or(Error::InvalidDefinition)?.disarm,
            )),
            Pick => Some(("sleight_of_hand", 1, 10)),
            Force | Move => Some(("athletics", 0, 15)),
            Pray => Some(("religion", 3, 10)),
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
        if !matches!(verb, Open | Close) {
            obj.tried.push(verb)
        }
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
                        Pray => "No light answers your prayer.",
                        _ => "Your attempt fails.",
                    }
                    .into()
                },
                |t| t.failure.clone(),
            )
        } else {
            match verb {
                Examine => {
                    obj.examined = true;
                    if kind == Kind::BookPage && !obj.open {
                        "The writing is legible on closer inspection.".into()
                    } else {
                        def.detail.clone()
                    }
                }
                Consecrate | Silence | Vent | Interpret | Sneak | Brace => {
                    let t = technique.ok_or(Error::InvalidDefinition)?;
                    obj.open = true;
                    out.discovery = true;
                    neutralize = t.neutralizes.as_deref();
                    if kind == Kind::Rubble {
                        obj.hazard = None;
                        obj.detected = true
                    }
                    t.success.clone()
                }
                Investigate | Read if kind == Kind::BookPage => {
                    let key = obj.key.ok_or(Error::InvalidDefinition)?;
                    obj.open = true;
                    out.discovery = true;
                    if verb == Investigate {
                        obj.tried.push(Read);
                        obj.examined = true
                    }
                    format!("{} A key slips out of the fold ({key:?}).", def.detail)
                }
                Take => {
                    obj.collected = true;
                    let key = obj.key.take().ok_or(Error::InvalidDefinition)?;
                    self.keys.push(key);
                    format!("You pocket the {key:?} key.")
                }
                Search | Investigate if obj.hazard.is_some() => {
                    obj.detected = true;
                    out.discovery = true;
                    "You trace a trigger.".into()
                }
                Search | Investigate if matches!(kind, Kind::Chest | Kind::Rubble) => {
                    obj.detected = true;
                    "You find no trap.".into()
                }
                Pull | Search | Investigate if kind == Kind::Lever => {
                    obj.open = true;
                    reveal = Some(Barrier::Hidden);
                    out.discovery = true;
                    format!("{} A secret passage opens.", f.passage)
                }
                Search | Move => {
                    obj.open = true;
                    out.discovery = true;
                    "A hidden compartment slides into view.".into()
                }
                Disarm => {
                    obj.hazard = None;
                    "The trigger comes free.".into()
                }
                Unlock | Pick | Force => {
                    obj.locked = false;
                    if kind == Kind::Gate {
                        reveal = Some(Barrier::Locked)
                    }
                    format!("{} is unlocked.", def.name)
                }
                Open => {
                    obj.open = true;
                    if obj.reward == 0 {
                        "The lid swings open.".into()
                    } else if obj.collected {
                        "The chest is empty.".into()
                    } else {
                        "You see coins under the lid.".into()
                    }
                }
                Close => {
                    obj.open = false;
                    "You close the lid.".into()
                }
                Loot => {
                    obj.collected = true;
                    out.gold = obj.reward;
                    if let Some(key) = obj.key.take() {
                        self.keys.push(key);
                        format!("Packed {} gold and a {key:?} key.", out.gold)
                    } else {
                        format!("Packed {} gold.", out.gold)
                    }
                }
                Pray => {
                    obj.open = true;
                    let healed = hero.heal(2);
                    if healed == 0 {
                        "The light fades. Already at full health.".into()
                    } else {
                        format!("The shrine restores {healed} HP.")
                    }
                }
                Read if def.inscription.is_some() => {
                    def.inscription.clone().ok_or(Error::InvalidDefinition)?
                }
                Talk | Help | Threaten | Persuade | Secure | Calm | Present | Free | Pull
                | Read | Investigate => {
                    return Err(Error::Unavailable);
                }
            }
        };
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
                    hero.health.contract(book, id)?;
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
                    format!("-{loss} {:?}", class.resource)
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
            for item in self.rooms.iter_mut().flat_map(|r| &mut r.objects) {
                if item.hazard.as_deref() == Some(id) {
                    item.hazard = None
                }
            }
        }
        if let Some(b) = reveal {
            self.reveal(b)?
        }
        Ok(out)
    }
}

impl Game {
    /// Resolve against live custody and facts before moving the expedition into settlement.
    pub fn route(&self, book: &Book) -> Option<Route> {
        let Context::Dungeon(run) = &self.context else {
            return None;
        };
        match &run.spec {
            Mission::Contract(_) => run.contract_route(),
            Mission::Story { .. } => {
                let a = run.spec.adventure(book)?;
                (run.rooms
                    .iter()
                    .any(|r| r.archetype == a.destination && r.visited && r.enemy.is_none())
                    && a.requires.allows(self))
                .then_some(Route::Assignment)
            }
        }
    }
}
