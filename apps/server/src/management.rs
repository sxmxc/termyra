//! Only the admitted socket supplies the owner. Never deserialize owner or realm.
mod creation;
use super::*;
use engine::creation::{Build, Draft};
enum Pending<'a> {
    Lifecycle(Review<'a>),
    Create(Box<Draft>),
}
use protocol::roster::*;
use std::num::NonZeroU128;
use termyra_server::characters::{Change, Error, Review, Session, Status};

#[derive(Default)]
pub(super) struct Connection<'a> {
    pub(super) member: Option<crate::social::Membership>,
    player: Option<protocol::social::Player>,
    active: Option<Session<'a>>,
    pending: Option<(NonZeroU128, Pending<'a>)>,
    build: Option<Build>,
}
impl Connection<'_> {
    pub async fn current(&self, app: &App) -> Result<()> {
        if let Some(session) = &self.active {
            let mut tx = app.pool.begin().await?;
            session
                .lock(&mut tx)
                .await
                .map_err(|_| anyhow::anyhow!("character session ended"))?;
            tx.commit().await?;
        }
        Ok(())
    }
}
async fn nonce(app: &App) -> Result<NonZeroU128> {
    let raw: String = sqlx::query_scalar("SELECT replace(gen_random_uuid()::text,'-','')")
        .fetch_one(&app.pool)
        .await?;
    Ok(NonZeroU128::from_str_radix(&raw, 16)?)
}
fn rejection(e: Error) -> CharacterError {
    match e {
        Error::NoSlot => CharacterError::NoSlot,
        Error::NameTaken => CharacterError::NameTaken,
        Error::Unavailable | Error::RequestConflict => CharacterError::Stale,
        Error::Invalid(_) => CharacterError::Invalid,
        _ => CharacterError::Unavailable,
    }
}

