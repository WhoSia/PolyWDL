//! Re-derive the sample and compare it with the re-evaluations.

use std::collections::{BTreeMap, BTreeSet};

use crate::audit_header::{commitment, header_path, Header};
use crate::audit_sample::{select, Sample};
use crate::json::Json;
use crate::sha256::sha256_hex;
use crate::shard_manifest::{read, Grid};
use crate::shard_record::Record;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Audit {
    pub sample: Sample,
    pub mismatches: BTreeSet<u64>,
    /// Sampled positions missing or not comparable: neither passed nor failed.
    pub inconclusive: usize,
}

impl Audit {
    pub fn passed(&self) -> bool {
        self.mismatches.is_empty() && self.inconclusive == 0
    }
}

/// Exact equality is only expected from one binary, one hash size, one thread.
fn comparable(a: &Record, b: &Record) -> bool {
    let same = |f: &str| a.object.get(f) == b.object.get(f);
    let one = Some(&Json::Int(1));
    same("engine_sha256")
        && same("hash_mb")
        && a.object.get("threads") == one
        && b.object.get("threads") == one
}

/// The submitted records and the positions the header's seed picks.
pub fn draw(grid: &Grid, header: &Header) -> Result<(Vec<Record>, Sample), String> {
    let id = &header.shard_id;
    let commit = commitment(grid, &header.submission)?;
    let records = grid.submission(id, &header.submission)?;
    let plies = grid.plies(id)?;
    let sample = select(&records, &plies, id, &commit, &header.params);
    Ok((records, sample))
}

/// `None` if no audit of this submission was planned. An error means the
/// commitment, the files or the records do not hold up.
pub fn audit(grid: &Grid, shard_id: &str, submission: &str) -> Result<Option<Audit>, String> {
    let path = header_path(&grid.root, shard_id);
    if !path.exists() {
        return Ok(None);
    }
    let header = Header::read(&path)?;
    if header.shard_id != shard_id || header.submission != submission {
        return Ok(None);
    }
    let body = read(&grid.root.join("grid/submissions").join(submission))?;
    if sha256_hex(body.as_bytes()) != header.submission_sha256 {
        return Err("submission changed after the audit was planned".to_string());
    }
    let (records, sample) = draw(grid, &header)?;
    let mut again = BTreeMap::new();
    let rechecks = path.with_extension("jsonl");
    if rechecks.exists() {
        for line in read(&rechecks)?.lines() {
            let record = Record::parse(line)?;
            grid.check(&record, shard_id)?;
            if again.insert(record.key, record).is_some() {
                return Err("a position was re-evaluated twice".to_string());
            }
        }
    }
    let mut out = Audit::default();
    let submitted: BTreeMap<u64, &Record> = records.iter().map(|r| (r.key, r)).collect();
    for key in sample.keys() {
        match again.get(&key) {
            Some(b) if comparable(submitted[&key], b) => {
                let a = &submitted[&key].object;
                if ["pvs", "depth", "nodes"]
                    .iter()
                    .any(|f| a.get(*f) != b.object.get(*f))
                {
                    out.mismatches.insert(key);
                }
            }
            _ => out.inconclusive += 1,
        }
    }
    out.sample = sample;
    Ok(Some(out))
}
