//! Private Dungeon Master state. Never serialize a save directly to a client.
mod authored;
pub use authored::*;
mod board;
mod company;
pub mod dialogue;
mod progression;
pub mod quest;
mod recovery;
mod save;
mod settlement;
pub use company::*;
pub use progression::*;
use quest::{Campaign, Discovery, Quest, Requirements, StoryEffect};
pub use recovery::{Affliction, Exposure, Health};
use settlement::Exit;
pub use settlement::{ExpeditionRecord, Receipt};
mod director;
pub use director::*;
mod world;
pub use world::*;
mod field;
pub use field::*;
pub mod forge;
pub use forge::*;
mod inventory;
use crate::encounter::{Encounter, Knowledge, TurnContext};
pub use board::{Board, Opportunity};
pub use inventory::*;
mod discovery;
mod generation;
mod inhabitants;
mod layout;
use crate::{
    combat::*,
    resolution::{Degree, Edge, Roll, Stream},
};
pub use discovery::*;
pub use inhabitants::*;
pub use layout::{
    Barrier, Connection, Direction, Passage, Place, Room, RoomPlan, connections, construct,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    #[serde(default)]
    pub shelter: bool,
    #[serde(default)]
    pub obscured: bool,
    #[serde(default)]
    pub features: Vec<String>,
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub descriptions: Vec<ConditionalText>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub version: u32,
    pub creation_version: u32,
    pub sizes: Vec<[u8; 2]>,
    pub board_tiers: Vec<u8>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tonic {
    pub treats: Option<u8>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub restore: u8,
    pub id: String,
    pub name: String,
    pub healing: u8,
}
#[derive(Debug, Serialize)]
pub struct Book {
    pub npcs: Vec<dialogue::Person>,
    pub dialogue: Vec<dialogue::Script>,
    pub quests: Vec<Quest>,
    pub campaigns: Vec<Campaign>,
    pub adventures: Vec<Adventure>,
    pub guide: Guide,
    pub entities: Vec<Entity>,
    pub incidents: Vec<Incident>,
    pub settings: Vec<Setting>,
    pub sites: Vec<Site>,
    pub director: Settings,
    pub forge: Forge,
    pub progression: Progression,
    pub recruitment: Recruitment,
    pub market: Market,
    pub goods: Vec<Good>,
    pub treasures: Vec<Treasure>,
    pub families: Vec<Family>,
    pub tonics: Vec<Tonic>,
    pub tavern: Location,
    pub release: Release,
    pub classes: Vec<Discipline>,
    pub gear: Vec<Gear>,
    pub enemies: Vec<Enemy>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestTerms {
    #[serde(rename = "employer", default, skip_serializing_if = "Option::is_none")]
    pub source: Option<u32>,
    pub incident: String,
    pub setting: String,
    pub goal: Goal,
    pub targets: Vec<String>,
    pub followup: bool,
    pub bounty: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<QuestTerms>,
    pub level: u8,
    pub family: String,
    pub name: String,
    pub seed: u64,
    pub size: u8,
    pub threat: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expedition {
    findings: Vec<String>,
    pub opened: Vec<(usize, u8)>,
    pub company_percent: u16,
    pub luck_used: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative: Option<Alternative>,
    #[serde(default)]
    pub battles: u16,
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
    /// Set during a catalogue upgrade if the accepted bonus changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agreed_bonus: Option<u16>,
    pub spec: Destination,
    #[serde(default)]
    pub keys: Vec<Key>,
    pub rooms: Vec<Room>,
    pub position: usize,

    #[serde(default)]
    pub encounter: Option<Box<Encounter>>,
    #[serde(default)]
    pub groups: Vec<Group>,
    pub engaged: Option<usize>,
    pub paths: Vec<Connection>,
    pub activity: Vec<Activity>,
    pub(crate) reactions: Stream,
    #[serde(default)]
    pub knowledge: Knowledge,
    pub gold: u32,
    pub saves: [u8; 2],
    packed_at_home: usize,
    combat: Stream,
    checks: Stream,
}
impl Expedition {
    fn challenge(&self) -> crate::encounter::Challenge {
        crate::encounter::Challenge {
            level: self.spec.level(),
            threat: self.spec.threat(),
            company_percent: self.company_percent,
            seed: self.spec.seed(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Context {
    Home,
    Dungeon(Box<Expedition>),
    Fallen,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "save::Saved")]
pub struct Game {
    pub story: dialogue::Knowledge,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<Household>,
    pub inventory: Inventory,
    pub record: ExpeditionRecord,
    board: Board,
    pub version: u32,
    pub release: u32,
    pub hero: Hero,
    pub context: Context,
    pub pack: Vec<String>,
    pub gold: u64,
    pub xp: u64,
    pub seconds: u64,
    opportunities: Stream,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Command {
    Arrive,
    Talk(u32),
    Reply(String),
    Leave,
    Parley,
    Lead(u16),
    Company(CompanyAction),
    Inventory(InventoryAction),
    Depart(u32),
    Story(u32),
    Walk(Direction),
    Wait,
    Engage(usize),
    Retreat(Direction),
    Interact(u8, Verb),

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
    Waited,
    Dialogue(Option<Roll>),
    Open(tactics::Service),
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
    },

    Combat(Option<BattleResult>, Vec<Record>),
    Victory(Box<Encounter>),
    Pocketed(Key),
    Taken(u16, Option<String>),
    Packed {
        gold: u16,
        #[serde(default)]
        items: Vec<(String, u16)>,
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
        #[serde(default)]
        explored: bool,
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
    pub fn cures(&self, h: &Hero) -> bool {
        h.hp > 0
            && self
                .treats
                .is_some_and(|id| h.health.condition.is_some_and(|c| c.0 == id))
    }
    pub fn description(&self, b: &Guide) -> String {
        let mut text = if self.healing > 0 {
            format!("Restores up to {} HP.", self.healing)
        } else {
            String::new()
        };
        if let Some(c) = self.treats.and_then(|id| b.condition(id)) {
            text.push_str(&format!(" Cures {} even at full HP.", c.name));
        }
        if self.restore > 0 {
            text.push_str(&format!(
                " Restores up to {} resource points.",
                self.restore
            ));
        }
        text.trim_start().to_owned()
    }
    pub fn outcome(&self, h: &Hero, c: &Discipline) -> TreatmentOutcome {
        if h.hp <= 0 {
            return TreatmentOutcome::default();
        }
        TreatmentOutcome {
            hp: self
                .healing
                .min(u8::try_from(h.max_hp.saturating_sub(h.hp)).unwrap_or(u8::MAX)),
            points: self.restore.min(h.capacity(c).saturating_sub(h.points)),
            cure: self.cures(h),
        }
    }
    pub fn usable(&self, h: &Hero, c: &Discipline) -> bool {
        self.outcome(h, c) != TreatmentOutcome::default()
    }
}
#[derive(Default, PartialEq, Eq)]
pub struct TreatmentOutcome {
    pub hp: u8,
    pub points: u8,
    pub cure: bool,
}
impl Game {
    pub const SAVE_VERSION: u32 = 16;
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
    fn consume(hero: &mut Hero, b: &Book, t: &Tonic) -> Result<Event, Error> {
        let c = b
            .classes
            .iter()
            .find(|c| c.id == hero.class)
            .ok_or(Error::InvalidDefinition)?;
        let result = t.outcome(hero, c);
        if result == TreatmentOutcome::default() {
            return Err(Error::Unavailable);
        }
        if result.cure {
            hero.health.condition = None;
        }
        let points = result.points;
        hero.recover(c, points);
        let hp = hero.heal(result.hp);
        Ok(if points == 0 {
            Event::Drank(hp)
        } else {
            Event::Restored(hp, points)
        })
    }
    pub const REST_SECONDS: u32 = 28_800;
    pub fn new(hero: Hero, seed: u64, book: &Book) -> Self {
        let mut opportunities = Stream::new(seed);
        Self {
            version: Self::SAVE_VERSION,
            story: dialogue::Knowledge::new(seed),
            inventory: Inventory::default(),
            record: ExpeditionRecord::default(),
            company: None,
            release: book.release.version,
            board: Board::generate(&mut opportunities, book, 0, hero.level, &[]),
            hero,
            context: Context::Home,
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
        if self.hero.hp <= 0 || run.encounter.is_some() {
            return None;
        }
        let id = self.pack.last()?;
        let class = book.classes.iter().find(|c| c.id == self.hero.class)?;
        book.tonics
            .iter()
            .find(|t| t.id == *id && t.usable(&self.hero, class))
    }
    /// Project known costs without forecasting a check or revealing a hidden trap.
    pub fn preview_force(&self, b: &Book, slot: usize) -> Option<(i16, String)> {
        let Context::Dungeon(run) = &self.context else {
            return None;
        };
        if run.encounter.is_some() || !run.actions(b, slot)?.contains(&Verb::Force) {
            return None;
        }
        let obj = run.rooms.get(run.position)?.objects.get(slot)?;
        b.entity(&obj.id)?.force.as_ref()?;
        let mut projected = self.clone();
        let points =
            crate::encounter::actor_mut(run.lead, &mut projected.hero, projected.company.as_mut())
                .ok()?
                .points;
        let (Event::Interaction(_), _) = projected
            .resolve(
                b,
                Command::Interact(u8::try_from(slot).ok()?, Verb::Force),
                false,
            )
            .ok()?
        else {
            return None;
        };
        let lead =
            crate::encounter::actor_mut(run.lead, &mut projected.hero, projected.company.as_mut())
                .ok()?;
        let mut effect = match points.saturating_sub(lead.points) {
            0 => String::new(),
            1 => "Costs 1 resource point.".to_owned(),
            n => format!("Costs {n} resource points."),
        };
        if !run.quest_complete() && run.relevant_force(&run.rooms[run.position], slot) {
            effect.push_str(" No extra prize for forced work.")
        }
        if let Some(c) = lead.health.active(b) {
            effect.push_str(&format!(" {}. Attacks {:+}.", c.name, c.attack));
        }
        if effect.is_empty() {
            effect.push_str("You risk injury.")
        }
        let effect = effect.trim().to_owned();
        Some((lead.hp, effect))
    }
    /// Resolve on a bounded copy so any validation or arithmetic failure also rolls back RNG.
    pub fn apply(&mut self, book: &Book, command: Command) -> Result<Vec<Event>, Error> {
        self.apply_in_realm(book, command, false)
    }
    pub fn apply_in_realm(
        &mut self,
        book: &Book,
        command: Command,

        hardcore: bool,
    ) -> Result<Vec<Event>, Error> {
        if self.version != Self::SAVE_VERSION || self.release != book.release.version {
            return Err(Error::InvalidDefinition);
        }
        let mut candidate = self.clone();
        // Keep the last turn visible on reconnect, until a command is accepted.
        if let Context::Dungeon(run) = &mut candidate.context {
            run.activity.clear();
        }
        // A direct gameplay request also skips the introduction on acceptance.
        candidate.story.opening = false;
        if !matches!(command, Command::Company(CompanyAction::Advance(..))) {
            candidate.story.tutor = false;
        }
        if matches!(command, Command::Arrive) {
            if !self.story.opening || self.context != Context::Home {
                return Err(Error::Unavailable);
            }
            *self = candidate;
            return Ok(vec![]);
        }
        if self.story.conversation.is_some()
            || matches!(
                command,
                Command::Talk(_) | Command::Reply(_) | Command::Leave
            )
        {
            let reply = matches!(command, Command::Reply(_));
            let event = candidate.speak(book, command)?;
            let mut events = vec![];
            if reply
                && (candidate.story.decisions != self.story.decisions
                    || candidate.story.quests != self.story.quests
                    || candidate.story.attempts != self.story.attempts
                    || candidate.story.claims != self.story.claims)
            {
                candidate.field_response(self, book, &Command::Wait, &event, &mut events)?;
            }
            events.push(event);
            *self = candidate;
            return Ok(events);
        }
        let mut events = vec![];
        if matches!(command, Command::Take)
            && let Context::Dungeon(run) = &mut candidate.context
            && let Some(f) = run.spec.definition(book)
            && let Some(room) = run.rooms.get_mut(run.position)
        {
            for o in &mut room.objects {
                if o.state.is_some() {
                    continue;
                }
                let def = f
                    .objects
                    .iter()
                    .find(|d| d.id == o.id)
                    .ok_or(Error::InvalidDefinition)?;
                if o.safe_loot(def, &run.keys) {
                    room.gold = room
                        .gold
                        .checked_add(u16::from(o.reward))
                        .ok_or(Error::Limit)?;
                    if let Some(key) = o.key.take() {
                        run.keys.push(key.clone());
                        events.push(Event::Pocketed(key))
                    }
                    o.collected = true;
                    o.tried.push(Verb::Loot);
                }
                if o.open
                    && !o.collected
                    && def.kind == Kind::BookPage
                    && !o.locked
                    && o.hazard.is_none()
                {
                    let key = o.key.take().ok_or(Error::InvalidDefinition)?;
                    run.keys.push(key.clone());
                    o.collected = true;
                    events.push(Event::Pocketed(key));
                }
            }
        }
        let command = if let Command::Retreat(dir) = command {
            if !candidate.can_enter(book, dir) {
                return Err(Error::Unavailable);
            }
            let Context::Dungeon(r) = &mut candidate.context else {
                return Err(Error::Unavailable);
            };
            let exit = r
                .rooms
                .iter()
                .position(|q| q.visited && q.at == r.rooms[r.position].at.step(dir))
                .ok_or(Error::Unavailable)?;
            let battle = r.encounter.as_mut().ok_or(Error::Unavailable)?;
            battle.exit = exit;
            Command::Decide(tactics::Decision {
                encounter: battle.room,
                skill: tactics::Skill::Flee,
                targets: [0, 0],
            })
        } else {
            candidate.combat_drink(command)?
        };
        let drinking = matches!(
            command,
            Command::Decide(Decision {
                skill: Skill::Drink(_),
                ..
            }) | Command::Drink
                | Command::Inventory(InventoryAction::Drink(..))
        );
        let (event, elapsed) = candidate.resolve(book, command.clone(), !events.is_empty())?;
        if let Context::Dungeon(r) = &mut candidate.context
            && candidate.pack.len() < self.pack.len()
            && drinking
        {
            r.used = r.used.checked_add(1).ok_or(Error::Limit)?;
        }
        if !matches!(event, Event::Victory(_)) {
            candidate.after_inventory(self, book, &command)?;
        }
        candidate.field_response(self, book, &command, &event, &mut events)?;
        // Observe only opponents shown in an encounter. The expedition still owns
        // combat previews, so memories cannot change later attack calculations.
        for state in [&self.context, &candidate.context] {
            if let Context::Dungeon(run) = state
                && let Some(battle) = &run.encounter
            {
                for foe in &battle.foes {
                    candidate.story.enemies.entry(foe.kind.clone()).or_default();
                }
            }
        }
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
            candidate.finish_recovery(book, hardcore, &mut events)?;
        }
        *self = candidate;
        Ok(events)
    }
    /// Finish an already decided battle at a validated save upgrade boundary.
    /// Earlier saves could retain the encounter after a decisive counter on
    /// re-entry. No further action, attack roll or simulated time is due.
    pub fn resolve_pending_victory(&mut self, book: &Book) -> Result<Option<Event>, Error> {
        let Context::Dungeon(run) = &self.context else {
            return Ok(None);
        };
        let Some(battle) = &run.encounter else {
            return Ok(None);
        };
        if battle.wiped() || battle.living().next().is_some() {
            return Ok(None);
        }
        if !self.valid_world(book) || battle.foes.is_empty() {
            return Err(Error::InvalidDefinition);
        }
        let mut candidate = self.clone();
        let Context::Dungeon(run) = &mut candidate.context else {
            return Err(Error::InvalidDefinition);
        };
        let victory = run.encounter.take().ok_or(Error::InvalidDefinition)?;
        let event = candidate.victory(book, victory)?;
        *self = candidate;
        Ok(Some(event))
    }

    fn victory(&mut self, book: &Book, battle: Box<Encounter>) -> Result<Event, Error> {
        let Context::Dungeon(run) = &mut self.context else {
            return Err(Error::Unavailable);
        };
        recovery::rally(&mut self.hero, self.company.as_mut(), book, false)?;
        let index = run.engaged.take().ok_or(Error::InvalidDefinition)?;
        let group = &mut run.groups[index];
        group.resolution = GroupResolution::Victory;
        run.battles = run.battles.checked_add(1).ok_or(Error::Limit)?;
        if let Some(key) = run
            .spec
            .adventure(book)
            .and_then(|a| a.rooms.iter().find(|c| c.at == run.rooms[group.home].at))
            .and_then(|c| c.victory.as_ref())
        {
            self.story.decisions.insert(key.clone());
        }
        run.earned = run
            .earned
            .checked_add(u32::from(book.progression.encounter))
            .ok_or(Error::Limit)?;
        self.place_treasure(book, Some(Find::Victory(index)))?;
        Ok(Event::Victory(battle))
    }

    fn resolve(
        &mut self,
        book: &Book,
        command: Command,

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
            let event = if count == 3 {
                let fate = if success {
                    Fate::Stabilized
                } else {
                    Fate::Died
                };
                self.settle(book, Exit::Defeat(fate, roll))?
            } else {
                Event::Saved {
                    roll,
                    result: None,
                    saves,
                }
            };
            return Ok((event, 6));
        }
        if matches!(command, Command::Drink) {
            let tonic = self.available_tonic(book).ok_or(Error::Unavailable)?;
            let Context::Dungeon(run) = &mut self.context else {
                return Err(Error::Unavailable);
            };
            self.pack.pop();
            run.packed_at_home = run.packed_at_home.min(self.pack.len());
            let elapsed = 60;
            return Ok((Self::consume(&mut self.hero, book, tonic)?, elapsed));
        }
        if let Command::Company(action) = command {
            self.manage_company(book, action)?;
            return Ok((Event::Company(action), 0));
        }
        if let Command::Inventory(op) = command {
            return self.manage(book, op);
        }
        let (mut items, remaining) = if matches!(command, Command::Take) {
            self.collect_all(book)?
        } else {
            (vec![], false)
        };
        let units = items.iter().map(|(_, n)| *n).sum::<u16>();
        let fits = self.load(book)? < self.capacity();
        let story = if let Command::Story(id) = command {
            let a = book
                .adventures
                .iter()
                .find(|v| v.id == id && v.available(self, book))
                .ok_or(Error::Unavailable)?;
            Some(a.mission(self.opportunities.fork().seed()))
        } else {
            None
        };
        let posting = if let Command::Depart(id) = command
            && id >= self.board.next
        {
            self.postings(book)
                .into_iter()
                .chain(self.destinations(book))
                .find(|e| e.id == id)
                .map(|e| e.spec)
        } else {
            None
        };
        if let Command::Walk(dir) = command
            && !self.can_enter(book, dir)
        {
            return Err(Error::Unavailable);
        }
        let work = if let Command::Interact(slot, _) = command
            && let Context::Dungeon(run) = &self.context
            && run.encounter.is_none()
            && let Some(index) =
                usize::from(slot).checked_sub(run.rooms[run.position].objects.len())
        {
            self.field_actions(book).nth(index)
        } else {
            None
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
            (Context::Home, Command::Depart(id) | Command::Story(id)) => {
                if self.load(book)? > self.capacity() {
                    return Err(Error::Limit);
                }
                let spec = if let Some(spec) = story {
                    spec
                } else {
                    Destination::Generated(
                        self.board
                            .entries
                            .iter()
                            .find(|entry| entry.id == id)
                            .map(|entry| entry.spec.clone())
                            .or(posting)
                            .ok_or(Error::Unavailable)?,
                    )
                };
                // Keep the issued seed for the initial visit. Later visits draw
                // fresh geography independently of the previous outcome or pay.
                let subsequent_visit = self.record.receipt.is_some();
                self.record.archive();

                let mut spec = spec;
                if let Destination::Generated(s) = &mut spec
                    && !s.has_quest()
                {
                    // Direct visits already previewed the next draw. A saved
                    // board entry without a job instead needs a fresh seed.
                    let seed = self.opportunities.fork().seed();
                    if id < self.board.next {
                        s.seed = seed;
                    }
                }
                let mut rooms = match spec.generated() {
                    Some(s) if s.has_quest() && subsequent_visit => {
                        layout::visit(book, s, self.opportunities.fork().seed())?
                    }
                    _ => spec.construct(book)?,
                };
                let paths = connections(&rooms, spec.definition(book))?;
                let mut cleared = vec![];
                if let Some(a) = spec.adventure(book) {
                    if let Some(id) = a.assignment {
                        self.story.quests.entry(id).or_insert(None);
                    }
                    for (i, r) in rooms.iter_mut().enumerate() {
                        let c = a
                            .rooms
                            .iter()
                            .find(|c| c.id == r.archetype)
                            .ok_or(Error::InvalidDefinition)?;
                        if c.victory
                            .as_ref()
                            .is_some_and(|k| self.story.decisions.contains(k))
                        {
                            cleared.push(i);
                        }
                        if let Some(item) = &c.item
                            && c.unique
                                .is_none_or(|id| !self.owned_stacks().any(|s| s.unique == Some(id)))
                        {
                            self.inventory.insert(
                                book,
                                Stack {
                                    unique: c.unique,
                                    item: item.clone(),
                                    key: 0,
                                    roll: None,
                                    worn: None,
                                    room: Some(i),
                                    count: 1,
                                    found: true,
                                },
                            )?;
                        }
                    }
                }
                let mut root = Stream::new(spec.seed() ^ 0xc4b19635);
                let spawns: Vec<_> = rooms
                    .iter_mut()
                    .enumerate()
                    .filter_map(|(i, r)| Some((i, r.enemy.take()?)))
                    .collect();
                let mut run = Expedition {
                    agreed_bonus: None,
                    findings: vec![],
                    opened: vec![],
                    company_percent: Director::new(book)
                        .company_percent(self.hero.level, self.company.as_ref()),
                    luck_used: false,
                    alternative: spec
                        .generated()
                        .filter(|s| s.quest.as_ref().is_some_and(|q| q.goal == Goal::Explore))
                        .and_then(|s| s.definition(book)?.alternative),
                    battles: 0,
                    used: 0,
                    trail: vec![0],
                    earned: 0,
                    credited: vec![],
                    lead: 0,
                    spec,
                    keys: vec![],
                    rooms: rooms.into_iter().map(|r| r.room).collect(),
                    position: 0,

                    encounter: None,
                    paths,
                    groups: vec![],
                    engaged: None,
                    activity: vec![],
                    reactions: Stream::new(root.seed() ^ 0x1ac4),
                    knowledge: vec![],
                    gold: 0,
                    saves: [0; 2],
                    packed_at_home: self.pack.len(),
                    combat: root.fork(),
                    checks: root.fork(),
                };
                for (i, id) in spawns {
                    run.place_group(book, i, &id)?;
                    if cleared.contains(&i) {
                        let group = run.groups.last_mut().ok_or(Error::InvalidDefinition)?;
                        group.resolution = GroupResolution::Victory;
                        group.members.clear();
                    }
                }
                self.context = Context::Dungeon(Box::new(run));
                Ok((Event::Departed, 0))
            }
            (Context::Dungeon(run), Command::Wait) if run.encounter.is_none() => {
                Ok((Event::Waited, 60))
            }
            (Context::Dungeon(run), Command::Engage(i))
                if run.encounter.is_none()
                    && run.groups.get(i).is_some_and(|g| {
                        g.present()
                            && g.location == run.position
                            && g.attitude != Attitude::Friendly
                    }) =>
            {
                run.groups[i].attitude = Attitude::Hostile;
                Ok((Event::Waited, 0))
            }
            (Context::Dungeon(run), Command::Decide(d)) => {
                let mut b = run.encounter.take().ok_or(Error::Unavailable)?;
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
                for (id, element, affinity) in &run.knowledge {
                    if b.foes.iter().any(|f| f.kind == *id) {
                        let facts = self.story.enemies.entry(id.clone()).or_default();
                        if !facts.contains(&(*element, *affinity)) {
                            facts.push((*element, *affinity));
                        }
                    }
                }
                b.settle_defeats(&mut self.hero, self.company.as_mut(), book)?;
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
                if result == Some(BattleResult::Victory) {
                    return Ok((self.victory(book, b)?, 6));
                }
                let event = Event::Combat(result, b.log.iter().copied().collect());
                b.restore_log(previous);
                let elapsed = if b.quick_spent && result.is_none() {
                    0
                } else {
                    6
                };
                if result == Some(BattleResult::Escaped) {
                    recovery::rally(&mut self.hero, self.company.as_mut(), book, true)?;
                    if !run.neighbors(run.position).contains(&b.exit) || !run.rooms[b.exit].visited
                    {
                        return Err(Error::Unavailable);
                    }
                    run.position = b.exit;
                    run.groups[run.engaged.take().ok_or(Error::InvalidDefinition)?].suspended =
                        Some(b);
                } else {
                    run.encounter = Some(b)
                }
                Ok((event, elapsed))
            }
            (Context::Dungeon(run), Command::Parley) if run.can_parley(book) => {
                let family = run.spec.definition(book).ok_or(Error::InvalidDefinition)?;
                let mut text = family.accord.clone().ok_or(Error::InvalidDefinition)?;
                if let Some(side) = &family.relief {
                    if run.helped(family) {
                        text.push_str(&format!(" The {} testify for you.", side.group));
                    } else if run.relief_failed(family) {
                        text.push_str(" The writ prevailed despite the failed rescue.");
                    }
                }
                let guard = run
                    .groups
                    .iter_mut()
                    .find(|g| g.guardian && g.present())
                    .ok_or(Error::Unavailable)?;
                guard.resolution = GroupResolution::Peace;
                guard.suspended = None;
                guard.members.clear();
                run.rooms[guard.home].gold = 0;
                run.rooms[guard.home].tonic = None;
                run.earned = run
                    .earned
                    .checked_add(u32::from(book.progression.encounter))
                    .ok_or(Error::Limit)?;
                Ok((Event::Accord(text), 60))
            }
            (Context::Dungeon(run), Command::Lead(id)) if run.encounter.is_none() => {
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
            (Context::Dungeon(run), Command::Walk(dir)) if run.encounter.is_none() => {
                if !run.can_walk(dir) {
                    return Err(Error::Unavailable);
                }
                let at = run
                    .rooms
                    .get(run.position)
                    .ok_or(Error::InvalidDefinition)?
                    .at
                    .step(dir);

                let position = run
                    .rooms
                    .iter()
                    .position(|r| r.at == at)
                    .ok_or(Error::Unavailable)?;

                run.position = position;
                if !run.trail.contains(&position) {
                    run.trail.push(position)
                }

                let room = &mut run.rooms[position];
                let revisit = room.visited;
                if !room.visited {
                    let mut perception = None;
                    for scout in std::iter::once(&self.hero)
                        .chain(
                            self.company
                                .iter()
                                .flat_map(|t| t.active().map(|m| &m.hero)),
                        )
                        .filter(|h| h.hp > 0)
                    {
                        perception = perception.max(Some(book.guide.perception(scout)?));
                    }
                    room.observe(
                        perception.ok_or(Error::Unavailable)?,
                        run.spec.definition(book),
                    );
                }
                room.visited = true;
                if let Some(a) = run.spec.adventure(book)
                    && let Some(n) = a
                        .rooms
                        .iter()
                        .find(|c| c.id == room.archetype)
                        .and_then(|c| c.discovery)
                    && self.story.discoveries.insert(n)
                {
                    run.findings.push(book.discovery_text(n)?);
                }
                Ok((
                    Event::Arrived {
                        revisit,
                        noticed: !revisit && room.clue,
                    },
                    300,
                ))
            }
            (Context::Dungeon(run), Command::Interact(slot, verb)) if run.encounter.is_none() => {
                let origin = if run.lead == 0 {
                    self.hero.origin.clone()
                } else {
                    let index = run
                        .lead
                        .checked_sub(crate::encounter::FIRST_ALLY)
                        .ok_or(Error::Unavailable)?;
                    let member = self
                        .company
                        .as_ref()
                        .and_then(|t| t.active().nth(index as usize))
                        .ok_or(Error::Unavailable)?;
                    member.hero.origin.clone()
                };
                let mut help = std::collections::BTreeMap::new();
                let mut leader = None;
                if let Some(team) = &self.company {
                    for (id, name, h) in std::iter::once((0, "Player", &self.hero)).chain(
                        team.active().enumerate().map(|(n, m)| {
                            (
                                crate::encounter::FIRST_ALLY + n as u16,
                                m.name.as_str(),
                                &m.hero,
                            )
                        }),
                    ) {
                        if id == run.lead {
                            leader = Some(name.to_owned());
                        } else if h.hp > 0 {
                            for skill in h.skills.keys().filter(|k| h.trained(k)) {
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

                let prior_condition = lead.health.condition;
                let mut outcome = if let Some(w) = work {
                    let mut out = Outcome::new(verb);
                    if verb == w.verb
                        && let Some(test) = &w.check
                    {
                        let index = *book
                            .guide
                            .attributes
                            .get(&test.skill)
                            .ok_or(Error::InvalidDefinition)?;
                        run.roll_check(
                            lead,
                            &origin,
                            &help,
                            (&test.skill, index, test.dc),
                            &mut out,
                        );
                    }
                    w.perform(&mut self.story, &mut self.gold, verb, out)?
                } else {
                    run.interact(book, lead, slot, verb, &help, &origin)?
                };
                // Field work already records a permanent decision. Only fixed
                // objects need a separate cross-visit discovery receipt.
                if outcome.earns_credit()
                    && !run.credited.contains(&(run.position, slot))
                    && match (
                        &run.spec,
                        run.rooms[run.position].objects.get(usize::from(slot)),
                    ) {
                        (Destination::Authored { id, .. }, Some(object)) => {
                            self.story.credits.insert((*id, object.id.clone()))
                        }
                        _ => true,
                    }
                {
                    run.credited.push((run.position, slot));
                    run.earned = run
                        .earned
                        .checked_add(u32::from(book.progression.discovery))
                        .ok_or(Error::Limit)?;
                }
                if outcome.trap_save.is_none() && outcome.damage > 0 {
                    let mut loss = format!("Lost {} HP.", outcome.damage);
                    if prior_condition == lead.health.condition
                        && let Some(c) = lead.health.active(book)
                    {
                        loss.push_str(&format!(" {} persists. Attacks {:+}.", c.name, c.attack));
                    }
                    outcome.followup.push(loss);
                }
                if let Some((skill, _, _)) = &outcome.check {
                    let adjustment = origin.adjustment(skill, run.trail.len());
                    if adjustment != 0 {
                        let subject = skill.replace('_', " ");
                        outcome.followup.push(format!(
                            "Roll includes background {adjustment:+} to {subject}."
                        ));
                    }
                }
                if supported {
                    outcome.participants = leader.map(|name| {
                        (
                            name,
                            outcome
                                .check
                                .as_ref()
                                .and_then(|(skill, _, _)| help.get(skill).cloned()),
                        )
                    });
                }
                if lead.hp == 0 && supported {
                    lead.hp = 1;
                    outcome.text.push_str(" Allies stabilize the lead.");
                }
                Ok((
                    Event::Interaction(outcome),
                    if work.is_some() && verb != Verb::Examine {
                        60
                    } else {
                        0
                    },
                ))
            }
            (Context::Dungeon(run), command @ (Command::Take | Command::TakeGold))
                if run.encounter.is_none() =>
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
                let remaining =
                    remaining || room.tonic.is_some() && matches!(command, Command::Take);
                if let Some(id) = &tonic {
                    items.push((
                        book.tonics
                            .iter()
                            .find(|t| &t.id == id)
                            .ok_or(Error::InvalidDefinition)?
                            .name
                            .clone(),
                        1,
                    ));
                }
                if !items.is_empty() || remaining {
                    return Ok((
                        Event::Packed {
                            items,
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
                if run.encounter.is_none() && run.rooms.iter().skip(1).any(|r| r.visited) =>
            {
                Ok((self.settle(book, Exit::Abandon)?, 0))
            }
            (Context::Dungeon(run), Command::Extract) if run.encounter.is_none() => {
                Ok((self.settle(book, Exit::Extract)?, 0))
            }
            _ => Err(Error::Unavailable),
        }
    }
}

impl Game {
    pub fn services(&self) -> Vec<tactics::Service> {
        use tactics::Service::*;
        if self.context != Context::Home {
            return vec![];
        }
        let mut services = vec![Board, Rest, Sheet];
        if self.company.is_some() {
            services.push(Recruit);
        }
        services.push(Merchant);
        if !self.hero.origin.race.is_empty()
            || !self.story.quests.is_empty()
            || !self.story.discoveries.is_empty()
            || self.record.receipt.is_some()
            || !self.record.previous.is_empty()
            || !self.record.memorials.is_empty()
        {
            services.push(Journal);
        }
        services
    }
}
