use engine::creation::Draft;
use server::characters::{Change::*, Error, Store};
use sqlx::PgPool;
use std::num::NonZeroU128;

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
        "creation-v1.json",
        include_bytes!("../../../content/creation-v1.json"),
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
    let mut tx = pool.begin().await.unwrap();
    current.lock(&mut tx).await.unwrap();
    tx.commit().await.unwrap();
    a.manage(key(2), id, Delete).await.unwrap();
    assert!(matches!(a.enter(id).await, Err(Error::Unavailable)));
    a.manage(key(3), id, Restore).await.unwrap();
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
