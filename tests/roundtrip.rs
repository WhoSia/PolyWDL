//! Integration tests: Zobrist vectors from python-chess, fixture book build,
//! and the `polywdl` CLI end to end.

use std::process::Command;

use polywdl::book::{read_book_file, validate_entries};
use polywdl::zobrist::hash_fen_str;

const VECTORS: &str = include_str!("../fixtures/zobrist_vectors.tsv");
const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/sample_eval.jsonl");

#[test]
fn zobrist_hash_matches_all_python_chess_vectors() {
    let mut checked = 0;
    for line in VECTORS.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        let fen = parts.next().unwrap();
        let key_hex = parts.next().unwrap();
        let expected = u64::from_str_radix(key_hex.trim_start_matches("0x"), 16).unwrap();
        assert_eq!(hash_fen_str(fen).unwrap(), expected, "vector: {line}");
        checked += 1;
    }
    assert!(checked >= 20, "expected at least 20 vectors, got {checked}");
}

#[test]
fn cli_wdl_hash_stats_and_build_sample() {
    let bin = env!("CARGO_BIN_EXE_polywdl");

    let out = Command::new(bin)
        .args(["wdl", "--cp", "100", "--material", "78"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("W=0.500000"), "{stdout}");
    assert!(stdout.contains("model=sf19"), "{stdout}");

    let out = Command::new(bin)
        .args([
            "hash",
            "--fen",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        "0x463b96181691fc9c"
    );

    let book = std::env::temp_dir().join(format!("polywdl_cli_{}.bin", std::process::id()));
    let out = Command::new(bin)
        .args(["build-sample", FIXTURE, "-o"])
        .arg(&book)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("positions=2"), "{stdout}");
    assert!(stdout.contains("entries=6"), "{stdout}");

    let entries = read_book_file(&book).unwrap();
    assert!(validate_entries(&entries).is_ok());
    assert_eq!(entries.len(), 6);

    let out = Command::new(bin)
        .args(["stats"])
        .arg(&book)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("entries: 6"), "{stdout}");
    assert!(
        stdout.contains("root_key: 0x463b96181691fc9c sum=65000"),
        "{stdout}"
    );
    assert!(stdout.contains("e2e4"), "{stdout}");
    assert!(stdout.contains("42.41%"), "{stdout}");

    std::fs::remove_file(&book).unwrap();
}
