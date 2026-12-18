use crate::accounts::Api;
use anyhow::{Context, Result, bail};
use std::{env, fs, path::PathBuf};

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Connection {
    server: String,
    ca: Option<PathBuf>,
}

fn path() -> Option<PathBuf> {
    let root = if cfg!(windows) {
        env::var_os("APPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    root.map(|p| p.join("sud").join("connection.json"))
}

pub fn connection() -> Result<Option<Api>> {
    let mut args = env::args_os().skip(1);
    let mut server = env::var("ACCOUNT_ORIGIN").ok();
    let mut ca = env::var_os("ACCOUNT_CA").map(PathBuf::from);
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
    let settings = if let Some(server) = server {
        Connection {
            server,
            ca: ca.map(fs::canonicalize).transpose()?,
        }
    } else {
        if ca.is_some() || save {
            bail!("Specify --server with --ca or --save-server")
        }
        if env::var_os("SERVER_ADDR").is_some() {
            return Ok(None);
        }
        let file = path().context("Specify --server https://host[:port]")?;
        serde_json::from_slice(&fs::read(file).context("Specify --server https://host[:port]")?)?
    };
    let api = Api::load(settings.server.clone(), settings.ca.clone())?;
    if save {
        let file = path().context("Missing configuration directory")?;
        fs::create_dir_all(file.parent().context("Missing parent")?)?;
        fs::write(file, serde_json::to_vec_pretty(&settings)?)?;
    }
    Ok(Some(api))
}
