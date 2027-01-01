//! Preflight and post-build audit of grid roots (`polywdl grid-audit`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::book::read_book_bytes;
use crate::build::{build_book_from_jsonl, BuildConfig};
use crate::json_fields::int;
use crate::sha256::sha256_hex;
use crate::shard_manifest::{files, Grid};

/// One manifest shard and the keys of its tasks.
pub struct ShardAudit {
    pub id: String,
    pub keys: Vec<u64>,
}

/// What one grid root declares and what has a verification receipt.
pub struct RootAudit {
    pub index: usize,
    pub engine: (String, String),
    /// Shards listed in the manifest.
    pub declared: usize,
    /// Manifest shards that have a receipt in `grid/verified/`.
    pub receipts: usize,
    /// Manifest shards without a receipt.
    pub missing: Vec<String>,
    pub shards: Vec<ShardAudit>,
    /// Lowest and highest task ply; 0 when the tasks carry no ply.
    pub ply_min: i64,
    pub ply_max: i64,
    /// Tasks at `ply >= max_ply`: they can never add a book entry.
    pub boundary: usize,
}

impl RootAudit {
    pub fn tasks(&self) -> usize {
        self.shards.iter().map(|s| s.keys.len()).sum()
    }
}

fn audit_root(index: usize, root: &Path, max_ply: i64) -> Result<RootAudit, String> {
    let grid = Grid::open(root)?;
    let receipts: BTreeSet<String> = files(&root.join("grid/verified"), ".json")?
        .iter()
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect();
    let (mut missing, mut shards) = (Vec::new(), Vec::new());
    let (mut lo, mut hi, mut boundary) = (i64::MAX, 0i64, 0usize);
    for id in grid.tasks.keys() {
        if !receipts.contains(id) {
            missing.push(id.clone());
        }
        let mut keys = Vec::new();
        for (key, task) in grid.tasks_of(id)? {
            keys.push(u64::from_str_radix(&key, 16).map_err(|_| "bad task key".to_string())?);
            let ply = int(&task, "ply").unwrap_or(0);
            if ply > 0 {
                lo = lo.min(ply);
                hi = hi.max(ply);
                boundary += usize::from(ply >= max_ply);
            }
        }
        shards.push(ShardAudit {
            id: id.clone(),
            keys,
        });
    }
    Ok(RootAudit {
        index,
        receipts: receipts
            .iter()
            .filter(|id| grid.tasks.contains_key(*id))
            .count(),
        engine: grid.engine,
        declared: grid.tasks.len(),
        missing,
        shards,
        ply_min: if lo == i64::MAX { 0 } else { lo },
        ply_max: hi,
        boundary,
    })
}

/// Audit each root in command line order.
pub fn audit_roots(roots: &[PathBuf], max_ply: i64) -> Result<Vec<RootAudit>, String> {
    roots
        .iter()
        .enumerate()
        .map(|(i, root)| audit_root(i, root, max_ply))
        .collect()
}

/// `(duplicate task keys, keys that appear in more than one root)`.
pub fn duplicates(roots: &[RootAudit]) -> (usize, usize) {
    let mut all: BTreeSet<u64> = BTreeSet::new();
    let mut owners: BTreeMap<u64, usize> = BTreeMap::new();
    let mut total = 0;
    for root in roots {
        let local: BTreeSet<u64> = root
            .shards
            .iter()
            .flat_map(|s| s.keys.iter().copied())
            .collect();
        total += root.tasks();
        for key in &local {
            *owners.entry(*key).or_default() += 1;
        }
        all.extend(local);
    }
    let cross = owners.values().filter(|&&n| n > 1).count();
    (total - all.len(), cross)
}

/// The merged book compared with a rebuild from the same shards.
pub struct BookCheck {
    pub bytes: usize,
    pub sha256: String,
    pub rebuilt_sha256: String,
    pub keys: BTreeSet<u64>,
}

impl BookCheck {
    pub fn reproducible(&self) -> bool {
        self.sha256 == self.rebuilt_sha256
    }

    /// `(positions in the book, zero-yield shards with their task counts)`.
    pub fn yield_of(&self, root: &RootAudit) -> (usize, Vec<(String, usize)>) {
        let (mut hit, mut zero) = (0, Vec::new());
        for shard in &root.shards {
            let n = shard.keys.iter().filter(|k| self.keys.contains(k)).count();
            hit += n;
            if n == 0 && !shard.keys.is_empty() {
                zero.push((shard.id.clone(), shard.keys.len()));
            }
        }
        (hit, zero)
    }
}

/// Read `book` and rebuild the same records with `cfg`; compare the hashes.
pub fn check_book(book: &Path, jsonl: &str, cfg: &BuildConfig) -> Result<BookCheck, String> {
    let data = std::fs::read(book).map_err(|e| format!("{}: {e}", book.display()))?;
    let entries = read_book_bytes(&data).map_err(|e| e.to_string())?;
    let mut rebuilt = Vec::new();
    build_book_from_jsonl(jsonl.as_bytes(), &mut rebuilt, cfg)?;
    Ok(BookCheck {
        bytes: data.len(),
        sha256: sha256_hex(&data),
        rebuilt_sha256: sha256_hex(&rebuilt),
        keys: entries.iter().map(|e| e.key).collect(),
    })
}
