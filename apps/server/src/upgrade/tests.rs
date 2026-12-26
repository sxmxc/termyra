use super::*;
use engine::creation::Draft;
use protocol::Ruleset;
use protocol::play::Move;
use serde_json::json;
use termyra_server::characters::{Store, play::World};

const ROOT: &str = "../../content";

fn realm() -> Realm {
    Realm {
        realm: "west".into(),
        title: "West".into(),
        ruleset: Ruleset::NormalV1,
        slots: 9.try_into().unwrap(),
    }
}

#[sqlx::test(migrations = false)]
async fn unrecognized_prior_release_never_rewrites_database(pool: PgPool) {
    sqlx::migrate!("../../migrations")
        .run_to(20, &pool)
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
        20
    );
}

#[sqlx::test(migrations = false)]
#[ignore = "node tests/support/upgrade.mjs constructs snapshots with the prior release"]
async fn prior_release_upgrade(pool: PgPool) {
    let file = std::env::var_os("TERMYRA_PREVIOUS_FIXTURE").unwrap();
    let (old, cases): (Value, Vec<(Value, Value, u64, Value)>) =
        serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert_eq!(cases.len(), 9);
    sqlx::migrate!("../../migrations")
        .run_to(20, &pool)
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
                "Alder", "Bran", "Cedar", "Dawn", "Elan", "Fern", "Garth", "Hild", "Iris",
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

    // Even locally valid references cannot replace an accepted population.
    sqlx::query("UPDATE play_history SET initial_state=jsonb_set(initial_state,'{context,Dungeon,groups}','[]') WHERE character_id=3")
        .execute(&pool).await.unwrap();
    let mismatch = migrate(&pool, &cfg, Path::new(ROOT)).await.unwrap_err();
    assert!(
        mismatch.to_string().contains("differs from checkpoint"),
        "{mismatch:#}"
    );
    sqlx::query("UPDATE play_history SET initial_state=$1 WHERE character_id=3")
        .bind(&cases[2].3)
        .execute(&pool)
        .await
        .unwrap();

    // Force a failure after converting the earlier characters.
    sqlx::query(
        "ALTER TABLE play_history ADD CONSTRAINT fail_upgrade CHECK (character_id<3 OR revision=1)",
    )
    .execute(&pool)
    .await
    .unwrap();
    let error = migrate(&pool, &cfg, Path::new(ROOT)).await.unwrap_err();
    assert!(error.to_string().contains("fail_upgrade"), "{error:#}");
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT max(version) FROM _sqlx_migrations")
            .fetch_one(&pool)
            .await
            .unwrap(),
        20
    );
    let unchanged: bool = sqlx::query_scalar(
        "SELECT bool_and(revision=1 AND state->>'version'='16') FROM play_states",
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
        assert_eq!(after["version"], Game::SAVE_VERSION);
        assert_eq!(after["release"], 31);
        for k in [
            "hero",
            "company",
            "inventory",
            "record",
            "gold",
            "xp",
            "pack",
            "opportunities",
            "seconds",
            "story",
        ] {
            assert_eq!(before[k], after[k], "changed {k} in fixture {id}");
        }
        assert_eq!(before["board"]["next"], after["board"]["next"]);
        for (i, entry) in before["board"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let current = &after["board"]["entries"][i];
            assert_eq!(entry["id"], current["id"]);
            assert_eq!(entry["spec"]["seed"], current["spec"]["seed"]);
            for k in ["bounty", "followup"] {
                assert_eq!(entry["spec"]["quest"][k], current["spec"]["quest"][k]);
            }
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
            "paths",
            "groups",
            "reactions",
            "encounter",
            "activity",
            "battles",
            "engaged",
            "findings",
        ] {
            assert_eq!(prior[k], current[k], "changed {k} in fixture {id}");
        }
        if let Some(rooms) = prior["rooms"].as_array() {
            assert_eq!(rooms.len(), current["rooms"].as_array().unwrap().len());
            for (i, room) in rooms.iter().enumerate() {
                let mut converted = current["rooms"][i].clone();
                for (slot, o) in converted["objects"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .enumerate()
                {
                    if let Some(s) = o.get_mut("state") {
                        s["knows"] = s["knows"].is_string().into();
                        let reference = &room["objects"][slot]["state"]["reference"];
                        let expected = if let Some(n) = reference.as_u64() {
                            json!({"Read":room["objects"][n as usize]["state"]["key"]})
                        } else {
                            Value::Null
                        };
                        let contacted = room["objects"][slot]["tried"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|a| a == "talk");
                        assert_eq!(s["contacted"].as_bool().unwrap_or(false), contacted);
                        s.as_object_mut().unwrap().remove("contacted");
                        assert_eq!(s["support"], expected);
                        s.as_object_mut().unwrap().remove("support");
                        s["reference"] = reference.clone();
                    }
                }
                assert_eq!(*room, converted, "changed placement in fixture {id}");
            }
        }
        let restored: Game = serde_json::from_value(after.clone()).unwrap();
        assert!(restored.valid_world(&book));
        match *id {
            1 => assert!(restored.conversation(&book).is_some()),
            2 => assert_eq!(
                current["spec"]["quest"]["all"],
                json!([{"Friendly":"first"},{"Friendly":"second"}])
            ),
            3 => assert!(current["encounter"].is_object()),
            4 => assert!(
                current["groups"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|g| g["suspended"].is_object())
            ),
            5 => assert_eq!(prior["spec"], current["spec"]),
            6 => assert_eq!(current["spec"]["quest"]["finish"], json!([31, 1])),
            7 => assert_eq!(
                current["spec"]["quest"]["all"],
                json!([{"Learned":"trace"}])
            ),
            8 => assert!(after["record"]["receipt"].is_object()),
            9 => assert!(current["spec"].get("quest").is_none()),
            _ => unreachable!(),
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
        let (scene, _) = session
            .play(&world, character, None, 1)
            .await
            .unwrap_or_else(|e| panic!("Could not resume fixture {id}: {e:?}"));
        assert_eq!(scene.revision, "2");
        if matches!(*id, 7 | 9) {
            for request in [2, 3] {
                let (scene, _) = session
                    .play(&world, character, Some((2, Move::Extract)), request)
                    .await
                    .unwrap();
                assert_eq!(scene.revision, "3");
            }
            let settled: Value = sqlx::query_scalar(
                "SELECT state FROM play_states WHERE character_id=$1 AND revision=3",
            )
            .bind(*id as i64)
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(settled["context"], "Home");
            assert_eq!(
                settled["record"]["receipt"]["bounty"].as_u64().unwrap(),
                prior["spec"]["quest"]["bounty"].as_u64().unwrap_or(0)
            );
            assert_eq!(
                settled["gold"].as_u64().unwrap(),
                before["gold"].as_u64().unwrap()
                    + prior["gold"].as_u64().unwrap()
                    + prior["spec"]["quest"]["bounty"].as_u64().unwrap_or(0)
            );
        }
    }
}
