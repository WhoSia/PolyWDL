//! JSONL rows written by `seed-openings` and `plan-stockfish`.

use crate::eval::EvalBlock;
use crate::openings::Seed;
use crate::plan::{required_lines, Effort, Found};

/// Escape a string for a JSON document.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn seed_fields(seed: &Seed, priority: usize) -> String {
    format!(
        "\"priority\":{priority},\"key\":\"{:016x}\",\"fen\":\"{}\",\"ply\":{},\
         \"lines\":{},\"eco\":\"{}\",\"name\":\"{}\"",
        seed.key,
        seed.fen,
        seed.ply,
        seed.lines,
        escape(&seed.eco),
        escape(&seed.name),
    )
}

/// One `seed-openings` queue row.
pub fn queue_row(seed: &Seed, priority: usize) -> String {
    format!("{{{}}}", seed_fields(seed, priority))
}

fn effort_json(effort: Option<Effort>) -> String {
    match effort {
        Some(e) => format!(
            "{{\"depth\":{},\"knodes\":{},\"pv_lines\":{}}}",
            e.depth, e.knodes, e.pv_lines
        ),
        None => "null".to_string(),
    }
}

/// One `stockfish_todo.jsonl` row: what to run and what the DB already had.
pub fn todo_row(
    seed: &Seed,
    priority: usize,
    found: Option<&Found>,
    multipv: usize,
    min_depth: i32,
) -> String {
    let reason = match found {
        None => "missing",
        Some(_) => "insufficient",
    };
    format!(
        "{{{},\"multipv\":{},\"min_depth\":{min_depth},\"reason\":\"{reason}\",\
         \"have\":{{\"deepest\":{},\"widest\":{}}}}}",
        seed_fields(seed, priority),
        required_lines(seed, multipv),
        effort_json(found.and_then(|f| f.deepest)),
        effort_json(found.and_then(|f| f.widest)),
    )
}

/// A reusable block as a one-block Lichess-schema record for `build-book`.
pub fn reuse_row(fen: &str, block: &EvalBlock) -> String {
    let pvs: Vec<String> = block
        .pvs
        .iter()
        .filter_map(|pv| {
            let score = match (pv.cp, pv.mate) {
                (Some(cp), _) => format!("\"cp\":{cp}"),
                (None, Some(mate)) => format!("\"mate\":{mate}"),
                (None, None) => return None,
            };
            Some(format!("{{{score},\"line\":\"{}\"}}", escape(&pv.line)))
        })
        .collect();
    format!(
        "{{\"fen\":\"{}\",\"evals\":[{{\"pvs\":[{}],\"knodes\":{},\"depth\":{}}}]}}",
        escape(fen),
        pvs.join(","),
        block.knodes,
        block.depth
    )
}
