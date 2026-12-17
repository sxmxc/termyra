use super::*;
use protocol::roster::*;
use realms::Failure;

pub(super) struct Roster {
    pub page: RosterPage,
    pub selected: usize,
    pub after: String,
    serial: u32,
}

impl Roster {
    pub(super) fn input(&mut self, key: KeyCode) -> Option<(bool, String)> {
        match key {
            KeyCode::Char('a' | 'A') => Some((!self.page.archive, String::new())),
            KeyCode::Char('r' | 'R') => Some((self.page.archive, self.after.clone())),
            KeyCode::Char('f' | 'F') if !self.after.is_empty() => {
                Some((self.page.archive, String::new()))
            }
            KeyCode::Char('n' | 'N') if self.page.more => {
                Some((self.page.archive, self.page.rows.last()?.id.clone()))
            }
            _ => {
                if !self.page.rows.is_empty() {
                    navigation::navigate(key, &mut self.selected, self.page.rows.len());
                }
                None
            }
        }
    }
}
pub(super) async fn load(
    socket: &mut Socket,
    current: Option<&Roster>,
    archive: bool,
    after: String,
) -> Result<Roster, Failure> {
    let request = current.map_or(1, |r| r.serial.saturating_add(1));
    let input = CharacterRequest {
        version: protocol::ENTRY_VERSION,
        request,
        command: CharacterCommand::List {
            archive,
            after: after.clone(),
        },
    };
    let text = serde_json::to_string(&input).map_err(|_| Failure::Rejected)?;
    socket
        .send(Message::Text(text.into()))
        .await
        .map_err(|_| Failure::Offline)?;
    loop {
        let raw = match socket.next().await {
            Some(Ok(Message::Text(raw))) => raw,
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
            _ => return Err(Failure::Offline),
        };
        if matches!(
            serde_json::from_str::<protocol::Admission>(&raw),
            Ok(protocol::Admission::Rejected)
        ) {
            return Err(Failure::Expired);
        }
        let Ok(CharacterReply::Roster { request: id, page }) = serde_json::from_str(&raw) else {
            return Err(Failure::Offline);
        };
        if id != request || !page.valid(archive, &after) {
            return Err(Failure::Rejected);
        }
        let selected = current
            .and_then(|r| r.page.rows.get(r.selected))
            .and_then(|old| page.rows.iter().position(|r| r.id == old.id))
            .unwrap_or_default();
        return Ok(Roster {
            page,
            selected,
            after,
            serial: request,
        });
    }
}
