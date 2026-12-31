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

/// Compute the diagnostics of a book.
pub fn book_stats(entries: &[Entry], max_ply: Option<u32>) -> BookStats {
    let mut weights: BTreeMap<u64, Vec<u16>> = BTreeMap::new();
    for e in entries {
        weights.entry(e.key).or_default().push(e.weight);
    }
    let mut branch_hist: BTreeMap<usize, usize> = BTreeMap::new();
    let mut single = 0usize;
    let mut max_branch = 0usize;
    let mut ent_sum = 0.0f64;
    let mut ent_branch_sum = 0.0f64;
    let mut ent_branch_count = 0usize;
    let mut ent_max = 0.0f64;
    let mut branch_sum_ge2 = 0usize;
    for ws in weights.values() {
        let k = ws.len();
        *branch_hist.entry(k).or_insert(0) += 1;
        max_branch = max_branch.max(k);
        if k == 1 {
            single += 1;
        }
        let h = entropy_bits(ws);
        ent_sum += h;
        ent_max = ent_max.max(h);
        if k >= 2 {
            ent_branch_sum += h;
            ent_branch_count += 1;
            branch_sum_ge2 += k;
        }
    }
    let positions = weights.len();
    let walk = depth_map(entries, max_ply);
    let reachable_with_entries = walk
        .depths
        .keys()
        .filter(|k| weights.contains_key(k))
        .count();
    let mut depth_hist: HashMap<u32, usize> = HashMap::new();
    for &d in walk.depths.values() {
        *depth_hist.entry(d).or_insert(0) += 1;
    }
    let mut depth_histogram: Vec<(u32, usize)> = depth_hist.into_iter().collect();
    depth_histogram.sort_unstable();
    BookStats {
        positions,
        entries: entries.len(),
        max_branch,
        single_move_positions: single,
        single_move_pct: if positions == 0 {
            0.0
        } else {
            100.0 * single as f64 / positions as f64
        },
        branching_mean: if positions == 0 {
            0.0
        } else {
            entries.len() as f64 / positions as f64
        },
        branching_mean_ge2: if ent_branch_count == 0 {
            0.0
        } else {
            branch_sum_ge2 as f64 / ent_branch_count as f64
        },
        branching_histogram: branch_hist.into_iter().collect(),
        entropy_mean_all: if positions == 0 {
            0.0
        } else {
            ent_sum / positions as f64
        },
        entropy_mean_branching: if ent_branch_count == 0 {
            0.0
        } else {
            ent_branch_sum / ent_branch_count as f64
        },
        entropy_max: ent_max,
        reachable_positions: walk.depths.len(),
        reachable_with_entries,
        unreachable_positions: positions.saturating_sub(reachable_with_entries),
        transposition_edges: walk.transposition_edges,
        illegal_moves: walk.illegal_moves,
        max_depth: walk.max_depth,
        depth_histogram,
    }
}

fn hist_json<K: std::fmt::Display>(hist: &[(K, usize)]) -> String {
    let mut s = String::from("{");
    for (i, (k, v)) in hist.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("\"{k}\":{v}"));
    }
    s.push('}');
    s
}

/// JSON document (one object) of the diagnostics.
pub fn stats_json(s: &BookStats) -> String {
    format!(
        "{{\n  \"schema\": \"polywdl.bookstats.v1\",\n  \"positions\": {},\n  \"entries\": {},\n  \
         \"max_branch\": {},\n  \"single_move_positions\": {},\n  \"single_move_pct\": {:.2},\n  \
         \"branching_mean\": {:.4},\n  \"branching_mean_ge2\": {:.4},\n  \
         \"branching_histogram\": {},\n  \"entropy_mean_all\": {:.4},\n  \
         \"entropy_mean_branching\": {:.4},\n  \"entropy_max\": {:.4},\n  \
         \"reachable_positions\": {},\n  \"reachable_with_entries\": {},\n  \
         \"unreachable_positions\": {},\n  \"transposition_edges\": {},\n  \
         \"illegal_moves\": {},\n  \"max_depth\": {},\n  \"depth_histogram\": {}\n}}\n",
        s.positions,
        s.entries,
        s.max_branch,
        s.single_move_positions,
        s.single_move_pct,
        s.branching_mean,
        s.branching_mean_ge2,
        hist_json(&s.branching_histogram),
        s.entropy_mean_all,
        s.entropy_mean_branching,
        s.entropy_max,
        s.reachable_positions,
        s.reachable_with_entries,
        s.unreachable_positions,
        s.transposition_edges,
        s.illegal_moves,
        s.max_depth,
        hist_json(&s.depth_histogram),
    )
}

