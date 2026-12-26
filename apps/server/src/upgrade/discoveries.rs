//! Before save 16, only an active expedition retained individual credits.
//! Read the authenticated movement and interaction receipts in revision order.
//! No commands are executed and no previously issued XP is taken away.
use super::*;
use engine::adventure::{Direction, Outcome};
use futures_util::TryStreamExt;
use std::collections::BTreeSet;

type Credits = BTreeSet<(u32, String)>;

struct Visit {
    id: u32,
    rooms: Vec<Room>,
    position: usize,
    exit: usize,
}

impl Visit {
    fn checkpoint(run: &Value, credits: &mut Credits) -> Result<Option<Self>> {
        if !matches!(run["spec"]["source"].as_str(), Some("Story" | "Authored")) {
            return Ok(None);
        }
        let position = serde_json::from_value(run["position"].clone())?;
        let visit = Self {
            id: serde_json::from_value(run["spec"]["id"].clone())?,
            rooms: serde_json::from_value(run["rooms"].clone())?,
            position,
            exit: serde_json::from_value::<Option<usize>>(run["encounter"]["exit"].clone())?
                .unwrap_or(position),
        };
        for (i, slot) in serde_json::from_value::<Vec<(usize, usize)>>(run["credited"].clone())? {
            visit.credit(i, slot, credits)?;
        }
        Ok(Some(visit))
    }

    fn credit(&self, i: usize, slot: usize, credits: &mut Credits) -> Result<()> {
        // Slots after the fixed objects were one-shot field decisions.
        if let Some(object) = self
            .rooms
            .get(i)
            .context("Missing authored room")?
            .objects
            .get(slot)
        {
            credits.insert((self.id, object.id.clone()));
        }
        Ok(())
    }

    fn step(&mut self, command: &Value, events: &[Value], credits: &mut Credits) -> Result<()> {
        let escaped = events.iter().any(|e| e["Combat"][0] == "Escaped");
        if let Some(slot) = command["interact"][0].as_u64() {
            let outcome: Outcome = serde_json::from_value(
                events
                    .iter()
                    .find_map(|e| e.get("Interaction"))
                    .context("Missing interaction receipt")?
                    .clone(),
            )?;
            if outcome.earns_credit() {
                self.credit(self.position, slot.try_into()?, credits)?;
            }
        } else if let Some(heading) = command
            .get("retreat")
            .and_then(Value::as_str)
            .or_else(|| command.as_str())
        {
            let direction = match heading {
                "north" | "North" => Direction::North,
                "south" | "South" => Direction::South,
                "east" | "East" => Direction::East,
                "west" | "West" => Direction::West,
                _ => return Ok(()),
            };
            let at = self
                .rooms
                .get(self.position)
                .context("Missing authored position")?
                .at;
            ensure!(
                at.0.unsigned_abs() <= 21 && at.1.unsigned_abs() <= 21,
                "Invalid authored position"
            );
            let next = self
                .rooms
                .iter()
                .position(|room| room.at == at.step(direction))
                .context("Invalid authored movement")?;
            if command.get("retreat").is_some() {
                // A failed retreat still selects the exit for a later Flee.
                self.exit = next;
            } else {
                self.exit = self.position;
                self.position = next;
            }
        }
        if escaped {
            self.position = self.exit;
        }
        Ok(())
    }
}

