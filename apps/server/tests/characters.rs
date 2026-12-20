use engine::creation::Draft;
use sqlx::PgPool;
use std::num::NonZeroU128;
use termyra_server::characters::{Change::*, Error, Store};

fn key(i: u128) -> NonZeroU128 {
    NonZeroU128::new(i).unwrap()
}
async fn store(pool: &PgPool, realm: &str) -> Store {
    sqlx::query("INSERT INTO realms(id,ruleset) VALUES($1,$2) ON CONFLICT DO NOTHING")
        .bind(realm)
        .bind(if realm == "iron" {
            "hardcore_v1"
        } else {
            "normal_v1"
        })
        .execute(pool)
        .await
        .unwrap();
    Store::load(
        pool.clone(),
        realm.into(),
        1.try_into().unwrap(),
        game_content::load("../../content").unwrap(),
    )
    .await
    .unwrap()
}
fn draft(store: &Store, name: &str) -> Draft {
    Draft {
        name: name.into(),
        pronouns: None,
        build: store.catalog().recommend("human", "warrior", None).unwrap(),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn creation_races(pool: PgPool) {
    let s = store(&pool, "west").await;
    let a = s.for_account(1).unwrap();
    let b = s.for_account(2).unwrap();
    let x = draft(&s, "Elyra");
    let y = draft(&s, "ELYRA");
    let results = tokio::join!(a.create(key(1), &x), b.create(key(1), &y));
    assert!(matches!(
        results,
        (Ok(_), Err(Error::NameTaken)) | (Err(Error::NameTaken), Ok(_))
    ));
    let c = s.for_account(3).unwrap();
    let x = draft(&s, "Merel");
    let y = draft(&s, "Rian");
    let results = tokio::join!(c.create(key(1), &x), c.create(key(2), &y));
    assert!(matches!(
        results,
        (Ok(_), Err(Error::NoSlot)) | (Err(Error::NoSlot), Ok(_))
    ));
}

#[sqlx::test(migrations = "../../migrations")]
async fn retry_and_rollback(pool: PgPool) {
    let s = store(&pool, "west").await;
    let a = s.for_account(1).unwrap();
    let x = draft(&s, "Elyra");
    let expected = s.catalog().review(x.clone()).unwrap();
    sqlx::query("ALTER TABLE owned_items ADD CONSTRAINT fail_kit CHECK (creation_index=0)")
        .execute(&pool)
        .await
        .unwrap();
    assert!(matches!(a.create(key(1), &x).await, Err(Error::Storage(_))));
    let counts:(i64,i64,i64,i64)=sqlx::query_as("SELECT (SELECT count(*) FROM characters),(SELECT count(*) FROM companies),(SELECT count(*) FROM owned_items),(SELECT count(*) FROM character_history)").fetch_one(&pool).await.unwrap();
    assert_eq!(counts, (0, 0, 0, 0));
    sqlx::query("ALTER TABLE owned_items DROP CONSTRAINT fail_kit")
        .execute(&pool)
        .await
        .unwrap();
    let (first, second) = tokio::join!(a.create(key(1), &x), a.create(key(1), &x));
    let id = first.unwrap();
    assert_eq!(second.unwrap(), id);
    let db = PgPool::connect_with((*pool.connect_options()).clone())
        .await
        .unwrap();
    sqlx::migrate!("../../migrations").run(&db).await.unwrap();
    let reopened = store(&db, "west").await;
    let roster = reopened.for_account(1).unwrap();
    assert_eq!(roster.create(key(1), &x).await.unwrap(), id);
    assert!(matches!(
        roster.create(key(1), &draft(&s, "Aras")).await,
        Err(Error::RequestConflict)
    ));
    let items:Vec<String>=sqlx::query_scalar("SELECT item FROM owned_items JOIN companies ON owned_items.realm=companies.realm AND founder=character_id ORDER BY creation_index").fetch_all(&db).await.unwrap();
    assert_eq!(
        items,
        expected
            .grants()
            .iter()
            .map(|g| g.item.as_str())
            .collect::<Vec<_>>()
    );
    let snapshot: String =
        sqlx::query_scalar("SELECT creation::text FROM characters WHERE realm='west' AND owner=1")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&snapshot).unwrap(),
        serde_json::to_value(expected).unwrap()
    );
    db.close().await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn lifecycle(pool: PgPool) {
    let s = store(&pool, "west").await;
    let other = store(&pool, "east").await;
    let a = s.for_account(1).unwrap();
    let b = s.for_account(2).unwrap();
    let elsewhere = other.for_account(1).unwrap();
    let x = draft(&s, "Elwin");
    let id = a.create(key(1), &x).await.unwrap();
    assert_ne!(id, elsewhere.create(key(1), &x).await.unwrap());
    for outsider in [b, elsewhere] {
        assert!(matches!(
            outsider.manage(key(2), id, Delete).await,
            Err(Error::Unavailable)
        ));
    }
    a.manage(key(2), id, Delete).await.unwrap();
    assert!(matches!(b.create(key(1), &x).await, Err(Error::NameTaken)));
    a.manage(key(3), id, Restore).await.unwrap();
    a.manage(key(2), id, Delete).await.unwrap();
    assert!(matches!(
        a.create(key(4), &draft(&s, "Hara")).await,
        Err(Error::NoSlot)
    ));
    a.manage(key(5), id, Delete).await.unwrap();
    let next = a.create(key(6), &draft(&s, "Hara")).await.unwrap();
    assert!(matches!(
        a.manage(key(7), id, Restore).await,
        Err(Error::NoSlot)
    ));
    a.manage(key(8), next, Retire).await.unwrap();
    assert!(matches!(
        a.manage(key(9), next, Restore).await,
        Err(Error::Unavailable)
    ));
    assert!(matches!(
        a.create(key(10), &draft(&s, "Hara")).await,
        Err(Error::NameTaken)
    ));
    let days:Vec<i32>=sqlx::query_scalar("SELECT round(extract(epoch from reserved_until-clock_timestamp())/86400)::int FROM characters WHERE realm='west' ORDER BY id").fetch_all(&pool).await.unwrap();
    assert_eq!(days, [7, 30]);
    sqlx::query("UPDATE characters SET reserved_until=now() WHERE realm='west'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(matches!(
        a.manage(key(11), id, Restore).await,
        Err(Error::Unavailable)
    ));
    assert_ne!(b.create(key(1), &x).await.unwrap(), id);
    assert_ne!(a.create(key(10), &draft(&s, "Hara")).await.unwrap(), next);
}

