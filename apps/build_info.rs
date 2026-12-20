// Included by each application build script. Cargo supplies the consuming
// package's identity, even for the browser library.
use std::{env, path::Path, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .current_dir("../..")
        .arg("--no-optional-locks")
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

// Resolve through Git so linked worktrees can have their own HEAD and share refs.
// A packed branch can acquire a loose ref on the next commit.
fn watch_git() {
    let branch = git(&["symbolic-ref", "-q", "HEAD"]);
    for name in ["HEAD", "packed-refs", "refs/tags"]
        .into_iter()
        .chain(branch.as_deref())
    {
        let Some(path) = git(&["rev-parse", "--git-path", name]) else {
            continue;
        };
        let mut input = Path::new("../..").join(path);
        if Some(name) == branch.as_deref() && !input.exists() {
            input.pop();
        }
        if input.exists() {
            println!("cargo:rerun-if-changed={}", input.display());
        }
    }
}

pub fn identify() {
    for key in ["TERMYRA_REVISION", "TERMYRA_TAGS"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    for input in ["../build_info.rs", "Cargo.toml", "src"] {
        println!("cargo:rerun-if-changed={input}");
    }
    let name = env::var("CARGO_PKG_NAME").expect("package");
    let version = env::var("CARGO_PKG_VERSION").expect("version");
    let tag = format!("{}-v{version}", name.trim_start_matches("termyra-"));
    let (revision, tags) = if let Ok(id) = env::var("TERMYRA_REVISION") {
        (id, env::var("TERMYRA_TAGS").unwrap_or_default())
    } else if Path::new("../../.git").exists() {
        watch_git();
        let mut id = git(&["rev-parse", "--short=12", "HEAD"]).unwrap_or_default();
        if !git(&["status", "--porcelain", "--untracked-files=normal"])
            .is_some_and(|s| s.is_empty())
        {
            id.push_str("-dirty");
        }
        // Local debug binaries stay development builds even on tagged commits.
        // Cargo reports "release" for the release-derived dist and browser profiles.
        let tags = if env::var("PROFILE").as_deref() == Ok("release") {
            git(&["tag", "--points-at", "HEAD"]).unwrap_or_default()
        } else {
            String::new()
        };
        (id, tags)
    } else {
        Default::default()
    };
    let hash = revision.trim_end_matches("-dirty");
    let revision = if (7..=40).contains(&hash.len()) && hash.bytes().all(|c| c.is_ascii_hexdigit())
    {
        revision.as_str()
    } else {
        "unknown"
    };
    let released = revision != "unknown"
        && !revision.ends_with("-dirty")
        && tags
            .split_whitespace()
            .any(|t| t == tag || t.strip_prefix("termyra-") == Some(&tag));
    let build = if released {
        version
    } else {
        let (base, _) = version.split_once('+').unwrap_or((&version, ""));
        let marker = if base.contains('-') { ".dev" } else { "-dev" };
        let metadata = if revision == "unknown" {
            String::new()
        } else {
            format!("+g{revision}")
        };
        format!("{base}{marker}{metadata}")
    };
    let key = format!(
        "TERMYRA_{}_BUILD",
        name.trim_start_matches("termyra-").to_uppercase()
    );
    println!("cargo:rerun-if-env-changed={key}");
    if let Ok(label) = env::var(key)
        && !label.is_empty()
    {
        assert_eq!(label, build, "image version does not match application");
    }
    println!("cargo:rustc-env=APP_BUILD={build}");
    println!("cargo:rustc-env=APP_REVISION={revision}");
    println!(
        "cargo:rustc-env=APP_TARGET={}",
        env::var("TARGET").expect("target")
    );
}
