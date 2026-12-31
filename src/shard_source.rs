//! `build-book` input from grid roots: verified shards, optionally priors.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::json_fields::int;
use crate::shard_manifest::{files, read, Grid};
use crate::shard_record::Record;
use crate::shard_select::{lichess_line, select, usable_prior, SourceMode};

/// What the shard input contributed, for the manifest and sidecar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceReport {
    pub engine: (String, String),
    pub pinned_positions: usize,
    pub lichess_prior_positions: usize,
    /// Extra pinned records that lost the tie-break.
    pub pinned_extra_records: usize,
    /// Usable priors ignored because a pinned record exists.
    pub priors_shadowed: usize,
    pub priors_below_threshold: usize,
    pub unverified_submissions: usize,
}

pub struct ShardInput {
    /// Lichess-schema JSONL in key order.
    pub jsonl: String,
    /// The chosen input lines, verbatim (nulls included), in key order.
    pub selected: String,
    pub report: SourceReport,
}

pub fn load(roots: &[PathBuf], mode: SourceMode) -> Result<ShardInput, String> {
    let mut report = SourceReport::default();
    let mut records: Vec<Record> = Vec::new();
    let (mut min_depth, mut min_mpv) = (0, 0);
    let grids = roots
        .iter()
        .map(|r| Grid::open(r))
        .collect::<Result<Vec<_>, _>>()?;
    for grid in &grids {
        if grid.engine != grids[0].engine {
            return Err(format!(
                "mixed engines: {:?} and {:?}",
                grids[0].engine, grid.engine
            ));
        }
        min_depth = min_depth.max(int(&grid.params, "lichess_min_depth")?);
        min_mpv = min_mpv.max(int(&grid.params, "lichess_min_mpv")?);
        let mut used = HashSet::new();
        for receipt in files(&grid.root.join("grid/verified"), ".json")? {
            let (path, found) = grid.verified(&receipt)?;
            used.insert(path);
            records.extend(found);
        }
        let all = files(&grid.root.join("grid/submissions"), ".jsonl")?;
        report.unverified_submissions += all.iter().filter(|p| !used.contains(*p)).count();
    }
    report.engine = grids.first().ok_or("no grid root")?.engine.clone();
    let mut pinned: HashMap<u64, usize> = HashMap::new();
    for record in &records {
        *pinned.entry(record.key).or_default() += 1;
    }
    report.pinned_extra_records = records.len() - pinned.len();
    if mode == SourceMode::PinnedPlusLichessPrior {
        for grid in &grids {
            for path in files(&grid.root.join("grid/priors"), ".jsonl")? {
                for (number, line) in read(&path)?.lines().enumerate() {
                    let fail = |e| format!("{} line {}: {e}", path.display(), number + 1);
                    let record = Record::parse(line).map_err(fail)?;
                    if record.pinned {
                        return Err(fail("a prior must be lichess_cloud".to_string()));
                    }
                    if !usable_prior(&record, min_depth, min_mpv) {
                        report.priors_below_threshold += 1;
                        continue;
                    }
                    report.priors_shadowed += usize::from(pinned.contains_key(&record.key));
                    records.push(record);
                }
            }
        }
    }
    let chosen = select(&records);
    if chosen.is_empty() {
        return Err("no verified record to build from".to_string());
    }
    report.pinned_positions = pinned.len();
    report.lichess_prior_positions = chosen.len() - pinned.len();
    Ok(ShardInput {
        jsonl: chosen.values().map(|r| lichess_line(r)).collect(),
        selected: chosen.values().map(|r| format!("{}\n", r.raw)).collect(),
        report,
    })
}
