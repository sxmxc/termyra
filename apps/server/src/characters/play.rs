//! Lock order is character then context. The prior revision identifies a single
//! decision, including retries across socket replacement or lost replies.
mod catalogue;
mod inspection;
mod inventory;
#[cfg(feature = "preview")]
pub use inventory::{bag, project_bag, project_company};
mod scene;
use super::*;
use engine::{adventure::*, combat::Hero};
#[cfg(feature = "preview")]
pub use inspection::report;
use protocol::play::{Move, Scene};
#[cfg(feature = "preview")]
pub use scene::project;

pub struct World {
    book: Book,
    digest: Vec<u8>,
    realm: String,
}
fn json<T: Serialize>(v: &T) -> Result<String, Error> {
    serde_json::to_string(v).map_err(|_| Error::Unavailable)
}
fn decode<T: serde::de::DeserializeOwned>(v: &str) -> Result<T, Error> {
    serde_json::from_str(v).map_err(|_| Error::Unavailable)
}
impl World {
    pub fn discipline(&self, id: &str) -> Option<&engine::combat::Discipline> {
        self.book.classes.iter().find(|c| c.id == id)
    }
    pub async fn load(pool: &PgPool, realm: &str, book: Book) -> Result<Self, Error> {
        let digest = catalogue::register(pool, realm, &book).await?;
        Ok(Self {
            realm: realm.into(),
            book,
            digest,
        })
    }
}

#[derive(sqlx::FromRow)]
struct Save {
    revision: i64,
    state: String,
    events: String,
    unchanged_sightings: Vec<i16>,
    release: Vec<u8>,
    checkpoint: Option<String>,
}

impl Save {
    async fn load(
        tx: &mut Tx<'_>,
        realm: &str,
        owner: i64,
        id: i64,
    ) -> Result<Option<Self>, Error> {
        // Keep all readers on the same ownership and checkpoint boundary.
        let row = sqlx::query_as(
            "SELECT s.revision,s.state::text,s.events::text,s.unchanged_sightings,s.release,
                    (SELECT h.initial_state #>> '{context,Dungeon}'
                     FROM play_history h
                     WHERE (h.realm,h.owner,h.character_id)=(s.realm,s.owner,s.character_id)
                       AND h.revision BETWEEN c.adventure_id AND s.revision AND h.initial_state IS NOT NULL
                     ORDER BY h.revision DESC LIMIT 1) AS checkpoint
             FROM play_states s JOIN characters c ON (c.realm,c.owner,c.id)=(s.realm,s.owner,s.character_id)
             WHERE s.realm=$1 AND s.owner=$2 AND s.character_id=$3"
        ).bind(realm).bind(owner).bind(id).fetch_optional(&mut **tx).await?;
        Ok(row)
    }
}

