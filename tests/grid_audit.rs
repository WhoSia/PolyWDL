//! End-to-end CLI tests for `polywdl grid-audit` (v0.9.5).

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{record, TestGrid, BIN_SHA};
use polywdl::sha256::sha256_hex;

const P: &str = "pinned_sf";

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_polywdl")
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn field(record: &str, key: &str) -> String {
    record
        .split(&format!("\"{key}\":\""))
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_string()
}

/// `(key, fen)` task line of a record, with an optional ply.
fn task_line(record: &str, ply: Option<i64>) -> String {
    let (key, fen) = (field(record, "key"), field(record, "fen"));
    match ply {
        Some(p) => format!("{{\"key\":\"{key}\",\"fen\":\"{fen}\",\"ply\":{p}}}\n"),
        None => format!("{{\"key\":\"{key}\",\"fen\":\"{fen}\"}}\n"),
    }
}

/// Rename a record's shard id (the fixture always says s0001).
fn in_shard(record: &str, id: &str) -> String {
    record.replace("\"shard_id\":\"s0001\"", &format!("\"shard_id\":\"{id}\""))
}

/// A grid of the given shards: `(id, task lines, records)`; no records means
/// the shard was declared but never submitted (a missing shard).
fn write_grid(dir: &Path, shards: &[(&str, String, Vec<String>)]) {
    let mut listed = Vec::new();
    for (id, tasks, _) in shards {
        write(&dir.join(format!("tasks/shards/{id}.jsonl")), tasks);
        let sha = sha256_hex(tasks.as_bytes());
        listed.push(format!(
            "{{\"id\":\"{id}\",\"file\":\"{id}.jsonl\",\"sha256\":\"{sha}\"}}"
        ));
    }
    let manifest = format!(
        "{{\"schema\":\"polywdl.shards.v1\",\"engine\":{{\"name\":\"Mock\",\"version\":\"1\",\
         \"sha256\":[\"{BIN_SHA}\"]}},\"params\":{{\"depth\":14,\"multipv\":2,\
         \"lichess_min_depth\":14,\"lichess_min_mpv\":2}},\"shards\":[{}]}}",
        listed.join(",")
    );
    write(&dir.join("tasks/shards/manifest.json"), &manifest);
    let manifest_sha = sha256_hex(manifest.as_bytes());
    for (id, _, records) in shards {
        if records.is_empty() {
            continue;
        }
        let body: String = records.iter().map(|r| format!("{r}\n")).collect();
        write(
            &dir.join(format!("grid/submissions/{id}.tester.jsonl")),
            &body,
        );
        let receipt = format!(
            "{{\"shard_id\":\"{id}\",\"submission\":\"{id}.tester.jsonl\",\"records\":{},\
             \"sha256\":\"{}\",\"strict_engine\":true,\"manifest_sha256\":\"{manifest_sha}\"}}",
            records.len(),
            sha256_hex(body.as_bytes())
        );
        write(&dir.join(format!("grid/verified/{id}.json")), &receipt);
    }
}

