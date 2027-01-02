//! `plan-adaptive`: width and depth from the Lichess statistics cache.
//!
//! The numbers are the Lichess masters answers fetched on 2027-01-02: the
//! start position (2,997,412 games), after 1. e4 (1,368,125), the Najdorf
//! after 5...a6 (134,173) and after 6. Bg5 (27,803).

use std::fs;
use std::process::Command;

const ROOT: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const AFTER_E4: &str = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
const NAJDORF: &str = "rnbqkb1r/1p2pppp/p2p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R w KQkq - 0 1";
const AFTER_BG5: &str = "rnbqkb1r/1p2pppp/p2p1n2/6B1/3NP3/2N5/PPP2PPP/R2QKB1R b KQkq - 0 1";
const SIX_PIECES: &str = "5pp1/8/8/4k3/8/4K3/4P3/6R1 w - - 0 80";
const EIGHT_PIECES: &str = "4r1k1/5ppp/8/8/4K3/8/4P3/6R1 w - - 0 70";

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("polywdl_adaptive_{tag}_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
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

fn task(fen: &str, ply: u32) -> String {
    format!("{{\"fen\":\"{fen}\",\"ply\":{ply},\"priority\":1.0}}")
}

/// A stats line whose total is written explicitly.
fn stats_with_total(fen: &str, total: u64, moves: &[(&str, u64)]) -> String {
    let moves: Vec<String> = moves
        .iter()
        .map(|(uci, n)| format!("{{\"uci\":\"{uci}\",\"games\":{n}}}"))
        .collect();
    format!(
        "{{\"schema\":\"polywdl.lichess_stats.v1\",\"fen\":\"{fen}\",\"total\":{total},\"moves\":[{}]}}",
        moves.join(",")
    )
}

#[test]
fn plan_adaptive_orders_tasks_by_voi_and_sets_width_and_depth() {
    let dir = temp_dir("plan");
    let tasks = dir.join("tasks.jsonl");
    let stats = dir.join("stats.jsonl");
    let out = dir.join("todo.jsonl");
    let summary = dir.join("summary.json");
    fs::write(
        &tasks,
        [
            task(ROOT, 0),
            task(AFTER_E4, 1),
            task(NAJDORF, 10),
            task(AFTER_BG5, 11),
            task(SIX_PIECES, 78),
            task(EIGHT_PIECES, 70),
        ]
        .join("\n")
            + "\n",
    )
    .unwrap();
    fs::write(
        &stats,
        [
            stats_with_total(
                ROOT,
                2_997_412,
                &[
                    ("e2e4", 1_368_125),
                    ("d2d4", 1_070_515),
                    ("g1f3", 303_299),
                    ("c2c4", 206_316),
                ],
            ),
            stats_with_total(
                AFTER_E4,
                1_368_125,
                &[
                    ("e7e5", 430_000),
                    ("c7c5", 380_000),
                    ("e7e6", 190_000),
                    ("c7c6", 165_000),
                    ("d7d5", 70_000),
                    ("d7d6", 45_000),
                    ("g7g6", 40_000),
                    ("g8f6", 30_000),
                ],
            ),
            stats_with_total(
                NAJDORF,
                134_173,
                &[
                    ("c1e3", 44_889),
                    ("c1g5", 27_802),
                    ("f1e2", 16_777),
                    ("h2h3", 11_873),
                    ("f2f3", 8_856),
                    ("f1c4", 7_861),
                    ("f2f4", 4_545),
                ],
            ),
            stats_with_total(
                AFTER_BG5,
                27_803,
                &[
                    ("e7e6", 21_945),
                    ("b8d7", 5_195),
                    ("b8c6", 569),
                    ("e7e5", 36),
                ],
            ),
        ]
        .join("\n")
            + "\n",
    )
    .unwrap();
    let stdout = run(&[
        "plan-adaptive",
        tasks.to_str().unwrap(),
        "--stats",
        stats.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--summary",
        summary.to_str().unwrap(),
    ]);
    assert!(stdout.contains("tasks=6 planned=6"), "{stdout}");
    assert!(stdout.contains("missing_stats=2"), "{stdout}");
    let rows: Vec<String> = fs::read_to_string(&out)
        .unwrap()
        .lines()
        .map(|l| l.to_string())
        .collect();
    assert_eq!(rows.len(), 6);
    // VOI order: the start position first, the unseen endgames last.
    assert!(rows[0].contains("\"ply\":0") && rows[0].contains("\"class\":\"core\""));
    assert!(rows[0].contains("\"min_depth\":20") && rows[0].contains("\"multipv\":5"));
    // 1. e4: 1,368,125 games -> eight lines at depth 20.
    assert!(rows[1].contains("\"ply\":1") && rows[1].contains("\"multipv\":8"));
    assert!(rows[1].contains("\"min_depth\":20"));
    // Najdorf after 5...a6: seven played moves -> eight lines, depth 16.
    let najdorf = rows.iter().find(|r| r.contains("\"ply\":10")).unwrap();
    assert!(najdorf.contains("\"class\":\"core\""), "{najdorf}");
    assert!(najdorf.contains("\"multipv\":8") && najdorf.contains("\"min_depth\":16"));
    assert!(najdorf.contains("\"k_practical\":7") && najdorf.contains("\"total\":134173"));
    // After 6. Bg5: three played moves -> four lines, depth 12.
    let bg5 = rows.iter().find(|r| r.contains("\"ply\":11")).unwrap();
    assert!(
        bg5.contains("\"multipv\":4") && bg5.contains("\"min_depth\":12"),
        "{bg5}"
    );
    assert!(bg5.contains("\"k_practical\":3"));
    // Six pieces: the tablebase answers, one exact move and no search depth.
    let exact = rows.iter().find(|r| r.contains("\"pieces\":6")).unwrap();
    assert!(
        exact.contains("\"class\":\"exact\"") && exact.contains("\"exact\":true"),
        "{exact}"
    );
    assert!(exact.contains("\"multipv\":1") && exact.contains("\"min_depth\":0"));
    // Eight pieces: the bridge band, an engine plan flagged bridge.
    let bridge = rows.iter().find(|r| r.contains("\"pieces\":8")).unwrap();
    assert!(bridge.contains("\"bridge\":true"), "{bridge}");
    assert!(!bridge.contains("\"exact\":true"));
    let summary_text = fs::read_to_string(&summary).unwrap();
    assert!(summary_text.contains("\"schema\":\"polywdl.adaptive_summary.v1\""));
    assert!(summary_text.contains("\"exact\":1"));
    assert!(summary_text.contains("\"baseline_depth\":14"));
}

#[test]
fn plan_adaptive_max_ply_drops_tasks_at_the_cap() {
    let dir = temp_dir("ply");
    let tasks = dir.join("tasks.jsonl");
    let stats = dir.join("stats.jsonl");
    let out = dir.join("todo.jsonl");
    fs::write(
        &tasks,
        format!("{}\n{}\n", task(ROOT, 0), task(SIX_PIECES, 78)),
    )
    .unwrap();
    fs::write(&stats, stats_with_total(ROOT, 1000, &[("e2e4", 600)])).unwrap();
    let stdout = run(&[
        "plan-adaptive",
        tasks.to_str().unwrap(),
        "--stats",
        stats.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--max-ply",
        "50",
        "--limit",
        "1",
    ]);
    assert!(
        stdout.contains("tasks=2 planned=1 dropped_ply=1"),
        "{stdout}"
    );
    assert_eq!(fs::read_to_string(&out).unwrap().lines().count(), 1);
}