/// One-line summary printed by `build-book` and `book-stats`.
pub fn summary_line(s: &BookStats) -> String {
    format!(
        "stats: positions={} entries={} reachable_with_entries={} unreachable={} max_depth={} \
         branching_mean={:.3} single_move={:.2}% entropy_mean={:.4} bits entropy_branching={:.4} bits",
        s.positions,
        s.entries,
        s.reachable_with_entries,
        s.unreachable_positions,
        s.max_depth,
        s.branching_mean,
        s.single_move_pct,
        s.entropy_mean_all,
        s.entropy_mean_branching
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::read_book_bytes;
    use crate::build::{build_book_from_jsonl, BuildConfig};
    use crate::polyglot::encode_move;
    use crate::zobrist::START_POSITION_KEY;

    const FIXTURE: &str = include_str!("../fixtures/lichess_v02_sample.jsonl");

    fn fixture_book() -> Vec<Entry> {
        let mut out = Vec::new();
        build_book_from_jsonl(FIXTURE.as_bytes(), &mut out, &BuildConfig::default()).unwrap();
        read_book_bytes(&out).unwrap()
    }

    #[test]
    fn entropy_bits_of_single_equal_and_skewed_weights() {
        assert_eq!(entropy_bits(&[65000]), 0.0);
        assert!((entropy_bits(&[32500, 32500]) - 1.0).abs() < 1e-12);
        assert!((entropy_bits(&[32500, 16250, 8125, 8125]) - 1.75).abs() < 1e-12);
        assert!((entropy_bits(&[40000, 25000]) - 0.9612).abs() < 1e-3);
        assert_eq!(entropy_bits(&[0, 0]), 0.0);
    }

    #[test]
    fn fixture_book_diagnostics() {
        let s = book_stats(&fixture_book(), None);
        assert_eq!(s.positions, 44);
        assert_eq!(s.entries, 130);
        assert_eq!(s.reachable_with_entries, 44);
        assert_eq!(s.unreachable_positions, 0);
        assert_eq!(s.illegal_moves, 0);
        assert_eq!(s.transposition_edges, 2);
        assert_eq!(s.max_depth, 17);
        assert_eq!(s.max_branch, 5);
        assert_eq!(s.single_move_positions, 0);
        assert_eq!(s.single_move_pct, 0.0);
        assert!((s.branching_mean - 130.0 / 44.0).abs() < 1e-9);
        assert!((s.branching_mean_ge2 - s.branching_mean).abs() < 1e-9);
        assert!(s.entropy_mean_all > 1.0 && s.entropy_mean_all <= s.entropy_mean_branching);
        assert!(s.entropy_max >= 2.0 && s.entropy_max <= 5f64.log2() + 1e-9);
        let depth_total: usize = s.depth_histogram.iter().map(|&(_, n)| n).sum();
        assert_eq!(depth_total, s.reachable_positions);
    }

    #[test]
    fn single_move_book_has_zero_entropy() {
        let book = vec![Entry::new(
            START_POSITION_KEY,
            encode_move(12, 28, 0),
            65000,
        )];
        let s = book_stats(&book, None);
        assert_eq!(s.positions, 1);
        assert_eq!(s.single_move_pct, 100.0);
        assert_eq!(s.single_move_positions, 1);
        assert_eq!(s.entropy_mean_all, 0.0);
        assert_eq!(s.entropy_mean_branching, 0.0);
        assert_eq!(s.max_branch, 1);
        assert_eq!(s.depth_histogram, vec![(0, 1), (1, 1)]);
    }

    #[test]
    fn json_and_summary_carry_the_diagnostics() {
        let s = book_stats(&fixture_book(), None);
        let json = stats_json(&s);
        for needle in [
            "\"schema\": \"polywdl.bookstats.v1\"",
            "\"positions\": 44",
            "\"entries\": 130",
            "\"reachable_with_entries\": 44",
            "\"unreachable_positions\": 0",
            "\"max_depth\": 17",
            "\"branching_histogram\": {",
            "\"depth_histogram\": {\"0\":1,",
        ] {
            assert!(json.contains(needle), "missing {needle}\n{json}");
        }
        assert!(json.starts_with('{') && json.ends_with("}\n"));
        let line = summary_line(&s);
        assert!(line.starts_with("stats: positions=44 entries=130"));
        assert!(line.contains("unreachable=0 max_depth=17"));
        assert!(line.contains(" bits "));
    }
}