pub(super) async fn restore(
    tx: &mut Transaction<'_, Postgres>,
    realm: &str,
    owner: i64,
    id: i64,
    state: &mut Value,
    book: &Book,
) -> Result<()> {
    let mut credits = Credits::new();
    let mut visit: Option<Visit> = None;
    let mut rows = sqlx::query_as::<_, (bool, Option<Value>, Value, Value)>(
        "SELECT initial_state IS NOT NULL,
                CASE WHEN initial_state #>> '{context,Dungeon,spec,source}' IN ('Authored','Story')
                     THEN initial_state #> '{context,Dungeon}' END,
                command, events
         FROM play_history WHERE realm=$1 AND owner=$2 AND character_id=$3
           AND (initial_state IS NOT NULL OR command ?| ARRAY['north','south','east','west','interact','retreat']
                OR events @> '[{\"Combat\":[\"Escaped\"]}]'::jsonb)
         ORDER BY revision"
    ).bind(realm).bind(owner).bind(id).fetch(&mut **tx);
    while let Some((checkpoint, run, command, events)) = rows.try_next().await? {
        if checkpoint {
            visit = Visit::checkpoint(&run.unwrap_or_default(), &mut credits)?;
        } else if let Some(v) = &mut visit {
            v.step(
                &command,
                events.as_array().context("Invalid event history")?,
                &mut credits,
            )?;
        }
    }
    Visit::checkpoint(&state["context"]["Dungeon"], &mut credits)?;
    // Completed adventures are permanently unavailable.
    let finished: BTreeSet<u32> = serde_json::from_value(state["story"]["finished"].clone())?;
    credits.retain(|(id, _)| !finished.contains(id) && book.adventures.iter().any(|a| a.id == *id));
    state["story"]["credits"] = serde_json::to_value(credits)?;
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::upgrade::tests::v15;
    use engine::{
        adventure::{Command::*, Verb},
        combat::Hero,
        creation::Draft,
    };
    use protocol::play::Move;
    use termyra_server::characters::Store;

    #[test]
    fn a_later_escape_uses_the_last_attempted_exit() {
        let mut credits = Credits::new();
        let mut visit = Visit::checkpoint(
            &json!({
                "spec":{"source":"Authored","id":600}, "position":0, "encounter":{"exit":1},
                "credited":[], "rooms":[
                    {"at":[0,0],"archetype":"kit","gold":0,"visited":true},
                    {"at":[0,-1],"archetype":"muster","gold":0,"visited":true},
                    {"at":[-1,0],"archetype":"drill","gold":0,"visited":true}
                ]
            }),
            &mut credits,
        )
        .unwrap()
        .unwrap();
        let retreat = Move::Retreat(protocol::play::Heading::West);
        visit
            .step(
                &json!(retreat),
                &[json!({"Combat":[null,{}]})],
                &mut credits,
            )
            .unwrap();
        assert_eq!(visit.position, 0);
        visit
            .step(
                &json!({"decide":{}}),
                &[json!({"Combat":["Escaped",{}]})],
                &mut credits,
            )
            .unwrap();
        assert_eq!(visit.position, 2);
    }

    pub(crate) async fn prepare(pool: &PgPool, store: &Store, book: &Book) {
        let data = store.catalog();
        let draft = Draft {
            name: "Finch".into(),
            pronouns: None,
            build: data.recommend("human", "warlock", None).unwrap(),
        };
        let id = store
            .for_account(1)
            .unwrap()
            .create(3_u128.try_into().unwrap(), &draft)
            .await
            .unwrap();
        assert_eq!(id.0.get(), 3);
        let (actor, grants) = data.resolve(&draft.build).unwrap();
        let class = book.classes.iter().find(|c| c.id == "warlock").unwrap();
        let hero = Hero::initialize(&actor, &grants, 1, class, &book.gear).unwrap();
        let mut game = Game::new(hero, 43, book);
        game.hero.origin = book.guide.background(&draft.build);
        game.initialize_inventory(
            book,
            &grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
        )
        .unwrap();
        game.initialize_company(book, id).unwrap();
        game.story.quests.insert(20, None);
        for (index, (wire, command)) in [
            (Move::Story(200), Story(200)),
            (Move::East, Walk(Direction::East)),
            (Move::Interact(0, Verb::Read), Interact(0, Verb::Read)),
            (Move::West, Walk(Direction::West)),
            (Move::Extract, Extract),
        ]
        .into_iter()
        .enumerate()
        {
            let events = game.apply(book, command).unwrap();
            let state = matches!(wire, Move::Story(_) | Move::Extract).then(|| v15(&game));
            sqlx::query("INSERT INTO play_history VALUES ('west',1,3,$1,$2,$3,$4)")
                .bind(index as i64 + 1)
                .bind(json!(wire))
                .bind(json!(events))
                .bind(state)
                .execute(pool)
                .await
                .unwrap();
        }
        sqlx::query(
            "INSERT INTO play_states SELECT r.realm,1,3,digest,h.revision,h.initial_state,h.events
                     FROM play_releases r JOIN play_history h USING (realm)
                     WHERE h.character_id=3 AND h.revision=5",
        )
        .execute(pool)
        .await
        .unwrap();
    }

    pub(crate) async fn verify(pool: &PgPool, _: &Store, book: &Book) {
        let value: Value = sqlx::query_scalar("SELECT state FROM play_states WHERE character_id=3")
            .fetch_one(pool)
            .await
            .unwrap();
        let mut game: Game = serde_json::from_value(value).unwrap();
        assert!(game.valid_world(book));
        assert_eq!(game.xp, u64::from(book.progression.discovery));
        let before = game.clone();
        for action in [
            Story(200),
            Walk(Direction::East),
            Interact(0, Verb::Read),
            Walk(Direction::West),
            Extract,
        ] {
            game.apply(book, action).unwrap();
        }
        assert_eq!(game.xp, before.xp);
        assert_eq!(game.board(), before.board());
        assert_eq!(game.company, before.company);
        assert_eq!(game.inventory.account, before.inventory.account);
    }
}
