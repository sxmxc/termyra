//! Load one deterministic release before accepting connections. No runtime file reads.
mod catalogue;
pub use catalogue::{PLAY_30_PIN, compatible_play, mechanical};
mod dialogue;
mod narrative;
pub use dialogue::load_dialogue;
mod play;
pub use play::load_play;
mod validate;
use engine::content::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u32,
    content_version: u32,
    sources: Vec<String>,
}

/// A validated release serializes without host paths or discovery metadata.
#[derive(Debug, Serialize)]
pub struct Registry {
    schema_version: u32,
    definitions: Definitions,
}
impl Registry {
    pub fn data(&self) -> &Definitions {
        &self.definitions
    }
}

fn valid_key(key: &str) -> bool {
    (1..=48).contains(&key.len())
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn read<T: DeserializeOwned>(file: &Path) -> Result<T, String> {
    let result = || {
        let metadata = fs::symlink_metadata(file).map_err(|e| e.to_string())?;
        if !metadata.is_file() || metadata.len() > 1024 * 1024 {
            return Err("expected regular file up to 1 MiB".to_owned());
        }
        let bytes = fs::read(file).map_err(|e| e.to_string())?;
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())
    };
    result().map_err(|e| format!("{}: {e}", file.display()))
}

fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let list = || -> std::io::Result<Vec<PathBuf>> {
        if !fs::symlink_metadata(dir)?.is_dir() {
            return Err(std::io::Error::other("expected directory"));
        }
        fs::read_dir(dir)?.map(|e| e.map(|x| x.path())).collect()
    };
    let mut paths = list().map_err(|e| format!("{}: {e}", dir.display()))?;
    paths.sort();
    Ok(paths)
}

// Root documentation is allowed. Within source directories every entry must
// conform to the declared layout, including class-owned specialization lists.
fn discover(
    root: &Path,
    sources: &[String],
) -> Result<BTreeMap<&'static str, Vec<PathBuf>>, String> {
    let mut files = BTreeMap::new();
    for dir in [
        "races",
        "names",
        "classes",
        "backgrounds",
        "traits/starting",
        "skills",
        "proficiencies",
        "equipment/packages",
        "items",
    ] {
        if sources.iter().filter(|s| *s == dir).count() != 1 {
            return Err(format!(
                "{}/manifest.json: sources must include {dir} exactly once",
                root.display()
            ));
        }
        let paths = entries(&root.join(dir))?;
        if paths.is_empty() || paths.len() > 1024 {
            return Err(format!("{dir}: expected 1–1024 sources"));
        }
        if dir == "classes" {
            let mut classes = vec![];
            let mut specs = vec![];
            for path in paths {
                let class = path.join("class.json");
                let specializations = path.join("specializations.json");
                if entries(&path)? != [class.as_path(), specializations.as_path()] {
                    return Err(format!(
                        "{}: expected only class.json and specializations.json",
                        path.display()
                    ));
                }
                classes.push(class);
                specs.push(specializations);
            }
            files.insert("specializations", specs);
            files.insert(dir, classes);
        } else {
            for path in &paths {
                if path.extension().is_none_or(|e| e != "json") {
                    return Err(format!("{}: expected .json source", path.display()));
                }
            }
            files.insert(dir, paths);
        }
    }
    if sources.len() + 1 != files.len() {
        return Err(format!(
            "{}/manifest.json: unexpected source",
            root.display()
        ));
    }
    Ok(files)
}

#[derive(Default)]
struct Origins(BTreeMap<&'static str, BTreeMap<String, PathBuf>>);
impl Origins {
    fn load<T: DeserializeOwned>(
        &mut self,
        kind: &'static str,
        paths: &[PathBuf],
        id: impl Fn(&T) -> &str,
    ) -> Result<Vec<T>, String> {
        let mut ordered = BTreeMap::new();
        let index = self.0.entry(kind).or_default();
        for path in paths {
            let values: Vec<T> = match kind {
                "races" | "names" | "classes" | "backgrounds" | "traits/starting" => {
                    vec![read(path)?]
                }
                _ => read(path)?,
            };
            if values.is_empty() {
                return Err(format!("{}: empty collection", path.display()));
            }
            for value in values {
                let key = id(&value);
                if !valid_key(key) {
                    return Err(format!("{}: invalid id {key:?}", path.display()));
                }
                if let Some(first) = index.insert(key.to_owned(), path.clone()) {
                    return Err(format!(
                        "{}: duplicate {kind} id {key}, also in {}",
                        path.display(),
                        first.display()
                    ));
                }
                if index.len() > 1024 {
                    return Err(format!("{kind}: maximum 1024 definitions"));
                }
                ordered.insert(key.to_owned(), value);
            }
        }
        Ok(ordered.into_values().collect())
    }
}

pub fn load(root: impl AsRef<Path>) -> Result<Registry, String> {
    let root = root.as_ref();
    let manifest: Manifest = read(&root.join("manifest.json"))?;
    if (manifest.schema_version, manifest.content_version) != (1, 1) {
        return Err(format!(
            "{}/manifest.json: unsupported schema_version {} or content_version {}",
            root.display(),
            manifest.schema_version,
            manifest.content_version
        ));
    }
    let files = discover(root, &manifest.sources)?;
    let mut origins = Origins::default();
    macro_rules! definitions {
        ($kind:literal,$ty:ty) => {
            origins.load($kind, &files[$kind], |x: &$ty| &x.id)?
        };
    }
    let mut data = Definitions {
        version: manifest.content_version,
        races: definitions!("races", Race),
        names: definitions!("names", NamePool),
        skills: definitions!("skills", Skill),
        classes: definitions!("classes", Class),
        backgrounds: definitions!("backgrounds", Background),
        traits: definitions!("traits/starting", Trait),
        items: definitions!("items", Item),
        packages: definitions!("equipment/packages", Package),
        proficiencies: definitions!("proficiencies", Named),
        specializations: definitions!("specializations", Named),
    };
    data.skills.sort_by_key(|s| s.recommendation_order);
    origins.validate(&data)?;
    Ok(Registry {
        schema_version: manifest.schema_version,
        definitions: data,
    })
}
