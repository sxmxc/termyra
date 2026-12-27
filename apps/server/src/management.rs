//! Only the admitted socket supplies the owner. Never deserialize owner or realm.
mod creation;
use super::*;
use game_rules::creation::{Build, Draft};
enum Pending<'a> {
    Lifecycle(Review<'a>),
    Create(Box<Draft>),
}
use protocol::roster::*;
use std::num::NonZeroU128;
use termyra_server::characters::{Change, Error, Review, Session, Status};

#[derive(Default)]
pub(super) struct Connection<'a> {
    pub(super) username: String,
    pub(super) activity: Option<tokio::time::Instant>,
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
        Error::ActionUnavailable => CharacterError::Invalid,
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
    let mut accepted = |text| {
        connection.activity = Some(tokio::time::Instant::now());
        Ok(text)
    };
    let fail =
        |code| serde_json::to_string(&CharacterReply::Failed { request, code }).map_err(Into::into);
    if limited {
        return fail(CharacterError::RateLimited);
    }
    if input.version != input.command.contract(&protocol::CONTRACTS).1 {
        return fail(CharacterError::Incompatible);
    }
    if request == 0 {
        return fail(CharacterError::Invalid);
    }
    if let CharacterCommand::Play {
        id,
        revision,
        action,
    } = &input.command
    {
        let (Some(session), Some(world), Some(key)) =
            (&connection.active, &app.play, character_key(id))
        else {
            return fail(CharacterError::Invalid);
        };
        let decision = match (revision, action) {
            (None, None) => None,
            (Some(s), Some(a)) => match s.parse::<i64>() {
                Ok(n) if n >= 0 && n.to_string() == *s => Some((n, a.clone())),
                _ => return fail(CharacterError::Invalid),
            },
            _ => return fail(CharacterError::Invalid),
        };
        return match session
            .play(world, game_rules::CharacterId(key), decision, request)
            .await
        {
            Ok((scene, text)) => {
                if matches!(scene.state, protocol::play::PlayState::Memorial) {
                    connection.member = None;
                } else if let (Some(player), Some(authority)) =
                    (&mut connection.player, &app.authority)
                {
                    let at_tavern = matches!(scene.state, protocol::play::PlayState::Tavern(_));
                    if let Some(m) = &connection.member {
                        m.update_presence(at_tavern, scene.level)
                    } else {
                        let mut tx = app.pool.begin().await?;
                        session
                            .lock(&mut tx)
                            .await
                            .map_err(|_| anyhow::anyhow!("character session ended"))?;
                        let profile =
                            crate::social::Profile::load(&mut tx, &app.realm.realm, owner).await?;
                        player.level = scene.level;
                        connection.member =
                            Some(authority.hub.join(player.clone(), at_tavern, profile));
                        tx.commit().await?;
                    }
                }
                accepted(text)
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
        let (Some(session), Some(world), Some(key)) =
            (&connection.active, &app.play, character_key(id))
        else {
            return fail(CharacterError::Invalid);
        };
        return match session
            .company(world, game_rules::CharacterId(key), revision, *offset)
            .await
        {
            Ok(data) if data.valid() => {
                accepted(serde_json::to_string(&CharacterReply::Company {
                    request,
                    data,
                })?)
            }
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
        let (Some(session), Some(world), Some(key)) =
            (&connection.active, &app.play, character_key(id))
        else {
            return fail(CharacterError::Invalid);
        };
        let result = if let Some(n) = history {
            if member.is_some() || *market {
                return fail(CharacterError::Invalid);
            }
            session
                .receipt(world, game_rules::CharacterId(key), revision, *offset, *n)
                .await
        } else {
            match member {
                Some(m) => {
                    session
                        .member_bag(
                            world,
                            game_rules::CharacterId(key),
                            revision,
                            *offset,
                            *m,
                            *market,
                        )
                        .await
                }
                None => {
                    session
                        .bag(
                            world,
                            game_rules::CharacterId(key),
                            revision,
                            *offset,
                            *market,
                        )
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
        return accepted(text);
    }
    if let CharacterCommand::Character {
        plan,
        id,
        revision,
        member,
    } = &input.command
    {
        let (Some(store), Some(world), Some(key)) = (&app.characters, &app.play, character_key(id))
        else {
            return fail(CharacterError::Unavailable);
        };
        if connection.active.is_some() != revision.is_some() {
            return fail(CharacterError::Invalid);
        }
        let Ok(roster) = store.for_account(owner) else {
            return fail(CharacterError::Unavailable);
        };
        let data = match roster
            .member_report(
                *member,
                *plan,
                world,
                game_rules::CharacterId(key),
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
        return accepted(text);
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
            match creation::options(
                catalog,
                connection.build.as_ref(),
                category,
                offset,
                request,
                Some(slot),
                app.play.as_ref().map(|world| world.book()),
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
                    if let Some(b) = &connection.build {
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
            let preview = match creation::preview(catalog, &build) {
                Ok(p) => p,
                Err(code) => return fail(code),
            };

            let reply = CharacterReply::Preview {
                request,
                build: Box::new(preview),
            };
            let text = serde_json::to_string(&reply)?;
            if text.len() > protocol::MAX_SERVER_MESSAGE_BYTES {
                return fail(CharacterError::Unavailable);
            }
            connection.build = Some(build);
            return accepted(text);
        }
        CharacterCommand::Inspect { id, select } => {
            let Some(key) = character_key(&id).map(game_rules::CharacterId) else {
                return fail(CharacterError::Invalid);
            };
            let data = match roster.inspect(key).await {
                Ok(data) => data,
                Err(e) => return fail(rejection(e)),
            };
            let profile = match creation::profile(
                catalog,
                &data.draft.build,
                &data.actor,
                &data.grants,
                &data.inventory,
            ) {
                Ok(profile) => Some(Box::new(profile)),
                Err(code) => return fail(code),
            };
            let sheet = Sheet {
                profile,
                id,
                attributes: data.actor.attributes,
                items: data.inventory.len().try_into()?,
                trained: data.actor.training.len().try_into()?,
                pronouns: data.draft.pronouns,
            };
            if !sheet.valid() {
                return fail(CharacterError::Unavailable);
            }
            if select {
                let class = catalog
                    .classes
                    .iter()
                    .find(|c| c.id == data.draft.build.class)
                    .map(|c| c.display_name.clone())
                    .unwrap_or_else(|| data.draft.build.class.clone());
                connection.player = Some(protocol::social::Player {
                    role: Default::default(),
                    username: connection.username.clone(),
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
            let Some(key) = character_key(&id).map(game_rules::CharacterId) else {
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
                Some(game_rules::CharacterId(key))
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
                    summary: Some({
                        Box::new(Summary {
                            readiness: row.readiness.map(|v| protocol::roster::Readiness {
                                hp: v.hp,
                                max_hp: v.max_hp,
                                armor: v.armor,
                                points: v.points,
                                capacity: v.capacity,
                                resource: v.resource,
                                expedition: v.expedition,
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
            CharacterReply::Roster { request, page }
        }
    };
    let text = serde_json::to_string(&output)?;
    accepted(text)
}
