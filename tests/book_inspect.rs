//! `book-inspect`: entries, probabilities, legality flags, and refusals.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use polywdl::book::write_book_file;
use polywdl::movegen::Position;
use polywdl::polyglot::{parse_uci, Entry};

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .args(args)
        .output()
        .expect("run polywdl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

#[test]
fn book_inspect_lists_weights_probabilities_and_legality() {
    let dir: PathBuf = std::env::temp_dir().join(format!("polywdl-inspect-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let book = dir.join("b.bin");
    let json = dir.join("i.json");
    let key = Position::start().zobrist();
    // Weights descend. e2e5 is a book move that is illegal from the start position.
    let entries = vec![
        Entry::new(key, parse_uci("e2e4").unwrap(), 30),
        Entry::new(key, parse_uci("d2d4").unwrap(), 10),
        Entry::new(key, parse_uci("e2e5").unwrap(), 5),
    ];
    write_book_file(&book, &entries).unwrap();
    let (b, j) = (book.to_str().unwrap(), json.to_str().unwrap());

    let (ok, out) = run(&["book-inspect", b, "--fen", START, "--json", j]);
    assert!(ok, "{out}");
    for needle in [
        "total_weight: 45",
        "e2e4  weight=30  p=0.6667  legal=yes",
        "d2d4  weight=10  p=0.2222  legal=yes",
        "e2e5  weight=5  p=0.1111  legal=no",
    ] {
        assert!(out.contains(needle), "missing {needle:?}\n{out}");
    }
    let text = fs::read_to_string(&json).unwrap();
    for needle in [
        "\"schema\":\"polywdl.bookinspect.v1\"",
        "\"total_weight\":45",
        "\"move\":\"e2e5\",\"weight\":5,\"probability\":0.111111,\"legal\":false",
    ] {
        assert!(text.contains(needle), "missing {needle:?}\n{text}");
    }

    let (ok, out) = run(&["book-inspect", b, "--fen", "4k3/8/8/8/8/8/8/4K3 w - - 0 1"]);
    assert!(ok, "{out}");
    assert!(out.contains("not in book"), "{out}");

    assert!(!run(&["book-inspect", b, "--fen", "not a fen"]).0);
    assert!(!run(&["book-inspect", b]).0, "--fen is required");
    let _ = fs::remove_dir_all(&dir);
}
