//! Tests for the opt-in `freq-novelty` planner mode.

use std::fs;
use std::process::Command;

use polywdl::doe::config::{DoeConfig, Mode};
use polywdl::doe::evalmap::load;
use polywdl::doe::expand::{run_plan, run_plan_with};
use polywdl::doe::freq::{FreqRecord, FreqTable};
use polywdl::movegen::Position;
use polywdl::zobrist::START_POSITION_KEY;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/fixtures/lichess_v02_sample.jsonl"
);
const E4_KEY: u64 = 0x823c_9b50_fd11_4196;
const D4_KEY: u64 = 0x830e_b9b2_0758_d1de;

fn key_after(uci: &str) -> u64 {
    Position::start().apply_uci(uci).unwrap().zobrist()
}

fn record(moves: &[(&str, i32)]) -> String {
    let pvs: Vec<String> = moves
        .iter()
        .map(|(line, cp)| format!("{{\"line\":\"{line}\",\"cp\":{cp}}}"))
        .collect();
    format!(
        "{{\"fen\":\"{fen}\",\"evals\":[{{\"pvs\":[{pvs}],\"knodes\":300,\"depth\":14}}]}}",
        fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        pvs = pvs.join(",")
    )
}

#[test]
fn default_doe_mode_is_identical_with_the_freq_plumbing() {
    let map = load(fs::read(FIXTURE).unwrap().as_slice(), 5).unwrap();
    let cfg = DoeConfig {
        max_evals: Some(8),
        max_tasks: 20,
        ..DoeConfig::default()
    };
    let base = run_plan(&map, &cfg).unwrap();
    let again = run_plan_with(&map, &cfg, &FreqTable::default()).unwrap();
    assert_eq!(base, again);
    // Even with a table at hand, `doe` mode ignores every frequency signal.
    let mut freq = FreqTable::default();
    freq.records.insert(
        D4_KEY,
        FreqRecord {
            total: 900,
            moves: None,
        },
    );
    freq.max_total = 900;
    let ignored = run_plan_with(&map, &cfg, &freq).unwrap();
    assert_eq!(base, ignored);
}

#[test]
fn frequency_weighting_moves_a_frequent_child_to_the_top() {
    let map = load(fs::read(FIXTURE).unwrap().as_slice(), 5).unwrap();
    let mut freq = FreqTable::default();
    freq.records.insert(
        START_POSITION_KEY,
        FreqRecord {
            total: 1000,
            moves: None,
        },
    );
    freq.records.insert(
        D4_KEY,
        FreqRecord {
            total: 800,
            moves: None,
        },
    );
    freq.records.insert(
        E4_KEY,
        FreqRecord {
            total: 1,
            moves: None,
        },
    );
    freq.max_total = 1000;
    let cfg = DoeConfig {
        max_evals: Some(8),
        max_tasks: 20,
        mode: Mode::FreqNovelty,
        freq_alpha: 1.0,
        novelty_lambda: 0.0,
        ..DoeConfig::default()
    };
    let base = run_plan(&map, &DoeConfig::default()).unwrap();
    let report = run_plan_with(&map, &cfg, &freq).unwrap();
    assert_eq!(
        base.steps[1].key, E4_KEY,
        "plain DOE keeps the larger reach"
    );
    assert_eq!(report.steps[1].key, D4_KEY, "the frequent child wins now");
    assert_eq!(report.summary.freq_records, 3);
    assert!(report.summary.freq_nodes >= 3);
    let d4 = &report.steps[1];
    let pop = (1.0 + 800.0f64).ln() / (1.0 + 1000.0f64).ln();
    let expect = cfg.priority(d4.r_dag, d4.ply) * pop;
    assert!(
        (d4.priority - expect).abs() <= expect * 1e-12,
        "{} vs {}",
        d4.priority,
        expect
    );
}

