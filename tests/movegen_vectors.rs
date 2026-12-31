//! Replay python-chess move vectors through the Rust move generator.
//!
//! `fixtures/move_vectors.tsv` holds UCI move lists from the start position
//! whose final 4-field FEN and Polyglot Zobrist hash were produced by
//! python-chess 1.11.2 (`scripts/make_move_vectors.py`): special lines for
//! castling, en passant and promotions, plus seeded random games.

use polywdl::movegen::Position;

const VECTORS: &str = include_str!("../fixtures/move_vectors.tsv");

#[test]
fn replaying_move_vectors_matches_python_chess() {
    let mut checked = 0;
    let mut labels: Vec<&str> = Vec::new();
    for line in VECTORS.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        assert_eq!(parts.len(), 4, "bad vector line: {line}");
        let (moves, fen, key_hex, label) = (parts[0], parts[1], parts[2], parts[3]);
        let expected_key = u64::from_str_radix(key_hex.trim_start_matches("0x"), 16).unwrap();
        let mut pos = Position::start();
        for token in moves.split_whitespace() {
            pos = pos
                .apply_uci(token)
                .unwrap_or_else(|e| panic!("{label}: {e} (move {token})"));
        }
        assert_eq!(pos.to_fen_fields(), fen, "FEN mismatch for {label}");
        assert_eq!(pos.zobrist(), expected_key, "Zobrist mismatch for {label}");
        labels.push(label);
        checked += 1;
    }
    assert!(checked >= 40, "expected at least 40 vectors, got {checked}");
    for required in [
        "castling_both_sides",
        "castling_queenside",
        "en_passant",
        "promotion_queen",
        "promotion_knight",
        "promotion_rook",
        "fools_mate",
        "scholars_mate",
    ] {
        assert!(labels.contains(&required), "missing vector {required}");
    }
}
