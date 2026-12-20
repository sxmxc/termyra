// Included by each application build script. Cargo supplies the consuming
// package's identity, even for the browser library.
use std::{env, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .current_dir("../..")
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub fn identify() {
    for key in ["TERMYRA_REVISION", "TERMYRA_TAGS"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    println!("cargo:rerun-if-changed=../build_info.rs");
    let name = env::var("CARGO_PKG_NAME").expect("package");
    let version = env::var("CARGO_PKG_VERSION").expect("version");
    let tag = format!("{}-v{version}", name.trim_start_matches("termyra-"));
    let (revision, tags) = if let Ok(id) = env::var("TERMYRA_REVISION") {
        (id, env::var("TERMYRA_TAGS").unwrap_or_default())
    } else if std::path::Path::new("../../.git").exists() {
        // Git state includes untracked files, loose refs and packed tags.
        // Re-probe on every invocation. Identical rustc-env values are stable.
        println!("cargo:rerun-if-changed=../../.git/termyra-recheck");
        let mut id = git(&["rev-parse", "--short=12", "HEAD"]).unwrap_or_default();
        if !git(&["status", "--porcelain", "--untracked-files=normal"])
            .is_some_and(|s| s.is_empty())
        {
            id.push_str("-dirty");
        }
        (id, git(&["tag", "--points-at", "HEAD"]).unwrap_or_default())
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
