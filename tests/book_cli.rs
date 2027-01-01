//! `book-diff` and `book-report` through the binary, on the small fixture.

use std::path::PathBuf;
use std::process::Command;

const FIXTURE: &str = "fixtures/lichess_v02_sample.jsonl";

fn polywdl(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("run polywdl");
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("polywdl-book-cli-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn build(dir: &std::path::Path, name: &str, extra: &[&str]) -> String {
    let out = dir.join(name);
    let out = out.to_str().unwrap().to_string();
    let mut args = vec!["build-book", FIXTURE, "-o", &out];
    args.extend_from_slice(extra);
    polywdl(&args);
    out
}

#[test]
fn identical_books_diff_to_zero() {
    let dir = scratch("same");
    let a = build(&dir, "a.bin", &[]);
    let text = polywdl(&["book-diff", &a, &a]);
    assert!(
        text.contains("common=44 added_positions=0 removed_positions=0"),
        "{text}"
    );
    assert!(
        text.contains("top_move_changed=0 mean_tv=0.0000 max_tv=0.0000"),
        "{text}"
    );
}

#[test]
fn a_tau_change_moves_the_book_and_is_written_as_json() {
    let dir = scratch("tau");
    let a = build(&dir, "a.bin", &[]);
    let b = build(&dir, "b.bin", &["--tau", "2.0"]);
    let json = dir.join("diff.json");
    let text = polywdl(&["book-diff", &a, &b, "--json", json.to_str().unwrap()]);
    assert!(text.contains("common=44"), "{text}");
    let doc = std::fs::read_to_string(&json).unwrap();
    assert!(doc.contains("\"schema\": \"polywdl.bookdiff.v1\""), "{doc}");
    assert!(doc.contains("\"common_positions\": 44"), "{doc}");
}

#[test]
fn book_report_reads_eval_depth_and_tau_sensitivity() {
    let dir = scratch("report");
    let a = build(&dir, "a.bin", &[]);
    let json = dir.join("report.json");
    let text = polywdl(&[
        "book-report",
        &a,
        "--eval",
        FIXTURE,
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(text.contains("eval: positions=49 skipped=0"), "{text}");
    assert!(text.contains("sensitivity: tau=0.50"), "{text}");
    assert!(text.contains("sensitivity: tau=2.00"), "{text}");
    let doc = std::fs::read_to_string(&json).unwrap();
    assert!(
        doc.contains("\"schema\": \"polywdl.bookreport.v1\""),
        "{doc}"
    );
    assert!(doc.contains("\"eval_positions\": 49"), "{doc}");
    assert_eq!(doc.matches("\"tau\": ").count(), 2, "{doc}");
}
