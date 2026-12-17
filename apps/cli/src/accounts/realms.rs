use super::*;
use protocol::{Admission, Entry, RealmInfo};
use rustls::pki_types::{CertificateDer, pem::PemObject};
use std::sync::Arc;
use tokio_tungstenite::{Connector, connect_async_tls_with_config};

fn tls(api: &Api) -> Result<Connector> {
    let mut roots =
        rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    if let Some(file) = &api.ca {
        roots.add(CertificateDer::from_pem_file(file)?)?;
    }
    let config = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()?
    .with_root_certificates(roots)
    .with_no_client_auth();
    Ok(Connector::Rustls(Arc::new(config)))
}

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
async fn body(response: Result<reqwest::Response, reqwest::Error>) -> Result<Vec<u8>, Failure> {
    let mut response = response.map_err(|_| Failure::Offline)?;
    if response.status() == 401 {
        return Err(Failure::Expired);
    }
    if response.status() != 200 {
        return Err(Failure::Offline);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| Failure::Offline)? {
        if bytes.len() + chunk.len() > LIMIT {
            return Err(Failure::Offline);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub(super) async fn directory(
    api: &Api,
    cookie: &str,
) -> Result<(Vec<RealmInfo>, Option<String>), Failure> {
    let mut entries: Vec<RealmInfo> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let username = loop {
        let response = api
            .client
            .get(format!("{}/api/v1/realms", api.origin))
            .header("x-directory-version", "2")
            .header(
                "x-after-realm",
                entries.last().map_or("", |r| r.id.as_str()),
            )
            .header("cookie", cookie)
            .send()
            .await;
        let username = response
            .as_ref()
            .ok()
            .and_then(|r| r.headers().get("x-account-username"))
            .and_then(|v| v.to_str().ok())
            .filter(|v| {
                (3..=24).contains(&v.len())
                    && v.as_bytes()[0].is_ascii_alphabetic()
                    && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            })
            .map(str::to_owned);
        let more = response
            .as_ref()
            .is_ok_and(|r| r.headers().get("x-more-realms").is_some_and(|v| v == "1"));
        let bytes = body(response).await?;
        let page: Vec<RealmInfo> = serde_json::from_slice(&bytes).map_err(|_| Failure::Offline)?;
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
        if !more {
            break username;
        }
    };
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok((entries, username))
}

pub(super) async fn enter(api: &Api, cookie: &str, realm: &RealmInfo) -> Result<Socket, Failure> {
    if !realm.available {
        return Err(Failure::Offline);
    }
    let bytes = body(
        api.client
            .post(format!("{}/api/v1/realms/{}/ticket", api.origin, realm.id))
            .header("cookie", cookie)
            .header("x-account-request", "1")
            .send()
            .await,
    )
    .await?;
    let ticket = String::from_utf8(bytes).map_err(|_| Failure::Rejected)?;
    if !protocol::valid_secret(&ticket) {
        return Err(Failure::Rejected);
    }
    let url = realm.endpoint.as_str();
    let config = WebSocketConfig::default()
        .max_message_size(Some(LIMIT))
        .max_frame_size(Some(LIMIT));
    let connector = tls(api).map_err(|_| Failure::Offline)?;
    let (mut socket, _) = connect_async_tls_with_config(url, Some(config), false, Some(connector))
        .await
        .map_err(|_| Failure::Offline)?;
    let text = serde_json::to_string(&Entry {
        version: protocol::ENTRY_VERSION,
        ticket,
    })
    .map_err(|_| Failure::Rejected)?;
    socket
        .send(Message::Text(text.into()))
        .await
        .map_err(|_| Failure::Offline)?;
    let Some(Ok(Message::Text(reply))) = socket.next().await else {
        return Err(Failure::Offline);
    };
    match serde_json::from_str::<Admission>(&reply) {
        Ok(Admission::Entered { realm: id, ruleset })
            if realm.id == id && realm.ruleset == ruleset =>
        {
            Ok(socket)
        }
        Ok(Admission::Unavailable) => Err(Failure::Offline),
        _ => Err(Failure::Rejected),
    }
}
