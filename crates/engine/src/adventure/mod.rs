//! Private Dungeon Master state. Never serialize a save directly to a client.
mod board;
mod company;
mod progression;
mod recovery;
pub use company::*;
pub use progression::*;
pub use recovery::Health;
mod director;
pub use director::*;
mod field;
pub use field::*;
mod forge;
pub use forge::*;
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
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub remedy: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub restore: u8,
    pub id: String,
    pub name: String,
    pub healing: u8,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide: Option<Guide>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forge: Option<Forge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progression: Option<Progression>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recruitment: Option<Recruitment>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case: Option<String>,
    #[serde(default)]
    pub followup: bool,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<Field>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative: Option<Alternative>,
    #[serde(default)]
    pub battles: u16,
    /// Sorted initial patrol identities, independent of summons and display order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    previous_patrol: Vec<String>,
    #[serde(default)]
    pub used: u32,
    #[serde(default)]
    pub trail: Vec<usize>,
    #[serde(default)]
    pub earned: u32,
    #[serde(default)]
    credited: Vec<(usize, u8)>,
    #[serde(default)]
    pub lead: u16,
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
    #[serde(default)]
    pub accord: bool,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<Household>,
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
    Parley,
    Lead(u16),
    Company(CompanyAction),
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
    Abandon,
    Rest,
    DeathSave,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    HealthChanged(String, Health, Health),
    Accord(String),
    Leading(String),
    Company(CompanyAction),
    Inventory(InventoryAction),
    Departed,
    Abandoned(u32),
    LostMember(String),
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
    Restored(i16, u8),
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
fn is_zero(n: &u8) -> bool {
    *n == 0
}
impl Tonic {
    pub fn recovery(&self, h: &Hero, class: &Discipline) -> u8 {
        self.restore.min(class.capacity.saturating_sub(h.points))
    }
    pub fn usable(&self, h: &Hero, c: &Discipline) -> bool {
        h.hp > 0 && (h.hp < h.max_hp || self.remedy && h.health.sick || self.recovery(h, c) > 0)
    }
}
impl Game {
    pub fn acting_companion(&self) -> Option<&Member> {
        let Context::Dungeon(r) = &self.context else {
            return None;
        };
        let battle = r.encounter.as_ref()?;
        if battle.wiped() {
            return None;
        }
        let index = battle.actor().checked_sub(crate::encounter::FIRST_ALLY)?;
        self.company.as_ref()?.active().nth(usize::from(index))
    }
    fn consume(&mut self, b: &Book, t: &Tonic) -> Result<Event, Error> {
        let c = b
            .classes
            .iter()
            .find(|c| c.id == self.hero.class)
            .ok_or(Error::InvalidDefinition)?;
        if !t.usable(&self.hero, c) {
            return Err(Error::Unavailable);
        }
        if t.remedy {
            self.hero.health.sick = false;
        }
        let points = t.recovery(&self.hero, c);
        self.hero.recover(c, points);
        let hp = self.hero.heal(t.healing);
        Ok(if points == 0 {
            Event::Drank(hp)
        } else {
            Event::Restored(hp, points)
        })
    }
    pub const REST_SECONDS: u32 = 28_800;
    /// Normal realms recover a fallen solo character without expedition spoils.
    pub fn revive(&mut self, book: &Book) -> Result<(), Error> {
        if !matches!(self.context, Context::Fallen) {
            return Err(Error::Unavailable);
        }
        recovery::rally(&mut self.hero, self.company.as_mut(), book, false)?;
        self.return_home(book)?;
        Ok(())
    }
    pub fn new(home: String, hero: Hero, seed: u64, book: &Book) -> Self {
        let mut opportunities = Stream::new(seed);
        Self {
            version: 2,
            inventory: None,
            company: None,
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
            || run.encounter.is_some()
            || run.battle.as_ref().is_some_and(|b| b.quick_spent)
        {
            return None;
        }
        let id = self.pack.last()?;
        let class = book.classes.iter().find(|c| c.id == self.hero.class)?;
        book.tonics
            .iter()
            .find(|t| t.id == *id && t.usable(&self.hero, class))
    }
    /// Project only the current field contact. Use the same interaction,
    /// fever and stabilization rules on a disposable copy.
    pub fn preview_force(&self, book: &Book) -> Option<(u8, i16, String)> {
        let Context::Dungeon(run) = &self.context else {
            return None;
        };
        if run.encounter.is_some() || !run.contact(book)?.actions.contains(&Verb::Force) {
            return None;
        }
        let slot = u8::try_from(run.rooms.get(run.position)?.objects.len()).ok()?;
        let mut copy = self.clone();
        let (Event::Interaction(out), _) = copy
            .resolve(book, Command::Interact(slot, Verb::Force), book, false)
            .ok()?
        else {
            return None;
        };
        let lead =
            crate::encounter::actor_mut(run.lead, &mut copy.hero, copy.company.as_mut()).ok()?;
        Some((slot, lead.hp, out.text))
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
        self.apply_in_realm(book, command, next, false)
    }
    pub fn apply_in_realm(
        &mut self,
        book: &Book,
        command: Command,
        next: &Book,
        hardcore: bool,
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
        if let Context::Dungeon(r) = &mut candidate.context
            && candidate.pack.len() < self.pack.len()
            && matches!(
                command,
                Command::Decide(Decision {
                    skill: Skill::Drink(_),
                    ..
                }) | Command::Drink
                    | Command::Inventory(InventoryAction::Drink(_))
            )
        {
            r.used = r.used.checked_add(1).ok_or(Error::Limit)?;
        }
        candidate.after_inventory(self, book, command)?;
        candidate.seconds = candidate.seconds.checked_add(elapsed).ok_or(Error::Limit)?;
        if events.is_empty() || !matches!(event, Event::Taken(0, None)) {
            events.push(event)
        }
        if (self.hero.hp > 0
            || matches!(&self.context,Context::Dungeon(r) if r.encounter.as_ref().is_some_and(|b|!b.wiped())))
            && candidate.hero.hp == 0
            && !matches!(&candidate.context,Context::Dungeon(r) if r.encounter.as_ref().is_some_and(|b|!b.wiped()))
        {
            events.push(Event::Downed)
        }
        if self.hero.health != candidate.hero.health {
            events.push(Event::HealthChanged(
                "Player".into(),
                self.hero.health,
                candidate.hero.health,
            ));
        }
        if let (Some(before), Some(after)) = (&self.company, &candidate.company) {
            for m in &after.members {
                if let Some(old) = before.members.iter().find(|x| x.id == m.id)
                    && old.hero.health != m.hero.health
                {
                    events.push(Event::HealthChanged(
                        m.name.clone(),
                        old.hero.health,
                        m.hero.health,
                    ));
                }
            }
        }
        if matches!(self.context, Context::Dungeon(_))
            && !matches!(candidate.context, Context::Dungeon(_))
        {
            candidate.settle_health(book, hardcore, &mut events)?;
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
        if self.hero.hp <= 0
            && !matches!(&self.context,Context::Dungeon(r) if r.encounter.as_ref().is_some_and(|b|!b.wiped() && !b.allies.is_empty()))
        {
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
                self.xp = self
                    .xp
                    .checked_add(u64::from(run.earned))
                    .ok_or(Error::Limit)?;
                if let Some(team) = &mut self.company {
                    team.award(run.earned)?;
                }
                self.pack.truncate(run.packed_at_home);
            }
            let result = if count < 3 {
                None
            } else if success {
                recovery::rally(&mut self.hero, self.company.as_mut(), book, false)?;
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
            return Ok((self.consume(book, tonic)?, elapsed));
        }
        if let Command::Company(action) = command {
            self.manage_company(book, action)?;
            return Ok((Event::Company(action), 0));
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
                if let Some(team) = &mut self.company {
                    for m in &mut team.members {
                        m.hero.rest(
                            book.classes
                                .iter()
                                .find(|c| c.id == m.hero.class)
                                .ok_or(Error::InvalidDefinition)?,
                        )
                    }
                }
                Ok((Event::Rested, Self::REST_SECONDS.into()))
            }
            (Context::Home, Command::Depart(id)) => {
                if self.load(book)? > self.capacity() {
                    return Err(Error::Limit);
                }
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
                    field: Director::new(book).place(&spec, &rooms)?,
                    alternative: if spec.followup {
                        None
                    } else {
                        spec.definition(book).and_then(|f| f.alternative)
                    },
                    battles: 0,
                    previous_patrol: vec![],
                    used: 0,
                    trail: vec![0],
                    earned: 0,
                    credited: vec![],
                    lead: 0,
                    spec,
                    keys: vec![],
                    rooms,
                    position: 0,
                    battle: None,
                    encounter: None,
                    escaped: vec![],
                    knowledge: vec![],
                    gold: 0,
                    accord: false,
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
                let mut result = if d.targets[1] == 1 && b.is_ally(d.targets[0]) {
                    b.assist(
                        d,
                        &mut self.hero,
                        self.company.as_mut().ok_or(Error::Unavailable)?,
                        book,
                    )?;
                    None
                } else {
                    let actor = crate::encounter::actor_mut(
                        b.actor(),
                        &mut self.hero,
                        self.company.as_mut(),
                    )?;
                    let class = book
                        .classes
                        .iter()
                        .find(|c| c.id == actor.class)
                        .ok_or(Error::InvalidDefinition)?;
                    b.act(
                        d,
                        TurnContext {
                            hero: actor,
                            class,
                            book,
                            rng: &mut run.combat,
                            knowledge: &mut run.knowledge,
                            pack: &mut self.pack,
                            packed: &mut run.packed_at_home,
                        },
                    )?
                };
                if !b.quick_spent && result != Some(BattleResult::Escaped) {
                    b.advance(&mut self.hero, book, &mut run.combat, self.company.as_mut())?;
                    result = if b.wiped() {
                        Some(BattleResult::Downed)
                    } else if b.living().next().is_none() {
                        Some(BattleResult::Victory)
                    } else {
                        None
                    };
                }
                if matches!(result, Some(BattleResult::Escaped | BattleResult::Victory)) {
                    recovery::rally(
                        &mut self.hero,
                        self.company.as_mut(),
                        book,
                        result == Some(BattleResult::Escaped),
                    )?;
                }
                if result == Some(BattleResult::Victory) {
                    let lead = run.rooms[run.position]
                        .enemy
                        .take()
                        .ok_or(Error::Unavailable)?;
                    run.battles = run.battles.checked_add(1).ok_or(Error::Limit)?;
                    run.boss_defeated |= lead == run.spec.boss(book);
                    run.rooms[run.position].cleared = Some(lead);
                    if let Some(p) = &book.progression {
                        run.earned = run
                            .earned
                            .checked_add(u32::from(p.encounter))
                            .ok_or(Error::Limit)?;
                    }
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
            (Context::Dungeon(run), Command::Parley) if run.can_parley(book) => {
                let family = run.spec.definition(book).ok_or(Error::InvalidDefinition)?;
                let mut text = family.accord.clone().ok_or(Error::InvalidDefinition)?;
                if book.release.version >= 6
                    && let Some(side) = &family.relief
                {
                    if run.helped(family) {
                        text.push_str(&format!(" The {} testify for you.", side.group));
                    } else if run.relief_failed(family) {
                        text.push_str(" The writ prevailed despite the failed rescue.");
                    }
                }
                let boss = run.spec.boss(book);
                let index = run
                    .rooms
                    .iter()
                    .position(|r| r.enemy.as_deref() == Some(boss))
                    .ok_or(Error::InvalidDefinition)?;
                let room = &mut run.rooms[index];
                room.enemy = None;
                room.gold = 0;
                room.tonic = None;
                run.escaped.retain(|b| usize::from(b.room) != index);
                run.accord = true;
                if let Some(p) = &book.progression {
                    run.earned = run
                        .earned
                        .checked_add(u32::from(p.encounter))
                        .ok_or(Error::Limit)?;
                }
                Ok((Event::Accord(text), 60))
            }
            (Context::Dungeon(run), Command::Lead(id))
                if run.encounter.is_none() && run.battle.is_none() =>
            {
                let team = self.company.as_ref().ok_or(Error::Unavailable)?;
                if run.lead == id || team.company.active().is_empty() {
                    return Err(Error::Unavailable);
                }
                let name = if id == 0 {
                    "Player".into()
                } else {
                    let n = id
                        .checked_sub(crate::encounter::FIRST_ALLY)
                        .ok_or(Error::Unavailable)?;
                    team.active()
                        .nth(n as usize)
                        .filter(|m| m.hero.hp > 0)
                        .ok_or(Error::Unavailable)?
                        .name
                        .clone()
                };
                run.lead = id;
                Ok((Event::Leading(name), 0))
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
                if !run.trail.contains(&position) {
                    run.trail.push(position)
                }
                let revisit = room.visited;
                if !room.visited {
                    let scout = std::iter::once(&self.hero)
                        .chain(
                            self.company
                                .iter()
                                .flat_map(|t| t.active().map(|m| &m.hero)),
                        )
                        .filter(|h| h.hp > 0)
                        .max_by_key(|h| h.check_bonus("perception", h.attributes[4]))
                        .ok_or(Error::Unavailable)?;
                    room.observe(scout, run.spec.definition(book));
                }
                room.visited = true;
                let supported = self
                    .company
                    .as_ref()
                    .is_some_and(|t| t.active().any(|m| m.hero.hp > 0));
                let save = if std::mem::take(&mut room.hazard) {
                    let lead = crate::encounter::actor_mut(
                        run.lead,
                        &mut self.hero,
                        self.company.as_mut(),
                    )?;
                    let discipline = book
                        .classes
                        .iter()
                        .find(|c| c.id == lead.class)
                        .ok_or(Error::InvalidDefinition)?;
                    let bonus =
                        lead.save_bonus(discipline, crate::Attribute::Dexterity, lead.dexterity);
                    let roll = Edge::default().check(&mut run.checks, bonus, 10);
                    if matches!(roll.degree(false), Degree::Failure | Degree::Severe) {
                        lead.hp = (lead.hp - 1).max(i16::from(supported))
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
                            b.advance(
                                &mut self.hero,
                                book,
                                &mut run.combat,
                                self.company.as_mut(),
                            )?;
                            b
                        } else {
                            let b = Encounter::begin_party(
                                position as u8,
                                exit,
                                foe,
                                run.spec.threat,
                                id == run.spec.boss(book),
                                &mut self.hero,
                                book,
                                &mut run.combat,
                                self.company.as_mut(),
                                &run.previous_patrol,
                                (
                                    run.field
                                        .as_ref()
                                        .map_or(0, |f| f.pressure(book, run.trail.len())),
                                    self.inventory.as_ref().map_or(0, |i| i.origin.initiative()),
                                ),
                            )?;
                            if book.release.version >= 6 && id != run.spec.boss(book) {
                                run.previous_patrol =
                                    b.foes.iter().map(|f| f.kind.clone()).collect();
                                run.previous_patrol.sort();
                            }
                            b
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
                let member_origin = run
                    .lead
                    .checked_sub(crate::encounter::FIRST_ALLY)
                    .and_then(|n| {
                        self.company
                            .as_ref()?
                            .active()
                            .nth(n as usize)?
                            .build
                            .as_ref()
                    })
                    .and_then(|build| book.guide.as_ref().map(|g| g.background(build)))
                    .unwrap_or_default();
                let mut help = std::collections::BTreeMap::new();
                let mut leader = None;
                if let Some(team) = &self.company {
                    for (id, name, h, kit) in
                        std::iter::once((0, "Player", &self.hero, self.inventory.as_ref())).chain(
                            team.active().enumerate().map(|(n, m)| {
                                (
                                    crate::encounter::FIRST_ALLY + n as u16,
                                    m.name.as_str(),
                                    &m.hero,
                                    Some(&m.kit),
                                )
                            }),
                        )
                    {
                        if id == run.lead {
                            leader = Some(name.to_owned());
                        } else if h.hp > 0
                            && let Some(kit) = kit
                        {
                            for skill in h.skills.keys().filter(|k| kit.trained(k)) {
                                help.entry(skill.clone()).or_insert_with(|| name.to_owned());
                            }
                        }
                    }
                }
                let supported = self
                    .company
                    .as_ref()
                    .is_some_and(|t| t.active().any(|m| m.hero.hp > 0));
                let lead =
                    crate::encounter::actor_mut(run.lead, &mut self.hero, self.company.as_mut())?;

                let origin = if run.lead == 0 {
                    self.inventory
                        .as_ref()
                        .map(|i| i.origin.clone())
                        .unwrap_or_default()
                } else {
                    member_origin
                };
                let field = usize::from(slot) == run.rooms[run.position].objects.len();
                let mut outcome = if field {
                    run.field_action(book, lead, verb, &help, &origin)?
                } else {
                    run.interact(book, lead, slot, verb, &help, &origin)?
                };
                if let Some(p) = &book.progression
                    && (outcome.discovery
                        || outcome.check.as_ref().is_some_and(|(_, _, roll)| {
                            matches!(roll.degree(false), Degree::Success | Degree::Exceptional)
                        }))
                    && !run.credited.contains(&(run.position, slot))
                {
                    run.credited.push((run.position, slot));
                    run.earned = run
                        .earned
                        .checked_add(u32::from(p.discovery))
                        .ok_or(Error::Limit)?;
                }
                if field && book.progression.is_some() && outcome.damage > 0 {
                    lead.health.sick = true;
                }
                if let Some((skill, _, _)) = &outcome.check {
                    if !field {
                        let extra = origin.adjustment(skill, run.trail.len());
                        if extra != 0 {
                            outcome.text.push_str(&format!(" Origin/traits {extra:+}."));
                        }
                        if lead.health.exhausted {
                            outcome.text.push_str(" Exhaustion -1.");
                        }
                    }
                    if supported {
                        outcome.participants = leader.map(|name| (name, help.get(skill).cloned()));
                    }
                }
                if lead.hp == 0 && supported {
                    lead.hp = 1;
                    outcome.text.push_str(" Allies stabilize the lead.");
                }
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
            (Context::Dungeon(run), Command::Abandon)
                if run.battle.is_none()
                    && run.encounter.is_none()
                    && run.rooms.iter().skip(1).any(|r| r.visited) =>
            {
                let xp = run.earned;
                self.pack.truncate(run.packed_at_home);
                self.xp = self.xp.checked_add(u64::from(xp)).ok_or(Error::Limit)?;
                if let Some(t) = &mut self.company {
                    t.award(xp)?
                }
                self.return_home(next)?;
                Ok((Event::Abandoned(xp), 0))
            }
            (Context::Dungeon(run), Command::Extract)
                if run.battle.is_none()
                    && run.encounter.is_none()
                    && (run.complete()
                        || (run.position == 0 && run.rooms.iter().skip(1).any(|r| r.visited))) =>
            {
                let completed = run.complete();
                let bounty = if completed {
                    u32::from(run.spec.bounty)
                } else {
                    0
                };
                let gold = run.gold.checked_add(bounty).ok_or(Error::Limit)?;
                let xp = run.return_xp(book)?;
                self.gold = self.gold.checked_add(u64::from(gold)).ok_or(Error::Limit)?;
                let total = self.xp.checked_add(u64::from(xp)).ok_or(Error::Limit)?;
                if let Some(team) = &mut self.company {
                    team.award(xp)?;
                    if completed {
                        team.refresh(next, total)?;
                    }
                }
                self.xp = total;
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
