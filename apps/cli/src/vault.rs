//! A lease covers the entire read → server rotation → verified replacement.
//! Never route an in-flight write to another store.
use std::{env, time::Duration};

#[cfg(target_os = "linux")]
mod local;

pub fn valid(v: &str) -> bool {
    v.len() == 32 && v.bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Clone, Copy, PartialEq)]
pub enum Backend {
    System,
    File,
}
pub struct Lease {
    pub backend: Backend,
    pub saved: Option<String>,
    store: Store,
}
enum Store {
    #[cfg(target_os = "linux")]
    File(local::Local),
    #[cfg(any(target_os = "linux", windows))]
    System(SystemLock, String),
}
#[cfg(target_os = "linux")]
type SystemLock = std::os::unix::net::UnixDatagram;
#[cfg(windows)]
type SystemLock = std::fs::File;

#[cfg(target_os = "linux")]
fn lock(origin: &str) -> Result<SystemLock, ()> {
    use std::os::{linux::net::SocketAddrExt, unix::net::SocketAddr};
    let name = format!(
        "termyra.{}.{}",
        rustix::process::geteuid().as_raw(),
        local::digest(origin)
    );
    SystemLock::bind_addr(&SocketAddr::from_abstract_name(name).map_err(|_| ())?).map_err(|_| ())
}
#[cfg(windows)]
fn lock(_: &str) -> Result<SystemLock, ()> {
    let dir = std::path::PathBuf::from(env::var_os("LOCALAPPDATA").ok_or(())?).join("Termyra");
    std::fs::create_dir_all(&dir).map_err(|_| ())?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("account.lock"))
        .map_err(|_| ())?;
    file.try_lock().map_err(|_| ())?;
    Ok(file)
}

#[cfg(any(target_os = "linux", windows))]
mod system {
    use super::*;
    use keyring::{Entry, Error};
    fn read(entry: &Entry) -> Result<Option<String>, ()> {
        match entry.get_password() {
            Ok(s) if valid(&s) => Ok(Some(s)),
            Err(Error::NoEntry) => Ok(None),
            _ => Err(()),
        }
    }
    fn delete(entry: &Entry) -> Result<(), ()> {
        match entry.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            _ => Err(()),
        }
    }
    fn current(origin: &str) -> Result<Entry, ()> {
        Entry::new("termyra.account", origin).map_err(|_| ())
    }
    pub fn replace(origin: &str, value: Option<&str>) -> Result<(), ()> {
        let entry = current(origin)?;
        match value {
            Some(s) => entry.set_password(s).map_err(|_| ())?,
            None => delete(&entry)?,
        }
        (read(&entry)?.as_deref() == value).then_some(()).ok_or(())
    }
    pub fn load(origin: &str) -> Result<Option<String>, ()> {
        let saved = read(&current(origin)?)?;
        let legacy = Entry::new("sud.account", origin).map_err(|_| ())?;
        migrate(
            saved,
            || read(&legacy),
            |value| replace(origin, Some(value)),
            || delete(&legacy),
        )
    }
    fn migrate(
        current: Option<String>,
        legacy: impl FnOnce() -> Result<Option<String>, ()>,
        persist: impl FnOnce(&str) -> Result<(), ()>,
        remove: impl FnOnce() -> Result<(), ()>,
    ) -> Result<Option<String>, ()> {
        if current.is_some() {
            // Finish cleanup after an interruption, without reading old secrets.
            remove()?;
            return Ok(current);
        }
        let old = legacy()?;
        if let Some(s) = &old {
            persist(s)?;
            remove()?;
        }
        Ok(old)
    }
    #[test]
    fn migration_requires_verified_storage() {
        let old = || Ok(Some("a".repeat(32)));
        assert!(migrate(None, old, |_| Err(()), || panic!()).is_err());
        assert!(migrate(None, old, |_| Ok(()), || Err(())).is_err());
        let newer = Some("b".repeat(32));
        assert!(migrate(newer.clone(), || panic!(), |_| panic!(), || Ok(())).unwrap() == newer);
        assert!(migrate(None, old, |_| Ok(()), || Ok(())).unwrap() == old().unwrap());
    }
}

// Desktop unlock prompts can outlive a timeout. Keep the lock in the
// worker and avoid making Tokio shutdown wait for an unresponsive service.
async fn worker<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ()> + Send + 'static,
) -> Result<T, ()> {
    let (send, recv) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = send.send(work());
        })
        .map_err(|_| ())?;
    tokio::time::timeout(Duration::from_secs(3), recv)
        .await
        .map_err(|_| ())?
        .map_err(|_| ())?
}
impl Backend {
    pub async fn acquire(self, origin: &str) -> Result<Lease, ()> {
        let origin = origin.to_owned();
        worker(move || {
            let (store, saved) = match self {
                #[cfg(target_os = "linux")]
                Self::File => {
                    let file = local::Local::open(&origin).map_err(|_| ())?;
                    let saved = file.read().map_err(|_| ())?;
                    (Store::File(file), saved)
                }
                #[cfg(any(target_os = "linux", windows))]
                Self::System => {
                    let guard = lock(&origin)?;
                    let saved = system::load(&origin)?;
                    (Store::System(guard, origin), saved)
                }
                #[cfg(not(target_os = "linux"))]
                _ => return Err(()),
            };
            Ok(Lease {
                backend: self,
                store,
                saved,
            })
        })
        .await
    }
}
impl Lease {
    pub async fn select(origin: &str) -> Option<Self> {
        let mode = match env::var("TERMYRA_CREDENTIAL_STORE") {
            Ok(mode) => mode,
            Err(env::VarError::NotPresent) => "auto".into(),
            Err(env::VarError::NotUnicode(_)) => return None,
        };
        match mode.as_str() {
            "file" => Backend::File.acquire(origin).await.ok(),
            "system" => Backend::System.acquire(origin).await.ok(),
            "auto" => {
                let system = Backend::System.acquire(origin).await.ok();
                if system.as_ref().is_some_and(|s| s.saved.is_some()) {
                    return system;
                }
                let file = Backend::File.acquire(origin).await.ok();
                if file.as_ref().is_some_and(|s| s.saved.is_some()) {
                    file
                } else {
                    system.or(file)
                }
            }
            _ => None,
        }
    }
    pub async fn replace(self, value: Option<String>) -> Result<(), ()> {
        if value.as_deref().is_some_and(|s| !valid(s)) {
            return Err(());
        }
        if value.is_none() && self.saved.is_none() {
            return Ok(());
        }
        worker(move || match self.store {
            #[cfg(target_os = "linux")]
            Store::File(f) => f.replace(value.as_deref()).map_err(|_| ()),
            #[cfg(any(target_os = "linux", windows))]
            Store::System(_guard, origin) => system::replace(&origin, value.as_deref()),
        })
        .await
    }
}
