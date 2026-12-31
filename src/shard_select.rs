//! Source priority and the conversion to Lichess-schema lines.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::shard_record::Record;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceMode {
    PinnedOnly,
    PinnedPlusLichessPrior,
}

impl SourceMode {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "pinned-only" => Ok(Self::PinnedOnly),
            "pinned-plus-lichess-prior" => Ok(Self::PinnedPlusLichessPrior),
            other => Err(format!("unknown source mode '{other}'")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::PinnedOnly => "pinned-only",
            Self::PinnedPlusLichessPrior => "pinned-plus-lichess-prior",
        }
    }
}

/// Order among records of one key: pinned, then depth, then nodes, then the
/// lexicographically smallest line. Independent of input order.
fn rank(r: &Record) -> (bool, i64, i64, Reverse<&str>) {
    (r.pinned, r.depth, r.nodes.unwrap_or(0), Reverse(&r.raw))
}

/// The one record used per key.
pub fn select(records: &[Record]) -> BTreeMap<u64, &Record> {
    let mut best: BTreeMap<u64, &Record> = BTreeMap::new();
    for record in records {
        let slot = best.entry(record.key).or_insert(record);
        if rank(record) > rank(slot) {
            *slot = record;
        }
    }
    best
}

/// A `lichess_cloud` record may be a fallback only if deep and wide enough.
pub fn usable_prior(r: &Record, min_depth: i64, min_mpv: i64) -> bool {
    let need = (min_mpv.max(0) as usize).min(r.legal);
    !r.pinned && r.depth >= min_depth && r.multipv >= need as i64 && r.pvs.len() >= need
}

/// The line `build-book` consumes. Unknown nodes become 0 knodes there.
pub fn lichess_line(r: &Record) -> String {
    let pvs: Vec<String> = r
        .pvs
        .iter()
        .map(|(mv, kind, value)| format!("{{\"line\":\"{mv}\",\"{kind}\":{value}}}"))
        .collect();
    format!(
        "{{\"fen\":\"{}\",\"evals\":[{{\"pvs\":[{}],\"knodes\":{},\"depth\":{}}}]}}\n",
        r.fen,
        pvs.join(","),
        r.nodes.unwrap_or(0) / 1000,
        r.depth
    )
}
