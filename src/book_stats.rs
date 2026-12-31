//! Book diagnostics: branching distribution, Shannon entropy and depth.
//!
//! For a position with weights `w_i`, `p_i = w_i / sum(w)` and the Shannon
//! entropy is `H = -sum p_i log2 p_i` bits: `H = 0` for a single-move
//! position and `H = log2 k` for `k` equally weighted moves.

use std::collections::{BTreeMap, HashMap};

use crate::closure::depth_map;
use crate::polyglot::Entry;

/// Shannon entropy (bits) of one position's weights.
pub fn entropy_bits(weights: &[u16]) -> f64 {
    let total: f64 = weights.iter().map(|&w| w as f64).sum();
    if total <= 0.0 {
        return 0.0;
    }
    weights
        .iter()
        .filter(|&&w| w > 0)
        .map(|&w| {
            let p = w as f64 / total;
            -p * p.log2()
        })
        .sum()
}

/// Diagnostics over a whole book (reachability uses the Polyglot move walk).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BookStats {
    pub positions: usize,
    pub entries: usize,
    pub max_branch: usize,
    pub single_move_positions: usize,
    pub single_move_pct: f64,
    pub branching_mean: f64,
    pub branching_mean_ge2: f64,
    pub branching_histogram: Vec<(usize, usize)>,
    pub entropy_mean_all: f64,
    pub entropy_mean_branching: f64,
    pub entropy_max: f64,
    pub reachable_positions: usize,
    pub reachable_with_entries: usize,
    pub unreachable_positions: usize,
    pub transposition_edges: usize,
    pub illegal_moves: usize,
    pub max_depth: u32,
    pub depth_histogram: Vec<(u32, usize)>,
}
