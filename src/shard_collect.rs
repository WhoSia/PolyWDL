//! Read the receipts of one root; quarantine what does not hold up.

use std::collections::HashSet;

use crate::shard_manifest::{files, Grid};
use crate::shard_quarantine::{admit, Quarantined};
use crate::shard_record::Record;
use crate::shard_report::SourceReport;

/// All admitted records of one root; the rest is counted in `report`.
pub fn collect(
    grid: &Grid,
    index: usize,
    require: bool,
    report: &mut SourceReport,
) -> Result<Vec<Record>, String> {
    let (mut records, mut used) = (Vec::new(), HashSet::new());
    let mut set_aside = Vec::new();
    for receipt in files(&grid.root.join("grid/verified"), ".json")? {
        match admit(grid, &receipt, require, &mut report.spot_check) {
            Ok((path, found)) => {
                used.insert(path);
                records.extend(found);
            }
            Err(reason) => {
                let id = receipt.file_stem().unwrap_or_default().to_string_lossy();
                set_aside.push(format!("{id}."));
                report.quarantined.push(Quarantined {
                    root: index,
                    shard_id: id.into_owned(),
                    // Reasons go into the manifest: no local paths.
                    reason: reason.replace(&*grid.root.to_string_lossy(), "."),
                });
            }
        }
    }
    for path in files(&grid.root.join("grid/submissions"), ".jsonl")? {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let skipped = set_aside.iter().any(|id| name.starts_with(id.as_str()));
        report.unverified_submissions += usize::from(!skipped && !used.contains(&path));
    }
    Ok(records)
}
