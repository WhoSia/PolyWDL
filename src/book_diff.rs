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
