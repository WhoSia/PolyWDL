//! Reachability closure and normalization of Polyglot books.
//!
//! `build-book` emits only keys reachable from the starting position.
//! [`close_book`] gives the same guarantee to any book (including external
//! ones such as GM databases): it walks the book's own moves from the
//! starting position, keeps only the keys a path reaches, drops illegal
//! moves, merges duplicate `(key, move)` rows by summing their weights,
//! rescales positions whose weight sum exceeds 65,535 down to the 65,000
//! headroom, and returns entries sorted (key asc, weight desc, move asc).
//! A book built by `build-book` is already closed: closing it returns the
//! same entries.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::movegen::Position;
use crate::polyglot::Entry;
use crate::weighting::{MAX_POSITION_WEIGHT_SUM, QUANT_SUM};

/// What a walk over the book graph from the starting position found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DepthReport {
    /// Shortest book ply of every key reachable from the starting position.
    pub depths: HashMap<u64, u32>,
    /// Moves whose child key was already reached (transpositions and cycles).
    pub transposition_edges: usize,
    /// Book moves that are not legal in their position.
    pub illegal_moves: usize,
    pub max_depth: u32,
}

/// Index the moves of every position key.
pub fn group_moves(entries: &[Entry]) -> HashMap<u64, Vec<u16>> {
    let mut moves: HashMap<u64, Vec<u16>> = HashMap::new();
    for e in entries {
        moves.entry(e.key).or_default().push(e.mv);
    }
    moves
}

/// Walk the book from the starting position over legal moves.
///
/// `max_ply` limits how deep positions are expanded (`None` = no limit).
/// Returns the shortest ply of every reached key and the walk counters.
pub fn depth_map(entries: &[Entry], max_ply: Option<u32>) -> DepthReport {
    let moves = group_moves(entries);
    let start = Position::start();
    let mut report = DepthReport::default();
    report.depths.insert(start.zobrist(), 0);
    let mut queue: VecDeque<(Position, u32)> = VecDeque::new();
    queue.push_back((start, 0));
    while let Some((pos, depth)) = queue.pop_front() {
        if max_ply.is_some_and(|m| depth >= m) {
            continue;
        }
        let key = pos.zobrist();
        let Some(list) = moves.get(&key) else {
            continue;
        };
        for &mv in list {
            match pos.apply_polyglot(mv) {
                Ok(child) => {
                    let child_key = child.zobrist();
                    if report.depths.contains_key(&child_key) {
                        report.transposition_edges += 1;
                        continue;
                    }
                    let d = depth + 1;
                    report.depths.insert(child_key, d);
                    report.max_depth = report.max_depth.max(d);
                    queue.push_back((child, d));
                }
                Err(_) => report.illegal_moves += 1,
            }
        }
    }
    report
}

/// Counters of one [`close_book`] run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClosureStats {
    pub input_entries: usize,
    pub input_positions: usize,
    pub output_entries: usize,
    pub output_positions: usize,
    pub dropped_unreachable_positions: usize,
    pub dropped_unreachable_entries: usize,
    pub dropped_beyond_max_ply_positions: usize,
    pub dropped_beyond_max_ply_entries: usize,
    pub dropped_illegal_entries: usize,
    pub dropped_illegal_positions: usize,
    pub merged_duplicate_entries: usize,
    pub rescaled_positions: usize,
    pub transposition_edges: usize,
    pub max_depth: u32,
}

/// Merge duplicate moves of one position by summing their weights, then
/// sort weight descending and move code ascending.
fn merge_moves(group: &[Entry]) -> (Vec<(u16, u32)>, usize) {
    let mut by_move: HashMap<u16, u32> = HashMap::new();
    for e in group {
        *by_move.entry(e.mv).or_insert(0) += e.weight as u32;
    }
    let merged = group.len().saturating_sub(by_move.len());
    let mut out: Vec<(u16, u32)> = by_move.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    (out, merged)
}

