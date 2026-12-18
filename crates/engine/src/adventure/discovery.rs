use super::*;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    pub id: String,
    pub title: String,
    pub passage: String,
    pub objective: String,
    pub names: Vec<String>,
    pub entry: String,
    pub lair: String,
    pub rooms: Vec<Location>,
    pub inhabitants: Vec<String>,
    pub boss: String,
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
    Examine,
    Read,
    Search,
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
    pub hazard: Option<String>,
    pub detected: bool,
    pub tried: Vec<Verb>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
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
            if keys.contains(&if kind == Kind::Gate {
                Key::Brass
            } else {
                Key::Iron
            }) {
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
impl Room {
    pub(super) fn observe(&mut self, hero: &Hero) {
        if 10 + modifier(hero.attributes[4]) + hero.skills.get("perception").copied().unwrap_or(0)
            >= 12
        {
            for obj in &mut self.objects {
                obj.detected = obj.hazard.is_some();
                self.clue |= obj.detected;
            }
        }
    }
}
impl Expedition {
    pub(super) fn interact(
        &mut self,
        book: &Book,
        hero: &mut Hero,
        slot: u8,
        verb: Verb,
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
        if !obj.actions(kind, &self.keys).contains(&verb)
            || (verb == Pray && hero.hp >= hero.max_hp)
        {
            return Err(Error::Unavailable);
        }
        if !matches!(verb, Open | Close) {
            obj.tried.push(verb)
        }
        let skill = match verb {
            Pick | Disarm => Some(("sleight_of_hand", 1, 10)),
            Force | Move => Some(("athletics", 0, 15)),
            Search if obj.hazard.is_none() && matches!(kind, Kind::Chest | Kind::Rubble) => None,
            Search => Some(("investigation", 3, 10)),
            Pray => Some(("religion", 3, 10)),
            _ => None,
        };
        let check = skill.map(|(skill, index, dc)| {
            let training = hero.skills.get(skill).copied().unwrap_or(0);
            let roll = Edge::default().check(
                &mut self.checks,
                modifier(hero.attributes[index]) + training,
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
            check,
            damage: 0,
            gold: 0,
            discovery: false,
        };
        let mut reveal = None;
        out.text = if !success {
            "That approach fails. You cannot try it again.".into()
        } else {
            match verb {
                Examine => {
                    obj.examined = true;
                    obj.detected = obj.hazard.is_some();
                    out.discovery = obj.detected;
                    match &obj.hazard {
                        Some(h) => format!("{} You spot a trap · {h}.", def.detail),
                        None => def.detail.clone(),
                    }
                }
                Read => {
                    obj.open = true;
                    out.discovery = true;
                    format!("{} You find a brass key.", def.detail)
                }
                Take => {
                    obj.collected = true;
                    self.keys.push(Key::Brass);
                    "You pocket the brass gate key.".into()
                }
                Search if obj.hazard.is_some() => {
                    obj.detected = true;
                    out.discovery = true;
                    "You trace a trigger. Disarm it or leave it alone.".into()
                }
                Search if matches!(kind, Kind::Chest | Kind::Rubble) => {
                    "The mechanism is safe.".into()
                }
                Pull | Search if kind == Kind::Lever => {
                    obj.open = true;
                    reveal = Some(Barrier::Hidden);
                    out.discovery = true;
                    let reward = if verb == Search {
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
                    out.gold = 2;
                    if let Some(key) = obj.key.take() {
                        self.keys.push(key);
                        "Packed 2 gold and an iron chest key.".into()
                    } else {
                        "Packed 2 gold.".into()
                    }
                }
                Pray => {
                    obj.open = true;
                    let healed = hero.heal(2);
                    format!("Warm light fades. Recovered {healed} HP.")
                }
                Pull => return Err(Error::Unavailable),
            }
        };
        if (matches!(verb, Open | Force | Move) || verb == Disarm && !success)
            && let Some(trap) = obj.hazard.take()
        {
            out.damage = 1;
            hero.hp = (hero.hp - 1).max(0);
            out.text.push_str(&format!(" {trap} · 1 damage."));
        }
        self.gold = self
            .gold
            .checked_add(u32::from(out.gold))
            .ok_or(Error::Limit)?;
        if let Some(b) = reveal {
            self.reveal(b)?
        }
        Ok(out)
    }
}
