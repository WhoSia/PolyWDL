//! A grid root and its task manifest.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::json::Json;
use crate::json_fields::{object, text, Object};
use crate::sha256::sha256_hex;

pub struct Grid {
    pub root: PathBuf,
    /// Pinned engine name and version.
    pub engine: (String, String),
    pub params: Object,
    pub(crate) accepted: Vec<String>,
    /// Shard id to `(task file, SHA-256)`.
    pub(crate) tasks: BTreeMap<String, (String, String)>,
    pub(crate) manifest_sha256: String,
}

pub fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn child<'a>(map: &'a Object, name: &str) -> Result<&'a Object, String> {
    match map.get(name) {
        Some(Json::Obj(inner)) => Ok(inner),
        _ => Err(format!("'{name}' must be an object")),
    }
}

/// Files of `dir` ending in `suffix`, sorted; empty if `dir` is absent.
pub fn files(dir: &Path, suffix: &str) -> Result<Vec<PathBuf>, String> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let fail = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(fail)? {
        let path = entry.map_err(fail)?.path();
        if path.to_string_lossy().ends_with(suffix) {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

impl Grid {
    pub fn open(root: &Path) -> Result<Grid, String> {
        let raw = read(&root.join("tasks/shards/manifest.json"))?;
        let manifest = object(&raw)?;
        if text(&manifest, "schema")? != "polywdl.shards.v1" {
            return Err("unknown manifest schema".to_string());
        }
        let engine = child(&manifest, "engine")?;
        // A list of hashes, or a {platform: hash} map.
        let hashes: Vec<&Json> = match engine.get("sha256") {
            Some(Json::Arr(list)) => list.iter().collect(),
            Some(Json::Obj(map)) => map.values().collect(),
            _ => Vec::new(),
        };
        let Some(Json::Arr(shards)) = manifest.get("shards") else {
            return Err("manifest lacks shards".to_string());
        };
        let accepted = hashes.into_iter().filter_map(|h| match h {
            Json::Str(s) => Some(s.clone()),
            _ => None,
        });
        let mut tasks = BTreeMap::new();
        for shard in shards {
            let Json::Obj(s) = shard else {
                return Err("bad shard entry".to_string());
            };
            let file = (text(s, "file")?.to_string(), text(s, "sha256")?.to_string());
            tasks.insert(text(s, "id")?.to_string(), file);
        }
        Ok(Grid {
            root: root.to_path_buf(),
            engine: (
                text(engine, "name")?.to_string(),
                text(engine, "version")?.to_string(),
            ),
            params: child(&manifest, "params")?.clone(),
            accepted: accepted.collect(),
            tasks,
            manifest_sha256: sha256_hex(raw.as_bytes()),
        })
    }
}
