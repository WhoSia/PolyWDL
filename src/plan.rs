//! Join opening seeds with a Lichess eval JSONL stream: reuse records that are
//! already good enough, list the rest for a Stockfish run.

use std::collections::{HashMap, HashSet};
use std::io::BufRead;

use crate::eval::{parse_eval_line, pv_score_side_to_move, EvalBlock};
use crate::fen::{Color, Fen};
use crate::movegen::Position;
use crate::openings::Seed;
use crate::zobrist::hash_fen;

/// Depth, nodes and usable PV lines of one eval block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Effort {
    pub depth: i32,
    pub knodes: i64,
    /// Distinct legal first moves that carry a score.
    pub pv_lines: usize,
}

/// What the stream holds for one seed position.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// Best block meeting both thresholds, with the FEN of its record.
    pub reuse: Option<(String, EvalBlock, Effort)>,
    /// Deepest and widest block seen, qualifying or not.
    pub deepest: Option<Effort>,
    pub widest: Option<Effort>,
}

/// PV lines a position needs: `multipv`, or every legal move if fewer.
pub fn required_lines(seed: &Seed, multipv: usize) -> usize {
    multipv.min(seed.legal_moves)
}

fn effort(fen: &Fen, block: &EvalBlock, multipv: usize) -> Effort {
    let position = Position::from_fen(fen);
    let white = fen.turn == Color::White;
    let moves: HashSet<_> = block
        .pvs
        .iter()
        .take(multipv)
        .filter(|pv| pv_score_side_to_move(pv, white).is_some())
        .filter_map(|pv| position.legal_move_from_uci(pv.line.split_whitespace().next()?))
        .collect();
    Effort {
        depth: block.depth,
        knodes: block.knodes,
        pv_lines: moves.len(),
    }
}

/// The `fen` value, read without parsing the whole record.
fn quick_fen(line: &str) -> Option<&str> {
    let rest = line.split_once("\"fen\"")?.1;
    let rest = rest
        .trim_start()
        .strip_prefix(':')?
        .trim_start()
        .strip_prefix('"')?;
    rest.split_once('"').map(|(fen, _)| fen)
}

/// Stream the eval JSONL once, keeping only records for `targets`. Returns the
/// findings and the number of unreadable lines.
pub fn scan<R: BufRead>(
    reader: R,
    targets: &[&Seed],
    multipv: usize,
    min_depth: i32,
) -> Result<(HashMap<u64, Found>, usize), String> {
    let wanted: HashMap<u64, &Seed> = targets.iter().map(|s| (s.key, *s)).collect();
    let mut found: HashMap<u64, Found> = HashMap::new();
    let mut bad = 0;
    for line in reader.split(b'\n') {
        let line = line.map_err(|e| format!("read error: {e}"))?;
        let text = std::str::from_utf8(&line).map(str::trim);
        if text == Ok("") {
            continue;
        }
        let Some((text, Ok(fen))) = text.ok().and_then(|t| Some((t, Fen::parse(quick_fen(t)?))))
        else {
            bad += 1;
            continue;
        };
        let key = hash_fen(&fen);
        let Some(seed) = wanted.get(&key) else {
            continue;
        };
        let Ok(record) = parse_eval_line(text) else {
            bad += 1;
            continue;
        };
        let slot = found.entry(key).or_default();
        for block in record.evals {
            let e = effort(&fen, &block, multipv);
            if slot.deepest.is_none_or(|d| e.depth > d.depth) {
                slot.deepest = Some(e);
            }
            if slot.widest.is_none_or(|w| e.pv_lines > w.pv_lines) {
                slot.widest = Some(e);
            }
            let good = e.depth >= min_depth && e.pv_lines >= required_lines(seed, multipv);
            let rank = |x: &Effort| (x.depth, x.pv_lines, x.knodes);
            if good && slot.reuse.as_ref().is_none_or(|r| rank(&e) > rank(&r.2)) {
                slot.reuse = Some((record.fen.clone(), block, e));
            }
        }
    }
    Ok((found, bad))
}
