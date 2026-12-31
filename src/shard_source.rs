//! `build-book` input from grid roots: verified shards, optionally priors.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::json_fields::int;
use crate::shard_collect::collect;
use crate::shard_manifest::{files, read, Grid};
use crate::shard_record::Record;
pub use crate::shard_report::SourceReport;
use crate::shard_select::{lichess_line, select, usable_prior, SourceMode};

pub struct ShardInput {
    /// Lichess-schema JSONL in key order.
    pub jsonl: String,
    /// The chosen input lines, verbatim (nulls included), in key order.
    pub selected: String,
    pub report: SourceReport,
}

pub fn load(roots: &[PathBuf], mode: SourceMode) -> Result<ShardInput, String> {
    load_with(roots, mode, false)
}

/// Like `load`; with `require`, shards without a passed spot-check stay out.
pub fn load_with(roots: &[PathBuf], mode: SourceMode, require: bool) -> Result<ShardInput, String> {
    let mut report = SourceReport::default();
    let mut records: Vec<Record> = Vec::new();
    let (mut min_depth, mut min_mpv) = (0, 0);
    let grids = roots
        .iter()
        .map(|r| Grid::open(r))
        .collect::<Result<Vec<_>, _>>()?;
    for (index, grid) in grids.iter().enumerate() {
        if grid.engine != grids[0].engine {
            return Err(format!(
                "mixed engines: {:?} and {:?}",
                grids[0].engine, grid.engine
            ));
        }
        min_depth = min_depth.max(int(&grid.params, "lichess_min_depth")?);
        min_mpv = min_mpv.max(int(&grid.params, "lichess_min_mpv")?);
        records.extend(collect(grid, index, require, &mut report)?);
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
        let why: Vec<&str> = report
            .quarantined
            .iter()
            .map(|q| q.reason.as_str())
            .collect();
        return Err(format!(
            "no verified record to build from {}",
            why.join("; ")
        ));
    }
    report.pinned_positions = pinned.len();
    report.lichess_prior_positions = chosen.len() - pinned.len();
    Ok(ShardInput {
        jsonl: chosen.values().map(|r| lichess_line(r)).collect(),
        selected: chosen.values().map(|r| format!("{}\n", r.raw)).collect(),
        report,
    })
}
