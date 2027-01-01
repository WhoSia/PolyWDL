//! `build-book` input from grid roots: verified shards, optionally priors.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use crate::json_fields::int;
use crate::shard_ban::{apply, ban_set, recorded, Policy};
use crate::shard_collect::collect;
use crate::shard_manifest::Grid;
use crate::shard_priors::add_priors;
use crate::shard_record::Record;
pub use crate::shard_report::SourceReport;
use crate::shard_select::{lichess_line, select, SourceMode};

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
    let policy = Policy {
        require_spot_check: require,
        ..Policy::default()
    };
    load_policy(roots, mode, policy)
}

/// Like `load`, admitting shards under `policy`.
pub fn load_policy(
    roots: &[PathBuf],
    mode: SourceMode,
    policy: Policy,
) -> Result<ShardInput, String> {
    load_with_empty(roots, mode, policy, false)
}

/// Like `load_policy`, but an empty selection is returned, not an error.
pub fn load_audit(
    roots: &[PathBuf],
    mode: SourceMode,
    policy: Policy,
) -> Result<ShardInput, String> {
    load_with_empty(roots, mode, policy, true)
}

fn load_with_empty(
    roots: &[PathBuf],
    mode: SourceMode,
    policy: Policy,
    allow_empty: bool,
) -> Result<ShardInput, String> {
    let mut report = SourceReport::default();
    let (mut per_root, mut banned) = (Vec::new(), BTreeSet::new());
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
        recorded(&grid.root, &mut banned)?;
        per_root.push(collect(
            grid,
            index,
            policy.require_spot_check,
            &mut report,
        )?);
    }
    ban_set(&mut banned, &report.spot_check.failed_by, policy);
    let mut records: Vec<Record> = Vec::new();
    for (index, found) in per_root.into_iter().enumerate() {
        records.extend(apply(index, found, &banned, &mut report.quarantined));
    }
    report.engine = grids.first().ok_or("no grid root")?.engine.clone();
    let mut pinned: HashMap<u64, usize> = HashMap::new();
    for record in &records {
        *pinned.entry(record.key).or_default() += 1;
    }
    report.pinned_extra_records = records.len() - pinned.len();
    if mode == SourceMode::PinnedPlusLichessPrior {
        let floor = (min_depth, min_mpv);
        add_priors(&grids, &mut records, &pinned, floor, &mut report)?;
    }
    let chosen = select(&records);
    if chosen.is_empty() && !allow_empty {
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
