//! Only the admitted socket supplies the owner. Never deserialize owner or realm.
use super::*;
use protocol::roster::*;
use server::characters::Status;

pub(super) async fn handle(
    app: &App,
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
    if input.version != protocol::ENTRY_VERSION {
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
    match input.command {
        CharacterCommand::List { archive, after } => {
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
    }
}
