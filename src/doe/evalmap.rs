//! Streaming eval JSONL into a key → weighted-candidate map for `plan-doe`.
//!
//! The record rules match `build-book` pass 1: the highest-depth block wins
//! (`select_block`), the first `multipv` PVs become side-to-move candidates,
//! illegal or duplicate first moves are skipped, and the first record for a
//! Polyglot key wins. Weights are assigned later, at expansion time.

use std::collections::HashMap;
use std::io::BufRead;

use crate::eval::{parse_eval_line, pv_score_side_to_move, select_block};
use crate::fen::{Color, Fen};
use crate::movegen::Position;
use crate::weighting::Candidate;
use crate::zobrist::hash_fen;

/// One accepted eval record: the position FEN and its candidate moves.
#[derive(Clone, Debug, PartialEq)]
pub struct EvalRecord {
    pub fen: String,
    pub material: u32,
    pub candidates: Vec<Candidate>,
}

/// Accepted records by Polyglot key plus the ingest counters.
#[derive(Clone, Debug, Default)]
pub struct EvalMap {
    pub records: HashMap<u64, EvalRecord>,
    pub lines: usize,
    pub skipped: usize,
    pub duplicates: usize,
}

impl EvalMap {
    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn get(&self, key: u64) -> Option<&EvalRecord> {
        self.records.get(&key)
    }
}

/// One JSONL line into `map`; returns false when the line was skipped.
fn ingest(line: &str, multipv: usize, map: &mut EvalMap) -> bool {
    let Ok(pe) = parse_eval_line(line) else {
        return false;
    };
    let Some(block) = select_block(&pe.evals) else {
        return false;
    };
    let Ok(fen) = Fen::parse(&pe.fen) else {
        return false;
    };
    let key = hash_fen(&fen);
    if map.records.contains_key(&key) {
        map.duplicates += 1;
        return true;
    }
    let position = Position::from_fen(&fen);
    let white_to_move = fen.turn == Color::White;
    let mut candidates: Vec<Candidate> = Vec::new();
    for pv in block.pvs.iter().take(multipv) {
        let Some(first) = pv.line.split_whitespace().next() else {
            continue;
        };
        let Some(cp) = pv_score_side_to_move(pv, white_to_move) else {