impl World {
    fn resume(&self, row: &Save) -> Result<Game, Error> {
        let mut game: Game = decode(&row.state)?;
        game.refresh_dialogue(&self.book);
        let checkpoint = match &game.context {
            Context::Dungeon(run) => row
                .checkpoint
                .as_deref()
                .map(decode::<Expedition>)
                .transpose()?
                .is_some_and(|initial| run.matches_checkpoint(&initial)),
            _ => row.checkpoint.is_none(),
        };
        if row.release != self.digest
            || !checkpoint
            || !game.valid_world(&self.book)
            || game.release != self.book.release.version
            || game.company.is_none()
            || std::iter::once(&game.hero)
                .chain(
                    game.company
                        .iter()
                        .flat_map(|t| t.members.iter().chain(&t.candidates))
                        .map(|m| &m.hero),
                )
                .any(|h| {
                    h.health.condition.is_some_and(|(id, n)| {
                        self.book.guide.condition(id).is_none_or(|c| c.attack != n)
                    })
                })
        {
            return Err(Error::Content(
                "Incompatible save. Restore a matching backup or initialize a fresh installation."
                    .into(),
            ));
        }
        Ok(game)
    }
}
impl Session<'_> {
    async fn initialize(&self, tx: &mut Tx<'_>, world: &World) -> Result<Game, Error> {
        let (snapshot, seed): (String, i64) = sqlx::query_as(
            "SELECT creation::text,hashtextextended(gen_random_uuid()::text,0) FROM characters
            WHERE realm=$1 AND owner=$2 AND id=$3 AND adventure_id IS NULL",
        )
        .bind(&world.realm)
        .bind(self.roster.owner)
        .bind(self.id)
        .fetch_one(&mut **tx)
        .await?;
        let record: super::read::CreationRecord = decode(&snapshot)?;
        if record.version != world.book.release.creation_version {
            return Err(Error::Unavailable);
        }
        let class = world
            .book
            .classes
            .iter()
            .find(|c| c.id == record.draft.build.class)
            .ok_or(Error::Unavailable)?;
        let hero = Hero::initialize(
            &record.actor,
            &record.grants,
            record.level,
            class,
            &world.book.gear,
        )
        .map_err(|_| Error::Unavailable)?;
        let mut game = Game::new(hero, seed as u64, &world.book);
        let snapshot = self.roster.snapshot(character_id(self.id)?, tx).await?;
        game.initialize_inventory(&world.book, &snapshot.inventory)
            .map_err(|_| Error::Unavailable)?;
        game.story.opening = true;
        game.hero.origin = world.book.guide.background(&record.draft.build);
        game.initialize_company(&world.book, character_id(self.id)?)
            .map_err(|_| Error::Unavailable)?;
        let state = json(&game)?;
        sqlx::query("INSERT INTO play_states VALUES ($1,$2,$3,$4,0,$5::text::jsonb,'[]')")
            .bind(&world.realm)
            .bind(self.roster.owner)
            .bind(self.id)
            .bind(&world.digest)
            .bind(&state)
            .execute(&mut **tx)
            .await?;
        sqlx::query("INSERT INTO play_history VALUES ($1,$2,$3,0,'null','[]',$4::text::jsonb)")
            .bind(&world.realm)
            .bind(self.roster.owner)
            .bind(self.id)
            .bind(state)
            .execute(&mut **tx)
            .await?;
        Ok(game)
    }
    pub async fn play(
        &self,
        world: &World,
        id: CharacterId,
        decision: Option<(i64, Move)>,
        request: u32,
    ) -> Result<(Scene, String), Error> {
        if self.roster.store.realm != world.realm || character_id(self.id)? != id {
            return Err(Error::Unavailable);
        }
        let realm = &world.realm;
        let owner = self.roster.owner;
        let mut tx = self.roster.store.pool.begin().await?;
        self.lock(&mut tx).await?;
        let row = Save::load(&mut tx, realm, owner, self.id).await?;
        let unchanged = row
            .as_ref()
            .map(|s| s.unchanged_sightings.as_slice())
            .unwrap_or_default();
        let (mut rev, mut game, mut events): (i64, Game, Vec<Event>) = match row.as_ref() {
            Some(row) => (row.revision, world.resume(row)?, decode(&row.events)?),
            None if decision.is_none() => (0, self.initialize(&mut tx, world).await?, vec![]),
            None => return Err(Error::Unavailable),
        };
        let book = &world.book;
        let (hard,active):(bool,Option<i64>)=sqlx::query_as("SELECT ruleset='hardcore_v1',adventure_id FROM characters c JOIN realms r ON r.id=c.realm WHERE realm=$1 AND owner=$2 AND c.id=$3")
            .bind(realm).bind(owner).bind(self.id).fetch_one(&mut *tx).await?;
        if active.is_some() != matches!(game.context, Context::Dungeon(_)) {
            return Err(Error::Unavailable);
        }
        let reading = decision.is_none();
        let mut previous = Vec::new();
        if let Some((expected, action)) = decision {
            if expected == rev {
                rev = rev.checked_add(1).ok_or(Error::Unavailable)?;
                let encoded = json(&action)?;
                let command = scene::command(action);
                let departing = matches!(command, Command::Depart(_) | Command::Story(_));
                previous = scene::sightings(book, &game);
                events = game
                    .apply_in_realm(book, command, hard)
                    .map_err(|_| Error::ActionUnavailable)?;
                let repeated: Vec<_> = scene::sightings(book, &game)
                    .iter()
                    .filter(|pair| previous.contains(pair))
                    .map(|(i, _)| i16::try_from(*i).map_err(|_| Error::Unavailable))
                    .collect::<Result<_, _>>()?;
                let state = json(&game)?;
                let log = json(&events)?;
                if matches!(game.context, Context::Fallen) {
                    self.roster
                        .transition(&mut tx, id, None, active, Some(self.epoch))
                        .await?;
                } else if active.is_some() != matches!(game.context, Context::Dungeon(_)) {
                    sqlx::query("UPDATE characters SET adventure_id=$4 WHERE realm=$1 AND owner=$2 AND id=$3")
                    .bind(realm).bind(owner).bind(self.id).bind(active.is_none().then_some(rev)).execute(&mut *tx).await?;
                }
                sqlx::query("INSERT INTO play_history
                    SELECT realm,owner,character_id,$4,$5::text::jsonb,$6::text::jsonb,$7::text::jsonb
                    FROM play_states WHERE realm=$1 AND owner=$2 AND character_id=$3")
                    .bind(realm).bind(owner).bind(self.id).bind(rev).bind(encoded).bind(&log)
                    .bind((departing || active.is_some() && !matches!(game.context,Context::Dungeon(_))).then_some(&state)).execute(&mut *tx).await?;
                sqlx::query("UPDATE play_states SET revision=$4,state=$5::text::jsonb,events=$6::text::jsonb,unchanged_sightings=$7 WHERE realm=$1 AND owner=$2 AND character_id=$3")
                    .bind(realm).bind(owner).bind(self.id).bind(rev).bind(state).bind(log).bind(repeated).execute(&mut *tx).await?;
            } else {
                let duplicate:bool=sqlx::query_scalar("SELECT command=$5::text::jsonb FROM play_history WHERE realm=$1 AND owner=$2 AND character_id=$3 AND revision=$4")
                    .bind(realm).bind(owner).bind(self.id).bind(rev).bind(json(&action)?).fetch_one(&mut *tx).await?;
                if expected != rev - 1 || !duplicate {
                    return Err(Error::RequestConflict);
                }
                previous = scene::sightings(book, &game)
                    .into_iter()
                    .filter(|(i, _)| i16::try_from(*i).is_ok_and(|n| unchanged.contains(&n)))
                    .collect();
            }
        }
        let mut view = scene::project_after(book, &game, rev, &events, hard, &previous)?;
        if reading {
            view.story.service = None;
        }
        // A read after handoff may recover public outcomes from this run only.
        if reading
            && matches!(view.state, protocol::play::PlayState::Expedition { .. })
            && !matches!(events.first(), Some(Event::Departed))
        {
            let previous: Vec<(String, bool)> = sqlx::query_as(
                "SELECT events::text,command='null'::jsonb FROM play_history
                 WHERE realm=$1 AND owner=$2 AND character_id=$3 AND revision<=$4
                 ORDER BY revision DESC LIMIT 5",
            )
            .bind(realm)
            .bind(owner)
            .bind(self.id)
            .bind(rev)
            .fetch_all(&mut *tx)
            .await?;
            if let protocol::play::PlayState::Expedition { exploration, .. } = &mut view.state {
                // Initial states and version transitions are replay boundaries.
                for (row, _) in previous
                    .into_iter()
                    .take_while(|(_, checkpoint)| !checkpoint)
                    .skip(1)
                {
                    let batch: Vec<Event> = decode(&row)?;
                    if matches!(batch.first(), Some(Event::Departed)) {
                        break;
                    }
                    // Menu acknowledgements contain no observations to recall.
                    if matches!(batch.as_slice(), [Event::Inventory(_) | Event::Company(_)]) {
                        continue;
                    }
                    if let Some(line) = scene::history(&batch, hard, book)
                        .pop()
                        .filter(|s| s.len() <= 160)
                    {
                        exploration.recent.insert(0, line);
                    }
                }
            }
        }
        if !view.valid() {
            return Err(Error::Unavailable);
        }
        // Verify the exact reply before making the command durable.
        let reply = protocol::roster::CharacterReply::Playing {
            request,
            scene: Box::new(view),
        };
        let text = json(&reply)?;
        if text.len() > protocol::MAX_SERVER_MESSAGE_BYTES {
            return Err(Error::Unavailable);
        }
        let protocol::roster::CharacterReply::Playing { scene, .. } = reply else {
            return Err(Error::Unavailable);
        };
        tx.commit().await?;
        Ok((*scene, text))
    }
}