pub(super) async fn handle<'a>(
    app: &'a App,
    connection: &mut Connection<'a>,
    owner: i64,
    input: CharacterRequest,
    limited: bool,
) -> Result<String> {
    let request = input.request;
    let fail =
        |code| serde_json::to_string(&CharacterReply::Failed { request, code }).map_err(Into::into);
    if limited {
        return fail(CharacterError::RateLimited);
    }
    if let CharacterCommand::Play {
        id,
        revision,
        action,
    } = &input.command
    {
        if input.version
            != if matches!(action, Some(protocol::play::Move::Inventory(_))) {
                protocol::inventory::VERSION
            } else {
                protocol::play::PLAY_VERSION
            }
        {
            return fail(CharacterError::Incompatible);
        }
        let (Some(session), Some(world), Some(key)) =
            (&connection.active, &app.play, character_key(id))
        else {
            return fail(CharacterError::Invalid);
        };
        let decision = match (revision, action) {
            (None, None) => None,
            (Some(s), Some(a)) => match s.parse::<i64>() {
                Ok(n) if n >= 0 && n.to_string() == *s => Some((n, *a)),
                _ => return fail(CharacterError::Invalid),
            },
            _ => return fail(CharacterError::Invalid),
        };
        if request == 0 {
            return fail(CharacterError::Invalid);
        }
        return match session
            .play(world, engine::CharacterId(key), decision)
            .await
        {
            Ok(scene) => {
                if matches!(scene.state, protocol::play::PlayState::Memorial) {
                    connection.member = None;
                } else if let (Some(player), Some(authority)) = (&connection.player, &app.authority)
                {
                    let home = matches!(scene.state, protocol::play::PlayState::Tavern(_))
                        .then(|| scene.location.clone());
                    if let Some(m) = &connection.member {
                        m.move_to(home)
                    } else {
                        let mut tx = app.pool.begin().await?;
                        session
                            .lock(&mut tx)
                            .await
                            .map_err(|_| anyhow::anyhow!("character session ended"))?;
                        connection.member = Some(authority.hub.join(player.clone(), home));
                        tx.commit().await?;
                    }
                }
                Ok(serde_json::to_string(&CharacterReply::Playing {
                    request,
                    scene: Box::new(scene),
                })?)
            }
            Err(e) => fail(rejection(e)),
        };
    }
    if let CharacterCommand::Company {
        id,
        revision,
        offset,
    } = &input.command
    {
        if input.version != protocol::play::PLAY_VERSION {
            return fail(CharacterError::Incompatible);
        }
        let (Some(session), Some(world), Some(key)) =
            (&connection.active, &app.play, character_key(id))
        else {
            return fail(CharacterError::Invalid);
        };
        if request == 0 {
            return fail(CharacterError::Invalid);
        }
        return match session
            .company(world, engine::CharacterId(key), revision, *offset)
            .await
        {
            Ok(data) if data.valid() => Ok(serde_json::to_string(&CharacterReply::Company {
                request,
                data,
            })?),
            Ok(_) => fail(CharacterError::Unavailable),
            Err(e) => fail(rejection(e)),
        };
    }
    if let CharacterCommand::Bag {
        history,
        member,
        market,
        id,
        revision,
        offset,
    } = &input.command
    {
        if input.version != protocol::inventory::VERSION {
            return fail(CharacterError::Incompatible);
        }
        let (Some(session), Some(world), Some(key)) =
            (&connection.active, &app.play, character_key(id))
        else {
            return fail(CharacterError::Invalid);
        };
        if request == 0 {
            return fail(CharacterError::Invalid);
        }
        let result = if let Some(n) = history {
            if member.is_some() || *market {
                return fail(CharacterError::Invalid);
            }
            session
                .receipt(world, engine::CharacterId(key), revision, *offset, *n)
                .await
        } else {
            match member {
                Some(m) => {
                    session
                        .member_bag(
                            world,
                            engine::CharacterId(key),
                            revision,
                            *offset,
                            *m,
                            *market,
                        )
                        .await
                }
                None => {
                    session
                        .bag(world, engine::CharacterId(key), revision, *offset, *market)
                        .await
                }
            }
        };
        let data = match result {
            Ok(d) if d.valid() => d,
            Ok(_) => return fail(CharacterError::Unavailable),
            Err(e) => return fail(rejection(e)),
        };
        let text = serde_json::to_string(&CharacterReply::Bag {
            request,
            data: Box::new(data),
        })?;
        return if text.len() <= LIMIT {
            Ok(text)
        } else {
            fail(CharacterError::Unavailable)
        };
    }
    if let CharacterCommand::Character {
        id,
        revision,
        member,
    } = &input.command
    {
        if input.version != protocol::inspection::VERSION {
            return fail(CharacterError::Incompatible);
        }
        let (Some(store), Some(world), Some(key)) = (&app.characters, &app.play, character_key(id))
        else {
            return fail(CharacterError::Unavailable);
        };
        if request == 0 || connection.active.is_some() != revision.is_some() {
            return fail(CharacterError::Invalid);
        }
        let Ok(roster) = store.for_account(owner) else {
            return fail(CharacterError::Unavailable);
        };
        let data = match roster
            .member_report(
                *member,
                world,
                engine::CharacterId(key),
                connection.active.as_ref(),
                revision.as_deref(),
            )
            .await
        {
            Ok(r) if r.valid() => r,
            Ok(_) => return fail(CharacterError::Unavailable),
            Err(e) => return fail(rejection(e)),
        };
        let text = serde_json::to_string(&CharacterReply::Character {
            request,
            data: Box::new(data),
        })?;
        return if text.len() <= LIMIT {
            Ok(text)
        } else {
            fail(CharacterError::Unavailable)
        };
    }
    let readiness =
        input.version == protocol::roster::ROSTER_VERSION && input.command.supports_profile();
    let rich = readiness || input.version == protocol::creation::CHARACTER_VERSION;
    if !rich && input.version != protocol::ENTRY_VERSION {
        return fail(CharacterError::Incompatible);
    }
    if request == 0 {
        return fail(CharacterError::Invalid);
    }
    let Some(store) = &app.characters else {
        return fail(CharacterError::Unavailable);
    };
    let Ok(roster) = store.for_account(owner) else {
        return fail(CharacterError::Unavailable);
    };
    if !matches!(input.command, CharacterCommand::Confirm { .. }) {
        connection.pending = None;
    }
    if let Some(session) = connection.active.take() {
        if !matches!(input.command, CharacterCommand::List { .. }) {
            connection.active = Some(session);
            return fail(CharacterError::Invalid);
        }
        connection.player = None;
        connection.member = None;
        if let Err(e) = session.leave().await {
            return fail(rejection(e));
        }
    }
    let catalog = store.catalog();
    let output = match input.command {
        CharacterCommand::Company { .. }
        | CharacterCommand::Bag { .. }
        | CharacterCommand::Character { .. }
        | CharacterCommand::Play { .. } => {
            return fail(CharacterError::Invalid);
        }
        CharacterCommand::Explore {
            category,
            offset,
            slot,
        } => {
            if !rich {
                return fail(CharacterError::Incompatible);
            }
            match creation::options(
                catalog,
                connection.build.as_ref(),
                category,
                offset,
                request,
                Some(slot),
                if readiness { app.play.as_ref() } else { None },
            ) {
                Ok(page) => page,
                Err(e) => return fail(e),
            }
        }
        CharacterCommand::Options { category, offset } => match creation::options(
            catalog,
            connection.build.as_ref(),
            category,
            offset,
            request,
            None,
            None,
        ) {
            Ok(page) => page,
            Err(code) => return fail(code),
        },
        CharacterCommand::Suggest => {
            let Some(build) = &connection.build else {
                return fail(CharacterError::Invalid);
            };
            let draw = nonce(app).await?.get() as u64;
            let name = match roster.suggest(&build.race, draw).await {
                Ok(name) => name,
                Err(e) => return fail(rejection(e)),
            };
            CharacterReply::Suggestion { request, name }
        }
        CharacterCommand::Review { name, pronouns } => {
            let Some(build) = connection.build.clone() else {
                return fail(CharacterError::Invalid);
            };
            let draft = Draft {
                name,
                pronouns,
                build,
            };
            if let Err(e) = catalog.review(draft.clone()) {
                return fail(creation::invalid(e));
            }
            let key = nonce(app).await?;
            connection.pending = Some((key, Pending::Create(Box::new(draft))));
            CharacterReply::Prepared {
                request,
                token: format!("{key:032x}"),
            }
        }
        change @ (CharacterCommand::Recommend { .. } | CharacterCommand::Edit { .. }) => {
            let candidate = match change {
                CharacterCommand::Recommend { race, class } => {
                    let (Some(r), Some(c)) = (
                        catalog.races.get(usize::from(race)),
                        catalog.classes.get(usize::from(class)),
                    ) else {
                        return fail(CharacterError::Invalid);
                    };
                    if rich && let Some(b) = &connection.build {
                        catalog.revise(b, &r.id, &c.id, &b.background)
                    } else {
                        catalog.recommend(&r.id, &c.id, None)
                    }
                    .map_err(creation::invalid)
                }
                CharacterCommand::Edit {
                    category,
                    index,
                    slot,
                } => {
                    let Some(b) = &connection.build else {
                        return fail(CharacterError::Invalid);
                    };
                    creation::edit(catalog, b, category, index, slot)
                }
                _ => return fail(CharacterError::Invalid),
            };
            let build = match candidate {
                Ok(b) => b,
                Err(code) => return fail(code),
            };
            let mut preview = match creation::preview(catalog, &build) {
                Ok(p) => p,
                Err(code) => return fail(code),
            };
            if !rich {
                preview.details = None
            }
            let reply = CharacterReply::Preview {
                request,
                build: Box::new(preview),
            };
            let text = serde_json::to_string(&reply)?;
            if text.len() > LIMIT {
                return fail(CharacterError::Unavailable);
            }
            connection.build = Some(build);
            return Ok(text);
        }
        CharacterCommand::Inspect { id, select } => {
            let Some(key) = character_key(&id).map(engine::CharacterId) else {
                return fail(CharacterError::Invalid);
            };
            let data = match roster.inspect(key).await {
                Ok(data) => data,
                Err(e) => return fail(rejection(e)),
            };
            let pinned = if data.current_release {
                Some(catalog)
            } else {
                data.release.as_ref()
            };
            let profile = if rich {
                pinned
                    .and_then(|d| {
                        creation::profile(
                            d,
                            &data.draft.build,
                            &data.actor,
                            &data.grants,
                            &data.inventory,
                        )
                        .ok()
                    })
                    .map(Box::new)
            } else {
                None
            };
            let mut sheet = Sheet {
                profile,
                id,
                attributes: data.actor.attributes,
                items: data.inventory.len().try_into()?,
                trained: data.actor.training.len().try_into()?,
                pronouns: data.draft.pronouns,
            };
            if serde_json::to_vec(&sheet)?.len() > LIMIT - 100 {
                sheet.profile = None
            }
            if !sheet.valid() {
                return fail(CharacterError::Unavailable);
            }
            if select {
                let class = pinned
                    .and_then(|d| d.classes.iter().find(|c| c.id == data.draft.build.class))
                    .map(|c| c.display_name.clone())
                    .unwrap_or_else(|| data.draft.build.class.clone());
                connection.player = Some(protocol::social::Player {
                    id: sheet.id.clone(),
                    name: data.draft.name,
                    class,
                    level: data.level,
                });
                connection.active = Some(match roster.enter(key).await {
                    Ok(session) => session,
                    Err(e) => return fail(rejection(e)),
                });
                if let (Some(a), Some(session)) = (&app.authority, &connection.active) {
                    let mut tx = app.pool.begin().await?;
                    session
                        .lock(&mut tx)
                        .await
                        .map_err(|_| anyhow::anyhow!("character session ended"))?;
                    a.hub.revoke(&sheet.id);
                    tx.commit().await?;
                }
            }
            CharacterReply::Inspected {
                request,
                sheet,
                selected: select,
            }
        }
        CharacterCommand::Prepare { id, change } => {
            let Some(key) = character_key(&id).map(engine::CharacterId) else {
                return fail(CharacterError::Invalid);
            };
            let action = match change {
                Lifecycle::Delete => Change::Delete,
                Lifecycle::Restore => Change::Restore,
                Lifecycle::Retire => Change::Retire,
            };
            let review = match roster.prepare(key, action).await {
                Ok(data) => data,
                Err(e) => return fail(rejection(e)),
            };
            let token = nonce(app).await?;
            connection.pending = Some((token, Pending::Lifecycle(review)));
            CharacterReply::Prepared {
                request,
                token: format!("{token:032x}"),
            }
        }
        CharacterCommand::Confirm { token } => {
            let Some((key, review)) = &connection.pending else {
                return fail(CharacterError::Stale);
            };
            if format!("{key:032x}") != token {
                return fail(CharacterError::Stale);
            }
            let result = match review {
                Pending::Lifecycle(review) => review.confirm(*key).await,
                Pending::Create(draft) => roster.create(*key, draft).await,
            };
            match result {
                Ok(id) => CharacterReply::Saved {
                    request,
                    id: id.0.to_string(),
                },
                Err(e) => return fail(rejection(e)),
            }
        }
        CharacterCommand::List { archive, after } => {
            connection.build = None;
            let cursor = if after.is_empty() {
                None
            } else if let Some(key) = character_key(&after) {
                Some(engine::CharacterId(key))
            } else {
                return fail(CharacterError::Invalid);
            };
            let Ok(data) = roster.list(archive, cursor).await else {
                return fail(CharacterError::Unavailable);
            };
            let mut rows = vec![];
            for row in data.entries {
                let state = match row.status {
                    Status::Active => CharacterState::Active,
                    Status::Recoverable => CharacterState::Recoverable,
                    Status::Expired => CharacterState::Expired,
                    Status::Retired => CharacterState::Retired,
                    Status::Deceased => CharacterState::Deceased,
                };
                rows.push(CharacterRow {
                    summary: rich.then(|| {
                        Box::new(Summary {
                            readiness: row.readiness.filter(|_| readiness).map(|v| {
                                protocol::roster::Readiness {
                                    hp: v.hp,
                                    max_hp: v.max_hp,
                                    armor: v.armor,
                                    points: v.points,
                                    capacity: v.capacity,
                                    resource: v.resource,
                                    expedition: v.expedition,
                                }
                            }),
                            background: row.background,
                            package: row.package,
                            attributes: row.attributes,
                            trained: row.trained,
                            items: row.items,
                            recover_until: row.recover_until,
                        })
                    }),
                    id: row.id.0.to_string(),
                    name: row.name,
                    race: row.race_name,
                    class: row.class_name,
                    level: row.level,
                    state,
                });
            }
            let page = RosterPage {
                slots: app.realm.slots.get(),
                used: data.used,
                archive,
                more: data.more,
                rows,
            };
            if !page.valid(archive, &after) {
                return fail(CharacterError::Unavailable);
            }
            let mut reply = CharacterReply::Roster { request, page };
            // Escaping quotes in long authored labels can enlarge the JSON.
            // Stop at a row boundary and let the caller continue by cursor.
            loop {
                let encoded = serde_json::to_string(&reply)?;
                if encoded.len() <= LIMIT {
                    return Ok(encoded);
                }
                let CharacterReply::Roster { page, .. } = &mut reply else {
                    return fail(CharacterError::Unavailable);
                };
                if page.rows.len() <= 1 {
                    return fail(CharacterError::Unavailable);
                }
                page.rows.pop();
                page.more = true;
            }
        }
    };
    let text = serde_json::to_string(&output)?;
    ensure!(text.len() <= LIMIT);
    Ok(text)
}
