use crate::accounts::Api;
use anyhow::{Context, Result, bail, ensure};
use std::{env, fs, path::PathBuf};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Connection {
    pub name: String,
    pub server: String,
    pub ca: Option<PathBuf>,
}

fn path() -> Option<PathBuf> {
    let root = if cfg!(windows) {
        env::var_os("APPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    root.map(|p| p.join("termyra").join("connection.json"))
}

pub fn connection() -> Result<Option<Connection>> {
    let mut args = env::args_os().skip(1);
    let mut server = env::var("ACCOUNT_ORIGIN").ok();
    let mut ca = None;
    let env_server = server.clone();
    let mut save = false;
    while let Some(arg) = args.next() {
        if arg == "--server" {
            server = Some(
                args.next()
                    .and_then(|v| v.into_string().ok())
                    .context("Expected HTTPS origin")?,
            );
        } else if arg == "--ca" {
            ca = Some(PathBuf::from(args.next().context("Expected PEM path")?));
        } else if arg == "--save-server" {
            save = true;
        } else {
            bail!("Usage: termyra --server https://host[:port] [--ca root.crt] [--save-server]")
        }
    }
    if let Some(server) = server {
        if ca.is_none() && env_server.as_ref().is_none_or(|s| s == &server) {
            ca = env::var_os("ACCOUNT_CA").map(PathBuf::from);
        }
        let entry = Connection::new("", &server, ca)?;
        if save {
            entry.connect()?;
            let mut list = Directory::load()?;
            list.select(entry.clone())?;
        }
        return Ok(Some(entry));
    }
    ensure!(
        ca.is_none() && env::var_os("ACCOUNT_CA").is_none() && !save,
        "Specify --server with --ca or --save-server"
    );
    if env::var_os("SERVER_ADDR").is_some() {
        return Ok(None);
    }
    let list = Directory::load()?;
    Ok(Some(list.entries[list.selected].clone()))
}

const OFFICIAL: &str = "https://termyra.voidmoose.net";
pub fn label(origin: &str, private: bool) -> String {
    if private {
        format!("Custom CA  {origin}")
    } else if origin == OFFICIAL {
        format!("Official Termyra  {origin}")
    } else {
        format!("Custom  {origin}")
    }
}

impl Connection {
    pub fn new(name: &str, server: &str, ca: Option<PathBuf>) -> Result<Self> {
        let url = url::Url::parse(server)?;
        ensure!(
            server
                .split_once("://")
                .is_some_and(|(_, rest)| !rest.strip_suffix('/').unwrap_or(rest).contains('/')),
            "Expected HTTPS origin"
        );
        ensure!(
            url.scheme() == "https"
                && url.host().is_some()
                && url.port() != Some(0)
                && url.username().is_empty()
                && url.password().is_none()
                && url.path() == "/"
                && url.query().is_none()
                && url.fragment().is_none()
                && !server.contains(['@', '\\'])
                && !server.chars().any(char::is_whitespace),
            "Expected HTTPS origin without credentials or path"
        );
        let server = url.origin().ascii_serialization();
        ensure!(
            server.len() <= 264 && name.len() <= 32 && name.bytes().all(|b| (32..127).contains(&b)),
            "Invalid profile"
        );
        ensure!(
            ca.as_ref()
                .is_none_or(|p| !p.to_string_lossy().chars().any(char::is_control)),
            "Invalid CA path"
        );
        Ok(Self {
            name: name.trim().into(),
            server,
            ca: ca.map(fs::canonicalize).transpose()?,
        })
    }
    pub fn connect(&self) -> Result<Api> {
        Api::load(&self.name, self.server.clone(), self.ca.clone())
    }
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Directory {
    pub entries: Vec<Connection>,
    pub selected: usize,
}
impl Directory {
    fn initial() -> Self {
        Self {
            entries: vec![Connection {
                name: String::new(),
                server: OFFICIAL.into(),
                ca: None,
            }],
            selected: 0,
        }
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let list: Self = serde_json::from_slice(bytes)?;
        ensure!(
            list.selected < list.entries.len()
                && list.entries[0].server == OFFICIAL
                && list.entries[0].ca.is_none(),
            "Invalid directory"
        );
        for item in &list.entries {
            ensure!(
                Connection::new(&item.name, &item.server, None)?.server == item.server
                    && item
                        .ca
                        .as_ref()
                        .is_none_or(|p| p.is_absolute()
                            && !p.to_string_lossy().chars().any(char::is_control)),
                "Invalid saved profile"
            );
        }
        Ok(list)
    }
    pub fn load() -> Result<Self> {
        if let Some(file) = path() {
            match fs::read(file) {
                Ok(bytes) => return Self::decode(&bytes),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
            }
        }
        Ok(Self::initial())
    }
    fn upsert(&mut self, entry: Connection) {
        self.selected = if let Some(i) = self
            .entries
            .iter()
            .position(|e| e.server == entry.server && e.ca == entry.ca)
        {
            if i != 0 {
                self.entries[i] = entry
            }
            i
        } else {
            self.entries.push(entry);
            self.entries.len() - 1
        };
    }
    pub fn select(&mut self, entry: Connection) -> Result<()> {
        self.upsert(entry);
        self.save()
    }
    pub fn save(&self) -> Result<()> {
        save_local(
            path().context("Missing configuration directory")?,
            &serde_json::to_vec_pretty(self)?,
        )
    }
}
pub fn load_settings() -> Result<Option<String>, ()> {
    let file = path().ok_or(())?.with_file_name("settings.json");
    match fs::symlink_metadata(&file) {
        Ok(meta) if meta.is_file() && meta.len() <= 4096 => {
            fs::read_to_string(file).map(Some).map_err(|_| ())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        _ => Err(()),
    }
}
pub fn save_settings(value: &str) -> bool {
    path().is_some_and(|p| save_local(p.with_file_name("settings.json"), value.as_bytes()).is_ok())
}
fn save_local(file: PathBuf, bytes: &[u8]) -> Result<()> {
    fs::create_dir_all(file.parent().context("Missing parent")?)?;
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    use std::io::Write;
    let mut out = fs::File::create_new(&tmp)?;
    let result = (|| -> Result<()> {
        out.write_all(bytes)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&tmp, file)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[test]
fn directory_and_origin_boundaries() {
    let mut list = Directory::initial();
    list.upsert(Connection::new("Test", "https://EXAMPLE.org:443/", None).unwrap());
    assert_eq!(list.entries[list.selected].server, "https://example.org");
    assert_eq!(
        Directory::decode(&serde_json::to_vec(&list).unwrap())
            .unwrap()
            .selected,
        1
    );
    for bad in [
        "http://example.org",
        "https://user@example.org",
        "https://example.org/path",
        "https://example.org?x",
        "https://example.org:0",
    ] {
        assert!(Connection::new("", bad, None).is_err())
    }
}
