//! Lock order is character then context. The prior revision identifies a single
//! decision, including retries across socket replacement or lost replies.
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
    home: String,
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
    pub async fn load(
        pool: &PgPool,
        realm: &str,
        home: Option<&str>,
        book: Book,
    ) -> Result<Self, Error> {
        let home = home.unwrap_or(&book.release.starting_location).to_owned();
        if !book.locations.iter().any(|l| l.id == home) {
            return Err(Error::Unavailable);
        }
        let digest = sqlx::query_scalar(
            "INSERT INTO play_releases(realm,digest,definitions)
            SELECT $1,sha256(convert_to(d::text,'UTF8')),d FROM (SELECT $2::text::jsonb d) source
            ON CONFLICT(realm,digest) DO UPDATE SET realm=excluded.realm
            WHERE play_releases.definitions=excluded.definitions RETURNING digest",
        )
        .bind(realm)
        .bind(json(&book)?)
        .fetch_one(pool)
        .await?;
        Ok(Self {
            realm: realm.into(),
            book,
            home,
            digest,
        })
    }
}

#[derive(sqlx::FromRow)]
struct Save {
    revision: i64,
    state: String,
    events: String,
    old: Option<String>,
}
// Rebuild only the immutable creation-derived statistics. A change in gear,
// resource semantics or stats needs an explicit migration. Never reissue grants.
fn compatible(
    game: &Game,
    pinned: &Book,
    next: &Book,
    record: &super::read::CreationRecord,
) -> Option<Hero> {
    if !(game.release..=10).contains(&next.release.version)
        || next.release.creation_version != record.version
        || game.hero.class != record.draft.build.class
        || !next.locations.iter().any(|l| l.id == game.home)
        || !game
            .pack
            .iter()
            .all(|id| next.tonics.iter().any(|t| t.id == *id))
    {
        return None;
    }
    if record.grants.iter().any(|g| {
        pinned.gear.iter().any(|v| v.id == g.item) && !next.gear.iter().any(|v| v.id == g.item)
    }) {
        return None;
    }
    if let Some(team) = &game.company
        && (next.recruitment.is_none()
            || team.members.iter().chain(&team.candidates).any(|m| {
                let mut projected = m.hero.clone();
                let before = pinned.classes.iter().find(|c| c.id == m.hero.class);
                let after = next.classes.iter().find(|c| c.id == m.hero.class);
                before.zip(after).is_none_or(|(a, b)| {
                    a.resource != b.resource || a.hit_die != b.hit_die || m.hero.points > b.capacity
                }) || m.kit.stacks.iter().any(|s| next.good(&s.item).is_err())
                    || m.kit.apply(next, &mut projected).is_err()
                    || {
                        let mut prior = m.hero.clone();
                        if game.release < 10 && next.release.version == 10 {
                            prior.skills.clone_from(&projected.skills);
                        }
                        projected != prior
                    }
            }))
    {
        return None;
    }
    let old = pinned.classes.iter().find(|d| d.id == game.hero.class)?;
    let class = next.classes.iter().find(|d| d.id == game.hero.class)?;
    if old.resource != class.resource || game.hero.points > class.capacity {
        return None;
    }
    let mut expected = Hero::initialize(
        &record.actor,
        &record.grants,
        record.level,
        class,
        &next.gear,
    )
    .ok()?;
    expected.health = game.hero.health;
    if game.hero.level > record.level {
        if pinned.progression.is_none()
            || next.progression.is_none()
            || old.hit_die != class.hit_die
        {
            return None;
        }
        expected = game.hero.clone();
    }
    if let Some(i) = &game.inventory {
        if i.stacks
            .iter()
            .chain(&i.account.storage)
            .chain(i.receipt.iter().flat_map(|r| &r.finds))
            .chain(i.previous.iter().flat_map(|r| &r.finds))
            .chain(i.account.sales.iter().map(|(s, _)| s))
            .any(|s| {
                next.good(&s.item).is_err()
                    || pinned.tonics.iter().any(|t| t.id == s.item)
                        != next.tonics.iter().any(|t| t.id == s.item)
            })
            || pinned.market.is_some() && next.market.is_none()
        {
            return None;
        }
        i.apply(next, &mut expected).ok()?;
    }
    expected.hp = game.hero.hp;
    expected.points = game.hero.points;
    let mut saved = game.hero.clone();
    saved.ranged = expected.ranged;
    if saved.attributes == [0; 6] {
        saved.attributes = expected.attributes
    }
    if saved.skills.is_empty() || game.release < 10 && next.release.version == 10 {
        saved.skills.clone_from(&expected.skills)
    }
    if game.release < 4 {
        saved.element = expected.element;
    }
    (saved == expected).then_some(saved)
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
        let mut game = Game::new(world.home.clone(), hero, seed as u64, &world.book);
        let snapshot = self.roster.snapshot(character_id(self.id)?, tx).await?;
        game.initialize_inventory(&world.book, &snapshot.inventory, &record.actor)
            .map_err(|_| Error::Unavailable)?;
        if let (Some(i), Some(g)) = (&mut game.inventory, &world.book.guide) {
            i.origin = g.background(&record.draft.build);
        }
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
    ) -> Result<Scene, Error> {
        if self.roster.store.realm != world.realm || character_id(self.id)? != id {
            return Err(Error::Unavailable);
        }
        let realm = &world.realm;
        let owner = self.roster.owner;
        let mut tx = self.roster.store.pool.begin().await?;
        self.lock(&mut tx).await?;
        let row:Option<Save>=sqlx::query_as("SELECT revision,state::text,events::text,
          CASE WHEN release<>$4 THEN definitions::text END AS old FROM play_states s JOIN play_releases r
          ON r.realm=s.realm AND r.digest=s.release WHERE s.realm=$1 AND owner=$2 AND character_id=$3")
          .bind(realm).bind(owner).bind(self.id).bind(&world.digest).fetch_optional(&mut *tx).await?;
        let (mut rev, mut game, mut events, mut old): (i64, Game, Vec<Event>, Option<Book>) =
            match row {
                Some(row) => (
                    row.revision,
                    decode(&row.state)?,
                    decode(&row.events)?,
                    row.old.as_deref().map(decode).transpose()?,
                ),
                None if decision.is_none() => {
                    (0, self.initialize(&mut tx, world).await?, vec![], None)
                }
                None => return Err(Error::Unavailable),
            };
        extend_catalogue(old.as_mut())?;
        let mut book = old.as_ref().unwrap_or(&world.book);
        if game.inventory.is_none() || game.hero.attributes == [0; 6] {
            let s = self.roster.snapshot(id, &mut tx).await?;
            game.initialize_inventory(book, &s.inventory, &s.actor)
                .map_err(|_| Error::Unavailable)?;
        }
        if game.version != 2 || game.release != book.release.version {
            return Err(Error::Unavailable);
        }
        let (hard,active):(bool,Option<i64>)=sqlx::query_as("SELECT ruleset='hardcore_v1',adventure_id FROM characters c JOIN realms r ON r.id=c.realm WHERE realm=$1 AND owner=$2 AND c.id=$3")
            .bind(realm).bind(owner).bind(self.id).fetch_one(&mut *tx).await?;
        if active.is_some() != matches!(game.context, Context::Dungeon(_)) {
            return Err(Error::Unavailable);
        }
        if let Some((expected, action)) = decision {
            if expected == rev {
                rev = rev.checked_add(1).ok_or(Error::Unavailable)?;
                let command = scene::command(action);
                let upgrade = if old.is_some()
                    && matches!(
                        command,
                        Command::Extract | Command::Abandon | Command::DeathSave
                    ) {
                    let snapshot:String=sqlx::query_scalar("SELECT creation::text FROM characters WHERE realm=$1 AND owner=$2 AND id=$3")
                        .bind(realm).bind(owner).bind(self.id).fetch_one(&mut *tx).await?;
                    let record: super::read::CreationRecord = decode(&snapshot)?;
                    compatible(&game, book, &world.book, &record).map(|h| (h, record.draft.build))
                } else {
                    None
                };
                let next = if upgrade.is_some() { &world.book } else { book };
                events = game
                    .apply_in_realm(book, command, next, hard)
                    .map_err(|_| Error::RequestConflict)?;
                if matches!(game.context, Context::Fallen) && !hard {
                    game.revive(next).map_err(|_| Error::Unavailable)?
                }
                let transition = upgrade.filter(|_| matches!(game.context, Context::Home));
                let digest = transition.as_ref().map(|_| world.digest.as_slice());
                if let Some((hero, build)) = transition {
                    if let (Some(i), Some(g)) = (&mut game.inventory, &next.guide) {
                        i.origin = g.background(&build);
                    }
                    game.hero.attributes = hero.attributes;
                    if let Some(i) = &game.inventory {
                        i.apply(next, &mut game.hero)
                            .map_err(|_| Error::Unavailable)?
                    }
                    if let Some(team) = &mut game.company {
                        for m in team.members.iter_mut().chain(&mut team.candidates) {
                            if let (Some(g), Some(build)) = (&next.guide, &m.build) {
                                m.kit.origin = g.background(build);
                            }
                            m.kit
                                .apply(next, &mut m.hero)
                                .map_err(|_| Error::Unavailable)?;
                        }
                    }
                    book = next;
                }
                game.initialize_company(book, id)
                    .map_err(|_| Error::Unavailable)?;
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
                    SELECT realm,owner,character_id,$4,$5::text::jsonb,$6::text::jsonb,$7::text::jsonb,
                        CASE WHEN $8::bytea IS NOT NULL THEN release END,$8
                    FROM play_states WHERE realm=$1 AND owner=$2 AND character_id=$3")
                    .bind(realm).bind(owner).bind(self.id).bind(rev).bind(json(&action)?).bind(&log)
                    .bind((digest.is_some() || matches!(command,Command::Depart(_)) || active.is_some() && !matches!(game.context,Context::Dungeon(_))).then_some(&state)).bind(digest).execute(&mut *tx).await?;
                sqlx::query("UPDATE play_states SET revision=$4,release=COALESCE($7,release),state=$5::text::jsonb,events=$6::text::jsonb WHERE realm=$1 AND owner=$2 AND character_id=$3")
                    .bind(realm).bind(owner).bind(self.id).bind(rev).bind(state).bind(log).bind(digest).execute(&mut *tx).await?;
            } else {
                let duplicate:bool=sqlx::query_scalar("SELECT command=$5::text::jsonb FROM play_history WHERE realm=$1 AND owner=$2 AND character_id=$3 AND revision=$4")
                    .bind(realm).bind(owner).bind(self.id).bind(rev).bind(json(&action)?).fetch_one(&mut *tx).await?;
                if expected != rev - 1 || !duplicate {
                    return Err(Error::RequestConflict);
                }
            }
        }
        let mut view = scene::project(book, &game, rev, &events, hard)?;
        // A read after handoff may recover public outcomes from this run only.
        // Keep current choices and rolls ahead of optional older context.
        if decision.is_none()
            && matches!(view.state, protocol::play::PlayState::Expedition { .. })
            && !matches!(events.first(), Some(Event::Departed))
        {
            let previous: Vec<String> = sqlx::query_scalar(
                "SELECT events::text FROM play_history
                 WHERE realm=$1 AND owner=$2 AND character_id=$3 AND revision<$4
                 ORDER BY revision DESC LIMIT 4",
            )
            .bind(realm)
            .bind(owner)
            .bind(self.id)
            .bind(rev)
            .fetch_all(&mut *tx)
            .await?;
            let mut budget = (protocol::LIMIT - 120).saturating_sub(json(&view)?.len());
            if let protocol::play::PlayState::Expedition { exploration, .. } = &mut view.state {
                for row in previous {
                    let batch: Vec<Event> = decode(&row)?;
                    if matches!(batch.first(), Some(Event::Departed)) {
                        break;
                    }
                    if let Some(line) = scene::history(&batch, hard)
                        .pop()
                        .filter(|s| s.len() <= 160)
                    {
                        let size = json(&line)?.len() + 1;
                        if size > budget {
                            break;
                        }
                        budget -= size;
                        exploration.recent.insert(0, line);
                    }
                }
            }
        }
        if !view.valid() || json(&view)?.len() > protocol::LIMIT - 100 {
            return Err(Error::Unavailable);
        }
        tx.commit().await?;
        Ok(view)
    }
}

// Pre-inventory releases retain their encounter tables, tonic order, gear
// effects and generated topology. Supply only absent inventory definitions.
fn extend_catalogue(old: Option<&mut Book>) -> Result<(), Error> {
    if let Some(b) = old
        && b.goods.is_empty()
    {
        // Frozen at 5d2bb7e. Never renew this supplement from installed content.
        let (goods, treasures, gear): (Vec<Good>, Vec<Treasure>, Vec<engine::combat::Gear>) =
            decode(include_str!("play/inventory-v1.json"))?;
        b.goods = goods;
        b.treasures = treasures;
        for g in gear {
            if !b.gear.iter().any(|v| v.id == g.id) {
                b.gear.push(g)
            }
        }
    }
    Ok(())
}
