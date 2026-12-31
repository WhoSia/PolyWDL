//! Lichess cloud priors of the grid roots.

use std::collections::HashMap;

use crate::shard_manifest::{files, read, Grid};
use crate::shard_record::Record;
use crate::shard_report::SourceReport;
use crate::shard_select::usable_prior;

/// Append the usable `grid/priors/` records, counting the rest in `report`.
pub fn add_priors(
    grids: &[Grid],
    records: &mut Vec<Record>,
    pinned: &HashMap<u64, usize>,
    (min_depth, min_mpv): (i64, i64),
    report: &mut SourceReport,
) -> Result<(), String> {
    for grid in grids {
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
    Ok(())
}
