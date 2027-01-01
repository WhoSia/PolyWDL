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

fn report_in(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("run polywdl");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn factors_choose_the_tau_rebuilds_and_default_to_half_and_double() {
    let dir = scratch("factors");
    let a = build(&dir, "a.bin", &[]);
    let json = dir.join("f.json");
    polywdl(&[
        "book-report",
        &a,
        "--eval",
        FIXTURE,
        "--factors",
        "1, 0.25",
        "--json",
        json.to_str().unwrap(),
    ]);
    let doc = std::fs::read_to_string(&json).unwrap();
    assert!(doc.contains("\"tau\": 1.00"), "{doc}");
    assert!(doc.contains("\"tau\": 0.25"), "{doc}");
    assert!(!doc.contains("\"tau\": 2.00"), "{doc}");
    assert_eq!(doc.matches("\"tau\": ").count(), 2, "{doc}");
    // tau x 1 is the default build itself: no change at all.
    assert!(doc.contains("\"tau\": 1.00, \"common_positions\": 44, \"top_move_changed\": 0, \"mean_tv\": 0.000000"), "{doc}");
}

#[test]
fn invalid_factors_are_refused_with_a_reason() {
    let dir = scratch("badfactors");
    let a = build(&dir, "a.bin", &[]);
    for (value, reason) in [
        ("0", "must be finite and greater than 0"),
        ("-1", "must be finite and greater than 0"),
        ("nan", "must be finite and greater than 0"),
        ("inf", "must be finite and greater than 0"),
        ("x", "is not a number"),
        ("", "is not a number"),
    ] {
        let (ok, err) = report_in(&["book-report", &a, "--eval", FIXTURE, "--factors", value]);
        assert!(!ok, "{value} accepted");
        assert!(err.contains(reason), "{value}: {err}");
    }
    let many = vec!["1"; 17].join(",");
    let (ok, err) = report_in(&["book-report", &a, "--eval", FIXTURE, "--factors", &many]);
    assert!(!ok && err.contains("give 1 to 16 values"), "{err}");
}

#[test]
fn the_default_factors_are_half_and_double() {
    let dir = scratch("defaults");
    let a = build(&dir, "a.bin", &[]);
    let json = dir.join("d.json");
    polywdl(&[
        "book-report",
        &a,
        "--eval",
        FIXTURE,
        "--json",
        json.to_str().unwrap(),
    ]);
    let doc = std::fs::read_to_string(&json).unwrap();
    assert!(doc.contains("\"tau\": 0.50"), "{doc}");
    assert!(doc.contains("\"tau\": 2.00"), "{doc}");
}
