//! The keyring crate has a mock fallback. Only compile the native backends
//! selected explicitly in Cargo.toml. Never use a file as a fallback.
use std::time::Duration;
pub enum Change {
    Read,
    Write(String),
    Forget,
}

#[cfg(any(target_os = "linux", windows))]
fn apply(origin: String, change: Change) -> Result<Option<String>, ()> {
    let entry = keyring::Entry::new("sud.account", &origin).map_err(|_| ())?;
    let result = match change {
        Change::Read => entry.get_password().map(Some),
        Change::Write(value) => entry.set_password(&value).map(|_| None),
        Change::Forget => entry.delete_credential().map(|_| None),
    };
    match result {
        Ok(v) => Ok(v),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err(()),
    }
}
#[cfg(not(any(target_os = "linux", windows)))]
fn apply(_: String, _: Change) -> Result<Option<String>, ()> {
    Err(())
}

pub async fn access(origin: &str, change: Change) -> Result<Option<String>, ()> {
    let origin = origin.to_owned();
    tokio::time::timeout(
        Duration::from_secs(5),
        tokio::task::spawn_blocking(move || apply(origin, change)),
    )
    .await
    .map_err(|_| ())?
    .map_err(|_| ())?
}
