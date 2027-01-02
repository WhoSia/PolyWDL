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
    /// Depth of the selected eval block (0 when the record has no depth).
    pub depth: i32,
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
            continue;
        };
        let Some(legal) = position.legal_move_from_uci(first) else {
            continue;
        };
        let mv = position.encode_polyglot(legal);
        if candidates.iter().any(|c| c.mv == mv) {
            continue;
        }
        candidates.push(Candidate::new(mv, cp));
    }
    if candidates.is_empty() {
        return false;
    }
    let record = EvalRecord {
        fen: pe.fen,
        material: fen.material(),
        depth: block.depth,
        candidates,
    };
    map.records.insert(key, record);
    true
}

/// Read a whole eval JSONL stream (blank lines ignored).
pub fn load<R: BufRead>(reader: R, multipv: usize) -> Result<EvalMap, String> {
    let mut map = EvalMap::default();
    for line in reader.split(b'\n') {
        let line = line.map_err(|e| format!("read error: {e}"))?;
        let text = std::str::from_utf8(&line).map_err(|_| "invalid UTF-8 line".to_string())?;
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        map.lines += 1;
        if !ingest(text, multipv, &mut map) {
            map.skipped += 1;
        }
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zobrist::START_POSITION_KEY;

    const ROOT: &str = r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","evals":[{"pvs":[{"line":"e2e4 e7e5","cp":19},{"line":"d2d4","cp":15},{"line":"e2e5","cp":99},{"line":"e2e4","cp":-3}],"knodes":10,"depth":14},{"pvs":[{"line":"g1f3","cp":50}],"knodes":10,"depth":9}]}"#;

    #[test]
    fn loads_records_keeps_the_deepest_block_and_drops_illegal_or_duplicate_moves() {
        let input = format!("{ROOT}\n\nnot json\n{ROOT}\n");
        let map = load(input.as_bytes(), 5).unwrap();
        assert_eq!(map.lines, 3);
        assert_eq!(map.records.len(), 1);
        assert_eq!(map.duplicates, 1);
        assert_eq!(map.skipped, 1);
        let rec = map.get(START_POSITION_KEY).expect("root record");
        assert_eq!(rec.material, 78);
        let moves: Vec<(u16, i32)> = rec.candidates.iter().map(|c| (c.mv, c.cp)).collect();
        assert_eq!(moves.len(), 2); // e2e4 (19) once, d2d4 (15); e2e5 illegal, g1f3 from the shallow block ignored
        assert_eq!(moves[0].1, 19);
        assert_eq!(moves[1].1, 15);
    }

    #[test]
    fn multipv_caps_the_candidate_lines() {
        let map = load(ROOT.as_bytes(), 1).unwrap();
        assert_eq!(map.get(START_POSITION_KEY).unwrap().candidates.len(), 1);
    }
}
