use super::*;
use protocol::RealmInfo;
use url::Url;
#[derive(Debug)]
pub(super) enum Failure {
    NewerRealm,
    OlderRealm,
    Cancelled,
    Expired,
    Rejected,
    Restricted(String),
    Offline,
}
impl Failure {
    pub(super) fn entry(version: u16) -> Self {
        if version > protocol::ENTRY_VERSION {
            Self::NewerRealm
        } else {
            Self::OlderRealm
        }
    }
    pub(super) fn message(&self) -> &'static str {
        match self {
            Self::NewerRealm => {
                if cfg!(target_arch = "wasm32") {
                    "Refresh Termyra. This realm needs a newer entry protocol."
                } else {
                    "Update Termyra. This realm needs a newer entry protocol."
                }
            }
            Self::OlderRealm => "Realm update required. Choose another realm.",
            Self::Cancelled => "Cancelled.",
            Self::Expired => "Session ended. Log in again.",
            Self::Restricted(_) => "Access restricted in this realm.",
            Self::Rejected => "Entry rejected or expired. Select again.",
            Self::Offline => "Unavailable. Press R to refresh.",
        }
    }
}
pub(super) fn append(
    entries: &mut Vec<RealmInfo>,
    seen: &mut std::collections::HashSet<String>,
    bytes: &[u8],
    more: bool,
) -> Result<(), Failure> {
    let page: Vec<RealmInfo> = serde_json::from_slice(bytes).map_err(|_| Failure::Offline)?;
    if page.len() > 9
        || entries.len() + page.len() > 4096
        || (more && page.is_empty())
        || page.iter().any(|r| {
            !protocol::valid_label(&r.name)
                || !(1..=48).contains(&r.id.len())
                || !r
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                || !seen.insert(r.id.clone())
                || r.details.as_ref().is_some_and(|d| {
                    (d.status == protocol::Availability::Online) != r.available
                        || d.software.as_ref().is_some_and(|s| !s.valid())
                        || d.players.is_some_and(|p| p > d.capacity.get())
                })
                || r.endpoint.len() > 240
                || !Url::parse(&r.endpoint).is_ok_and(|u| {
                    u.scheme() == "wss"
                        && u.username().is_empty()
                        && u.password().is_none()
                        && u.query().is_none()
                        && u.fragment().is_none()
                })
        })
    {
        return Err(Failure::Offline);
    }
    entries.extend(page);
    Ok(())
}

pub(super) fn mismatch(name: &str, ours: u16, theirs: u16) -> Option<String> {
    let advice = match ours.cmp(&theirs) {
        std::cmp::Ordering::Equal => return None,
        std::cmp::Ordering::Less if cfg!(target_arch = "wasm32") => {
            "Client update required. Refresh Termyra."
        }
        std::cmp::Ordering::Less => "Client update required. Update Termyra.",
        std::cmp::Ordering::Greater => "Realm update required. Choose another realm.",
    };
    Some(format!(
        "{advice} {name} protocol {ours} here, {theirs} on realm."
    ))
}
#[test]
fn compare_protocols() {
    assert!(mismatch("Gameplay", 11, 11).is_none());
    assert!(
        mismatch("Gameplay", 11, 12)
            .unwrap()
            .contains("Client update")
    );
    assert!(
        mismatch("Gameplay", 12, 11)
            .unwrap()
            .contains("Realm update")
    );
}
