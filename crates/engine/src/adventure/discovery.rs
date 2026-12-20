use super::*;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    pub group: String,
    pub bonus: u16,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative: Option<Alternative>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief: Option<Relief>,
    pub id: String,
    pub title: String,
    pub passage: String,
    pub objective: String,
    /// Two-floor contracts allow a documented accord at the lower shrine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accord: Option<String>,
    pub names: Vec<String>,
    pub entry: String,
    pub lair: String,
    pub rooms: Vec<Location>,
    pub inhabitants: Vec<String>,
    pub boss: String,
    #[serde(default)]
    pub exploration: Option<Environment>,
    #[serde(default)]
    pub hazards: Vec<String>,
    pub objects: Vec<FeatureDefinition>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureDefinition {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub aliases: Vec<String>,
    pub detail: String,
    pub technique: Option<Technique>,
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
pub struct Hazard {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub save: Option<crate::Attribute>,
    pub name: String,
    pub damage: u8,
    pub notice: i16,
    pub disarm: i16,
}
#[derive(Debug, Serialize, Deserialize)]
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
        self.exploration.as_ref().map_or_else(
            || self.hazards.join(" / "),
            |r| {
                r.traps
                    .iter()
                    .map(|h| h.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" / ")
            },
        )
    }
    fn hazard(&self, obj: &Object) -> Option<&Hazard> {
        self.exploration
            .as_ref()?
            .traps
            .iter()
            .find(|h| Some(&h.name) == obj.hazard.as_ref())
    }
}
impl Offer {
    pub fn definition<'a>(&self, book: &'a Book) -> Option<&'a Family> {
        book.families.iter().find(|f| f.id == self.family)
    }
    pub fn boss<'a>(&self, book: &'a Book) -> &'a str {
        self.definition(book)
            .map_or(&book.release.boss, |f| &f.boss)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Key {
    Brass,
    Iron,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verb {
    Talk,
    Help,
    Threaten,
    Persuade,
    Secure,
    Resolve,
    Examine,
    Read,
    Search,
    Investigate,
    Consecrate,
    Silence,
    Vent,
    Interpret,
    Sneak,
    Brace,
    Open,
    Close,
    Pick,
    Unlock,
    Force,
    Disarm,
    Move,
    Pull,
    Pray,
    Take,
    Loot,
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object {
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
    pub check: Option<(String, i16, Roll)>,
    pub damage: u8,
    pub gold: u8,
    pub discovery: bool,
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
        if self.open && !self.collected && matches!(kind, Kind::Chest | Kind::Rubble | Kind::Clue) {
            actions.push(Loot)
        }
        actions.retain(|v| !self.tried.contains(v) || matches!(v, Open | Close));
        actions
    }
}
// Keep the archived release 2 vocabulary unchanged for pinned runs.
impl Object {
    pub fn available(&self, def: &FeatureDefinition, f: &Family, keys: &[Key]) -> Vec<Verb> {
        use Verb::*;
        let mut actions = self.actions(def.kind, keys);
        if f.exploration.is_none() {
            return actions;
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
    Job,
    Keeper,
    Accord,
    Survey,
    Patrol,
}
impl Route {
    pub fn label(self) -> &'static str {
        match self {
            Self::Job => "job done",
            Self::Keeper => "keeper defeated",
            Self::Accord => "accord signed",
            Self::Survey => "survey delivered",
            Self::Patrol => "patrol cleared",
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
    pub fn complete(&self) -> bool {
        self.route().is_some()
    }
    pub fn route(&self) -> Option<Route> {
        if self.field.as_ref().is_some_and(|f| f.solved) {
            Some(Route::Job)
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
        !self.spec.followup
            && !self.complete()
            && self.encounter.is_none()
            && self.battle.is_none()
            && self.spec.definition(book).is_some_and(|f| {
                f.accord.is_some()
                    && (self.writ_read(f) || book.release.version >= 6 && self.helped(f))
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
        let f = self.spec.definition(book).ok_or(Error::Unavailable)?;

        let obj = self
            .rooms
            .get_mut(self.position)
            .and_then(|r| r.objects.get_mut(usize::from(slot)))
            .ok_or(Error::Unavailable)?;
        let def = f
            .objects
            .iter()
            .find(|o| o.id == obj.id)
            .ok_or(Error::InvalidDefinition)?;
        let kind = def.kind;
        if !obj.available(def, f, &self.keys).contains(&verb)
            || (verb == Pray && hero.hp >= hero.max_hp)
        {
            return Err(Error::Unavailable);
        }
        if !matches!(verb, Open | Close) {
            obj.tried.push(verb)
        }
        let current = f.exploration.is_some();
        let technique = def.technique.as_ref().filter(|t| t.verb == verb);
        let trap = f.hazard(obj);
        let skill = match verb {
            Consecrate | Silence | Vent | Interpret | Sneak | Brace => {
                let t = technique.ok_or(Error::InvalidDefinition)?;
                Some((
                    t.skill.as_str(),
                    t.attribute
                        .map_or_else(|| if t.skill == "stealth" { 1 } else { 3 }, |a| a as usize),
                    t.dc,
                ))
            }
            Investigate => Some(("investigation", 3, if obj.examined { 10 } else { 15 })),
            Search if current => Some(("perception", 4, 10)),
            Disarm if current => Some((
                "sleight_of_hand",
                1,
                trap.ok_or(Error::InvalidDefinition)?.disarm,
            )),
            Pick | Disarm => Some(("sleight_of_hand", 1, 10)),
            Force | Move => Some(("athletics", 0, 15)),
            Search if obj.hazard.is_none() && matches!(kind, Kind::Chest | Kind::Rubble) => None,
            Search => Some(("investigation", 3, 10)),
            Pray => Some(("religion", 3, 10)),
            _ => None,
        };
        let check = skill.map(|(skill, index, dc)| {
            let training = hero.skills.get(skill).copied().unwrap_or(0);
            let roll = Edge {
                advantage: help.contains_key(skill),
                disadvantage: false,
            }
            .check(
                &mut self.checks,
                origin.check(hero, skill, hero.attributes[index], self.trail.len()),
                dc,
            );
            (skill.to_owned(), training, roll)
        });
        let success = check.as_ref().is_none_or(|(_, _, r)| {
            matches!(r.degree(false), Degree::Success | Degree::Exceptional)
        });
        let mut out = Outcome {
            verb,
            text: String::new(),
            participants: None,
            check,
            damage: 0,
            gold: 0,
            discovery: false,
        };
        let mut neutralize = None;
        let mut reveal = None;
        out.text = if !success {
            technique.map_or_else(
                || "That approach fails. Try a different method.".into(),
                |t| t.failure.clone(),
            )
        } else {
            match verb {
                Examine if current => {
                    obj.examined = true;
                    def.detail.clone()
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
                Examine => {
                    obj.examined = true;
                    obj.detected = obj.hazard.is_some();
                    out.discovery = obj.detected;
                    match &obj.hazard {
                        Some(h) => format!("{} You spot a trap · {h}.", def.detail),
                        None => def.detail.clone(),
                    }
                }
                Investigate | Read if current && kind == Kind::BookPage => {
                    let key = obj.key.ok_or(Error::InvalidDefinition)?;
                    obj.open = true;
                    out.discovery = true;
                    if verb == Investigate {
                        obj.examined = true
                    }
                    format!("{} {key:?} key revealed. Type take key.", def.detail)
                }
                Read => {
                    obj.open = true;
                    out.discovery = true;
                    format!("{} Brass key revealed. Type take key.", def.detail)
                }
                Take => {
                    obj.collected = true;
                    let key = obj.key.take().unwrap_or(Key::Brass);
                    self.keys.push(key);
                    format!("You pocket the {key:?} key.")
                }
                Search | Investigate if obj.hazard.is_some() => {
                    obj.detected = true;
                    out.discovery = true;
                    "You trace a trigger. Disarm it or leave it alone.".into()
                }
                Search | Investigate if matches!(kind, Kind::Chest | Kind::Rubble) => {
                    if current {
                        obj.detected = true
                    }
                    "The mechanism is safe.".into()
                }
                Pull | Search | Investigate if kind == Kind::Lever => {
                    obj.open = true;
                    reveal = Some(Barrier::Hidden);
                    out.discovery = true;
                    let reward = if verb == Search && !current {
                        out.gold = 2;
                        " You salvage 2 gold."
                    } else {
                        ""
                    };
                    format!("{} A secret passage opens.{reward}", f.passage)
                }
                Search | Move => {
                    obj.open = true;
                    out.discovery = true;
                    "A hidden compartment slides into view. Loot it.".into()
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
                    if obj.collected {
                        "The chest is empty.".into()
                    } else {
                        "Coins shine inside. Loot the chest.".into()
                    }
                }
                Close => {
                    obj.open = false;
                    "You close the lid.".into()
                }
                Loot => {
                    obj.collected = true;
                    out.gold = if current { obj.reward } else { 2 };
                    if let Some(key) = obj.key.take() {
                        self.keys.push(key);
                        "Packed 2 gold and an iron chest key.".into()
                    } else {
                        format!("Packed {} gold.", out.gold)
                    }
                }
                Pray => {
                    obj.open = true;
                    let healed = hero.heal(2);
                    format!("Warm light fades. Recovered {healed} HP.")
                }
                Talk | Help | Threaten | Persuade | Secure | Resolve | Pull | Investigate => {
                    return Err(Error::Unavailable);
                }
            }
        };
        if (matches!(verb, Open | Force | Move) || verb == Disarm && !success)
            && let Some(trap) = obj.hazard.take()
        {
            let hazard = f
                .exploration
                .as_ref()
                .and_then(|r| r.traps.iter().find(|h| h.name == trap));
            out.damage = hazard.map_or(1, |h| h.damage);
            hero.hp = (hero.hp - i16::from(out.damage)).max(0);
            out.text
                .push_str(&format!(" {trap} · {} damage.", out.damage));
            if let Some(stat) = hazard.and_then(|h| h.save) {
                let class = book
                    .classes
                    .iter()
                    .find(|c| c.id == hero.class)
                    .ok_or(Error::InvalidDefinition)?;
                let bonus = hero.save_bonus(class, stat, hero.attributes[stat as usize]);
                let roll = Edge::default().check(&mut self.checks, bonus, 10);
                let resisted = roll.kept + bonus >= 10;
                if !resisted {
                    hero.health.sick = true;
                }
                out.text.push_str(&format!(
                    " {stat:?} save {} {bonus:+} vs 10 · {}.",
                    roll.kept,
                    if resisted { "resisted Fever" } else { "failed" }
                ));
            } else if book.progression.is_some() {
                hero.health.sick = true;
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