#[test]
fn branch_novelty_boosts_a_multi_move_frontier_node() {
    // Root: e2e4 30 / d2d4 20. After e2e4 the record is single-move; after
    // d2d4 two moves are kept, so d2d4 is the branching hot spot.
    let e4_fen = Position::start().apply_uci("e2e4").unwrap().to_fen_fields();
    let d4_fen = Position::start().apply_uci("d2d4").unwrap().to_fen_fields();
    let e4_line = format!(
        "{{\"fen\":\"{e4_fen}\",\"evals\":[{{\"pvs\":[{{\"line\":\"e7e5\",\"cp\":0}}],\"depth\":14}}]}}"
    );
    let d4_line = format!(
        "{{\"fen\":\"{d4_fen}\",\"evals\":[{{\"pvs\":[{{\"line\":\"d7d5\",\"cp\":0}},{{\"line\":\"g8f6\",\"cp\":-10}}],\"depth\":14}}]}}"
    );
    let jsonl = format!(
        "{}\n{e4_line}\n{d4_line}\n",
        record(&[("e2e4", 30), ("d2d4", 20)])
    );
    let map = load(jsonl.as_bytes(), 5).unwrap();
    let e4 = key_after("e2e4");
    let d4 = key_after("d2d4");
    let plain = run_plan(&map, &DoeConfig::default()).unwrap();
    assert!(
        plain.steps.iter().position(|s| s.key == e4).unwrap()
            < plain.steps.iter().position(|s| s.key == d4).unwrap()
    );
    let cfg = DoeConfig {
        mode: Mode::FreqNovelty,
        novelty_lambda: 6.0,
        ..DoeConfig::default()
    };
    let report = run_plan_with(&map, &cfg, &FreqTable::default()).unwrap();
    assert_eq!(
        report.summary.branch_nodes, 2,
        "the root and the d4 node branch"
    );
    let evaluated: Vec<u64> = report
        .steps
        .iter()
        .filter(|s| s.status == polywdl::doe::expand::StepStatus::Evaluated)
        .map(|s| s.key)
        .collect();
    assert_eq!(evaluated[0], START_POSITION_KEY);
    assert_eq!(
        evaluated[1], d4,
        "the non-single-move node is explored first"
    );
    let d4_step = report.steps.iter().find(|s| s.key == d4).unwrap();
    let base = cfg.priority(d4_step.r_dag, d4_step.ply);
    assert!((d4_step.priority - base * 3.0).abs() <= base * 1e-12);
}

#[test]
fn cli_freq_novelty_accepts_a_table_and_refuses_bad_combinations() {
    let bin = env!("CARGO_BIN_EXE_polywdl");
    let dir = std::env::temp_dir().join(format!("polywdl_freqnov_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let freq = dir.join("freq.jsonl");
    fs::write(
        &freq,
        "{\"key\":\"463b96181691fc9c\",\"total\":1000,\"moves\":{\"d2d4\":1000}}\n\
         {\"key\":\"830eb9b20758d1de\",\"total\":900}\n",
    )
    .unwrap();
    let plan = dir.join("plan.jsonl");
    let summary = dir.join("summary.json");
    let tasks = dir.join("tasks.jsonl");
    let out = Command::new(bin)
        .args([
            "plan-doe",
            FIXTURE,
            "--profile",
            "tier-s",
            "--max-evals",
            "8",
            "--max-tasks",
            "4",
            "--mode",
            "freq-novelty",
            "--freq",
        ])
        .arg(&freq)
        .args(["--alpha", "0.8", "--lambda", "0.0", "-o"])
        .arg(&plan)
        .arg("--summary")
        .arg(&summary)
        .arg("--tasks")
        .arg(&tasks)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    for needle in [
        "plan-doe: order=doe mode=freq-novelty",
        "alpha=0.8",
        "lambda=0",
        "freq: lines=2 records=2 duplicates=0 skipped=0 max_total=1000",
    ] {
        assert!(stdout.contains(needle), "missing {needle:?} in\n{stdout}");
    }
    let rows = fs::read_to_string(&plan).unwrap();
    let second = rows.lines().nth(1).unwrap();
    assert!(
        second.contains("\"key\":\"0x830eb9b20758d1de\""),
        "{second}"
    );
    let json = fs::read_to_string(&summary).unwrap();
    for needle in [
        "\"mode\": \"freq-novelty\"",
        "\"freq_alpha\": 0.8",
        "\"novelty_lambda\": 0.0",
        "\"freq_records\": 2",
    ] {
        assert!(json.contains(needle), "missing {needle:?} in\n{json}");
    }
    let task_rows = fs::read_to_string(&tasks).unwrap();
    assert_eq!(task_rows.lines().count(), 4);
    assert!(task_rows.lines().next().unwrap().contains("\"priority\":"));
    // Misuse is refused with a reason.
    let bad = Command::new(bin)
        .args(["plan-doe", FIXTURE, "--freq"])
        .arg(&freq)
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("--mode freq-novelty"));
    let bfs = Command::new(bin)
        .args([
            "plan-doe",
            FIXTURE,
            "--mode",
            "freq-novelty",
            "--order",
            "bfs",
        ])
        .output()
        .unwrap();
    assert!(!bfs.status.success());
    let bogus = Command::new(bin)
        .args(["plan-doe", FIXTURE, "--mode", "novelty"])
        .output()
        .unwrap();
    assert!(!bogus.status.success());
}