/// Rescale a position whose weight sum exceeds 65,535 to 65,000, keeping
/// every weight at least 1. `moves` is sorted weight descending and the
/// remainder goes to the first (best) move.
fn rescale_overflow(moves: &mut [(u16, u32)]) -> bool {
    let total: u32 = moves.iter().map(|&(_, w)| w).sum();
    if total <= MAX_POSITION_WEIGHT_SUM {
        return false;
    }
    let mut scaled: Vec<(u16, u32)> = moves
        .iter()
        .map(|&(mv, w)| {
            let s = ((w as u64 * QUANT_SUM as u64) / total as u64).max(1) as u32;
            (mv, s)
        })
        .collect();
    let mut sum: u32 = scaled.iter().map(|&(_, w)| w).sum();
    // The floor and the >= 1 clamp leave the difference on the best move.
    if sum < QUANT_SUM {
        scaled[0].1 += QUANT_SUM - sum;
        sum = QUANT_SUM;
    }
    while sum > QUANT_SUM {
        let mut idx: Option<usize> = None;
        for (i, &(mv, w)) in scaled.iter().enumerate() {
            if w <= 1 {
                continue;
            }
            let better = match idx {
                None => true,
                Some(j) => w > scaled[j].1 || (w == scaled[j].1 && mv < scaled[j].0),
            };
            if better {
                idx = Some(i);
            }
        }
        let Some(i) = idx else { break };
        scaled[i].1 -= 1;
        sum -= 1;
    }
    scaled.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    moves.copy_from_slice(&scaled);
    true
}

