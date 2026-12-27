use game_rules::creation::Draft;
use sqlx::PgPool;
use std::num::NonZeroU128;
use termyra_server::characters::{Change::*, Error, Store};

async fn play(
    session: &termyra_server::characters::Session<'_>,
    world: &termyra_server::characters::play::World,
    id: game_rules::CharacterId,
    decision: Option<(i64, protocol::play::Move)>,
) -> Result<protocol::play::Scene, Error> {
    let (scene, reply) = session.play(world, id, decision, u32::MAX).await?;
    assert!(reply.len() <= protocol::MAX_SERVER_MESSAGE_BYTES);
    Ok(scene)
}

fn key(i: u128) -> NonZeroU128 {
    NonZeroU128::new(i).unwrap()
}
async fn store(pool: &PgPool, realm: &str) -> Store {
    store_with_slots(pool, realm, 1).await
}
async fn store_with_slots(pool: &PgPool, realm: &str, slots: u8) -> Store {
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
    let mut tx = pool.begin().await.unwrap();
    let store = Store::load(
        &mut tx,
        pool.clone(),
        realm.into(),
        slots.try_into().unwrap(),
        game_content::load("../../content").unwrap(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    store
}

async fn load_world(
    pool: &PgPool,
    realm: &str,
    book: game_rules::adventure::Book,
) -> Result<termyra_server::characters::play::World, Error> {
    let mut tx = pool.begin().await?;
    let world = termyra_server::characters::play::World::load(&mut tx, realm, book).await?;
    tx.commit().await?;
    Ok(world)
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

#[sqlx::test(migrations = "../../migrations")]
async fn session_replacement(pool: PgPool) {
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
async fn expedition_resume(pool: PgPool) {
    use protocol::play::Move;
    let s = store(&pool, "west").await;
    let world = load_world(
        &pool,
        "west",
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
    let home = play(&first, &world, id, None).await.unwrap();
    assert_eq!(home.location, "The Tin Bell");
    assert_eq!(home.revision, "0");
    let mut renamed = game_content::load_play("../../content", s.catalog()).unwrap();
    renamed.home.name = "Edited sign".into();
    let text = "Channel your class through this tool.";
    for good in &mut renamed.goods {
        good.description = text.into();
    }
    let same = load_world(&pool, "west", renamed).await.unwrap();
    let mut relabeled = play(&first, &same, id, None).await.unwrap();
    assert_eq!(relabeled.location, "Edited sign");
    relabeled.location.clone_from(&home.location);
    assert_eq!(
        serde_json::to_value(relabeled).unwrap(),
        serde_json::to_value(&home).unwrap()
    );
    let edited = first.bag(&same, id, "0", 0, false).await.unwrap();
    assert!(edited.rows.iter().any(|r| r.description == text));
    let pack = first.bag(&world, id, "0", 0, false).await.unwrap();
    assert!(pack.valid() && pack.rows.iter().any(|r| r.worn == Some(0)));
    assert!(first.bag(&world, id, "1", 0, false).await.is_err());
    assert!(
        play(
            &first,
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
    use protocol::play::Service::*;
    assert!(home.story.opening && home.story.prologue.is_some());
    assert_eq!(
        tavern.services,
        [Board, Rest, Sheet, Recruit, Merchant, Journal]
    );
    let visible = serde_json::to_string(&home).unwrap();
    assert!(!visible.contains("seed") && !visible.contains("choices"));
    assert_eq!(
        visible,
        serde_json::to_string(&play(&first, &world, id, None).await.unwrap()).unwrap()
    );
    assert!(
        play(&first, &world, id, Some((0, Move::Depart(u32::MAX))))
            .await
            .is_err()
    );
    assert_eq!(
        visible,
        serde_json::to_string(&play(&first, &world, id, None).await.unwrap()).unwrap()
    );
    // Set the two-foe budget before generation. Threat changes the seeded
    // trap and cache placement that must still match on reconnect.
    sqlx::query(
        "UPDATE play_states SET state=jsonb_set(state, '{board,entries,0,spec,threat}', '2')
         WHERE realm='west' AND owner=1",
    )
    .execute(&pool)
    .await
    .unwrap();
    // Changing only threat must fail closed. Generate a whole matching
    // offer, since the bounty also depends on the work and any second job.
    assert!(matches!(
        play(&first, &world, id, None).await,
        Err(Error::Content(_))
    ));
    let book = game_content::load_play("../../content", s.catalog()).unwrap();
    let actor = load_expedition(&pool).await.hero;
    let offer = (0..100)
        .find_map(|seed| {
            let fixture = game_rules::adventure::Game::new(actor.clone(), seed, &book);
            fixture
                .board()?
                .iter()
                .find(|o| o.spec.threat == 2 && o.spec.has_quest() && o.spec.inhabitants.is_empty())
                .map(|o| o.spec.clone())
        })
        .unwrap();
    sqlx::query(
        "UPDATE play_states SET state=jsonb_set(state, '{board,entries,0,spec}', $1)
         WHERE realm='west' AND owner=1",
    )
    .bind(serde_json::to_value(offer).unwrap())
    .execute(&pool)
    .await
    .unwrap();
    let command = Some((0, Move::Depart(tavern.board.journeys[0].id)));
    let (a, b) = tokio::join!(
        play(&first, &world, id, command.clone()),
        play(&first, &world, id, command)
    );
    let room = a.unwrap();
    assert_eq!(room.revision, "1");
    assert_eq!(room.location, b.unwrap().location);
    assert!(
        play(&first, &world, id, Some((0, Move::Depart(1))))
            .await
            .is_err()
    );
    assert!(
        play(&first, &world, id, Some((1, Move::Extract)))
            .await
            .is_err()
    );
    let again = store(&pool, "west").await;
    let replacement = again.for_account(1).unwrap().enter(id).await.unwrap();
    let protocol::play::PlayState::Expedition { choices, .. } = &room.state else {
        panic!()
    };
    let next = Some((1, choices[0].action.clone()));
    assert!(play(&first, &world, id, next.clone()).await.is_err());
    let resumed = play(&replacement, &world, id, None).await.unwrap();
    assert_eq!(
        serde_json::to_value(&resumed).unwrap(),
        serde_json::to_value(&room).unwrap()
    );
    // Place a guard on the selected legal exit to isolate combat rollback.
    let mut game = load_expedition(&pool).await;
    let game_rules::adventure::Context::Dungeon(run) = &mut game.context else {
        panic!()
    };
    use game_rules::adventure::Direction;
    let dir = match choices[0].action {
        Move::North => Direction::North,
        Move::South => Direction::South,
        Move::East => Direction::East,
        Move::West => Direction::West,
        _ => panic!(),
    };
    let dest = run.rooms[0].at.step(dir);
    game.hero.hp = game.hero.max_hp - 1;
    game.inventory.grant(&book, "rowan", 1, false).unwrap();
    // Select a two-foe formation using the real budget and eligible leads.
    let room = run.rooms.iter().position(|r| r.at == dest).unwrap();
    let level = run.spec.level();
    let guards = run.spec.definition(&book).unwrap().inhabitants.clone();
    assert!(guards.iter().any(|id| {
        if !book
            .enemies
            .iter()
            .any(|e| e.id == *id && e.eligible(level))
        {
            return false;
        }
        run.place_group(&book, room, id).unwrap();
        run.groups.last().unwrap().roster().len() == 2
    }));
    let group = run.groups.last_mut().unwrap();
    group.population = None;
    group.attitude = game_rules::adventure::Attitude::Hostile;
    save_expedition(&pool, &game).await;
    // Each corruption still decodes. None may be silently repaired, accepted
    // by another reader or allowed to become the next committed revision.
    let saved = serde_json::to_value(&game).unwrap();
    let replace = "UPDATE play_states SET state=$1 WHERE realm='west' AND owner=1";
    for defect in [
        "missing group",
        "extra gold",
        "oversized stack",
        "extra key",
        "altered attack",
        "unearned weapon bonus",
        "orphaned lock",
        "floor",
        "visibility",
        "placement",
    ] {
        let mut damaged = saved.clone();
        let run = &mut damaged["context"]["Dungeon"];
        match defect {
            "extra gold" => run["rooms"][0]["gold"] = u16::MAX.into(),
            "oversized stack" => damaged["inventory"]["stacks"][0]["count"] = u8::MAX.into(),
            "extra key" => run["keys"] = serde_json::json!(["Iron"]),
            "missing group" => {
                run["groups"].as_array_mut().unwrap().pop();
            }
            "unearned weapon bonus" => damaged["hero"]["weapon_modifier"] = 99.into(),
            "altered attack" => {
                let group = run["groups"].as_array_mut().unwrap().last_mut().unwrap();
                group["members"][0]["attack"] = 99.into();
            }
            "orphaned lock" => run["paths"][0]["barrier"] = "Locked".into(),
            "floor" => run["rooms"][0]["lower"] = true.into(),
            "visibility" => {
                run["paths"][0]["visible"] = (!run["paths"][0]["visible"].as_bool().unwrap()).into()
            }
            "placement" => {
                run["rooms"][1]["archetype"] = run["rooms"][0]["archetype"].clone();
            }
            _ => unreachable!(),
        }
        assert_ne!(damaged, saved);
        sqlx::query(replace)
            .bind(&damaged)
            .execute(&pool)
            .await
            .unwrap();
        assert!(
            matches!(
                play(&replacement, &world, id, next.clone()).await,
                Err(Error::Content(_))
            ),
            "{defect}"
        );
        assert!(matches!(
            replacement.bag(&world, id, "1", 0, false).await,
            Err(Error::Content(_))
        ));
        assert_eq!(
            serde_json::to_value(load_expedition(&pool).await).unwrap(),
            damaged
        );
    }
    sqlx::query(replace)
        .bind(&saved)
        .execute(&pool)
        .await
        .unwrap();
    let battle = play(&replacement, &world, id, next).await.unwrap();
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
    assert_eq!(stats.supplies, 1);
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
        play(&replacement, &world, id, attack.clone()).await,
        Err(Error::Storage(_))
    ));
    let retry = play(&replacement, &world, id, None).await.unwrap();
    assert_eq!(
        serde_json::to_value(&retry).unwrap(),
        serde_json::to_value(&battle).unwrap()
    );
    sqlx::query("ALTER TABLE play_history DROP CONSTRAINT reject_turn")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(b.foes.len(), 2);
    let supply = b
        .actions
        .iter()
        .find(|a| matches!(a.skill, Skill::Use(_)))
        .unwrap();
    let use_item = Some((
        2,
        Move::Decide(Decision {
            skill: supply.skill,
            encounter: b.encounter,
            targets: [0, 0],
        }),
    ));
    let (a, b) = tokio::join!(
        play(&replacement, &world, id, use_item.clone()),
        play(&replacement, &world, id, use_item)
    );
    let after = a.unwrap();
    assert_eq!(after.revision, "3");
    assert_eq!(after.supplies, 0);
    let protocol::play::PlayState::Combat(turn) = &after.state else {
        panic!()
    };
    assert!(!turn.quick);
    let Skill::Use(key) = supply.skill else {
        unreachable!()
    };
    assert_eq!(turn.consumed, [(key, "Rowan cordial".into())]);
    assert!(
        turn.actions
            .iter()
            .any(|a| a.skill == Skill::Weapon && a.reason.is_none())
    );
    assert!(play(&replacement, &world, id, attack).await.is_err());
    let resumed = again.for_account(1).unwrap().enter(id).await.unwrap();
    for snapshot in [b.unwrap(), play(&resumed, &world, id, None).await.unwrap()] {
        assert_eq!(
            serde_json::to_value(snapshot).unwrap(),
            serde_json::to_value(&after).unwrap()
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_settlement(pool: PgPool) {
    use game_rules::adventure::{Command, Context, Event, Fate, Game};
    use protocol::play::Move;
    use termyra_server::characters::Status;
    for realm in ["west", "iron"] {
        let s = store(&pool, realm).await;
        let roster = s.for_account(1).unwrap();
        let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
        let session = roster.enter(id).await.unwrap();
        let world = load_world(
            &pool,
            realm,
            game_content::load_play("../../content", s.catalog()).unwrap(),
        )
        .await
        .unwrap();
        play(&session, &world, id, None).await.unwrap();
        let encoded: String =
            sqlx::query_scalar("SELECT state::text FROM play_states WHERE realm=$1 AND owner=1")
                .bind(realm)
                .fetch_one(&pool)
                .await
                .unwrap();
        let mut game: Game = serde_json::from_str(&encoded).unwrap();
        // Take the kit before departure. Floor stacks belong to one map.
        play(&session, &world, id, Some((0, Move::Depart(0))))
            .await
            .unwrap();
        // Arrange the final decision in the isolated database. The actual
        // resolution, receipt, slot release and archival use the realm transaction.
        let action = if realm == "west" {
            let book = game_content::load_play("../../content", s.catalog()).unwrap();
            game = (0..200)
                .find_map(|seed| {
                    let mut sample = Game::new(game.hero.clone(), seed, &book);
                    sample.company = game.company.clone();
                    sample.inventory = game.inventory.clone();
                    let id = sample
                        .board()?
                        .iter()
                        .find(|o| {
                            o.spec
                                .inhabitants
                                .iter()
                                .any(|lead| o.spec.requires_group(lead))
                        })?
                        .id;
                    sample.apply(&book, Command::Depart(id)).ok()?;
                    Some(sample)
                })
                .unwrap();
            let Context::Dungeon(run) = &mut game.context else {
                panic!()
            };
            let defeated = run
                .groups
                .iter_mut()
                .find(|g| run.spec.generated().unwrap().requires_group(&g.lead))
                .unwrap();
            defeated.resolution = game_rules::adventure::GroupResolution::Victory;
            defeated.members.clear();
            assert!(run.quest_complete());
            run.gold = 7;
            game.inventory.grant(&book, "rowan", 1, true).unwrap();
            Move::Extract
        } else {
            let book = game_content::load_play("../../content", s.catalog()).unwrap();
            let mut terminal = None;
            for seed in 0..100 {
                let mut attempt = Game::new(game.hero.clone(), seed, &book);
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
        stage_expedition(&pool, realm, &game).await;
        let cmd = Some((1, action));
        let (x, y) = tokio::join!(
            play(&session, &world, id, cmd.clone()),
            play(&session, &world, id, cmd.clone())
        );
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
            let Context::Dungeon(run) = &game.context else {
                panic!()
            };
            let book = game_content::load_play("../../content", s.catalog()).unwrap();
            let (base, bonus) = run.settlement_xp(&book, true).unwrap();
            let reward = run.earned + base + bonus;
            let gold = (game.gold + 7 + u64::from(run.spec.bounty())).to_string();
            let xp = (game.xp + u64::from(reward)).to_string();
            assert_eq!((&result.gold, &result.xp), (&gold, &xp));
            assert_eq!(play(&session, &world, id, cmd).await.unwrap().gold, gold);
            assert_eq!(
                play(&roster.enter(id).await.unwrap(), &world, id, None)
                    .await
                    .unwrap()
                    .xp,
                xp
            );
            let next = roster.enter(id).await.unwrap();
            let protocol::play::PlayState::Tavern(home) = result.state else {
                panic!()
            };
            play(
                &next,
                &world,
                id,
                Some((2, Move::Depart(home.board.journeys[0].id))),
            )
            .await
            .unwrap();
            let before = load_expedition(&pool).await;
            assert!(session.receipt(&world, id, "3", 0, 0).await.is_err());
            assert!(next.receipt(&world, id, "3", 0, 1).await.is_err());
            for _ in 0..2 {
                let receipt = next.receipt(&world, id, "3", 0, 0).await.unwrap();
                assert!(receipt.valid());
                assert_eq!(receipt.xp, reward);
                assert!(receipt.rows.iter().all(|r| r.receipt));
                assert_eq!(receipt.rows[0].name, "Rowan cordial");
            }
            assert_eq!(before, load_expedition(&pool).await);
        } else {
            assert_eq!(snapshot.context, Context::Fallen);
            assert_eq!(snapshot.company.unwrap().members.len(), 1);
            assert!(play(&session, &world, id, cmd).await.is_err());
            assert!(roster.enter(id).await.is_err());
            assert!(matches!(
                roster.inspect(id).await.unwrap().status,
                Status::Deceased
            ));
            assert_eq!(roster.list(false, None).await.unwrap().used, 0);
        }
    }
}

async fn load_expedition(pool: &PgPool) -> game_rules::adventure::Game {
    let json: String =
        sqlx::query_scalar("SELECT state::text FROM play_states WHERE realm='west' AND owner=1")
            .fetch_one(pool)
            .await
            .unwrap();
    serde_json::from_str(&json).unwrap()
}
async fn save_expedition(pool: &PgPool, game: &game_rules::adventure::Game) {
    stage_expedition(pool, "west", game).await;
}

// Fixtures that substitute a whole expedition must stage its departure too.
async fn stage_expedition(pool: &PgPool, realm: &str, game: &game_rules::adventure::Game) {
    sqlx::query(
        "WITH changed AS (
             UPDATE play_states SET state=$1::text::jsonb WHERE realm=$2 AND owner=1
             RETURNING realm, owner, character_id, state
         )
         UPDATE play_history h SET initial_state=s.state
         FROM changed s JOIN characters c ON (c.realm,c.owner,c.id)=(s.realm,s.owner,s.character_id)
         WHERE (h.realm,h.owner,h.character_id,h.revision)=(s.realm,s.owner,s.character_id,c.adventure_id)"
    )
        .bind(serde_json::to_string(game).unwrap())
        .bind(realm)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_discovery_retry_and_release_pin(pool: PgPool) {
    use protocol::play::{Move, PlayState, Verb};
    let s = store(&pool, "west").await;
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let session = roster.enter(id).await.unwrap();
    let world = load_world(
        &pool,
        "west",
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    play(&session, &world, id, None).await.unwrap();
    let home = load_expedition(&pool).await;
    play(&session, &world, id, Some((0, Move::Depart(0))))
        .await
        .unwrap();
    let book = game_content::load_play("../../content", s.catalog()).unwrap();
    // Pick a generated site deterministically. Never replace an existing room's objects.
    let (mut game, i, n) = (0..512)
        .find_map(|seed| {
            let mut fixture = game_rules::adventure::Game::new(home.hero.clone(), seed, &book);
            fixture.company = home.company.clone();
            fixture.inventory = home.inventory.clone();
            fixture
                .apply(&book, game_rules::adventure::Command::Depart(0))
                .unwrap();
            let game_rules::adventure::Context::Dungeon(run) = &fixture.context else {
                panic!()
            };
            // Isolate discovery from patrols that could start combat after Search.
            if !run.groups.is_empty() {
                return None;
            }
            let family = run.spec.definition(&book)?;
            let (i, n) = run.rooms.iter().enumerate().find_map(|(i, room)| {
                room.objects
                    .iter()
                    .position(|o| {
                        family
                            .objects
                            .iter()
                            .any(|d| d.id == o.id && d.cache == Some(Verb::Move))
                    })
                    .map(|n| (i, n as u8))
            })?;
            Some((fixture, i, n))
        })
        .unwrap();
    let game_rules::adventure::Context::Dungeon(run) = &mut game.context else {
        panic!()
    };
    run.position = i;
    run.rooms[i].visited = true;
    assert!(run.matches_checkpoint(run));
    assert!(game.valid_loadouts(&book));
    assert!(game.valid_world(&book));
    save_expedition(&pool, &game).await;
    let state = "SELECT state::text FROM play_states WHERE realm='west' AND owner=1";
    let before: String = sqlx::query_scalar(state).fetch_one(&pool).await.unwrap();
    for invalid in [
        Move::Interact(220, Verb::Search),
        Move::Interact(n, Verb::Loot),
    ] {
        assert!(
            play(&session, &world, id, Some((1, invalid)))
                .await
                .is_err()
        );
    }
    assert_eq!(
        before,
        sqlx::query_scalar::<_, String>(state)
            .fetch_one(&pool)
            .await
            .unwrap()
    );
    let search = Some((1, Move::Interact(n, Verb::Search)));
    let (a, b) = tokio::join!(
        play(&session, &world, id, search.clone()),
        play(&session, &world, id, search)
    );
    let outcome = a.unwrap();
    let PlayState::Expedition { exploration, .. } = &outcome.state else {
        panic!()
    };
    assert!(exploration.outcome.as_ref().unwrap().check.is_some());
    let view = serde_json::to_value(outcome).unwrap();
    assert_eq!(view, serde_json::to_value(b.unwrap()).unwrap());
    assert!(
        play(
            &session,
            &world,
            id,
            Some((2, Move::Interact(n, Verb::Search)))
        )
        .await
        .is_err()
    );
    let saved = load_expedition(&pool).await;
    let revised = || {
        let mut book = game_content::load_play("../../content", s.catalog()).unwrap();
        book.entities[0]
            .observation
            .push("A different view.".into());
        book.home.name = "Renamed inn".into();
        book.requests.first_mut().unwrap().request = "The village needs help.".into();
        for family in &mut book.families {
            for room in &mut family.rooms {
                room.description = "A new inscription catches the light.".into();
            }
        }
        book
    };
    let revised_world = load_world(&pool, "west", revised()).await.unwrap();
    let resumed = play(&session, &revised_world, id, None).await.unwrap();
    assert!(resumed.description.contains("new inscription"));
    assert_eq!(saved, load_expedition(&pool).await);
    let mut incompatible = revised();
    incompatible.enemies[0].hp += 1;
    assert!(load_world(&pool, "west", incompatible).await.is_err());
    assert_eq!(saved, load_expedition(&pool).await);
    let new_session = roster.enter(id).await.unwrap();
    assert_eq!(
        view,
        serde_json::to_value(play(&new_session, &world, id, None).await.unwrap()).unwrap()
    );
    let mut expanded = revised();
    let mut extra = expanded.enemies[0].clone();
    extra.id = "unused_enemy".into();
    expanded.enemies.push(extra);
    expanded.market.upgrade += 1;
    let expanded = load_world(&pool, "west", expanded).await.unwrap();
    play(&new_session, &expanded, id, None).await.unwrap();
    assert_eq!(saved, load_expedition(&pool).await);
    assert!(load_world(&pool, "west", revised()).await.is_err());
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM play_history WHERE realm='west' AND owner=1"
        )
        .fetch_one(&pool)
        .await
        .unwrap(),
        3
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_inventory(pool: PgPool) {
    use protocol::play::{InventoryAction::*, Move};
    let s = store(&pool, "west").await;
    let world = load_world(
        &pool,
        "west",
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let a = roster.enter(id).await.unwrap();
    play(&a, &world, id, None).await.unwrap();
    let bag = a.bag(&world, id, "0", 0, false).await.unwrap();
    let again = a.bag(&world, id, "0", 0, false).await.unwrap();
    assert_eq!(
        serde_json::to_value(&bag).unwrap(),
        serde_json::to_value(again).unwrap()
    );
    let sheet = roster
        .character(&world, id, Some(&a), Some("0"))
        .await
        .unwrap();
    assert!(!sheet.items.is_empty());
    assert!(!load_expedition(&pool).await.inventory.stacks.is_empty());
    let k = bag.rows.iter().find(|r| r.worn == Some(0)).unwrap().key;
    let remove = Some((0, Move::Inventory(Remove(k))));
    let (x, y) = tokio::join!(
        play(&a, &world, id, remove.clone()),
        play(&a, &world, id, remove)
    );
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
        play(&b, &world, id, Some((0, Move::Inventory(Equip(k, false)))))
            .await
            .is_err()
    );
    play(&b, &world, id, Some((1, Move::Inventory(Equip(k, false)))))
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
    let s = store(&pool, "west").await;
    let world = load_world(
        &pool,
        "west",
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let a = roster.enter(id).await.unwrap();
    play(&a, &world, id, None).await.unwrap();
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
    let (left, right) = tokio::join!(
        play(&a, &world, id, buy.clone()),
        play(&a, &world, id, buy.clone())
    );
    assert_eq!(left.unwrap().revision, "1");
    assert_eq!(right.unwrap().revision, "1");
    let b = roster.enter(id).await.unwrap();
    assert!(a.bag(&world, id, "1", 0, true).await.is_err());
    assert!(b.bag(&world, id, "0", 0, true).await.is_err());
    assert_eq!(play(&b, &world, id, buy).await.unwrap().revision, "1");
    let saved = load_expedition(&pool).await;
    assert_eq!(saved.gold, 0);
    let count = |game: &game_rules::adventure::Game| {
        game.inventory
            .stacks
            .iter()
            .filter(|s| s.item == "rowan" && s.room.is_none())
            .map(|s| u16::from(s.count))
            .sum::<u16>()
    };
    assert_eq!(count(&saved), count(&g) + 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_company(pool: PgPool) {
    use game_rules::adventure::{Context, Direction};
    use protocol::play::{CompanyAction::*, Decision, Move, PlayState, Skill};
    let s = store(&pool, "west").await;
    let book = game_content::load_play("../../content", s.catalog()).unwrap();
    let world = load_world(
        &pool,
        "west",
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let a = roster.enter(id).await.unwrap();
    play(&a, &world, id, None).await.unwrap();
    // Reproduce initiative as well as the roster. A random tier-three keeper
    // can incapacitate a level-one member before their first defensive turn.
    let saved = load_expedition(&pool).await;
    let mut state = game_rules::adventure::Game::new(saved.hero, 13, &book);
    state.inventory = saved.inventory;
    state.initialize_company(&book, id).unwrap();
    state.inventory.grant(&book, "rowan", 1, false).unwrap();
    state.gold = 16;
    save_expedition(&pool, &state).await;
    for rev in 0..3 {
        let data = a.company(&world, id, &rev.to_string(), 0).await.unwrap();
        assert!(data.valid());
        let prospect = data.rows.iter().find(|r| r.candidate).unwrap();
        let sheet = roster
            .member_report(
                Some(prospect.key),
                None,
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
        let (x, y) = tokio::join!(
            play(&a, &world, id, hire.clone()),
            play(&a, &world, id, hire)
        );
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
        let supply = bag.rows.iter().find(|r| !r.treatments.is_empty()).unwrap();
        assert_eq!(supply.treatments.len(), 4);
        assert_eq!(supply.treatments[0].id, None);
        assert!(supply.treatments.iter().any(|v| v.id == Some(member.key())));
        assert_eq!(bag.rows.iter().filter(|v| v.key == supply.key).count(), 1);
        let prices = a
            .member_bag(&world, id, "3", 0, member.key(), true)
            .await
            .unwrap();
        assert!(prices.valid());
        assert_eq!(prices.shop.unwrap().fitting, Some([bag.load, bag.capacity]));
        assert_eq!(prices.load, g.load(&book).unwrap());
    }
    assert_eq!(g.company.unwrap().active().count(), 3);
    let room = play(&a, &world, id, Some((3, Move::Depart(3))))
        .await
        .unwrap();
    let PlayState::Expedition { choices, .. } = room.state else {
        panic!()
    };
    let action = choices[0].action.clone();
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
    let room = run.rooms.iter().position(|r| r.at == at).unwrap();
    let family = run.spec.definition(&book).unwrap();
    // Arrange hostile contact at the first exit.
    run.place_group(&book, room, &family.inhabitants[0])
        .unwrap();
    save_expedition(&pool, &game).await;
    let mut view = play(&a, &world, id, Some((4, action))).await.unwrap();
    let second = roster.enter(id).await.unwrap();
    assert!(a.company(&world, id, "5", 0).await.is_err());
    assert_eq!(
        serde_json::to_value(&view).unwrap(),
        serde_json::to_value(play(&second, &world, id, None).await.unwrap()).unwrap()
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
        view = play(&second, &world, id, Some((rev, act))).await.unwrap();
    }
    assert_eq!(actors.len(), 4);
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_advanced_sheets(pool: PgPool) {
    use protocol::{company::CompanyAction::*, play::Move};
    let store = store(&pool, "west").await;
    let world = load_world(
        &pool,
        "west",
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
    play(&session, &world, id, None).await.unwrap();
    let page = session.company(&world, id, "0", 0).await.unwrap();
    let ally = page.rows[0].key;
    play(
        &session,
        &world,
        id,
        Some((0, Move::Company(Hire(ally, page.fee)))),
    )
    .await
    .unwrap();
    let mut saved = load_expedition(&pool).await;
    saved.xp = 4000;
    saved.company.as_mut().unwrap().members[0].xp = 4000;
    save_expedition(&pool, &saved).await;
    let mut rev = 1;
    for member in [0, ally] {
        for level in 2..=6 {
            let action = Move::Company(Advance(
                member,
                if level == 6 { 20 } else { level },
                Default::default(),
            ));
            let next = play(&session, &world, id, Some((rev, action.clone())))
                .await
                .unwrap();
            assert_eq!(
                play(&session, &world, id, Some((rev, action)))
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
            .member_report(
                member,
                None,
                &world,
                id,
                Some(&session),
                Some(&rev.to_string()),
            )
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
        assert!(serde_json::to_vec(&reply).unwrap().len() <= protocol::MAX_SERVER_MESSAGE_BYTES);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn expedition_incompatible_release_preserves_active_and_settled_states(pool: PgPool) {
    let s = store(&pool, "west").await;
    let load = || game_content::load_play("../../content", s.catalog()).unwrap();
    let world = load_world(&pool, "west", load()).await.unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let session = roster.enter(id).await.unwrap();
    play(&session, &world, id, None).await.unwrap();
    let game = load_expedition(&pool).await;
    // Exercise catalogue rejection independently of the save-format constraint.
    for (release, active) in [
        (12, true),
        (12, false),
        (13, true),
        (13, false),
        (32, true),
        (32, false),
    ] {
        let mut prior = serde_json::to_value(&game).unwrap();
        // The schema rejects an inconsistent save identity even before
        // the catalogue check. Keep that independent guard in the test.
        let rejected=sqlx::query("UPDATE play_states SET state=jsonb_set(state,'{release}',to_jsonb($1::int)) WHERE realm='west'")
            .bind(release).execute(&pool).await.unwrap_err();
        assert_eq!(
            rejected.as_database_error().and_then(|e| e.constraint()),
            Some("play_states_state_check")
        );
        if release == 12 {
            for row in prior["board"]["entries"].as_array_mut().unwrap() {
                row["spec"].as_object_mut().unwrap().remove("level");
            }
        }
        if active {
            prior["context"] = serde_json::json!({"Dungeon":{}});
        }
        let mut old = serde_json::to_value(load()).unwrap();
        old["release"]["version"] = release.into();
        sqlx::query(
            "WITH changed AS (
        UPDATE play_releases SET definitions=d,digest=sha256(convert_to(d::text,'UTF8'))
        FROM (SELECT $1::text::jsonb d) source WHERE realm='west' RETURNING digest)
        UPDATE play_states SET release=changed.digest,state=$2::text::jsonb FROM changed WHERE realm='west'",
        )
        .bind(old.to_string())
        .bind(prior.to_string())
        .execute(&pool)
        .await
        .unwrap();
        assert!(matches!(
            load_world(&pool, "west", load()).await,
            Err(Error::Content(_))
        ));
        let unchanged: String =
            sqlx::query_scalar("SELECT state::text FROM play_states WHERE realm='west'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&unchanged).unwrap(),
            prior
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_recovery_and_duplicate_settlement(pool: PgPool) {
    use protocol::play::Move::*;
    let s = store(&pool, "west").await;
    let catalogue = || {
        let mut book = game_content::load_play("../../content", s.catalog()).unwrap();
        macro_rules! fixture {
            ($path:literal) => {
                serde_json::from_str(include_str!(concat!(
                    "../../../crates/content/tests/fixtures/crossing/",
                    $path,
                    ".json"
                )))
                .unwrap()
            };
        }
        book.requests.retain(|e| e.source.is_none());
        book.npcs = fixture!("npcs/ada");
        let rigger: Vec<_> = fixture!("npcs/rigger");
        book.npcs.extend(rigger);
        book.dialogue = [
            include_str!("../../../crates/content/tests/fixtures/crossing/dialogue/ada.yaml"),
            include_str!("../../../crates/content/tests/fixtures/crossing/dialogue/rigger.yaml"),
        ]
        .into_iter()
        .map(|yaml| game_content::load_dialogue(yaml).unwrap())
        .collect();
        book.adventures = fixture!("adventures/crossing");
        book.quests.clear();
        book.campaigns.clear();
        book
    };
    let world = load_world(&pool, "west", catalogue()).await.unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let first = roster.enter(id).await.unwrap();
    play(&first, &world, id, None).await.unwrap();
    for (revision, action) in [Story(550), East, Talk(521), Reply("cross".into())]
        .into_iter()
        .enumerate()
    {
        play(&first, &world, id, Some((revision as i64, action)))
            .await
            .unwrap();
    }
    let before = load_expedition(&pool).await;
    assert!(
        play(&first, &world, id, Some((2, Reply("cross".into()))))
            .await
            .is_err()
    );
    assert_eq!(before, load_expedition(&pool).await);
    drop(world);
    let world = load_world(&pool, "west", catalogue()).await.unwrap();
    let resumed = roster.enter(id).await.unwrap();
    let scene = play(&resumed, &world, id, None).await.unwrap();
    assert_eq!(scene.location, "Pier");
    assert_eq!(
        scene.description,
        "The planks are wet. Belongings lie on the ground."
    );
    assert_eq!(scene.revision, "4");
    assert_eq!(before, load_expedition(&pool).await);
    assert_eq!(
        scene.story.dialogue.unwrap().lines[0].text(),
        "Then we can cross."
    );
    assert!(play(&first, &world, id, Some((4, Leave))).await.is_err());
    play(&resumed, &world, id, Some((4, Leave))).await.unwrap();
    play(&resumed, &world, id, Some((5, Take))).await.unwrap();
    let finish = Some((6, Extract));
    let (a, b) = tokio::join!(
        play(&resumed, &world, id, finish.clone()),
        play(&resumed, &world, id, finish)
    );
    assert_eq!(a.unwrap().revision, "7");
    assert_eq!(b.unwrap().revision, "7");
    let settled = load_expedition(&pool).await;
    assert_eq!(settled.gold, before.gold + 3);
    assert!(settled.story.finished.contains(&550));
    assert!(s.for_account(2).unwrap().enter(id).await.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn additive_dialogue_preserves_two_companies(pool: PgPool) {
    use protocol::play::Move::*;
    let s = store(&pool, "west").await;
    let load = || game_content::load_play("../../content", s.catalog()).unwrap();
    let world = load_world(&pool, "west", load()).await.unwrap();
    let roster = s.for_account(1).unwrap();
    let first = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let other = s.for_account(2).unwrap();
    let second = other.create(key(2), &draft(&s, "Indigo")).await.unwrap();
    for (id, count) in [(first, 6), (second, 1)] {
        let session = (if id == first { &roster } else { &other })
            .enter(id)
            .await
            .unwrap();
        play(&session, &world, id, None).await.unwrap();
        for i in 0..count {
            play(&session, &world, id, Some((2 * i, Talk(i as u32 + 1))))
                .await
                .unwrap();
            if id == first {
                play(&session, &world, id, Some((2 * i + 1, Leave)))
                    .await
                    .unwrap();
            }
        }
    }
    let snapshot = || {
        sqlx::query_scalar::<_, String>("SELECT state::text FROM play_states ORDER BY state::text")
            .fetch_all(&pool)
    };
    let before = snapshot().await.unwrap();
    let extend = |destination: &str| {
        let mut b = load();
        b.requests.push(
            serde_json::from_str(r#"{"sites":["survey"],"source":88,"npc":6,"when":{"all":[{"met":6}]},"request":"The carriers ask for a survey.","id":"sample","skill":"investigation","task":"Inspect the work.","ending":"Survey complete.","all":[{"Examined":"workers"}]}"#).unwrap()
        );
        let yaml = include_str!("../../../content/play/dialogue/edric.yaml").replace(
            "  below:\n",
            &format!("      - {{id: round, say: 'Another round?', go: {destination}}}\n  below:\n"),
        );
        *b.dialogue.iter_mut().find(|d| d.id == "edric").unwrap() =
            game_content::load_dialogue(&yaml).unwrap();
        b
    };
    let updated = load_world(&pool, "west", extend("welcome")).await.unwrap();
    for id in [first, second] {
        let session = (if id == first { &roster } else { &other })
            .enter(id)
            .await
            .unwrap();
        let scene = play(&session, &updated, id, None).await.unwrap();
        let protocol::play::PlayState::Tavern(home) = &scene.state else {
            panic!()
        };
        assert_eq!(
            home.board
                .destinations
                .iter()
                .any(|d| d.objective.contains("The carriers ask")),
            id == first
        );
        if id == second {
            assert!(
                scene
                    .story
                    .dialogue
                    .unwrap()
                    .responses
                    .iter()
                    .any(|r| r.0 == "round")
            );
        } else {
            assert!(scene.story.dialogue.is_none());
        }
    }
    assert_eq!(before, snapshot().await.unwrap());
    let mut invalid = extend("return");
    load_world(&pool, "west", extend("return")).await.unwrap();
    invalid.release.version += 1;
    assert!(matches!(
        load_world(&pool, "west", invalid).await,
        Err(Error::Content(_))
    ));
    assert!(load_world(&pool, "west", load()).await.is_err());
    assert_eq!(before, snapshot().await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn reconnect_preserves_the_meal_quake_and_return(pool: PgPool) {
    use protocol::play::Move::*;
    let s = store(&pool, "west").await;
    let book = game_content::load_play("../../content", s.catalog()).unwrap();
    let world = load_world(&pool, "west", book).await.unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let mut session = roster.enter(id).await.unwrap();
    let mut scene = play(&session, &world, id, None).await.unwrap();
    for action in [
        Arrive,
        Talk(10),
        Leave,
        Talk(11),
        Reply("join_supper".into()),
        Reply("sit_down".into()),
        Reply("earthquake".into()),
        Leave,
        Reply("bench".into()),
        Reply("departure".into()),
        Leave,
        Talk(10),
        Reply("letter".into()),
        Reply("ask_trust".into()),
    ] {
        let revision = scene.revision.parse().unwrap();
        scene = play(&session, &world, id, Some((revision, action.clone())))
            .await
            .unwrap();
        session.leave().await.unwrap();
        session = roster.enter(id).await.unwrap();
        let resumed = play(&session, &world, id, None).await.unwrap();
        assert_eq!(resumed.revision, scene.revision);
        assert_eq!(
            serde_json::to_value(&resumed.story).unwrap(),
            serde_json::to_value(&scene.story).unwrap()
        );
        // An exact retry returns the committed revision without applying it again.
        let before = load_expedition(&pool).await;
        let retry = play(&session, &world, id, Some((revision, action)))
            .await
            .unwrap();
        assert_eq!(retry.revision, scene.revision);
        assert_eq!(load_expedition(&pool).await, before);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn promised_contract_survives_concurrent_departure_and_catalogue_addition(pool: PgPool) {
    use protocol::play::{Move::*, PlayState};
    let s = store(&pool, "west").await;
    let load = || game_content::load_play("../../content", s.catalog()).unwrap();
    let world = load_world(&pool, "west", load()).await.unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Sable")).await.unwrap();
    let session = roster.enter(id).await.unwrap();
    let mut scene = play(&session, &world, id, None).await.unwrap();
    for cmd in [
        Talk(10),
        Leave,
        Talk(11),
        Reply("join_supper".into()),
        Reply("sit_down".into()),
        Reply("earthquake".into()),
        Reply("door".into()),
        Reply("departure".into()),
        Leave,
        Talk(10),
        Reply("letter".into()),
        Reply("ask_trust".into()),
        Leave,
        Talk(10),
        Reply("alone".into()),
        Leave,
        Story(100),
        East,
        East,
        Talk(12),
        Reply("ration".into()),
        Reply("copper".into()),
        Leave,
        Extract,
        Talk(10),
        Reply("rations".into()),
        Leave,
        Talk(10),
        Reply("stores".into()),
        Reply("need".into()),
        Leave,
    ] {
        scene = play(
            &session,
            &world,
            id,
            Some((scene.revision.parse().unwrap(), cmd)),
        )
        .await
        .unwrap();
    }
    let PlayState::Tavern(home) = scene.state else {
        panic!()
    };
    let job = home
        .board
        .journeys
        .iter()
        .find(|c| {
            home.board.destinations[usize::from(c.destination)]
                .objective
                .contains("Elian Voss")
        })
        .unwrap();
    let revision = scene.revision.parse::<i64>().unwrap();
    let command = Some((revision, Depart(job.id)));
    let (a, b) = tokio::join!(
        play(&session, &world, id, command.clone()),
        play(&session, &world, id, command)
    );
    assert_eq!(a.unwrap().revision, (revision + 1).to_string());
    assert_eq!(b.unwrap().revision, (revision + 1).to_string());
    let saved = load_expedition(&pool).await;
    let game_rules::adventure::Context::Dungeon(run) = &saved.context else {
        panic!()
    };
    assert_eq!(
        run.spec.generated().unwrap().quest.as_ref().unwrap().source,
        Some(5)
    );
    assert_eq!(saved.story.quests[&31], None);
    drop(world);
    let mut expanded = load();
    expanded.requests.push(
        serde_json::from_str(r#"{"sites":["drugs"],"source":77,"request":"The dispensary needs supplies.","id":"supplies","skill":"investigation","task":"Collect the supplies.","ending":"Delivered.","all":[{"Collected":"shipment"}]}"#).unwrap()
    );
    let world = load_world(&pool, "west", expanded).await.unwrap();
    let resumed = roster.enter(id).await.unwrap();
    assert!(matches!(
        play(&resumed, &world, id, None).await.unwrap().state,
        PlayState::Expedition { .. }
    ));
    assert_eq!(load_expedition(&pool).await, saved);
}

#[sqlx::test(migrations = "../../migrations")]
async fn roster_tracks_applied_growth_across_pages(pool: PgPool) {
    use protocol::{company::CompanyAction::Advance, play::Move};

    let s = store_with_slots(&pool, "west", 10).await;
    let book = game_content::load_play("../../content", s.catalog()).unwrap();
    assert_eq!(book.classes.len(), 9);
    let world = load_world(
        &pool,
        "west",
        game_content::load_play("../../content", s.catalog()).unwrap(),
    )
    .await
    .unwrap();
    let roster = s.for_account(1).unwrap();
    let fresh = roster.create(key(1), &draft(&s, "Newleaf")).await.unwrap();
    let mut cursor = None;
    for (index, class) in book.classes.iter().enumerate() {
        let mut d = draft(&s, &format!("Vale{}", char::from(b'a' + index as u8)));
        d.build = s.catalog().recommend("human", &class.id, None).unwrap();
        let id = roster.create(key(index as u128 + 2), &d).await.unwrap();
        let session = roster.enter(id).await.unwrap();
        play(&session, &world, id, None).await.unwrap();
        let db_id = i64::try_from(id.0.get()).unwrap();
        // Earn the cap up front. Only committed levels may increase the pool.
        sqlx::query("UPDATE play_states SET state=jsonb_set(state,'{xp}',to_jsonb($2::int)) WHERE realm='west' AND owner=1 AND character_id=$1")
            .bind(db_id).bind(book.progression.thresholds()[19] as i32).execute(&pool).await.unwrap();
        let mut levels = std::collections::BTreeSet::from([1, 13, 20]);
        for &(level, _) in &class.growth {
            levels.extend([level - 1, level, level + 1]);
        }
        let mut revision = 0;
        for level in levels {
            if level > 1 {
                play(
                    &session,
                    &world,
                    id,
                    Some((
                        revision,
                        Move::Company(Advance(0, level, Default::default())),
                    )),
                )
                .await
                .unwrap();
                revision += 1;
            }
            let scene = play(&session, &world, id, Some((revision, Move::Rest)))
                .await
                .unwrap();
            revision += 1;
            let expected = class.capacity
                + class
                    .growth
                    .iter()
                    .filter(|(at, _)| *at <= level)
                    .map(|(_, gain)| gain)
                    .sum::<u8>();
            assert_eq!(scene.capacity, expected);
            let zero = class.rest_empty;
            assert_eq!(scene.points, if zero { 0 } else { expected });
            for points in [scene.points, expected, expected - 1] {
                if points != scene.points {
                    sqlx::query("UPDATE play_states SET state=jsonb_set(state,'{hero,points}',to_jsonb($2::int)) WHERE realm='west' AND owner=1 AND character_id=$1")
                        .bind(db_id).bind(i32::from(points)).execute(&pool).await.unwrap();
                }
                let page = roster.list(false, cursor).await.unwrap();
                let row = page.entries.last().unwrap();
                assert_eq!((row.id, row.level), (id, Some(level)));
                let stats = row.readiness.as_ref().unwrap();
                assert_eq!(
                    (stats.points, stats.capacity),
                    (points, expected),
                    "{} level {level}",
                    class.id
                );
            }
        }
        let session = roster.enter(id).await.unwrap();
        let reopened = play(&session, &world, id, None).await.unwrap();
        assert_eq!(reopened.level, 20);
        assert_eq!(reopened.points + 1, reopened.capacity);
        if index == 6 {
            cursor = Some(id);
        }
    }
    let first = roster.list(false, None).await.unwrap();
    assert!(first.more && first.entries[0].id == fresh && first.entries[0].readiness.is_none());
    let second = roster.list(false, cursor).await.unwrap();
    assert!(!second.more && second.entries.len() == 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn harvest_gate_and_additive_upgrade_preserve_saved_decisions(pool: PgPool) {
    use game_rules::adventure::Verb;
    use protocol::play::Move::*;
    let s = store_with_slots(&pool, "west", 5).await;
    let catalogue = |requirement: &str, expanded: bool| {
        let mut b = game_content::load_play("../../content", s.catalog()).unwrap();
        let yaml = include_str!("../../../content/play/dialogue/tern.yaml")
            .replace("outcome_69_1", requirement);
        if expanded {
            b.requests.push(serde_json::from_str(r#"{"sites":["survey"],"source":88,"npc":6,"when":{"all":[{"met":6}]},"request":"The carriers ask for a survey.","id":"sample","skill":"investigation","task":"Inspect the work.","ending":"Survey complete.","all":[{"Examined":"workers"}]}"#).unwrap());
        }
        *b.dialogue.iter_mut().find(|d| d.id == "tern").unwrap() =
            game_content::load_dialogue(&yaml).unwrap();
        b
    };
    let old = load_world(&pool, "west", catalogue("outcome_69_1", false))
        .await
        .unwrap();
    let roster = s.for_account(1).unwrap();
    let mut ids = vec![];
    for (i, name) in ["Sable", "Indigo", "Rowan", "Juniper", "Alder"]
        .into_iter()
        .enumerate()
    {
        let mut d = draft(&s, name);
        d.build = s.catalog().recommend("human", "druid", None).unwrap();
        let id = roster.create(key(i as u128 + 1), &d).await.unwrap();
        ids.push(id);
        let session = roster.enter(id).await.unwrap();
        play(&session, &old, id, None).await.unwrap();
        let mut path = vec![];
        if i == 1 {
            path.push(Talk(1));
        }
        if i >= 2 {
            path.extend([
                Arrive,
                Talk(10),
                Leave,
                Talk(11),
                Reply("tapping".into()),
                Reply("back".into()),
                Reply("join_supper".into()),
                Reply("sit_down".into()),
                Reply("earthquake".into()),
                Reply("bench".into()),
                Reply("departure".into()),
                Leave,
                Talk(10),
                Reply("letter".into()),
                Reply("ask_trust".into()),
                Leave,
                Talk(68),
                Reply("brief".into()),
                Leave,
                Story(680),
                East,
            ]);
        }
        if i >= 3 {
            path.extend([
                East,
                West,
                South,
                Interact(0, Verb::Force),
                East,
                Talk(69),
                Reply("redirect".into()),
                Leave,
                Extract,
                Talk(68),
                Reply(if i == 4 { "feed_crews" } else { "feed_school" }.into()),
                Leave,
            ]);
        }
        if i == 4 {
            // The ration harvest qualifies for the rota. Preserve that decision
            // across an additive update and rejected changes to the gate.
            path.extend([
                Talk(3),
                Reply("register".into()),
                Reply("convoy".into()),
                Leave,
                Story(100),
                East,
                Talk(13),
                Reply("tally".into()),
                Leave,
                East,
                Talk(12),
                Reply("lift".into()),
                Leave,
                Extract,
                Talk(10),
                Reply("clerk".into()),
                Leave,
            ]);
            let read = Interact(0, Verb::Read);
            for (quest, route, answer) in [
                (
                    40,
                    vec![East, read.clone(), North, South, East, East],
                    "haul",
                ),
                (
                    41,
                    vec![South, read.clone(), East, East, read.clone(), West, North],
                    "protect_register",
                ),
                (
                    42,
                    vec![West, read.clone(), South, East, South],
                    "wait_for_crossing",
                ),
                (
                    43,
                    vec![
                        North,
                        read.clone(),
                        West,
                        read.clone(),
                        East,
                        East,
                        read.clone(),
                        North,
                    ],
                    "read_aloud",
                ),
                (
                    44,
                    vec![South, East, North, read.clone(), South, East],
                    "isolate",
                ),
                (
                    45,
                    vec![
                        East,
                        read.clone(),
                        North,
                        West,
                        read.clone(),
                        North,
                        South,
                        East,
                        East,
                        North,
                    ],
                    "seal",
                ),
            ] {
                let action = |v| Interact(0, v);
                match quest {
                    41 => path.extend([
                        Story(402),
                        action(Verb::Close),
                        East,
                        action(Verb::Open),
                        South,
                        East,
                        action(Verb::Pull),
                        East,
                        Extract,
                        Story(403),
                        East,
                        Interact(1, Verb::Pull),
                        North,
                        East,
                        East,
                        South,
                        action(Verb::Secure),
                        Extract,
                        Story(404),
                        action(Verb::Move),
                        East,
                        action(Verb::Move),
                        South,
                        action(Verb::Help),
                        Extract,
                    ]),
                    42 => path.extend([
                        Story(412),
                        East,
                        North,
                        action(Verb::Silence),
                        East,
                        action(Verb::Silence),
                        East,
                        action(Verb::Free),
                        Extract,
                    ]),
                    43 => path.extend([
                        Story(422),
                        East,
                        action(Verb::Open),
                        East,
                        Interact(1, Verb::Help),
                        Extract,
                        Story(423),
                        East,
                        action(Verb::Move),
                        Interact(1, Verb::Pull),
                        East,
                        North,
                        West,
                        Interact(2, Verb::Help),
                        Extract,
                    ]),
                    44 => path.extend([
                        Story(432),
                        East,
                        action(Verb::Move),
                        North,
                        action(Verb::Open),
                        West,
                        Extract,
                    ]),
                    45 => path.extend([
                        Story(442),
                        action(Verb::Pull),
                        East,
                        action(Verb::Pull),
                        South,
                        East,
                        action(Verb::Brace),
                        Extract,
                        Story(443),
                        action(Verb::Brace),
                        East,
                        North,
                        action(Verb::Help),
                        South,
                        action(Verb::Secure),
                        Extract,
                    ]),
                    _ => {}
                }
                path.extend([
                    Talk(40),
                    Reply(
                        [
                            "enter_duct",
                            "visit_court",
                            "hear_pump_hand",
                            "present_records",
                            "follow_toll_road",
                            "last_shift",
                        ][(quest - 40) as usize]
                            .into(),
                    ),
                    Leave,
                    Story(10 * quest + 1),
                ]);
                path.extend(route);
                path.push(Talk(quest + 1));
                if quest == 45 {
                    path.push(Reply("relief".into()));
                }
                path.extend([Reply(answer.into()), Leave, Extract]);
            }
            path.extend([
                Talk(40),
                Reply("call_delegates".into()),
                Reply("settle".into()),
                Reply("free_and_seal".into()),
                Leave,
                Story(461),
                Interact(0, Verb::Secure),
                East,
                East,
                Interact(0, Verb::Read),
                East,
                East,
                East,
                South,
                Interact(0, Verb::Move),
                South,
                Interact(0, Verb::Help),
                North,
                Interact(1, Verb::Pull),
                North,
                West,
                West,
                North,
                Interact(0, Verb::Pull),
                Extract,
            ]);
        }
        for (rev, action) in path.into_iter().enumerate() {
            play(&session, &old, id, Some((rev as i64, action.clone())))
                .await
                .unwrap_or_else(|err| panic!("{action:?}: {err:?}"));
        }
    }
    let snapshot = || {
        sqlx::query_scalar::<_, String>(
            "SELECT (to_jsonb(s)-'release')::text FROM play_states s ORDER BY character_id",
        )
        .fetch_all(&pool)
    };
    let before = snapshot().await.unwrap();
    let updated = load_world(&pool, "west", catalogue("outcome_69_1", true))
        .await
        .unwrap();
    assert_eq!(before, snapshot().await.unwrap());
    for incompatible in ["outcome_68_1", "outcome_69_2"] {
        assert!(matches!(
            load_world(&pool, "west", catalogue(incompatible, true)).await,
            Err(Error::Content(_))
        ));
    }
    for id in ids {
        let session = roster.enter(id).await.unwrap();
        play(&session, &updated, id, None).await.unwrap();
    }
    assert_eq!(before, snapshot().await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn forged_stock_survives_restart_and_concurrent_purchase(pool: PgPool) {
    use protocol::{
        inventory::{InventoryAction, Trade},
        play::Move,
    };
    let s = store(&pool, "west").await;
    let load = || game_content::load_play("../../content", s.catalog()).unwrap();
    let world = load_world(&pool, "west", load()).await.unwrap();
    let roster = s.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&s, "Indigo")).await.unwrap();
    let a = roster.enter(id).await.unwrap();
    play(&a, &world, id, None).await.unwrap();
    let mut g = load_expedition(&pool).await;
    let mut seeded = game_rules::adventure::Game::new(g.hero, 13, &load());
    seeded.company = g.company;
    seeded.inventory = g.inventory;
    g = seeded;
    g.story.decisions.insert("plank".into());
    g.gold = 1000;
    save_expedition(&pool, &g).await;
    for (i, action) in [Move::Story(101), Move::East, Move::Extract]
        .into_iter()
        .enumerate()
    {
        play(&a, &world, id, Some((i as i64, action)))
            .await
            .unwrap();
    }
    let before = load_expedition(&pool).await;
    let (piece, price) = &before.inventory.account.consignments[0];
    let reopened = load_world(&pool, "west", load()).await.unwrap();
    let b = roster.enter(id).await.unwrap();
    play(&b, &reopened, id, Some((2, Move::Extract)))
        .await
        .unwrap();
    assert_eq!(before, load_expedition(&pool).await);
    let bag = b.bag(&reopened, id, "3", 0, true).await.unwrap();
    assert!(bag.valid());
    let row = bag.rows.iter().find(|r| r.key == piece.key).unwrap();
    assert_eq!(row.quote.as_ref().unwrap().unit, *price);
    let buy = Some((
        3,
        Move::Inventory(InventoryAction::Trade(Trade::Buy, piece.key, 1, *price)),
    ));
    let (left, right) = tokio::join!(
        play(&b, &reopened, id, buy.clone()),
        play(&b, &reopened, id, buy)
    );
    assert_eq!(left.unwrap().revision, "4");
    assert_eq!(right.unwrap().revision, "4");
    let after = load_expedition(&pool).await;
    assert_eq!(after.gold, before.gold - u64::from(*price));
    assert_eq!(after.inventory.stacks.last().unwrap().roll, piece.roll);
    assert_eq!(
        after.inventory.account.consignments,
        &before.inventory.account.consignments[1..]
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn current_save_validation_covers_every_actor_and_reader(pool: PgPool) {
    use protocol::{company::CompanyAction::Hire, play::Move};
    let store = store(&pool, "west").await;
    let book = game_content::load_play("../../content", store.catalog()).unwrap();
    let condition = book.guide.conditions.first().unwrap().id;
    let world = load_world(&pool, "west", book).await.unwrap();
    let roster = store.for_account(1).unwrap();
    let id = roster.create(key(1), &draft(&store, "Riva")).await.unwrap();
    let session = roster.enter(id).await.unwrap();
    play(&session, &world, id, None).await.unwrap();
    let page = session.company(&world, id, "0", 0).await.unwrap();
    let hire = Move::Company(Hire(page.rows[0].key, page.fee));
    play(&session, &world, id, Some((0, hire))).await.unwrap();

    let original = load_expedition(&pool).await;
    let invalid_version = game_rules::adventure::Game::SAVE_VERSION - 1;
    let mut prior = serde_json::to_value(&original).unwrap();
    prior["version"] = invalid_version.into();
    assert!(serde_json::from_value::<game_rules::adventure::Game>(prior.clone()).is_err());
    let rejected = sqlx::query("UPDATE play_states SET state=$1 WHERE realm='west'")
        .bind(prior)
        .execute(&pool)
        .await
        .unwrap_err();
    assert_eq!(
        rejected.as_database_error().and_then(|e| e.constraint()),
        Some("play_states_state_check")
    );
    assert_eq!(original, load_expedition(&pool).await);

    for actor in 0..3 {
        for invalid in [Some((condition, 127)), Some((255, 0)), None] {
            let mut damaged = original.clone();
            let company = damaged.company.as_mut().unwrap();
            let hero = match actor {
                0 => &mut damaged.hero,
                1 => &mut company.members[0].hero,
                _ => &mut company.candidates[0].hero,
            };
            if invalid.is_none() {
                hero.hp = hero.max_hp + 1;
            } else {
                hero.health.condition = invalid;
            }
            save_expedition(&pool, &damaged).await;
            assert!(matches!(
                play(&session, &world, id, Some((1, Move::Depart(0)))).await,
                Err(Error::Content(_))
            ));
            assert!(matches!(
                session.bag(&world, id, "1", 0, false).await,
                Err(Error::Content(_))
            ));
            assert!(matches!(
                roster.character(&world, id, None, None).await,
                Err(Error::Content(_))
            ));
            assert_eq!(damaged, load_expedition(&pool).await);
        }
    }
    save_expedition(&pool, &original).await;
    let reentered = roster.enter(id).await.unwrap();
    assert_eq!(
        play(&reentered, &world, id, None).await.unwrap().revision,
        "1"
    );
}
