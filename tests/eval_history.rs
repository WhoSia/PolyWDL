//! `history-append` / `history-materialize`: the append-only eval ledger.
//!
//! A pass that is already in the ledger is never rewritten; a deeper or
//! different pass of the same position is appended; the materialized view is
//! the strongest pass per position plus the multi-pass agreement report.

use std::fs;
use std::process::Command;

const ROOT: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const AFTER_E4: &str = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("polywdl_hist_{tag}_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn eval_line(fen: &str, depth: i32, knodes: i64, pvs: &[(&str, i32)]) -> String {
    let pvs: Vec<String> = pvs
        .iter()
        .map(|(line, cp)| format!("{{\"line\":\"{line}\",\"cp\":{cp}}}"))
        .collect();
    format!(
        "{{\"fen\":\"{fen}\",\"evals\":[{{\"pvs\":[{}],\"knodes\":{knodes},\"depth\":{depth}}}]}}",
        pvs.join(",")
    )
}

fn run(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).to_string()
}

#[test]
fn append_is_additive_and_materialize_takes_the_strongest_pass() {
    let dir = temp_dir("append");
    let ledger = dir.join("eval_history.jsonl");
    let ledger_s = ledger.to_str().unwrap();
    let wave_a = dir.join("wave_a.jsonl");
    let wave_b = dir.join("wave_b.jsonl");
    fs::write(
        &wave_a,
        format!(
            "{}\n{}\n",
            eval_line(ROOT, 14, 282, &[("e2e4 e7e5", 36), ("d2d4 e7e6", 31)]),
            eval_line(AFTER_E4, 14, 200, &[("c7c5", 22)])
        ),
    )
    .unwrap();
    fs::write(
        &wave_b,
        format!(
            "{}\n",
            eval_line(ROOT, 16, 500, &[("d2d4 e7e6", 30), ("e2e4", 28)])
        ),
    )
    .unwrap();

    let out = run(&[
        "history-append",
        "-o",
        ledger_s,
        wave_a.to_str().unwrap(),
        "--source",
        "server",
        "--sf-ver",
        "sf_19",
        "--ts",
        "2027-01-02T10:00:00Z",
    ]);
    assert!(out.contains("appended=2 duplicates=0"), "{out}");
    let first = fs::read_to_string(&ledger).unwrap();
    assert_eq!(first.lines().count(), 2);

    // The same wave again (another source label) is the same pass: nothing new.
    let out = run(&[
        "history-append",
        "-o",
        ledger_s,
        wave_a.to_str().unwrap(),
        "--source",
        "laptop",
        "--sf-ver",
        "sf_19",
        "--ts",
        "2027-01-02T11:00:00Z",
    ]);
    assert!(out.contains("appended=0 duplicates=2"), "{out}");
    assert_eq!(fs::read_to_string(&ledger).unwrap(), first);

    // A deeper pass of the root position is appended next to the old one.
    let out = run(&[
        "history-append",
        "-o",
        ledger_s,
        wave_b.to_str().unwrap(),
        "--source",
        "laptop",
        "--ts",
        "2027-01-02T12:00:00Z",
    ]);
    assert!(out.contains("appended=1"), "{out}");
    assert_eq!(fs::read_to_string(&ledger).unwrap().lines().count(), 3);

    let master = dir.join("master.jsonl");
    let report = dir.join("report.json");
    let out = run(&[
        "history-materialize",
        ledger_s,
        "-o",
        master.to_str().unwrap(),
        "--report",
        report.to_str().unwrap(),
    ]);
    assert!(
        out.contains("ledger_records=3 keys=2 out_records=2"),
        "{out}"
    );
    assert!(out.contains("multi_pass=1 unanimous=0 split=1"), "{out}");
    let text = fs::read_to_string(&master).unwrap();
    assert_eq!(text.lines().count(), 2);
    assert!(text.lines().next().unwrap().contains("\"depth\":16"));
    assert!(text.lines().next().unwrap().contains("\"knodes\":500"));
    let rep = fs::read_to_string(&report).unwrap();
    assert!(rep.contains("\"schema\":\"polywdl.history_report.v1\""));
    assert!(rep.contains("\"multi_pass_keys\":1"));
    assert!(rep.contains("\"split_keys\":1"));
    assert!(rep.contains("\"top_moves\":[\"e2e4\",\"d2d4\"]"));
    assert!(rep.contains("\"by_source\":{\"laptop\":1,\"server\":2}"));
}

#[test]
fn consensus_and_history_lines_pass_through_on_append() {
    let dir = temp_dir("consensus");
    let ledger = dir.join("eval_history.jsonl");
    let ledger_s = ledger.to_str().unwrap();
    let wave = dir.join("wave.jsonl");
    fs::write(
        &wave,
        format!(
            "{}\n{}\n",
            eval_line(ROOT, 16, 500, &[("d2d4 e7e6", 30), ("e2e4", 28)]),
            eval_line(ROOT, 16, 300, &[("d2d4", 29), ("e2e4", 27)])
        ),
    )
    .unwrap();
    run(&[
        "history-append",
        "-o",
        ledger_s,
        wave.to_str().unwrap(),
        "--source",
        "server",
    ]);
    assert_eq!(fs::read_to_string(&ledger).unwrap().lines().count(), 2);

    // A ledger is itself an acceptable input: the lines pass through unchanged.
    let out = run(&["history-append", "-o", ledger_s, ledger_s]);
    assert!(out.contains("appended=0"), "{out}");

    let master = dir.join("consensus.jsonl");
    let out = run(&[
        "history-materialize",
        ledger_s,
        "-o",
        master.to_str().unwrap(),
        "--consensus",
        "--depth-window",
        "0",
        "--max-lines",
        "4",
    ]);
    assert!(out.contains("consensus=true"), "{out}");
    let line = fs::read_to_string(&master).unwrap();
    // d2d4 = 30 (both passes agree), e2e4 = 28 (knodes-weighted), depth 16.
    assert!(line.contains("\"depth\":16"), "{line}");
    assert!(line.contains("\"knodes\":500"), "{line}");
    assert!(line.starts_with("{\"fen\":\"rnbqkbnr/"), "{line}");
    assert!(
        line.contains("{\"line\":\"d2d4 e7e6\",\"cp\":30}"),
        "{line}"
    );
    assert!(line.contains("{\"line\":\"e2e4\",\"cp\":28}"), "{line}");
}

#[test]
fn non_eval_lines_are_counted_as_skipped() {
    let dir = temp_dir("skip");
    let ledger = dir.join("eval_history.jsonl");
    let mixed = dir.join("mixed.jsonl");
    fs::write(
        &mixed,
        format!(
            "{}\n{{\"key\":\"463b96181691fc9c\",\"fen\":\"{ROOT}\",\"ply\":0,\"priority\":1.0}}\nnot json\n",
            eval_line(ROOT, 14, 100, &[("e2e4", 36)])
        ),
    )
    .unwrap();
    let out = run(&[
        "history-append",
        "-o",
        ledger.to_str().unwrap(),
        mixed.to_str().unwrap(),
        "--source",
        "laptop",
    ]);
    assert!(out.contains("records=3 appended=1"), "{out}");
    assert!(out.contains("skipped=2"), "{out}");
    assert!(fs::read_to_string(&ledger)
        .unwrap()
        .contains("\"source\":\"laptop\""));
}