#[sqlx::test(migrations = "../../migrations")]
async fn adventure_and_death(pool: PgPool) {
    for realm in ["west", "iron"] {
        let s = store(&pool, realm).await;
        let a = s.for_account(1).unwrap();
        let x = draft(&s, "Isle");
        let id = a.create(key(1), &x).await.unwrap();
        sqlx::query("UPDATE characters SET adventure_id=9 WHERE realm=$1 AND owner=1")
            .bind(realm)
            .execute(&pool)
            .await
            .unwrap();
        for action in [Delete, Retire] {
            assert!(matches!(
                a.manage(key(2), id, action).await,
                Err(Error::Unavailable)
            ));
        }
        assert!(matches!(
            a.finalize_death(key(2), id, 8).await,
            Err(Error::Unavailable)
        ));
        let death = a.finalize_death(key(2), id, 9).await;
        if realm == "west" {
            assert!(matches!(death, Err(Error::Unavailable)));
            continue;
        }
        assert_eq!(death.unwrap(), id);
        for action in [Delete, Restore, Retire] {
            assert!(matches!(
                a.manage(key(3), id, action).await,
                Err(Error::Unavailable)
            ));
        }
        assert!(matches!(
            s.for_account(2).unwrap().create(key(3), &x).await,
            Err(Error::NameTaken)
        ));
        assert_ne!(a.create(key(3), &x).await.unwrap(), id);
        let archived:i64=sqlx::query_scalar("SELECT count(*) FROM companies c JOIN characters p ON c.realm=p.realm AND c.founder=p.id WHERE p.realm='iron' AND p.status='deceased'").fetch_one(&pool).await.unwrap();
        assert_eq!(archived, 1);
    }
}

#[sqlx::test(migrations = false)]
async fn populated_upgrade_and_session_replacement(pool: PgPool) {
    let migrations = sqlx::migrate!("../../migrations");
    migrations.run_to(1, &pool).await.unwrap();
    sqlx::query("INSERT INTO realms VALUES ('west','normal_v1')")
        .execute(&pool)
        .await
        .unwrap();
    migrations.run(&pool).await.unwrap();
    let binding: String = sqlx::query_scalar("SELECT ruleset FROM realms WHERE id='west'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(binding, "normal_v1");
    let s = store(&pool, "west").await;
    let a = s.for_account(1).unwrap();
    let id = a.create(key(1), &draft(&s, "Morn")).await.unwrap();
    assert!(matches!(
        s.for_account(2).unwrap().enter(id).await,
        Err(Error::Unavailable)
    ));
    let stale = a.prepare(id, Retire).await.unwrap();
    let (one, two) = tokio::join!(a.enter(id), a.enter(id));
    let (one, two) = (one.unwrap(), two.unwrap());
    let mut tx = pool.begin().await.unwrap();
    let (current, old) = match (one.lock(&mut tx).await, two.lock(&mut tx).await) {
        (Ok(()), Err(Error::Unavailable)) => (one, two),
        (Err(Error::Unavailable), Ok(())) => (two, one),
        _ => panic!("exactly one entry must hold the character"),
    };
    tx.commit().await.unwrap();
    old.leave().await.unwrap();
    assert!(matches!(
        stale.confirm(key(7)).await,
        Err(Error::Unavailable)
    ));
    let mut tx = pool.begin().await.unwrap();
    current.lock(&mut tx).await.unwrap();
    tx.commit().await.unwrap();
    let delete = a.prepare(id, Delete).await.unwrap();
    let stale = a.prepare(id, Retire).await.unwrap();
    assert_eq!(delete.confirm(key(2)).await.unwrap(), id);
    assert!(matches!(a.enter(id).await, Err(Error::Unavailable)));
    a.manage(key(3), id, Restore).await.unwrap();
    assert_eq!(delete.confirm(key(2)).await.unwrap(), id);
    assert!(matches!(
        stale.confirm(key(8)).await,
        Err(Error::Unavailable)
    ));
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        current.lock(&mut tx).await,
        Err(Error::Unavailable)
    ));
    tx.rollback().await.unwrap();
    a.enter(id).await.unwrap().leave().await.unwrap();
    let reconnected = a.enter(id).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    reconnected.lock(&mut tx).await.unwrap();
    tx.commit().await.unwrap();
}

// A minimal prior release and its resolved v1 snapshot. The old background and
// item are deliberately absent from the current registry.
#[sqlx::test(migrations = "../../migrations")]
async fn old_release_stays_pinned(pool: PgPool) {
    sqlx::query("INSERT INTO realms VALUES ('west','normal_v1')")
        .execute(&pool)
        .await
        .unwrap();
    let legacy = serde_json::json!({
        "version":1,
        "backgrounds":[{"id":"courier","knowledge":"Lost roads"}],
        "items":[{"id":"sealed_letter","requires":null}]
    });
    let snapshot = serde_json::json!({
        "version":1,"level":1,
        "draft":{"name":"Fara","pronouns":null,"build":{
            "race":"elf","class":"ranger","background":"courier",
            "allocation":{"purchased":[12,15,13,10,14,8],"plus_two":"dexterity","plus_one":"wisdom"},
            "skills":["stealth"],"traits":[],"package":"road"}},
        "actor":{"attributes":[12,17,13,10,15,8],"training":[{"skill":"stealth","rank":"Trained","source":"class","selected":true}],"equipment_proficiencies":["bows"]},
        "grants":[{"item":"sealed_letter","source":"background"}]
    });
    let id: i64 = sqlx::query_scalar(
        "WITH release AS (
        INSERT INTO creation_releases SELECT 'west',sha256(convert_to(d::text,'UTF8')),d
        FROM (SELECT $1::text::jsonb d) source RETURNING digest)
        INSERT INTO characters(realm,owner,name,release,creation)
        SELECT 'west',1,'Fara',digest,$2::text::jsonb FROM release RETURNING id",
    )
    .bind(legacy.to_string())
    .bind(snapshot.to_string())
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO companies VALUES ('west',$1)")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO owned_items(realm,character_id,item,creation_index)
        VALUES ('west',$1,'sealed_letter',0)",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    let s = store(&pool, "west").await;
    let roster = s.for_account(1).unwrap();
    let id = engine::CharacterId(u64::try_from(id).unwrap().try_into().unwrap());
    roster.manage(key(2), id, Delete).await.unwrap();
    roster.manage(key(3), id, Restore).await.unwrap();
    roster.enter(id).await.unwrap().leave().await.unwrap();
    let page = roster.list(false, None).await.unwrap();
    assert_eq!(page.entries[0].race, "elf");
    assert_eq!(page.entries[0].class, "ranger");
    assert_eq!(page.entries[0].race_name, None);
    assert_eq!(page.entries[0].class_name, None);
    let world = termyra_server::characters::play::World::load(
        &pool,
        "west",
        None,
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let actor = roster.enter(id).await.unwrap();
    let view = actor.play(&world, id, None).await.unwrap();
    assert_eq!(view.max_hp, 11); // Ranger d10 and saved Constitution 13.
    actor.leave().await.unwrap();
    let prior = roster.inspect(id).await.unwrap();
    assert_eq!(prior.draft.build.background, "courier");
    assert_eq!(prior.inventory, ["sealed_letter"]);
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT r.definitions::text,c.creation::text,i.item FROM characters c
         JOIN creation_releases r ON r.realm=c.realm AND r.digest=c.release
         JOIN owned_items i ON i.realm=c.realm AND i.character_id=c.id
         WHERE c.realm='west' AND c.owner=1",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&rows[0].0).unwrap(),
        legacy
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&rows[0].1).unwrap(),
        snapshot
    );
    assert_eq!(rows[0].2, "sealed_letter");
}

