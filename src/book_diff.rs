//! `book-diff`: what changed between two Polyglot books.
//!
//! Positions are matched by Zobrist key and moves by move code. For a position
//! in both books, `p = w / sum(w)` and the total-variation distance is
//! `TV = 1/2 * sum |p_old - p_new|` over the union of moves (0 = identical,
//! 1 = disjoint). The top move is the largest weight; ties go to the lower code.

use std::collections::{BTreeMap, BTreeSet};

use crate::polyglot::Entry;

/// Move weights per position: key, then move code.
pub type Table = BTreeMap<u64, BTreeMap<u16, u32>>;

/// The move weights of a book, summed per position and move.
pub fn table(entries: &[Entry]) -> Table {
    let mut t: Table = BTreeMap::new();
    for e in entries {
        *t.entry(e.key).or_default().entry(e.mv).or_insert(0) += e.weight as u32;
    }
    t
}

/// The top move of one position; ties go to the lower move code.
pub fn top_move(moves: &BTreeMap<u16, u32>) -> Option<u16> {
    moves
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        .map(|(mv, _)| *mv)
}

/// Total-variation distance between two move distributions (0..=1).
pub fn total_variation(old: &BTreeMap<u16, u32>, new: &BTreeMap<u16, u32>) -> f64 {
    let (so, sn) = (sum(old) as f64, sum(new) as f64);
    if so == 0.0 || sn == 0.0 {
        return 0.0;
    }
    let moves: BTreeSet<u16> = old.keys().chain(new.keys()).copied().collect();
    let gap: f64 = moves
        .iter()
        .map(|mv| {
            let a = old.get(mv).copied().unwrap_or(0) as f64 / so;
            let b = new.get(mv).copied().unwrap_or(0) as f64 / sn;
            (a - b).abs()
        })
        .sum();
    gap / 2.0
}

fn sum(moves: &BTreeMap<u16, u32>) -> u64 {
    moves.values().map(|&w| w as u64).sum()
}

/// What changed from the old book to the new one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BookDiff {
    pub old_positions: usize,
    pub new_positions: usize,
    pub old_entries: usize,
    pub new_entries: usize,
    pub added_positions: usize,
    pub removed_positions: usize,
    pub common_positions: usize,
    /// Moves that only the new book has, over the common positions.
    pub added_moves: usize,
    /// Moves that only the old book has, over the common positions.
    pub removed_moves: usize,
    pub top_move_changed: usize,
    pub mean_tv: f64,
    pub max_tv: f64,
}

/// Compare two books entry by entry.
pub fn diff(old: &[Entry], new: &[Entry]) -> BookDiff {
    let (a, b) = (table(old), table(new));
    let mut d = BookDiff {
        old_positions: a.len(),
        new_positions: b.len(),
        old_entries: old.len(),
        new_entries: new.len(),
        removed_positions: a.keys().filter(|k| !b.contains_key(k)).count(),
        added_positions: b.keys().filter(|k| !a.contains_key(k)).count(),
        ..BookDiff::default()
    };
    let mut tv_sum = 0.0;
    for (key, new_moves) in &b {
        let Some(old_moves) = a.get(key) else { continue };
        d.common_positions += 1;
        d.added_moves += new_moves.keys().filter(|m| !old_moves.contains_key(m)).count();
        d.removed_moves += old_moves.keys().filter(|m| !new_moves.contains_key(m)).count();
        d.top_move_changed += usize::from(top_move(old_moves) != top_move(new_moves));
        let tv = total_variation(old_moves, new_moves);
        tv_sum += tv;
        d.max_tv = d.max_tv.max(tv);
    }
    if d.common_positions > 0 {
        d.mean_tv = tv_sum / d.common_positions as f64;
    }
    d
}

/// One-line summary used by the CLI.
pub fn summary_line(d: &BookDiff) -> String {
    format!(
        "diff: old_positions={} new_positions={} common={} added_positions={} removed_positions={} \
         added_moves={} removed_moves={} top_move_changed={} mean_tv={:.4} max_tv={:.4}",
        d.old_positions,
        d.new_positions,
        d.common_positions,
        d.added_positions,
        d.removed_positions,
        d.added_moves,
        d.removed_moves,
        d.top_move_changed,
        d.mean_tv,
        d.max_tv
    )
}

/// JSON document (one object) of the comparison.
pub fn diff_json(d: &BookDiff) -> String {
    format!(
        "{{\n  \"schema\": \"polywdl.bookdiff.v1\",\n  \"old_positions\": {},\n  \"new_positions\": {},\n  \
         \"old_entries\": {},\n  \"new_entries\": {},\n  \"common_positions\": {},\n  \
         \"added_positions\": {},\n  \"removed_positions\": {},\n  \"added_moves\": {},\n  \
         \"removed_moves\": {},\n  \"top_move_changed\": {},\n  \"mean_tv\": {:.6},\n  \"max_tv\": {:.6}\n}}\n",
        d.old_positions,
        d.new_positions,
        d.old_entries,
        d.new_entries,
        d.common_positions,
        d.added_positions,
        d.removed_positions,
        d.added_moves,
        d.removed_moves,
        d.top_move_changed,
        d.mean_tv,
        d.max_tv
    )
}
