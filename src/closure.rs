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
