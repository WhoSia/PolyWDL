//! Contributors who failed a spot-check. Handles compare without case.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::json_fields::{object, text};
use crate::shard_manifest::{files, read};
use crate::shard_quarantine::Quarantined;
use crate::shard_record::Record;

/// How strictly shards are admitted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    /// Only shards with a passed spot-check.
    pub require_spot_check: bool,
    /// Leave out every shard of a contributor with a failed spot-check.
    pub quarantine_contributor: bool,
}

/// `HANDLE` of `<shard>.<HANDLE>.jsonl`.
pub fn handle(submission: &str) -> &str {
    submission.split('.').nth(1).unwrap_or("")
}

/// Keep the failure after the shard is given to someone else. The name must
/// already be validated: nothing is escaped.
pub fn record_failure(root: &Path, submission: &str, mismatches: usize) -> Result<(), String> {
    let dir = root.join("grid/failed");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stem = submission.trim_end_matches(".jsonl");
    let json = format!(
        "{{\"contributor\": \"{}\", \"mismatches\": {mismatches}}}\n",
        handle(submission)
    );
    fs::write(dir.join(format!("{stem}.json")), json).map_err(|e| e.to_string())
}

/// Add the handles recorded in `grid/failed/`.
pub fn recorded(root: &Path, banned: &mut BTreeSet<String>) -> Result<(), String> {
    for path in files(&root.join("grid/failed"), ".json")? {
        let map = object(&read(&path)?)?;
        banned.insert(text(&map, "contributor")?.to_ascii_lowercase());
    }
    Ok(())
}

/// The handles to leave out: the recorded and the newly failed ones, or nobody
/// unless `policy` asks for it.
pub fn ban_set(banned: &mut BTreeSet<String>, failed: &BTreeSet<String>, policy: Policy) {
    banned.extend(failed.iter().cloned());
    if !policy.quarantine_contributor {
        banned.clear();
    }
}

/// Drop the records of banned contributors, listing each dropped shard once.
/// `root` is the position of the grid root they came from.
pub fn apply(
    root: usize,
    records: Vec<Record>,
    banned: &BTreeSet<String>,
    quarantined: &mut Vec<Quarantined>,
) -> Vec<Record> {
    let mut dropped = BTreeSet::new();
    let kept = records
        .into_iter()
        .filter(|record| {
            let field = |key| text(&record.object, key).unwrap_or("").to_string();
            let who = field("contributor");
            let banned = banned.contains(&who.to_ascii_lowercase());
            if banned {
                dropped.insert((field("shard_id"), who));
            }
            !banned
        })
        .collect();
    quarantined.extend(dropped.into_iter().map(|(shard_id, who)| Quarantined {
        root,
        reason: format!("{shard_id}: contributor {who} failed a spot-check"),
        shard_id,
    }));
    kept
}
