//! Optional `<book>.bin.polywdl.json` sidecar (schema v1).
//!
//! The `.bin` stays plain Polyglot; this file records which book it describes,
//! how it was built and how much search stands behind it.

use crate::build::{json_f64, BuildReport};

/// Schema identifier of the sidecar.
pub const SIDECAR_SCHEMA: &str = "polywdl.sidecar.v1";

/// Depth below which a position counts as shallow (the reuse threshold).
pub const SHALLOW_DEPTH: i32 = 14;

/// Search effort behind the positions that have entries in the book.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchHonesty {
    /// Fewest usable PV lines behind any book position.
    pub min_pv_lines: usize,
    /// Positions with fewer lines than `min(multipv, legal moves)`.
    pub shallow_pv_count: usize,
    pub depth_min: i32,
    /// Lower median.
    pub depth_median: i32,
    pub depth_max: i32,
    pub below_shallow_depth: usize,
}

/// Per-position effort kept from pass 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchInfo {
    pub depth: i32,
    pub pv_lines: usize,
    pub short_of_lines: bool,
}

impl SearchHonesty {
    /// `None` for an empty book: there is nothing to summarize.
    pub fn summarize(positions: impl Iterator<Item = SearchInfo>) -> Option<Self> {
        let all: Vec<SearchInfo> = positions.collect();
        let mut depths: Vec<i32> = all.iter().map(|p| p.depth).collect();
        depths.sort_unstable();
        Some(Self {
            min_pv_lines: all.iter().map(|p| p.pv_lines).min()?,
            shallow_pv_count: all.iter().filter(|p| p.short_of_lines).count(),
            depth_min: depths[0],
            depth_median: depths[(depths.len() - 1) / 2],
            depth_max: depths[depths.len() - 1],
            below_shallow_depth: depths.iter().filter(|&&d| d < SHALLOW_DEPTH).count(),
        })
    }

    fn json(&self) -> String {
        format!(
            "{{\"min_pv_lines\":{},\"shallow_pv_count\":{},\"depth\":{{\"min\":{},\
             \"median\":{},\"max\":{},\"below_{SHALLOW_DEPTH}\":{}}}}}",
            self.min_pv_lines,
            self.shallow_pv_count,
            self.depth_min,
            self.depth_median,
            self.depth_max,
            self.below_shallow_depth
        )
    }
}

/// Deterministic sidecar JSON. A move is kept only if it passes both cutoffs.
pub fn sidecar_json(report: &BuildReport) -> String {
    let c = &report.params;
    let w = &c.weight;
    let honesty = report
        .search_honesty
        .as_ref()
        .map_or_else(|| "null".to_string(), SearchHonesty::json);
    format!(
        "{{\n  \"schema\": \"{SIDECAR_SCHEMA}\",\n  \"book_sha256\": \"{}\",\n  \
         \"params\": {{\"tau\":{},\"cutoff_delta_u\":{},\"cutoff_delta_cp\":{},\
         \"cutoff_rule\":\"and\",\"beta\":{},\"max_ply\":{},\"multipv\":{}}},\n  \
         \"search_honesty\": {honesty}\n}}\n",
        report.book_sha256,
        json_f64(w.tau),
        json_f64(w.cutoff_delta_u),
        w.cutoff_delta_cp,
        json_f64(w.beta),
        c.max_ply,
        c.multipv,
    )
}

/// `book.bin` -> `book.bin.polywdl.json`.
pub fn sidecar_path(book: &str) -> String {
    format!("{book}.polywdl.json")
}