/// Close and normalize a book: keep only reachable, legal entries.
pub fn close_book(entries: &[Entry], max_ply: Option<u32>) -> (Vec<Entry>, ClosureStats) {
    let mut groups: HashMap<u64, Vec<Entry>> = HashMap::new();
    for e in entries {
        groups.entry(e.key).or_default().push(*e);
    }
    let mut stats = ClosureStats {
        input_entries: entries.len(),
        input_positions: groups.len(),
        ..ClosureStats::default()
    };
    let start = Position::start();
    let mut visited: HashSet<u64> = HashSet::from([start.zobrist()]);
    let mut queue: VecDeque<(Position, u32)> = VecDeque::from([(start, 0)]);
    let mut out: Vec<Entry> = Vec::new();
    let mut emitted: HashSet<u64> = HashSet::new();
    let mut boundary: HashSet<u64> = HashSet::new();
    while let Some((pos, depth)) = queue.pop_front() {
        let key = pos.zobrist();
        let Some(group) = groups.get(&key) else {
            continue;
        };
        if max_ply.is_some_and(|m| depth >= m) {
            boundary.insert(key);
            continue;
        }
        let (mut merged, duplicates) = merge_moves(group);
        stats.merged_duplicate_entries += duplicates;
        if rescale_overflow(&mut merged) {
            stats.rescaled_positions += 1;
        }
        let before = out.len();
        for &(mv, w) in &merged {
            match pos.apply_polyglot(mv) {
                Ok(child) => {
                    out.push(Entry::new(key, mv, w as u16));
                    let child_key = child.zobrist();
                    if visited.contains(&child_key) {
                        stats.transposition_edges += 1;
                    } else {
                        let d = depth + 1;
                        visited.insert(child_key);
                        stats.max_depth = stats.max_depth.max(d);
                        queue.push_back((child, d));
                    }
                }
                Err(_) => stats.dropped_illegal_entries += 1,
            }
        }
        if out.len() > before {
            emitted.insert(key);
        } else {
            stats.dropped_illegal_positions += 1;
        }
    }
    out.sort_by(|a, b| {
        a.key
            .cmp(&b.key)
            .then(b.weight.cmp(&a.weight))
            .then(a.mv.cmp(&b.mv))
    });
    stats.output_entries = out.len();
    stats.output_positions = emitted.len();
    for (key, group) in &groups {
        if emitted.contains(key) {
            continue;
        }
        if boundary.contains(key) {
            stats.dropped_beyond_max_ply_positions += 1;
            stats.dropped_beyond_max_ply_entries += group.len();
        } else if !visited.contains(key) {
            stats.dropped_unreachable_positions += 1;
            stats.dropped_unreachable_entries += group.len();
        }
    }
    (out, stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{read_book_bytes, validate_entries};
    use crate::build::{build_book_from_jsonl, BuildConfig};
    use crate::polyglot::encode_move;

    const FIXTURE: &str = include_str!("../fixtures/lichess_v02_sample.jsonl");

    fn fixture_book() -> Vec<Entry> {
        let mut out = Vec::new();
        build_book_from_jsonl(FIXTURE.as_bytes(), &mut out, &BuildConfig::default()).unwrap();
        read_book_bytes(&out).unwrap()
    }

    fn key_after(moves: &str) -> u64 {
        let mut pos = Position::start();
        for token in moves.split_whitespace() {
            pos = pos.apply_uci(token).unwrap();
        }
        pos.zobrist()
    }

    #[test]
    fn built_book_is_closed_and_unchanged_by_close_book() {
        let book = fixture_book();
        let (closed, stats) = close_book(&book, None);
        assert_eq!(closed, book);
        assert_eq!(stats.dropped_unreachable_entries, 0);
        assert_eq!(stats.dropped_illegal_entries, 0);
        assert_eq!(stats.merged_duplicate_entries, 0);
        assert_eq!(stats.rescaled_positions, 0);
        assert_eq!(stats.output_entries, book.len());
        assert_eq!(stats.output_positions, 44);
    }

    #[test]
    fn depth_map_matches_the_fixture_build() {
        let book = fixture_book();
        let report = depth_map(&book, None);
        assert_eq!(report.depths.len(), 129);
        assert_eq!(report.max_depth, 17);
        assert_eq!(report.illegal_moves, 0);
        assert_eq!(report.transposition_edges, 2);
    }

    #[test]
    fn orphan_keys_and_illegal_moves_are_dropped() {
        let start = Position::start().zobrist();
        let orphan = key_after("a2a3 h7h5");
        let entries = vec![
            Entry::new(start, encode_move(12, 28, 0), 100), // e2e4
            Entry::new(start, encode_move(12, 36, 0), 50),  // e2e5 illegal
            Entry::new(orphan, encode_move(0, 8, 0), 100),
        ];
        let (out, stats) = close_book(&entries, None);
        assert_eq!(stats.output_entries, 1);
        assert_eq!(stats.dropped_illegal_entries, 1);
        assert_eq!(stats.dropped_unreachable_positions, 1);
        assert_eq!(stats.dropped_unreachable_entries, 1);
        assert_eq!(out[0].key, start);
        assert!(validate_entries(&out).is_ok());
    }

    #[test]
    fn duplicate_moves_merge_and_overflow_is_rescaled() {
        let start = Position::start().zobrist();
        let mv_e4 = encode_move(12, 28, 0);
        let mv_d4 = encode_move(11, 27, 0);
        let entries = vec![
            Entry::new(start, mv_e4, 32767),
            Entry::new(start, mv_e4, 32767),
            Entry::new(start, mv_d4, 40000),
        ];
        let (out, stats) = close_book(&entries, None);
        assert_eq!(stats.merged_duplicate_entries, 1);
        assert_eq!(stats.rescaled_positions, 1);
        assert_eq!(out.len(), 2);
        let sum: u32 = out.iter().map(|e| e.weight as u32).sum();
        assert_eq!(sum, QUANT_SUM);
        assert_eq!(out[0].mv, mv_e4);
        assert!(out.iter().all(|e| e.weight >= 1));
        assert!(validate_entries(&out).is_ok());
    }

    #[test]
    fn max_ply_stops_expansion_and_drops_the_boundary() {
        let book = fixture_book();
        let full = depth_map(&book, None);
        let (closed, stats) = close_book(&book, Some(2));
        assert!(!closed.is_empty() && closed.len() < book.len());
        assert!(closed.iter().all(|e| full.depths[&e.key] < 2));
        assert!(stats.dropped_beyond_max_ply_positions > 0);
        assert_eq!(
            stats.output_positions
                + stats.dropped_unreachable_positions
                + stats.dropped_beyond_max_ply_positions
                + stats.dropped_illegal_positions,
            stats.input_positions
        );
    }
}
