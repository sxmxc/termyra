use super::*;
use engine::creation::Draft;
use protocol::Ruleset;
use termyra_server::characters::{Store, play::World};

const ROOT: &str = "../../content";

fn realm() -> Realm {
    Realm {
        realm: "west".into(),
        title: "West".into(),
        ruleset: Ruleset::NormalV1,
        slots: 8.try_into().unwrap(),
    }
}

#[sqlx::test(migrations = false)]
async fn unrecognized_prior_release_never_rewrites_database(pool: PgPool) {
    sqlx::migrate!("../../migrations")
        .run_to(18, &pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO realms(id,ruleset) VALUES ('west','normal_v1')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO play_releases VALUES ('west',sha256(convert_to('{}','UTF8')),'{}')")
        .execute(&pool)
        .await
        .unwrap();
    assert!(migrate(&pool, &realm(), Path::new(ROOT)).await.is_err());
    assert_eq!(
        sqlx::query_scalar::<_, Value>("SELECT definitions FROM play_releases")
            .fetch_one(&pool)
            .await
            .unwrap(),
        json!({})
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT max(version) FROM _sqlx_migrations")
            .fetch_one(&pool)
            .await
            .unwrap(),
        18
    );
}

#[sqlx::test(migrations = false)]
#[ignore = "node tests/support/upgrade.mjs constructs snapshots with the prior release"]
async fn prior_release_upgrade(pool: PgPool) {
    let file = std::env::var_os("TERMYRA_PREVIOUS_FIXTURE").unwrap();
    let (old, cases): (Value, Vec<(Value, Value, u64, Value)>) =
        serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert_eq!(cases.len(), 8);
    sqlx::migrate!("../../migrations")
        .run_to(18, &pool)
        .await
        .unwrap();
    let cfg = realm();
    cfg.register(&pool).await.unwrap();
    let store = Store::load(
        pool.clone(),
        cfg.realm.clone(),
        cfg.slots,
        game_content::load(ROOT).unwrap(),
    )
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO play_releases SELECT 'west',sha256(convert_to(d::text,'UTF8')),d FROM (SELECT $1::jsonb d) source"
    ).bind(&old).execute(&pool).await.unwrap();
    for (state, events, id, start) in &cases {
        let draft = Draft {
            name: [
                "Alder", "Bran", "Cedar", "Dawn", "Elan", "Fern", "Garth", "Hild",
            ][*id as usize - 1]
                .into(),
            pronouns: None,
            build: store
                .catalog()
                .recommend(
                    &store.catalog().races[0].id,
                    state["hero"]["class"].as_str().unwrap(),
                    None,
                )
                .unwrap(),
        };
        let account = store.for_account(1).unwrap();
        let character = account
            .create((*id as u128).try_into().unwrap(), &draft)
            .await
            .unwrap();
        assert_eq!(character.0.get(), *id);
        let id = *id as i64;
        if state["context"]["Dungeon"].is_object() {
            sqlx::query("UPDATE characters SET adventure_id=1 WHERE id=$1")
                .bind(id)
                .execute(&pool)
                .await
                .unwrap();
        }
        sqlx::query("INSERT INTO play_states SELECT realm,1,$1,digest,1,$2,$3 FROM play_releases")
            .bind(id)
            .bind(state)
            .bind(events)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO play_history VALUES ('west',1,$1,1,'null',$2,$3)")
            .bind(id)
            .bind(events)
            .bind(start)
            .execute(&pool)
            .await
            .unwrap();
    }
    // The target is independently pinned, even if the source is legitimate.
    let mut changed = game_content::load_play(ROOT, store.catalog()).unwrap();
    changed.director.budget[0] += 1;
    let mut tx = pool.begin().await.unwrap();
    let error = convert(&mut tx, "west", &old.to_string(), &changed)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Unsupported catalogue"));
    tx.rollback().await.unwrap();

    // Force a failure after converting the earlier characters.
    sqlx::query(
        "ALTER TABLE play_history ADD CONSTRAINT fail_upgrade CHECK (character_id<3 OR revision=1)",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(migrate(&pool, &cfg, Path::new(ROOT)).await.is_err());
    let unchanged: bool = sqlx::query_scalar(
        "SELECT bool_and(revision=1 AND state->>'version'='14') FROM play_states",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(unchanged);
    sqlx::query("ALTER TABLE play_history DROP CONSTRAINT fail_upgrade")
        .execute(&pool)
        .await
        .unwrap();
    migrate(&pool, &cfg, Path::new(ROOT)).await.unwrap();
    migrate(&pool, &cfg, Path::new(ROOT)).await.unwrap();
    let world = World::load(
        &pool,
        "west",
        game_content::load_play(ROOT, store.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let book = game_content::load_play(ROOT, store.catalog()).unwrap();
    for (before, _, id, start) in &cases {
        let after: Value = sqlx::query_scalar(
            "SELECT state FROM play_states WHERE character_id=$1 AND revision=2",
        )
        .bind(*id as i64)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(after["version"], 15);
        assert_eq!(after["release"], 30);
        for k in [
            "hero",
            "company",
            "inventory",
            "board",
            "record",
            "gold",
            "xp",
            "pack",
            "opportunities",
            "seconds",
            "story",
        ] {
            assert_eq!(before[k], after[k], "changed {k}");
        }
        let prior = &before["context"]["Dungeon"];
        let current = &after["context"]["Dungeon"];
        for k in [
            "position",
            "gold",
            "earned",
            "checks",
            "combat",
            "trail",
            "credited",
            "opened",
            "knowledge",
        ] {
            assert_eq!(prior[k], current[k], "changed {k}");
        }
        if let Some(rooms) = prior["rooms"].as_array() {
            assert_eq!(rooms.len(), current["rooms"].as_array().unwrap().len());
            for (i, r) in rooms.iter().enumerate() {
                for key in [
                    "at",
                    "archetype",
                    "visited",
                    "tonic",
                    "gold",
                    "lower",
                    "clue",
                ] {
                    assert_eq!(r[key], current["rooms"][i][key]);
                }
            }
            let mut active = prior["encounter"].clone();
            if !active.is_null() {
                upgrade_battle(&mut active).unwrap();
            }
            assert_eq!(active, current["encounter"]);
            for old in prior["escaped"].as_array().unwrap() {
                let mut paused = old.clone();
                upgrade_battle(&mut paused).unwrap();
                assert!(
                    current["groups"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|g| g["suspended"] == paused)
                );
            }
        }
        if matches!(*id, 4 | 7 | 8) {
            use engine::adventure::{Activity, Command, Context, Verb};
            let mut game: Game = serde_json::from_value(after.clone()).unwrap();
            let Context::Dungeon(run) = &game.context else {
                panic!()
            };
            match *id {
                4 => {
                    let [Activity::Escaped(group)] = run.activity.as_slice() else {
                        panic!()
                    };
                    assert!(run.groups[*group].suspended.is_some());
                }
                7 => {
                    assert_eq!(prior["accord"], true);
                    assert!(run.accord() && !run.guardian_defeated());
                }
                _ => {
                    let i = run.position;
                    let old: Vec<PreviousRoom> =
                        serde_json::from_value(start["context"]["Dungeon"]["rooms"].clone())
                            .unwrap();
                    let passage = old[i]
                        .links
                        .iter()
                        .find(|l| l.barrier == Barrier::Locked)
                        .unwrap();
                    let target = run
                        .rooms
                        .iter()
                        .position(|r| r.at == run.rooms[i].at.step(passage.dir))
                        .unwrap();
                    let slot = run.rooms[i]
                        .objects
                        .iter()
                        .position(|o| o.passage_to == Some(target) && !o.locked && o.open)
                        .unwrap() as u8;
                    assert!(run.can_walk(passage.dir));
                    for verb in [Verb::Close, Verb::Open] {
                        game.apply(&book, Command::Interact(slot, verb)).unwrap();
                        let Context::Dungeon(run) = &game.context else {
                            panic!()
                        };
                        assert_eq!(run.can_walk(passage.dir), verb == Verb::Open);
                        assert!(game.valid_world(&book));
                    }
                }
            }
        }
        let snapshots: Vec<Value> = sqlx::query_scalar(
            "SELECT initial_state FROM play_history WHERE character_id=$1 ORDER BY revision",
        )
        .bind(*id as i64)
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(snapshots, [start.clone(), after]);
        let character = engine::CharacterId((*id).try_into().unwrap());
        let account = store.for_account(1).unwrap();
        let session = account.enter(character).await.unwrap();
        let (scene, _) = session.play(&world, character, None, 1).await.unwrap();
        assert_eq!(scene.revision, "2");
    }
}