#[sqlx::test(migrations = "../../migrations")]
async fn scoped_roster_and_live_suggestions(pool: PgPool) {
    use termyra_server::characters::Status;
    let s = store(&pool, "west").await;
    let a = s.for_account(1).unwrap();
    let b = s.for_account(2).unwrap();
    let east = store(&pool, "east").await;
    let other = east.for_account(1).unwrap();
    assert!(a.list(false, None).await.unwrap().entries.is_empty());
    let names: Vec<_> = s
        .catalog()
        .suggestions("human", u64::MAX)
        .unwrap()
        .collect();
    for (n, name) in names.iter().enumerate() {
        assert_eq!(
            a.suggest("human", u64::MAX).await.unwrap().as_ref(),
            Some(name)
        );
        let x = draft(&s, name);
        let id = a.create(key(2 * n as u128 + 1), &x).await.unwrap();
        let active = a.list(false, None).await.unwrap();
        assert_eq!(active.used, 1);
        assert_eq!(active.entries[0].level, Some(1));
        assert_eq!(active.entries.len(), 1);
        assert_eq!(active.entries[0].id, id);
        assert_eq!(active.entries[0].race_name.as_deref(), Some("Human"));
        assert_eq!(active.entries[0].class_name.as_deref(), Some("Warrior"));
        assert_eq!(active.entries[0].status, Status::Active);
        if n == 0 {
            assert!(matches!(b.inspect(id).await, Err(Error::Unavailable)));
            assert!(matches!(other.inspect(id).await, Err(Error::Unavailable)));
            assert_eq!(
                other.suggest("human", u64::MAX).await.unwrap().as_ref(),
                Some(name)
            );
            assert!(matches!(b.create(key(1), &x).await, Err(Error::NameTaken)));
        }
        a.manage(key(2 * n as u128 + 2), id, Retire).await.unwrap();
        let saved = a.inspect(id).await.unwrap();
        assert_eq!(saved.status, Status::Retired);
        assert_eq!(saved.draft, x);
        assert_eq!(
            saved.inventory,
            saved
                .grants
                .iter()
                .map(|g| g.item.as_str())
                .collect::<Vec<_>>()
        );
    }
    assert_eq!(b.suggest("human", u64::MAX).await.unwrap(), None);
    assert!(b.list(true, None).await.unwrap().entries.is_empty());
    let mut cursor = None;
    let mut seen = vec![];
    loop {
        let page = a.list(true, cursor).await.unwrap();
        cursor = page.entries.last().map(|e| e.id);
        seen.extend(page.entries.into_iter().map(|e| e.name));
        if !page.more {
            break;
        }
    }
    assert_eq!(seen, names);
    sqlx::query("UPDATE characters SET reserved_until=now() WHERE realm='west' AND owner=1")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        b.suggest("human", u64::MAX).await.unwrap().as_ref(),
        names.first()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn roster_labels_follow_the_archived_release(pool: PgPool) {
    let store = store(&pool, "west").await;
    // Two revisions of the same definitions may use different display names.
    sqlx::query(
        "WITH source AS (
        INSERT INTO creation_releases SELECT 'west',sha256(convert_to(d::text,'UTF8')),d
        FROM (SELECT $1::text::jsonb d) data RETURNING digest)
        INSERT INTO characters(realm,owner,name,release,creation)
        SELECT 'west',1,'Risa',digest,$2::text::jsonb FROM source",
    )
    .bind(
        serde_json::json!({"schema_version":1,"definitions":{
            "races":[{"id":"human","display_name":"Prior ancestry"}],
            "classes":[{"id":"warrior","display_name":"Prior class"}]
        }})
        .to_string(),
    )
    .bind(serde_json::json!({"draft":draft(&store,"Risa")}).to_string())
    .execute(&pool)
    .await
    .unwrap();
    let roster = store.for_account(1).unwrap();
    let active = roster.list(false, None).await.unwrap();
    let entry = &active.entries[0];
    assert_eq!(entry.level, None);
    assert_eq!(entry.race_name.as_deref(), Some("Prior ancestry"));
    assert_eq!(entry.class_name.as_deref(), Some("Prior class"));
    roster.manage(key(1), entry.id, Retire).await.unwrap();
    let archived = roster.list(true, None).await.unwrap();
    assert_eq!(archived.entries[0].race_name, entry.race_name);
    assert_eq!(archived.entries[0].class_name, entry.class_name);
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_resume(pool: PgPool) {
    use protocol::play::Move;
    use termyra_server::characters::play::World;
    let s = store(&pool, "west").await;
    let world = World::load(
        &pool,
        "west",
        Some("ferryman"),
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    assert!(s.for_account(2).unwrap().enter(id).await.is_err());
    let before = roster.character(&world, id, None, None).await.unwrap();
    assert!(before.valid() && before.revision.is_none());
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM play_states")
            .fetch_one(&pool)
            .await
            .unwrap(),
        0
    );
    assert!(
        s.for_account(2)
            .unwrap()
            .character(&world, id, None, None)
            .await
            .is_err()
    );
    let first = roster.enter(id).await.unwrap();
    let home = first.play(&world, id, None).await.unwrap();
    assert_eq!(home.location, "Ferryman’s Rest");
    assert_eq!(home.revision, "0");
    let pack = first.bag(&world, id, "0", 0, false).await.unwrap();
    assert!(pack.valid() && pack.rows.iter().any(|r| r.worn == Some(0)));
    assert!(first.bag(&world, id, "1", 0, false).await.is_err());
    assert!(
        first
            .play(
                &world,
                id,
                Some((
                    0,
                    Move::Inventory(protocol::inventory::InventoryAction::Remove(u32::MAX))
                ))
            )
            .await
            .is_err()
    );
    let protocol::play::PlayState::Tavern(tavern) = &home.state else {
        panic!()
    };
    let visible = serde_json::to_string(&home).unwrap();
    assert!(!visible.contains("seed") && !visible.contains("choices"));
    assert_eq!(
        visible,
        serde_json::to_string(&first.play(&world, id, None).await.unwrap()).unwrap()
    );
    assert!(
        first
            .play(&world, id, Some((0, Move::Depart(u32::MAX))))
            .await
            .is_err()
    );
    assert_eq!(
        visible,
        serde_json::to_string(&first.play(&world, id, None).await.unwrap()).unwrap()
    );
    let command = Some((0, Move::Depart(tavern.board.contracts[0].id)));
    let (a, b) = tokio::join!(
        first.play(&world, id, command),
        first.play(&world, id, command)
    );
    let room = a.unwrap();
    assert_eq!(room.revision, "1");
    assert_eq!(room.location, b.unwrap().location);
    assert!(
        first
            .play(&world, id, Some((0, Move::Depart(1))))
            .await
            .is_err()
    );
    assert!(
        first
            .play(&world, id, Some((1, Move::Extract)))
            .await
            .is_err()
    );
    let again = store(&pool, "west").await;
    let replacement = again.for_account(1).unwrap().enter(id).await.unwrap();
    let protocol::play::PlayState::Expedition { choices, .. } = &room.state else {
        panic!()
    };
    let next = Some((1, choices[0].action));
    assert!(first.play(&world, id, next).await.is_err());
    let resumed = replacement.play(&world, id, None).await.unwrap();
    assert_eq!(
        serde_json::to_value(&resumed).unwrap(),
        serde_json::to_value(&room).unwrap()
    );
    // Place a guard on the selected legal exit to isolate combat rollback.
    let mut game = load_expedition(&pool).await;
    let engine::adventure::Context::Dungeon(run) = &mut game.context else {
        panic!()
    };
    use engine::adventure::Direction;
    let dir = match choices[0].action {
        Move::North => Direction::North,
        Move::South => Direction::South,
        Move::East => Direction::East,
        Move::West => Direction::West,
        _ => panic!(),
    };
    let dest = run.rooms[0].at.step(dir);
    let book = game_content::load_play("../../content", s.catalog()).unwrap();
    run.spec.threat = 2;
    game.hero.hp = game.hero.max_hp - 1;
    game.pack = vec!["rowan".into()];
    run.rooms.iter_mut().find(|r| r.at == dest).unwrap().enemy =
        Some(run.spec.definition(&book).unwrap().inhabitants[0].clone());
    save_expedition(&pool, &game).await;
    let battle = replacement.play(&world, id, next).await.unwrap();
    assert_eq!(battle.revision, "2");
    let saved = serde_json::to_value(load_expedition(&pool).await).unwrap();
    assert!(
        roster
            .character(&world, id, Some(&first), Some("2"))
            .await
            .is_err()
    );
    assert!(
        roster
            .character(&world, id, Some(&replacement), Some("1"))
            .await
            .is_err()
    );
    let inspected = roster
        .character(&world, id, Some(&replacement), Some("2"))
        .await
        .unwrap();
    assert!(inspected.valid());
    let stats = inspected.combat.unwrap();
    assert!(stats.fighting);
    assert_eq!(stats.tonics, 1);
    assert_eq!(stats.hp, battle.hp as i16);
    assert_eq!(stats.points, battle.points);
    assert_eq!(
        serde_json::to_value(load_expedition(&pool).await).unwrap(),
        saved
    );
    let protocol::play::PlayState::Combat(b) = &battle.state else {
        panic!()
    };
    use protocol::play::{Decision, Skill};
    assert!(b.actions.iter().any(|c| c.skill == Skill::Weapon));
    sqlx::query("ALTER TABLE play_history ADD CONSTRAINT reject_turn CHECK (revision<3)")
        .execute(&pool)
        .await
        .unwrap();
    let attack = Some((
        2,
        Move::Decide(Decision {
            skill: Skill::Weapon,
            encounter: b.encounter,
            targets: [b.foes[0].id, 0],
        }),
    ));
    assert!(matches!(
        replacement.play(&world, id, attack).await,
        Err(Error::Storage(_))
    ));
    let retry = replacement.play(&world, id, None).await.unwrap();
    assert_eq!(
        serde_json::to_value(&retry).unwrap(),
        serde_json::to_value(&battle).unwrap()
    );
    sqlx::query("ALTER TABLE play_history DROP CONSTRAINT reject_turn")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(b.foes.len(), 2);
    let tonic = b
        .actions
        .iter()
        .find(|a| matches!(a.skill, Skill::Drink(_)))
        .unwrap();
    let drink = Some((
        2,
        Move::Decide(Decision {
            skill: tonic.skill,
            encounter: b.encounter,
            targets: [0, 0],
        }),
    ));
    let (a, b) = tokio::join!(
        replacement.play(&world, id, drink),
        replacement.play(&world, id, drink)
    );
    let after = a.unwrap();
    assert_eq!(after.revision, "3");
    assert_eq!(after.tonics, 0);
    let protocol::play::PlayState::Combat(turn) = &after.state else {
        panic!()
    };
    assert!(!turn.quick);
    assert!(
        turn.actions
            .iter()
            .any(|a| a.skill == Skill::Weapon && a.reason.is_none())
    );
    assert!(replacement.play(&world, id, attack).await.is_err());
    let resumed = again.for_account(1).unwrap().enter(id).await.unwrap();
    for snapshot in [b.unwrap(), resumed.play(&world, id, None).await.unwrap()] {
        assert_eq!(
            serde_json::to_value(snapshot).unwrap(),
            serde_json::to_value(&after).unwrap()
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_settlement(pool: PgPool) {
    use engine::adventure::{Command, Context, Event, Fate, Game};
    use protocol::play::Move;
    use termyra_server::characters::{Status, play::World};
    for realm in ["west", "iron"] {
        let s = store(&pool, realm).await;
        let roster = s.for_account(1).unwrap();
        let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
        let session = roster.enter(id).await.unwrap();
        let world = World::load(
            &pool,
            realm,
            None,
            game_content::load_play("../../content", s.catalog()).unwrap(),
        )
        .await
        .unwrap();
        session.play(&world, id, None).await.unwrap();
        session
            .play(&world, id, Some((0, Move::Depart(0))))
            .await
            .unwrap();
        let encoded: String =
            sqlx::query_scalar("SELECT state::text FROM play_states WHERE realm=$1 AND owner=1")
                .bind(realm)
                .fetch_one(&pool)
                .await
                .unwrap();
        let mut game: Game = serde_json::from_str(&encoded).unwrap();
        // Arrange the final decision in the isolated database. The actual
        // resolution, receipt, slot release and archival use the realm transaction.
        let action = if realm == "west" {
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            run.boss_defeated = true;
            run.gold = 7;
            game.pack.push("rowan".into());
            Move::Extract
        } else {
            let book = game_content::load_play("../../content", s.catalog()).unwrap();
            let mut terminal = None;
            for seed in 0..100 {
                let mut attempt = Game::new(game.home.clone(), game.hero.clone(), seed, &book);
                attempt.inventory = game.inventory.clone();
                attempt.initialize_company(&book, id).unwrap();
                let key = attempt.company.as_ref().unwrap().candidates[0].key();
                attempt
                    .apply(
                        &book,
                        Command::Company(protocol::play::CompanyAction::Hire(key, 0)),
                    )
                    .unwrap();
                attempt.apply(&book, Command::Depart(0)).unwrap();
                attempt.company.as_mut().unwrap().members[0].hero.hp = 0;
                attempt.hero.hp = 0;
                let Context::Dungeon(run) = &mut attempt.context else {
                    panic!()
                };
                run.saves = [2, 0];
                let mut probe = attempt.clone();
                if matches!(
                    probe.apply(&book, Command::DeathSave).unwrap()[0],
                    Event::Saved {
                        result: Some(Fate::Died),
                        ..
                    }
                ) {
                    terminal = Some(attempt);
                    break;
                }
            }
            game = terminal.unwrap();
            Move::DeathSave
        };
        sqlx::query("UPDATE play_states SET state=$2::text::jsonb WHERE realm=$1 AND owner=1")
            .bind(realm)
            .bind(serde_json::to_string(&game).unwrap())
            .execute(&pool)
            .await
            .unwrap();
        let cmd = Some((1, action));
        let (x, y) = tokio::join!(session.play(&world, id, cmd), session.play(&world, id, cmd));
        let result = if realm == "west" {
            let result = x.unwrap();
            assert_eq!(result.revision, y.unwrap().revision);
            result
        } else {
            assert_ne!(x.is_ok(), y.is_ok());
            x.or(y).unwrap()
        };
        let terminal:String=sqlx::query_scalar("SELECT initial_state::text FROM play_history WHERE realm=$1 AND owner=1 AND revision=2").bind(realm).fetch_one(&pool).await.unwrap();
        let snapshot: Game = serde_json::from_str(&terminal).unwrap();
        if realm == "west" {
            assert_eq!((result.gold.as_str(), result.xp.as_str()), ("17", "50"));
            assert_eq!(session.play(&world, id, cmd).await.unwrap().gold, "17");
            assert_eq!(
                roster
                    .enter(id)
                    .await
                    .unwrap()
                    .play(&world, id, None)
                    .await
                    .unwrap()
                    .xp,
                "50"
            );
            let next = roster.enter(id).await.unwrap();
            next.play(&world, id, Some((2, Move::Depart(4))))
                .await
                .unwrap();
            let before = load_expedition(&pool).await;
            assert!(session.receipt(&world, id, "3", 0, 0).await.is_err());
            assert!(next.receipt(&world, id, "3", 0, 1).await.is_err());
            for _ in 0..2 {
                let receipt = next.receipt(&world, id, "3", 0, 0).await.unwrap();
                assert!(receipt.valid());
                assert_eq!(receipt.xp, 50);
                assert!(receipt.rows.iter().all(|r| r.receipt));
                assert_eq!(receipt.rows[0].name, "Rowan cordial");
            }
            assert_eq!(before, load_expedition(&pool).await);
        } else {
            assert_eq!(snapshot.context, Context::Fallen);
            assert_eq!(snapshot.company.unwrap().members.len(), 1);
            assert!(session.play(&world, id, cmd).await.is_err());
            assert!(roster.enter(id).await.is_err());
            assert!(matches!(
                roster.inspect(id).await.unwrap().status,
                Status::Deceased
            ));
            assert_eq!(roster.list(false, None).await.unwrap().used, 0);
        }
    }
}

async fn load_expedition(pool: &PgPool) -> engine::adventure::Game {
    let json: String =
        sqlx::query_scalar("SELECT state::text FROM play_states WHERE realm='west' AND owner=1")
            .fetch_one(pool)
            .await
            .unwrap();
    serde_json::from_str(&json).unwrap()
}
async fn save_expedition(pool: &PgPool, game: &engine::adventure::Game) {
    sqlx::query("UPDATE play_states SET state=$1::text::jsonb WHERE realm='west' AND owner=1")
        .bind(serde_json::to_string(game).unwrap())
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_legacy_home_upgrade_only_on_commit(pool: PgPool) {
    use protocol::play::{Move, PlayState};
    use termyra_server::characters::play::World;
    let s = store(&pool, "west").await;
    let mut book = game_content::load_play("../../content", s.catalog()).unwrap();
    book.release.board_tiers = None;
    book.release.version = 1;
    book.families.clear();
    let original = World::load(&pool, "west", None, book).await.unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let session = roster.enter(id).await.unwrap();
    let before = session.play(&original, id, None).await.unwrap();
    let PlayState::Tavern(home) = &before.state else {
        panic!()
    };
    // Recreate the old stored shape under the original release digest.
    let read = "SELECT state::text FROM play_states WHERE realm='west' AND owner=1";
    let state: String = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&state).unwrap();
    let board = v.as_object_mut().unwrap().remove("board").unwrap();
    let specs = board["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| &entry["spec"])
        .collect::<Vec<_>>();
    v["context"] = serde_json::json!({"Tavern":specs});
    v["version"] = 1.into();
    for field in ["attributes", "skills"] {
        v["hero"].as_object_mut().unwrap().remove(field);
    }
    v["hero"]["hp"] = 1.into();
    v["hero"]["points"] = before.capacity.into();
    sqlx::query("UPDATE play_states SET state=$1::text::jsonb WHERE realm='west' AND owner=1")
        .bind(v.to_string())
        .execute(&pool)
        .await
        .unwrap();
    let mut book = game_content::load_play("../../content", s.catalog()).unwrap();
    book.release.board_tiers = Some(vec![1, 0, 3, 0, 2, 2]);
    book.release.theme = "Another release".into();
    let current = World::load(&pool, "west", None, book).await.unwrap();
    let restored = session.play(&current, id, None).await.unwrap();
    assert_eq!(restored.revision, "0");
    assert_eq!(
        serde_json::to_value(&restored.state).unwrap(),
        serde_json::to_value(&before.state).unwrap()
    );
    assert!(
        session
            .play(&current, id, Some((0, Move::Depart(5))))
            .await
            .is_err()
    );
    let state: String = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&state).unwrap(),
        v
    );
    let rested = session
        .play(&current, id, Some((0, Move::Rest)))
        .await
        .unwrap();
    assert_eq!(rested.points, home.rest_points);
    assert_eq!(rested.hp, rested.max_hp);
    let PlayState::Tavern(after) = rested.state else {
        panic!()
    };
    assert!(after.rested);
    assert_eq!(
        serde_json::to_value(&after.board).unwrap(),
        serde_json::to_value(&home.board).unwrap()
    );
    let replay = session
        .play(&current, id, Some((0, Move::Rest)))
        .await
        .unwrap();
    assert_eq!(replay.revision, "1");
    let state: String = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
    let upgraded: serde_json::Value = serde_json::from_str(&state).unwrap();
    assert_eq!(upgraded["version"], 2);
    assert_eq!(upgraded["seconds"], 28800);
    assert_eq!(upgraded["opportunities"], v["opportunities"]);
    assert_eq!(upgraded["board"], board);
    session
        .play(&current, id, Some((1, Move::Depart(0))))
        .await
        .unwrap();
    let mut game = load_expedition(&pool).await;
    assert_eq!(game.release, 1);
    assert_eq!(game.hero.attributes, [0; 6]);
    let engine::adventure::Context::Dungeon(run) = &mut game.context else {
        panic!()
    };
    run.rooms[1].visited = true;
    run.gold = 5;
    save_expedition(&pool, &game).await;
    let exit = Some((2, Move::Extract));
    sqlx::query("ALTER TABLE play_states ADD CONSTRAINT block_upgrade CHECK(revision<3)")
        .execute(&pool)
        .await
        .unwrap();
    assert!(session.play(&current, id, exit).await.is_err());
    assert_eq!(load_expedition(&pool).await, game);
    sqlx::query("ALTER TABLE play_states DROP CONSTRAINT block_upgrade")
        .execute(&pool)
        .await
        .unwrap();
    let (a, b) = tokio::join!(
        session.play(&current, id, exit),
        session.play(&current, id, exit)
    );
    let scene = a.unwrap();
    assert_eq!(
        serde_json::to_value(&scene).unwrap(),
        serde_json::to_value(b.unwrap()).unwrap()
    );
    let PlayState::Tavern(home) = scene.state else {
        panic!()
    };
    assert_eq!(home.board.contracts.len(), 6);
    let saved = load_expedition(&pool).await;
    assert_eq!(saved.release, 10);
    assert!(saved.board().unwrap().iter().all(|e| e.spec.case.is_some()));
    assert_eq!(saved.gold, game.gold + 5);
    assert!(!saved.hero.skills.is_empty());
    assert_ne!(saved.hero.attributes, [0; 6]);
    assert_eq!(
        roster
            .enter(id)
            .await
            .unwrap()
            .play(&current, id, None)
            .await
            .unwrap()
            .revision,
        "3"
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM play_history WHERE previous_release<>next_release"
        )
        .fetch_one(&pool)
        .await
        .unwrap(),
        1
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_discovery_retry_and_release_pin(pool: PgPool) {
    use protocol::play::{Move, PlayState, Verb};
    use termyra_server::characters::play::World;
    let s = store(&pool, "west").await;
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let session = roster.enter(id).await.unwrap();
    let world = World::load(
        &pool,
        "west",
        None,
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    session.play(&world, id, None).await.unwrap();
    session
        .play(&world, id, Some((0, Move::Depart(0))))
        .await
        .unwrap();
    let mut game = load_expedition(&pool).await;
    let engine::adventure::Context::Dungeon(run) = &mut game.context else {
        panic!()
    };
    let book = game_content::load_play("../../content", s.catalog()).unwrap();
    let family = run.spec.definition(&book).unwrap();
    let rubble = family
        .objects
        .iter()
        .find(|d| d.kind == engine::adventure::Kind::Rubble)
        .unwrap();
    run.rooms[0].objects = vec![engine::adventure::Object {
        id: rubble.id.clone(),
        ..Default::default()
    }];
    save_expedition(&pool, &game).await;
    let state = "SELECT state::text FROM play_states WHERE realm='west' AND owner=1";
    let before: String = sqlx::query_scalar(state).fetch_one(&pool).await.unwrap();
    for invalid in [
        Move::Interact(220, Verb::Search),
        Move::Interact(0, Verb::Loot),
    ] {
        assert!(session.play(&world, id, Some((1, invalid))).await.is_err());
    }
    assert_eq!(
        before,
        sqlx::query_scalar::<_, String>(state)
            .fetch_one(&pool)
            .await
            .unwrap()
    );
    let search = Some((1, Move::Interact(0, Verb::Search)));
    let (a, b) = tokio::join!(
        session.play(&world, id, search),
        session.play(&world, id, search)
    );
    let outcome = a.unwrap();
    let PlayState::Expedition { exploration, .. } = &outcome.state else {
        panic!()
    };
    assert!(exploration.outcome.as_ref().unwrap().check.is_some());
    let view = serde_json::to_value(outcome).unwrap();
    assert_eq!(view, serde_json::to_value(b.unwrap()).unwrap());
    assert!(
        session
            .play(&world, id, Some((2, Move::Interact(0, Verb::Search))))
            .await
            .is_err()
    );
    let mut replacement = game_content::load_play("../../content", s.catalog()).unwrap();
    for f in &mut replacement.families {
        f.title = "Updated release".into();
        for r in &mut f.rooms {
            r.name = "New room".into()
        }
    }
    let world = World::load(&pool, "west", None, replacement).await.unwrap();
    let new_session = roster.enter(id).await.unwrap();
    assert_eq!(
        view,
        serde_json::to_value(new_session.play(&world, id, None).await.unwrap()).unwrap()
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM play_history WHERE realm='west' AND owner=1"
        )
        .fetch_one(&pool)
        .await
        .unwrap(),
        3
    );
    // An incompatible class resource must leave a working release behind.
    let mut next = game_content::load_play("../../content", s.catalog()).unwrap();
    next.classes
        .iter_mut()
        .find(|d| d.id == "warrior")
        .unwrap()
        .resource = engine::combat::Resource::Mana;
    next.release.theme = "Incompatible".into();
    let incompatible = World::load(&pool, "west", None, next).await.unwrap();
    let mut state = load_expedition(&pool).await;
    let engine::adventure::Context::Dungeon(run) = &mut state.context else {
        panic!()
    };
    run.rooms[1].visited = true;
    save_expedition(&pool, &state).await;
    let returned = new_session
        .play(&incompatible, id, Some((2, Move::Extract)))
        .await
        .unwrap();
    let PlayState::Tavern(t) = returned.state else {
        panic!()
    };
    assert_ne!(t.board.theme, "Incompatible");
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM play_history WHERE next_release IS NOT NULL"
        )
        .fetch_one(&pool)
        .await
        .unwrap(),
        0
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_inventory(pool: PgPool) {
    use protocol::play::{InventoryAction::*, Move};
    use termyra_server::characters::play::World;
    let s = store(&pool, "west").await;
    let world = World::load(
        &pool,
        "west",
        None,
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let a = roster.enter(id).await.unwrap();
    a.play(&world, id, None).await.unwrap();
    // Older saves have no mutable equipment. Read twice before committing.
    sqlx::query("UPDATE play_states SET state=state-'inventory'")
        .execute(&pool)
        .await
        .unwrap();
    let bag = a.bag(&world, id, "0", 0, false).await.unwrap();
    let mut release = game_content::load_play("../../content", s.catalog()).unwrap();
    release.goods.clear();
    release.treasures.clear();
    // Install a pre-A9 snapshot without altering any release in place.
    World::load(&pool, "west", None, release).await.unwrap();
    sqlx::query("UPDATE play_states SET release=(SELECT digest FROM play_releases WHERE definitions->'goods'='[]'::jsonb)").execute(&pool).await.unwrap();
    let mut newer = game_content::load_play("../../content", s.catalog()).unwrap();
    for good in &mut newer.goods {
        good.weight += 1;
        good.power += 1;
        good.name = "Changed".into();
    }
    newer.treasures.clear();
    let world = World::load(&pool, "west", None, newer).await.unwrap();
    let again = a.bag(&world, id, "0", 0, false).await.unwrap();
    assert_eq!(
        serde_json::to_value(&bag).unwrap(),
        serde_json::to_value(again).unwrap()
    );
    let sheet = roster
        .character(&world, id, Some(&a), Some("0"))
        .await
        .unwrap();
    assert!(sheet.items.iter().all(|i| i.0 != "Changed"));
    assert!(load_expedition(&pool).await.inventory.is_none());
    let k = bag.rows.iter().find(|r| r.worn == Some(0)).unwrap().key;
    let remove = Some((0, Move::Inventory(Remove(k))));
    let (x, y) = tokio::join!(a.play(&world, id, remove), a.play(&world, id, remove));
    assert_eq!(x.unwrap().revision, "1");
    assert_eq!(y.unwrap().revision, "1");
    let b = roster.enter(id).await.unwrap();
    assert!(a.bag(&world, id, "1", 0, false).await.is_err());
    assert!(b.bag(&world, id, "0", 0, false).await.is_err());
    let new = b.bag(&world, id, "1", 0, false).await.unwrap();
    assert_eq!(bag.load, new.load);
    assert_eq!(bag.rows.len(), new.rows.len());
    assert!(new.rows.iter().all(|r| r.worn != Some(0)));
    assert!(
        b.play(&world, id, Some((0, Move::Inventory(Equip(k, false)))))
            .await
            .is_err()
    );
    b.play(&world, id, Some((1, Move::Inventory(Equip(k, false)))))
        .await
        .unwrap();
    let restored = b.bag(&world, id, "2", 0, false).await.unwrap();
    assert_eq!(restored.current.attack, bag.current.attack);
    assert_eq!(restored.current.die, bag.current.die);
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_merchant(pool: PgPool) {
    use protocol::{
        inventory::{InventoryAction, Trade},
        play::Move,
    };
    use termyra_server::characters::play::World;
    let s = store(&pool, "west").await;
    let world = World::load(
        &pool,
        "west",
        None,
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let a = roster.enter(id).await.unwrap();
    a.play(&world, id, None).await.unwrap();
    let mut g = load_expedition(&pool).await;
    g.gold = 12;
    save_expedition(&pool, &g).await;
    let mut offset = 0;
    let mut buy = None;
    loop {
        let page = a.bag(&world, id, "0", offset, true).await.unwrap();
        assert!(page.valid());
        offset += page.rows.len() as u16;
        for row in page.rows {
            let q = row.quote.unwrap();
            if q.kind == Trade::Buy && row.name == "Rowan cordial" {
                buy = Some((
                    0,
                    Move::Inventory(InventoryAction::Trade(q.kind, row.key, 2, q.unit)),
                ));
            }
        }
        if !page.more {
            break;
        }
    }
    assert!(buy.is_some());
    let (left, right) = tokio::join!(a.play(&world, id, buy), a.play(&world, id, buy));
    assert_eq!(left.unwrap().revision, "1");
    assert_eq!(right.unwrap().revision, "1");
    let b = roster.enter(id).await.unwrap();
    assert!(a.bag(&world, id, "1", 0, true).await.is_err());
    assert!(b.bag(&world, id, "0", 0, true).await.is_err());
    assert_eq!(b.play(&world, id, buy).await.unwrap().revision, "1");
    let saved = load_expedition(&pool).await;
    assert_eq!(saved.gold, 0);
    assert_eq!(saved.pack.len(), g.pack.len() + 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_company(pool: PgPool) {
    use engine::adventure::{Context, Direction};
    use protocol::play::{CompanyAction::*, Decision, Move, PlayState, Skill};
    use termyra_server::characters::play::World;
    let s = store(&pool, "west").await;
    let book = game_content::load_play("../../content", s.catalog()).unwrap();
    let world = World::load(
        &pool,
        "west",
        None,
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let a = roster.enter(id).await.unwrap();
    a.play(&world, id, None).await.unwrap();
    // Reproduce initiative as well as the roster. A random tier-three keeper
    // can incapacitate a level-one member before their first defensive turn.
    let saved = load_expedition(&pool).await;
    let mut state = engine::adventure::Game::new(saved.home, saved.hero, 13, &book);
    state.inventory = saved.inventory;
    state.initialize_company(&book, id).unwrap();
    state.gold = 16;
    save_expedition(&pool, &state).await;
    for rev in 0..3 {
        let data = a.company(&world, id, &rev.to_string(), 0).await.unwrap();
        assert!(data.valid());
        let prospect = data.rows.iter().find(|r| r.candidate).unwrap();
        let sheet = roster
            .member_report(
                Some(prospect.key),
                &world,
                id,
                Some(&a),
                Some(&rev.to_string()),
            )
            .await
            .unwrap();
        assert!(sheet.valid());
        assert_eq!(sheet.name, prospect.name);
        let hire = Some((rev, Move::Company(Hire(prospect.key, data.fee))));
        let (x, y) = tokio::join!(a.play(&world, id, hire), a.play(&world, id, hire));
        assert_eq!(x.unwrap().revision, y.unwrap().revision);
    }
    let g = load_expedition(&pool).await;
    assert_eq!(g.gold, 0);
    for member in g.company.as_ref().unwrap().active() {
        let bag = a
            .member_bag(&world, id, "3", 0, member.key(), false)
            .await
            .unwrap();
        assert!(bag.valid());
        assert_eq!(bag.member, Some((member.key(), member.name.clone())));
        let prices = a
            .member_bag(&world, id, "3", 0, member.key(), true)
            .await
            .unwrap();
        assert!(prices.valid());
        assert_eq!(prices.shop.unwrap().fitting, Some([bag.load, bag.capacity]));
        assert_eq!(prices.load, g.load(&book).unwrap());
    }
    assert_eq!(g.company.unwrap().active().count(), 3);
    let room = a
        .play(&world, id, Some((3, Move::Depart(3))))
        .await
        .unwrap();
    let PlayState::Expedition { choices, .. } = room.state else {
        panic!()
    };
    let action = choices[0].action;
    let direction = match action {
        Move::North => Direction::North,
        Move::South => Direction::South,
        Move::West => Direction::West,
        Move::East => Direction::East,
        _ => panic!(),
    };
    let mut game = load_expedition(&pool).await;
    let Context::Dungeon(run) = &mut game.context else {
        panic!()
    };
    let at = run.rooms[0].at.step(direction);
    run.rooms.iter_mut().find(|r| r.at == at).unwrap().enemy = Some(run.spec.boss(&book).into());
    save_expedition(&pool, &game).await;
    let mut view = a.play(&world, id, Some((4, action))).await.unwrap();
    let second = roster.enter(id).await.unwrap();
    assert!(a.company(&world, id, "5", 0).await.is_err());
    assert_eq!(
        serde_json::to_value(&view).unwrap(),
        serde_json::to_value(second.play(&world, id, None).await.unwrap()).unwrap()
    );
    let mut actors = std::collections::HashSet::new();
    for rev in 5..9 {
        assert!(view.valid());
        let PlayState::Combat(c) = view.state else {
            panic!()
        };
        assert_eq!(c.party.len(), 4);
        actors.insert(c.order[0]);
        let act = Move::Decide(Decision {
            skill: Skill::Defend,
            targets: [0, 0],
            encounter: c.encounter,
        });
        view = second.play(&world, id, Some((rev, act))).await.unwrap();
    }
    assert_eq!(actors.len(), 4);
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_advanced_sheets(pool: PgPool) {
    use protocol::{company::CompanyAction::*, play::Move};
    use termyra_server::characters::play::World;
    let store = store(&pool, "west").await;
    let world = World::load(
        &pool,
        "west",
        None,
        game_content::load_play("../../content", store.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = store.for_account(1).unwrap();
    let id = roster
        .create(key(1), &draft(&store, "Sable"))
        .await
        .unwrap();
    let session = roster.enter(id).await.unwrap();
    session.play(&world, id, None).await.unwrap();
    let page = session.company(&world, id, "0", 0).await.unwrap();
    let ally = page.rows[0].key;
    session
        .play(&world, id, Some((0, Move::Company(Hire(ally, page.fee)))))
        .await
        .unwrap();
    let mut saved = load_expedition(&pool).await;
    saved.xp = 4000;
    saved.company.as_mut().unwrap().members[0].xp = 4000;
    save_expedition(&pool, &saved).await;
    let mut rev = 1;
    for member in [0, ally] {
        for level in 2..=6 {
            let action = Move::Company(Advance(member, level, if level == 6 { 6 } else { 0 }));
            let next = session.play(&world, id, Some((rev, action))).await.unwrap();
            assert_eq!(
                session
                    .play(&world, id, Some((rev, action)))
                    .await
                    .unwrap()
                    .revision,
                next.revision
            );
            rev += 1;
        }
    }
    let session = roster.enter(id).await.unwrap();
    for member in [None, Some(ally)] {
        let data = roster
            .member_report(member, &world, id, Some(&session), Some(&rev.to_string()))
            .await
            .unwrap();
        assert!(data.valid());
        assert_eq!(data.level, 20);
        let combat = data.combat.as_ref().unwrap();
        assert_eq!(combat.proficiency, 6);
        assert_eq!(combat.actions.len(), 9);
        if member.is_none() {
            let row = roster.list(false, None).await.unwrap().entries.remove(0);
            assert_eq!(row.attributes, Some(data.attributes.clone().map(|s| s.1)));
            assert_eq!(data.attributes[0].1, 20);
        }
        let reply = protocol::roster::CharacterReply::Character {
            request: u32::MAX,
            data: Box::new(data),
        };
        assert!(serde_json::to_vec(&reply).unwrap().len() <= protocol::LIMIT);
    }
}
