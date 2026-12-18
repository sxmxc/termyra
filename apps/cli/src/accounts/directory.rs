use super::*;
use protocol::RealmInfo;
use url::Url;
#[derive(Debug)]
pub(super) enum Failure {
    Cancelled,
    Expired,
    Rejected,
    Offline,
}
impl Failure {
    pub(super) fn message(&self) -> &'static str {
        match self {
            Self::Cancelled => "Cancelled.",
            Self::Expired => "Session ended. Log in again.",
            Self::Rejected => "Entry rejected or expired. Select again.",
            Self::Offline => "Unavailable. Press R to refresh.",
        }
    }
}
pub(super) fn append(entries:&mut Vec<RealmInfo>,seen:&mut std::collections::HashSet<String>,bytes:&[u8],more:bool)->Result<(),Failure>{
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
Ok(())}