fn temp_grid(tag: &str) -> (TestGrid, PathBuf) {
    let dir = std::env::temp_dir().join(format!("polywdl_ga_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    (TestGrid(dir.clone()), dir)
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().unwrap()
}

#[test]
fn grid_audit_reports_roots_yield_and_reproducible_book() {
    let a = TestGrid::new("ga-a", "1", &[record(P, "", "e2e4", 14, 1000)]);
    let b = TestGrid::new("ga-b", "1", &[record(P, "e2e4", "e7e5", 14, 1000)]);
    let book = std::env::temp_dir().join(format!("polywdl_ga_{}.bin", std::process::id()));
    let built = run(&[
        "build-book",
        "--shards",
        a.0.to_str().unwrap(),
        "--shards",
        b.0.to_str().unwrap(),
        "-o",
        book.to_str().unwrap(),
    ]);
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let out = run(&[
        "grid-audit",
        "--shards",
        a.0.to_str().unwrap(),
        "--shards",
        b.0.to_str().unwrap(),
        "--book",
        book.to_str().unwrap(),
    ]);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        out.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for needle in [
        "grid-audit: roots=2 mode=pinned-only engine=Mock 1 max_ply=30",
        "root 0: shards=1 receipts=1 missing=0 quarantined=0 tasks=1 ply=0..0 boundary=0",
        "root 1: shards=1 receipts=1 missing=0 quarantined=0 tasks=1 ply=0..0 boundary=0",
        "total: tasks=2 records=2 positions=2 duplicates=0 cross_root=0 unverified_submissions=0",
        "reproducible=true",
        "yield root 0: 1/1 (100.00%)",
        "yield root 1: 1/1 (100.00%)",
        "audit: problems=0 warnings=0",
    ] {
        assert!(stdout.contains(needle), "missing {needle:?} in\n{stdout}");
    }
    let _ = fs::remove_file(&book);
}

#[test]
fn grid_audit_flags_a_missing_shard_and_a_ply_at_the_boundary() {
    let (_guard, dir) = temp_grid("missing");
    let first = record(P, "", "e2e4", 14, 1000);
    let second = in_shard(&record(P, "e2e4", "e7e5", 14, 1000), "s0002");
    write_grid(
        &dir,
        &[
            ("s0001", task_line(&first, Some(4)), vec![first.clone()]),
            ("s0002", task_line(&second, Some(30)), vec![]),
        ],
    );
    let out = run(&["grid-audit", "--shards", dir.to_str().unwrap()]);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(!out.status.success());
    for needle in [
        "root 0: shards=2 receipts=1 missing=1 quarantined=0 tasks=2 ply=4..30 boundary=1",
        "total: tasks=2 records=1 positions=1 duplicates=0 cross_root=0 unverified_submissions=0",
        "problem: root 0: missing shards s0002",
        "problem: root 0: 1 tasks at ply >= 30 (no book entry possible)",
        "audit: problems=2 warnings=0",
    ] {
        assert!(stdout.contains(needle), "missing {needle:?} in\n{stdout}");
    }
}

#[test]
fn grid_audit_flags_duplicate_keys_across_roots() {
    let (_guard, one) = temp_grid("dup-a");
    let (_guard2, two) = temp_grid("dup-b");
    let shared = record(P, "", "e2e4", 14, 1000);
    let tasks = task_line(&shared, Some(2));
    write_grid(&one, &[("s0001", tasks.clone(), vec![shared.clone()])]);
    write_grid(&two, &[("s0001", tasks, vec![shared])]);
    let out = run(&[
        "grid-audit",
        "--shards",
        one.to_str().unwrap(),
        "--shards",
        two.to_str().unwrap(),
    ]);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(!out.status.success());
    for needle in [
        "total: tasks=2 records=2 positions=1 duplicates=1 cross_root=1 unverified_submissions=0",
        "problem: duplicate task keys: 1 (in several roots: 1)",
        "audit: problems=1 warnings=0",
    ] {
        assert!(stdout.contains(needle), "missing {needle:?} in\n{stdout}");
    }
}

#[test]
fn grid_audit_reports_a_quarantined_shard_even_with_no_record_left() {
    let (_guard, dir) = temp_grid("quarantine");
    let shallow = record(P, "", "e2e4", 14, 1000).replace("\"depth\":14", "\"depth\":2");
    write_grid(
        &dir,
        &[("s0001", task_line(&shallow, Some(2)), vec![shallow])],
    );
    let out = run(&["grid-audit", "--shards", dir.to_str().unwrap()]);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(!out.status.success());
    for needle in [
        "root 0: shards=1 receipts=1 missing=0 quarantined=1 tasks=1 ply=2..2 boundary=0",
        "total: tasks=1 records=0 positions=0 duplicates=0 cross_root=0 unverified_submissions=0",
        "problem: root 0: quarantined s0001: s0001.tester.jsonl line 1: depth or line count below the shard parameters",
        "audit: problems=1 warnings=0",
    ] {
        assert!(stdout.contains(needle), "missing {needle:?} in\n{stdout}");
    }
}

#[test]
fn grid_audit_flags_a_book_that_a_rebuild_does_not_reproduce() {
    let a = TestGrid::new("ga-stale-a", "1", &[record(P, "", "e2e4", 14, 1000)]);
    let b = TestGrid::new("ga-stale-b", "1", &[record(P, "e2e4", "e7e5", 14, 1000)]);
    let book = std::env::temp_dir().join(format!("polywdl_ga_stale_{}.bin", std::process::id()));
    let built = run(&[
        "build-book",
        "--shards",
        a.0.to_str().unwrap(),
        "-o",
        book.to_str().unwrap(),
    ]);
    assert!(built.status.success());
    let out = run(&[
        "grid-audit",
        "--shards",
        a.0.to_str().unwrap(),
        "--shards",
        b.0.to_str().unwrap(),
        "--book",
        book.to_str().unwrap(),
    ]);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(!out.status.success());
    for needle in [
        "reproducible=false",
        "yield root 0: 1/1 (100.00%)",
        "yield root 1: 0/1 (0.00%)",
        "warning: root 1: zero-yield shard s0001 (0/1)",
        "problem: book differs from a rebuild of these shards",
        "audit: problems=1 warnings=1",
    ] {
        assert!(stdout.contains(needle), "missing {needle:?} in\n{stdout}");
    }
    let _ = fs::remove_file(&book);
}
