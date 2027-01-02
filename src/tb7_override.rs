//! Forced single-move tablebase entries for `build-book --tb7-override`.
//!
//! Input is the JSONL written by `scripts/build_endgame_tb7.py --out-jsonl`: one
//! object per position with `key` (16 hex digits), `fen` and `moves[0].uci`. Each
//! line is checked against its FEN (Zobrist key, legality, at most seven pieces)
//! and becomes one Polyglot entry with weight 65000. The override replaces every
//! entry of the same key, so the softmax cannot dilute a tablebase move.

use std::collections::BTreeMap;
use std::io::BufRead;

use crate::fen::Fen;
use crate::json::Json;
use crate::json_fields;
use crate::movegen::Position;
use crate::polyglot::Entry;

/// The weight a forced tablebase move receives.
pub const TB7_WEIGHT: u16 = 65000;
/// The largest piece count the override accepts (kings included).
pub const TB7_MAX_PIECES: usize = 7;

pub fn load_file(path: &str) -> Result<Vec<Entry>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    load_tb7_override(std::io::BufReader::new(file))
}

pub fn load_tb7_override<R: BufRead>(reader: R) -> Result<Vec<Entry>, String> {
    let mut by_key: BTreeMap<u64, Entry> = BTreeMap::new();
    for (number, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| format!("line {}: {e}", number + 1))?;
        if line.trim().is_empty() {
            continue;
        }
        let entry = parse_line(&line).map_err(|e| format!("line {}: {e}", number + 1))?;
        match by_key.get(&entry.key) {
            Some(prev) if prev.mv != entry.mv => {
                return Err(format!(
                    "line {}: key {:016x} has two different tablebase moves",
                    number + 1,
                    entry.key
                ));
            }
            _ => {
                by_key.insert(entry.key, entry);
            }
        }
    }
    Ok(by_key.into_values().collect())
}

/// Replace every entry whose key is forced by `overrides`; output stays key-sorted.
pub fn apply_tb7_override(entries: &[Entry], overrides: &[Entry]) -> Vec<Entry> {
    let forced: std::collections::HashSet<u64> = overrides.iter().map(|e| e.key).collect();
    let mut out: Vec<Entry> = entries
        .iter()
        .copied()
        .filter(|e| !forced.contains(&e.key))
        .collect();
    out.extend_from_slice(overrides);
    out.sort_by_key(|e| e.key);
    out
}

fn parse_line(line: &str) -> Result<Entry, String> {
    let obj = json_fields::object(line)?;
    let key = u64::from_str_radix(json_fields::text(&obj, "key")?, 16)
        .map_err(|_| "'key' must be 16 hex digits".to_string())?;
    let fen_text = json_fields::text(&obj, "fen")?;
    let pieces = fen_text
        .split_whitespace()
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .count();
    if pieces > TB7_MAX_PIECES {
        return Err(format!(
            "{pieces} pieces exceeds the {TB7_MAX_PIECES}-piece limit"
        ));
    }
    let fen = Fen::parse(fen_text)?;
    let pos = Position::from_fen(&fen);
    if pos.zobrist() != key {
        return Err(format!("key {key:016x} does not match fen {fen_text}"));
    }
    let rows = match obj.get("moves") {
        Some(Json::Arr(rows)) => rows,
        _ => return Err("'moves' must be an array".to_string()),
    };
    let Some(Json::Obj(first)) = rows.first() else {
        return Err("'moves' must not be empty".to_string());
    };
    let uci = json_fields::text(first, "uci")?;
    let mv = pos
        .legal_move_from_uci(uci)
        .ok_or_else(|| format!("illegal tablebase move {uci} in {fen_text}"))?;
    Ok(Entry {
        key,
        mv: pos.encode_polyglot(mv),
        weight: TB7_WEIGHT,
        learn: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const KING_PAIR: &str = "8/8/8/8/8/8/8/K6k w - -";

    fn key_of(fen: &str) -> u64 {
        Position::from_fen(&Fen::parse(fen).unwrap()).zobrist()
    }

    fn line(fen: &str, uci: &str) -> String {
        format!(
            "{{\"key\": \"{:016x}\", \"fen\": \"{fen}\", \"moves\": [{{\"uci\": \"{uci}\", \"weight\": 65000}}]}}",
            key_of(fen)
        )
    }

    #[test]
    fn loads_a_legal_tablebase_move_as_a_forced_entry() {
        let entries = load_tb7_override(line(KING_PAIR, "a1b1").as_bytes()).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, key_of(KING_PAIR));
        assert_eq!(entries[0].weight, TB7_WEIGHT);
        assert_eq!(entries[0].learn, 0);
    }

    #[test]
    fn rejects_an_illegal_move_and_a_wrong_key() {
        let err = load_tb7_override(line(KING_PAIR, "a1a3").as_bytes()).unwrap_err();
        assert!(err.contains("illegal"), "{err}");
        let bad_key = format!(
            "{{\"key\": \"0000000000000001\", \"fen\": \"{KING_PAIR}\", \"moves\": [{{\"uci\": \"a1b1\"}}]}}"
        );
        assert!(load_tb7_override(bad_key.as_bytes())
            .unwrap_err()
            .contains("does not match"));
    }

    #[test]
    fn rejects_positions_over_seven_pieces() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";
        let err = load_tb7_override(line(fen, "e2e4").as_bytes()).unwrap_err();
        assert!(
            err.contains("7-piece limit") || err.contains("exceeds"),
            "{err}"
        );
    }

    #[test]
    fn override_leaves_exactly_one_entry_of_weight_65000_per_forced_key() {
        let k = key_of(KING_PAIR);
        let other = key_of("8/8/8/8/8/8/8/K5Rk w - -");
        let entries = vec![
            Entry {
                key: k,
                mv: 1,
                weight: 40000,
                learn: 0,
            },
            Entry {
                key: k,
                mv: 2,
                weight: 20000,
                learn: 0,
            },
            Entry {
                key: other,
                mv: 7,
                weight: 9000,
                learn: 0,
            },
        ];
        let forced = load_tb7_override(line(KING_PAIR, "a1b1").as_bytes()).unwrap();
        let out = apply_tb7_override(&entries, &forced);
        crate::book::validate_entries(&out).unwrap();
        let same: Vec<&Entry> = out.iter().filter(|e| e.key == k).collect();
        assert_eq!(same.len(), 1);
        assert_eq!(same[0].weight, TB7_WEIGHT);
        assert_eq!(out.iter().find(|e| e.key == other).unwrap().weight, 9000);
        assert!(out.windows(2).all(|w| w[0].key <= w[1].key));
    }
}
