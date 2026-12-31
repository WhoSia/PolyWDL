//! End-to-end CLI tests for the v0.9 `plan-doe` and `tiers` commands.

use std::fs;
use std::process::Command;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/fixtures/lichess_v02_sample.jsonl"
);

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("polywdl_{tag}_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cli_plan_doe_writes_the_plan_and_the_summary() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let dir = temp_dir("plan_doe");
    let plan = dir.join("plan.jsonl");
    let summary = dir.join("summary.json");
    let out = Command::new(bin)
        .args([
            "plan-doe",
            FIXTURE,
            "--max-evals",
            "5",
            "--max-tasks",
            "2",
            "-o",
        ])
        .arg(&plan)
        .arg("--summary")
        .arg(&summary)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    for needle in [
        "plan-doe: order=doe",
        "input: lines=49 skipped=0 duplicates=1 records=48",
        "steps: 5 evaluated, 2 pending",
        "plan: ",
    ] {
        assert!(stdout.contains(needle), "missing {needle:?} in\n{stdout}");
    }
    let text = fs::read_to_string(&plan).unwrap();
    let rows: Vec<&str> = text.lines().collect();
    assert_eq!(rows.len(), 7);
    assert!(rows[0].contains("\"rank\":1") && rows[0].contains("\"status\":\"evaluated\""));
    assert!(rows[0].contains("\"key\":\"0x463b96181691fc9c\""));
    assert!(
        rows[5].contains("\"status\":\"pending\"") && rows[6].contains("\"status\":\"pending\"")
    );
    let json = fs::read_to_string(&summary).unwrap();
    for needle in [
        "\"schema\": \"polywdl.doe.v1\"",
        "\"order\": \"doe\"",
        "\"top_k\": null",
        "\"max_evals\": 5",
        "\"evaluated\": 5",
        "\"entries_emitted\": 20",
        "\"reach_by_ply\": [",
    ] {
        assert!(json.contains(needle), "missing {needle:?} in\n{json}");
    }
    // Same input, same options -> byte-identical plan file.
    let plan_b = dir.join("plan_b.jsonl");
    let again = Command::new(bin)
        .args([
            "plan-doe",
            FIXTURE,
            "--max-evals",
            "5",
            "--max-tasks",
            "2",
            "-o",
        ])
        .arg(&plan_b)
        .output()
        .unwrap();
    assert!(again.status.success());
    assert_eq!(fs::read_to_string(&plan_b).unwrap(), text);
}

#[test]
fn cli_plan_doe_accepts_bfs_order_and_the_tier_profile() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let out = Command::new(bin)
        .args(["plan-doe", FIXTURE, "--order", "bfs", "--max-evals", "2"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let bfs = String::from_utf8(out.stdout).unwrap();
    assert!(bfs.contains("plan-doe: order=bfs"));
    assert_eq!(bfs.matches("\"status\":\"evaluated\"").count(), 2);
    let out = Command::new(bin)
        .args([
            "plan-doe",
            FIXTURE,
            "--profile",
            "tier-s",
            "--max-evals",
            "2",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("plan-doe: order=doe"));
    assert!(stdout.contains("cutoff_u=1.5"));
    assert!(stdout.contains("top_k=2"));
    assert!(stdout.contains("depth=14"));
    let bad = Command::new(bin)
        .args(["plan-doe", FIXTURE, "--order", "greedy"])
        .output()
        .unwrap();
    assert!(!bad.status.success());
}

fn field<'a>(row: &'a str, name: &str) -> &'a str {
    let pat = format!("\"{name}\":");
    let rest = &row[row.find(&pat).unwrap() + pat.len()..];
    rest.strip_prefix('"')
        .unwrap_or(rest)
        .split(['"', ',', '}'])
        .next()
        .unwrap()
}

#[test]
fn cli_plan_doe_exports_pending_frontier_tasks_with_fens() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let tasks = temp_dir("plan_tasks").join("tasks.jsonl");
    let args = [
        "plan-doe",
        FIXTURE,
        "--max-evals",
        "5",
        "--max-tasks",
        "2",
        "--tasks",
    ];
    let out = Command::new(bin).args(args).arg(&tasks).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = fs::read_to_string(&tasks).unwrap();
    let rows: Vec<&str> = text.lines().collect();
    assert_eq!(rows.len(), 2);
    for row in &rows {
        let (key, fen) = (field(row, "key"), field(row, "fen"));
        assert_eq!(key.len(), 16, "{row}");
        let hash = polywdl::zobrist::hash_fen_str(fen).unwrap();
        assert_eq!(format!("{hash:016x}"), key, "{row}");
    }
    assert_ne!(field(rows[0], "key"), field(rows[1], "key"));
    let priority = |row: &str| field(row, "priority").parse::<f64>().unwrap();
    assert!(
        priority(rows[0]) >= priority(rows[1]),
        "highest priority first"
    );
}

#[test]
fn cli_plan_doe_task_export_starts_at_the_root_and_needs_max_tasks() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let tasks = temp_dir("plan_tasks_root").join("tasks.jsonl");
    let args = [
        "plan-doe",
        FIXTURE,
        "--max-evals",
        "0",
        "--max-tasks",
        "1",
        "--tasks",
    ];
    let out = Command::new(bin).args(args).arg(&tasks).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = fs::read_to_string(&tasks).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(text.contains("\"key\":\"463b96181691fc9c\""), "{text}");
    assert!(text.contains("PPPPPPPP/RNBQKBNR w KQkq -"), "{text}");
    let bad = Command::new(bin)
        .args(["plan-doe", FIXTURE, "--tasks"])
        .arg(&tasks)
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("--max-tasks"));
}

#[test]
fn cli_tiers_prints_the_published_profiles() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let out = Command::new(bin)
        .args(["tiers", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        include_str!("../profiles/tier_profiles.json")
    );
    let text = Command::new(bin).args(["tiers"]).output().unwrap();
    let stdout = String::from_utf8(text.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 3);
    assert!(stdout.contains("tier-s") && stdout.contains("tier-m") && stdout.contains("tier-l"));
}
