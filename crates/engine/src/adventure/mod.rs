//! Private Dungeon Master state. Never serialize a save directly to a client.
mod board;
mod inventory;
use crate::encounter::{Encounter, Knowledge, TurnContext};
pub use board::{Board, Opportunity, Service};
pub use inventory::*;
mod discovery;
mod generation;
mod layout;
use crate::{
    combat::*,
    resolution::{Degree, Edge, Roll, Stream},
};
pub use discovery::*;
pub use layout::{Barrier, Direction, Passage, Place, Room, construct};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub id: String,
    pub name: String,
    pub description: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub starting_location: String,
    pub version: u32,
    pub creation_version: u32,
    #[serde(default)]
    pub sizes: Vec<[u8; 2]>,
    pub theme: String,
    pub boss: String,
    pub inhabitants: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board_tiers: Option<Vec<u8>>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fragment {
    pub id: String,
    pub text: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tonic {
    pub id: String,
    pub name: String,
    pub healing: u8,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market: Option<Market>,
    #[serde(default)]
    pub goods: Vec<Good>,
    #[serde(default)]
    pub treasures: Vec<Treasure>,
    #[serde(default)]
    pub families: Vec<Family>,
    pub tonics: Vec<Tonic>,
    pub locations: Vec<Location>,
    pub release: Release,
    pub classes: Vec<Discipline>,
    pub gear: Vec<Gear>,
    pub enemies: Vec<Enemy>,
    pub rooms: Vec<Fragment>,
    pub features: Vec<Fragment>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    #[serde(default)]
    pub family: String,
    #[serde(default)]
    pub name: String,
    pub seed: u64,
    pub size: u8,
    pub threat: u8,
    pub bounty: u16,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expedition {
    pub spec: Offer,
    #[serde(default)]
    pub keys: Vec<Key>,
    pub rooms: Vec<Room>,
    pub position: usize,
    /// Releases 1–3 only.
    pub battle: Option<Battle>,
    #[serde(default)]
    pub encounter: Option<Box<Encounter>>,
    #[serde(default)]
    pub escaped: Vec<Encounter>,
    #[serde(default)]
    pub knowledge: Knowledge,
    pub gold: u32,
    pub boss_defeated: bool,
    pub saves: [u8; 2],
    packed_at_home: usize,
    combat: Stream,
    checks: Stream,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Context {
    Home,
    Dungeon(Box<Expedition>),
    Fallen,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "board::Saved")]
pub struct Game {
    pub inventory: Option<Inventory>,
    board: Board,
    pub version: u32,
    pub release: u32,
    pub home: String,
    pub hero: Hero,
    pub context: Context,
    pub pack: Vec<String>,
    pub gold: u64,
    pub xp: u64,
    pub seconds: u64,
    opportunities: Stream,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Command {
    Inventory(InventoryAction),
    Depart(u32),
    Walk(Direction),
    Interact(u8, Verb),
    Fight(Action),
    Decide(Decision),
    Take,
    TakeGold,
    Drink,
    Extract,
    Rest,
    DeathSave,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Inventory(InventoryAction),
    Departed,
    Interaction(Outcome),
    Arrived {
        #[serde(default)]
        revisit: bool,
        #[serde(default)]
        noticed: bool,
        save: Option<Roll>,
        opening: Option<Strike>,
    },
    Fought(Turn),
    Combat(Option<BattleResult>, Vec<Record>),
    Victory(Box<Encounter>),
    Pocketed(Key),
    Taken(u16, Option<String>),
    Packed {
        gold: u16,
        units: u16,
        remaining: bool,
    },
    Drank(i16),
    Rested,
    Returned {
        gold: u32,
        xp: u32,
        completed: bool,
    },
    Downed,
    Saved {
        roll: Roll,
        result: Option<Fate>,
        #[serde(default)]
        saves: [u8; 2],
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fate {
    Stabilized,
    Died,
}
impl Game {
    pub const REST_SECONDS: u32 = 28_800;
    /// Normal realms recover a fallen solo character without expedition spoils.
    pub fn revive(&mut self, book: &Book) -> Result<(), Error> {
        if !matches!(self.context, Context::Fallen) {
            return Err(Error::Unavailable);
        }
        self.hero.hp = 1;
        self.return_home(book)?;
        Ok(())
    }
    pub fn new(home: String, hero: Hero, seed: u64, book: &Book) -> Self {
        let mut opportunities = Stream::new(seed);
        Self {
            version: 2,
            inventory: None,
            release: book.release.version,
            home,
            hero,
            context: Context::Home,
            board: Board::generate(&mut opportunities, book, 0),
            gold: 0,
            xp: 0,
            pack: vec![],
            seconds: 0,
            opportunities,
        }
    }
    pub fn available_tonic<'a>(&self, book: &'a Book) -> Option<&'a Tonic> {
        let Context::Dungeon(run) = &self.context else {
            return None;
        };
        if self.hero.hp <= 0
            || self.hero.hp >= self.hero.max_hp
            || run.encounter.is_some()
            || run.battle.as_ref().is_some_and(|b| b.quick_spent)
        {
            return None;
        }
        let id = self.pack.last()?;
        book.tonics.iter().find(|t| t.id == *id)
    }
    /// Resolve on a bounded copy so any validation or arithmetic failure also rolls back RNG.
    pub fn apply(&mut self, book: &Book, command: Command) -> Result<Vec<Event>, Error> {
        self.apply_with_next(book, command, book)
    }
    /// Resolve against the pinned definitions. Only settlement may use the
    /// caller-validated replacement release, for a single new board draw.
    pub fn apply_with_next(
        &mut self,
        book: &Book,
        command: Command,
        next: &Book,
    ) -> Result<Vec<Event>, Error> {
        if self.version != 2 || self.release != book.release.version {
            return Err(Error::InvalidDefinition);
        }
        let mut candidate = self.clone();
        let mut events = vec![];
        if matches!(command, Command::Take)
            && book.release.version >= 3
            && let Context::Dungeon(run) = &mut candidate.context
            && let Some(f) = run.spec.definition(book)
            && let Some(room) = run.rooms.get_mut(run.position)
        {
            for o in &mut room.objects {
                if o.open
                    && !o.collected
                    && f.objects
                        .iter()
                        .any(|d| d.id == o.id && d.kind == Kind::BookPage)
                {
                    let key = o.key.take().ok_or(Error::InvalidDefinition)?;
                    run.keys.push(key);
                    o.collected = true;
                    events.push(Event::Pocketed(key));
                }
            }
        }
        let command = candidate.combat_drink(command)?;
        let (event, elapsed) = candidate.resolve(book, command, next, !events.is_empty())?;
        candidate.after_inventory(self, book, command)?;
        candidate.seconds = candidate.seconds.checked_add(elapsed).ok_or(Error::Limit)?;
        if events.is_empty() || !matches!(event, Event::Taken(0, None)) {
            events.push(event)
        }
        if self.hero.hp > 0 && candidate.hero.hp == 0 {
            events.push(Event::Downed)
        }
        *self = candidate;
        Ok(events)
    }
    fn resolve(
        &mut self,
        book: &Book,
        command: Command,
        next: &Book,
        pocketed: bool,
    ) -> Result<(Event, u64), Error> {
        let class = book
            .classes
            .iter()
            .find(|c| c.id == self.hero.class)
            .ok_or(Error::InvalidDefinition)?;
        if self.hero.hp <= 0 {
            let (Context::Dungeon(run), Command::DeathSave) = (&mut self.context, command) else {
                return Err(Error::Unavailable);
            };
            let roll = Edge::default().check(&mut run.checks, 0, 10);
            let success = roll.kept >= 10;
            let count = &mut run.saves[usize::from(success)];
            *count = count.checked_add(1).ok_or(Error::Limit)?;
            let count = *count;
            let saves = run.saves;
            if let Some(b) = &mut run.encounter {
                b.record(0, 0, Fact::Save(roll.kept));
            }
            if count == 3 {
                self.pack.truncate(run.packed_at_home);
            }
            let result = if count < 3 {
                None
            } else if success {
                self.hero.hp = 1;
                self.return_home(next)?;
                Some(Fate::Stabilized)
            } else {
                self.context = Context::Fallen;
                Some(Fate::Died)
            };
            return Ok((
                Event::Saved {
                    roll,
                    result,
                    saves,
                },
                6,
            ));
        }
        if matches!(command, Command::Drink) {
            let tonic = self.available_tonic(book).ok_or(Error::Unavailable)?;
            let Context::Dungeon(run) = &mut self.context else {
                return Err(Error::Unavailable);
            };
            self.pack.pop();
            run.packed_at_home = run.packed_at_home.min(self.pack.len());
            let elapsed = if let Some(battle) = &mut run.battle {
                battle.quick_spent = true;
                0
            } else {
                60
            };
            return Ok((Event::Drank(self.hero.heal(tonic.healing)), elapsed));
        }
        if let Command::Inventory(op) = command {
            return self.manage(book, op);
        }
        let (units, remaining) = if matches!(command, Command::Take) {
            self.collect_all(book)?
        } else {
            (0, false)
        };
        let fits = if self.inventory.is_none() {
            self.pack.len() < 8
        } else {
            self.load(book)? < self.capacity()
        };
        match (&mut self.context, command) {
            (Context::Home, Command::Rest) => {
                self.hero.rest(class);
                Ok((Event::Rested, Self::REST_SECONDS.into()))
            }
            (Context::Home, Command::Depart(id)) => {
                let spec = self
                    .board
                    .entries
                    .iter()
                    .find(|entry| entry.id == id)
                    .map(|entry| &entry.spec)
                    .ok_or(Error::Unavailable)?
                    .clone();
                self.board.entries.clear();
                let rooms = layout::generate(book, &spec)?;
                let mut root = Stream::new(spec.seed ^ 0xc4b19635);
                self.context = Context::Dungeon(Box::new(Expedition {
                    spec,
                    keys: vec![],
                    rooms,
                    position: 0,
                    battle: None,
                    encounter: None,
                    escaped: vec![],
                    knowledge: vec![],
                    gold: 0,
                    boss_defeated: false,
                    saves: [0; 2],
                    packed_at_home: self.pack.len(),
                    combat: root.fork(),
                    checks: root.fork(),
                }));
                Ok((Event::Departed, 0))
            }
            (Context::Dungeon(run), Command::Decide(d)) if book.release.version >= 4 => {
                let mut b = run.encounter.take().ok_or(Error::Unavailable)?;
                let first = b.log.len();
                let previous = std::mem::take(&mut b.log);
                let result = b.act(
                    d,
                    TurnContext {
                        hero: &mut self.hero,
                        class,
                        book,
                        rng: &mut run.combat,
                        knowledge: &mut run.knowledge,
                        pack: &mut self.pack,
                        packed: &mut run.packed_at_home,
                    },
                )?;
                if result == Some(BattleResult::Victory) {
                    let lead = run.rooms[run.position]
                        .enemy
                        .take()
                        .ok_or(Error::Unavailable)?;
                    run.boss_defeated |= lead == run.spec.boss(book);
                    // Only the finishing decision belongs in this event.
                    return Ok((Event::Victory(b), 6));
                }
                let event = Event::Combat(result, b.log.iter().copied().collect());
                let skip = (first + b.log.len()).saturating_sub(48);
                b.log = previous.into_iter().chain(b.log).skip(skip).collect();
                b.prune_names();
                let elapsed = if b.quick_spent && result.is_none() {
                    0
                } else {
                    6
                };
                if result == Some(BattleResult::Escaped) {
                    if !run
                        .rooms
                        .get(b.exit)
                        .is_some_and(|r| r.visited && r.enemy.is_none())
                    {
                        return Err(Error::Unavailable);
                    }
                    run.position = b.exit;
                    run.escaped.push(*b)
                } else {
                    run.encounter = Some(b)
                }
                Ok((event, elapsed))
            }
            (Context::Dungeon(run), Command::Fight(action)) if book.release.version < 4 => {
                let battle = run.battle.as_mut().ok_or(Error::Unavailable)?;
                let enemy = book
                    .enemies
                    .iter()
                    .find(|e| e.id == battle.enemy)
                    .ok_or(Error::InvalidDefinition)?;
                let turn = battle.act(&mut self.hero, class, enemy, action, &mut run.combat)?;
                if battle.hp == 0 {
                    run.rooms
                        .get_mut(run.position)
                        .ok_or(Error::InvalidDefinition)?
                        .enemy = None;
                    run.boss_defeated |= enemy.id == run.spec.boss(book);
                    run.battle = None;
                }
                Ok((Event::Fought(turn), 6))
            }
            (Context::Dungeon(run), Command::Walk(dir))
                if run.battle.is_none() && run.encounter.is_none() =>
            {
                if !run.can_walk(dir) {
                    return Err(Error::Unavailable);
                }
                let at = run
                    .rooms
                    .get(run.position)
                    .ok_or(Error::InvalidDefinition)?
                    .at
                    .step(dir);
                let (position, room) = run
                    .rooms
                    .iter_mut()
                    .enumerate()
                    .find(|(_, r)| r.at == at)
                    .ok_or(Error::Unavailable)?;
                let exit = run.position;
                run.position = position;
                let revisit = room.visited;
                if !room.visited {
                    room.observe(&self.hero, run.spec.definition(book));
                }
                room.visited = true;
                let save = if std::mem::take(&mut room.hazard) {
                    let bonus = self.hero.save_bonus(
                        class,
                        crate::Attribute::Dexterity,
                        self.hero.dexterity,
                    );
                    let roll = Edge::default().check(&mut run.checks, bonus, 10);
                    if matches!(roll.degree(false), Degree::Failure | Degree::Severe) {
                        self.hero.hp = (self.hero.hp - 1).max(0)
                    }
                    Some(roll)
                } else {
                    None
                };
                let mut opening = None;
                if let Some(id) = &room.enemy
                    && self.hero.hp > 0
                {
                    let foe = book
                        .enemies
                        .iter()
                        .find(|e| e.id == *id)
                        .ok_or(Error::InvalidDefinition)?;
                    if book.release.version >= 4 {
                        let b = if let Some(slot) = run
                            .escaped
                            .iter()
                            .position(|b| usize::from(b.room) == position)
                        {
                            let mut b = run.escaped.remove(slot);
                            b.exit = exit;
                            b.advance(&mut self.hero, book, &mut run.combat)?;
                            b
                        } else {
                            Encounter::begin(
                                position as u8,
                                exit,
                                foe,
                                run.spec.threat,
                                id == run.spec.boss(book),
                                &mut self.hero,
                                book,
                                &mut run.combat,
                            )?
                        };
                        run.encounter = Some(Box::new(b));
                    } else {
                        let (battle, hit) = Battle::start(&mut self.hero, foe, &mut run.combat)?;
                        run.battle = Some(battle);
                        opening = hit;
                    }
                }
                Ok((
                    Event::Arrived {
                        save,
                        opening,
                        revisit,
                        noticed: !revisit && room.clue,
                    },
                    300,
                ))
            }
            (Context::Dungeon(run), Command::Interact(slot, verb))
                if run.battle.is_none() && run.encounter.is_none() =>
            {
                let outcome = run.interact(book, &mut self.hero, slot, verb)?;
                Ok((Event::Interaction(outcome), 0))
            }
            (Context::Dungeon(run), Command::Take | Command::TakeGold)
                if run.battle.is_none() && run.encounter.is_none() =>
            {
                let room = run
                    .rooms
                    .get_mut(run.position)
                    .ok_or(Error::InvalidDefinition)?;
                if !pocketed
                    && units == 0
                    && room.gold == 0
                    && (matches!(command, Command::TakeGold) || room.tonic.is_none() || !fits)
                {
                    return Err(Error::Unavailable);
                }
                let gold = std::mem::take(&mut room.gold);
                run.gold = run.gold.checked_add(u32::from(gold)).ok_or(Error::Limit)?;
                let tonic = if matches!(command, Command::Take) && fits {
                    room.tonic.take()
                } else {
                    None
                };
                if let Some(id) = &tonic {
                    self.pack.push(id.clone())
                }
                if units > 0 || remaining {
                    return Ok((
                        Event::Packed {
                            gold,
                            units: units + u16::from(tonic.is_some()),
                            remaining,
                        },
                        0,
                    ));
                }
                Ok((Event::Taken(gold, tonic), 0))
            }
            (Context::Dungeon(run), Command::Extract)
                if run.battle.is_none()
                    && run.encounter.is_none()
                    && (run.boss_defeated
                        || (run.position == 0 && run.rooms.iter().skip(1).any(|r| r.visited))) =>
            {
                let completed = run.boss_defeated;
                let bounty = if completed {
                    u32::from(run.spec.bounty)
                } else {
                    0
                };
                let gold = run.gold.checked_add(bounty).ok_or(Error::Limit)?;
                let xp = bounty * 5;
                self.gold = self.gold.checked_add(u64::from(gold)).ok_or(Error::Limit)?;
                self.xp = self.xp.checked_add(u64::from(xp)).ok_or(Error::Limit)?;
                self.return_home(next)?;
                Ok((
                    Event::Returned {
                        gold,
                        xp,
                        completed,
                    },
                    0,
                ))
            }
            _ => Err(Error::Unavailable),
        }
    }
}
