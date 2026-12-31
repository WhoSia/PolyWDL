//! Which opening seeds survive into a built book, and why the others do not.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::movegen::Position;
use crate::openings::SeedSet;
use crate::polyglot::Entry;

/// Where a seed position ends up relative to the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// The book has moves for it.
    InBook,
    /// Reachable through book moves at `max_ply` or later, so not expanded.
    MaxPly,
    /// No record in the eval stream (here or where the line breaks).
    MissingEval,
    /// A record exists but the build filtered it out or found no usable move.
    RejectedEval,
    /// The line's move was in the record's PVs but dropped by the Δ cutoff.
    Cutoff,
    /// The line's move is not among the record's PV first moves.
    NotInPv,
}

impl Fate {
    pub const ALL: [Fate; 6] = [
        Fate::InBook,
        Fate::MaxPly,
        Fate::MissingEval,
        Fate::RejectedEval,
        Fate::Cutoff,
        Fate::NotInPv,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Fate::InBook => "in_book",
            Fate::MaxPly => "max_ply",
            Fate::MissingEval => "missing_eval",
            Fate::RejectedEval => "rejected_eval",
            Fate::Cutoff => "cutoff",
            Fate::NotInPv => "not_in_pv",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub fate: Fate,
    /// A book path from the start position reaches this seed. `false` with a
    /// lost seed means it is an orphan.
    pub reachable: bool,
    /// Book ply of the position where the seed (or its line) stops.
    pub stop_ply: u32,
}

/// What the eval stream says about one position.
#[derive(Clone, Debug, Default)]
pub struct Evidence {
    /// The build accepted a record for this key.
    pub accepted: bool,
    /// PV first moves (Polyglot) of the record; empty if rejected.
    pub pv_moves: HashSet<u16>,
}

/// Book plies of every position reachable through `entries`.
fn book_depths(entries: &[Entry], max_ply: u32) -> HashMap<u64, u32> {
    let mut moves: HashMap<u64, Vec<u16>> = HashMap::new();
    for e in entries {
        moves.entry(e.key).or_default().push(e.mv);
    }
    let start = Position::start();
    let mut depths = HashMap::from([(start.zobrist(), 0)]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((pos, depth)) = queue.pop_front() {
        if depth >= max_ply {
            continue;
        }
        for &mv in moves.get(&pos.zobrist()).into_iter().flatten() {
            if let Ok(child) = pos.apply_polyglot(mv) {
                depths.entry(child.zobrist()).or_insert_with(|| {
                    queue.push_back((child, depth + 1));
                    depth + 1
                });
            }
        }
    }
    depths
}

/// Classify every seed. A lost, unreachable seed takes the cause at the
/// deepest book position from which one of its opening lines leaves the book.
pub fn classify(
    seeds: &SeedSet,
    entries: &[Entry],
    evidence: &HashMap<u64, Evidence>,
    max_ply: u32,
) -> HashMap<u64, Outcome> {
    let depths = book_depths(entries, max_ply);
    let in_book: HashSet<u64> = entries.iter().map(|e| e.key).collect();
    let stopped = |key: u64| match evidence.get(&key) {
        Some(e) if e.accepted => Fate::MaxPly,
        Some(_) => Fate::RejectedEval,
        None => Fate::MissingEval,
    };
    let mut out = HashMap::new();
    let mut children: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut breaks = Vec::new();
    for (parent, mv, child) in seeds.edges() {
        children.entry(parent).or_default().push(child);
        let Some(&stop_ply) = depths.get(&parent) else {
            continue;
        };
        if depths.contains_key(&child) {
            continue;
        }
        let fate = if !in_book.contains(&parent) {
            stopped(parent)
        } else if evidence
            .get(&parent)
            .is_some_and(|e| e.pv_moves.contains(&mv))
        {
            Fate::Cutoff
        } else {
            Fate::NotInPv
        };
        breaks.push((stop_ply, child, fate));
    }
    for seed in seeds.queue() {
        if let Some(&stop_ply) = depths.get(&seed.key) {
            let fate = if in_book.contains(&seed.key) {
                Fate::InBook
            } else {
                stopped(seed.key)
            };
            let reachable = true;
            out.insert(
                seed.key,
                Outcome {
                    fate,
                    reachable,
                    stop_ply,
                },
            );
        }
    }
    // Deepest break first; ties are settled by key and cause order.
    breaks.sort_by_key(|&(ply, key, fate)| (std::cmp::Reverse(ply), key, fate as u8));
    for (stop_ply, first, fate) in breaks {
        let mut todo = vec![first];
        while let Some(key) = todo.pop() {
            if depths.contains_key(&key) || out.contains_key(&key) {
                continue;
            }
            let reachable = false;
            out.insert(
                key,
                Outcome {
                    fate,
                    reachable,
                    stop_ply,
                },
            );
            todo.extend(children.get(&key).into_iter().flatten());
        }
    }
    out
}
