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

