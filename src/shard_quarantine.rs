//! Admit a verified shard, or set it aside with a reason. No file is moved.

use std::path::{Path, PathBuf};

use crate::audit_check::audit;
use crate::shard_ban::handle;
use crate::shard_manifest::Grid;
use crate::shard_record::Record;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quarantined {
    /// Position of the root on the command line.
    pub root: usize,
    pub shard_id: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpotStats {
    pub passed: usize,
    pub failed: usize,
    pub incomplete: usize,
    pub unaudited: usize,
    /// Sampled positions over all audited shards.
    pub sampled: usize,
    pub stratified: usize,
    pub suspicious: usize,
    pub mismatches: usize,
    pub inconclusive: usize,
    /// Lowercased handles whose recheck found a mismatch.
    pub failed_by: std::collections::BTreeSet<String>,
}

/// The submission and its records, or why the shard is kept out.
pub(crate) fn admit(
    grid: &Grid,
    receipt: &Path,
    require: bool,
    stats: &mut SpotStats,
) -> Result<(PathBuf, Vec<Record>), String> {
    let (path, records) = grid.verified(receipt)?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let shard_id = name.split('.').next().unwrap_or("");
    let found = audit(grid, shard_id, name).inspect_err(|_| stats.failed += 1)?;
    let Some(found) = found else {
        stats.unaudited += 1;
        if require {
            return Err(format!("{shard_id}: no spot-check"));
        }
        return Ok((path, records));
    };
    stats.sampled += found.sample.keys().len();
    stats.stratified += found.sample.stratified.len();
    stats.suspicious += found.sample.suspicious.len();
    stats.mismatches += found.mismatches.len();
    stats.inconclusive += found.inconclusive;
    if !found.mismatches.is_empty() {
        stats.failed += 1;
        stats.failed_by.insert(handle(name).to_ascii_lowercase());
        let n = found.mismatches.len();
        return Err(format!("{shard_id}: spot-check failed on {n} positions"));
    }
    if found.passed() {
        stats.passed += 1;
    } else {
        stats.incomplete += 1;
        if require {
            return Err(format!("{shard_id}: spot-check incomplete"));
        }
    }
    Ok((path, records))
}
