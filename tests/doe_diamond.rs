//! Integration tests for the v0.9 DOE planner on a real transposition diamond
//! (`1.e4 e5 2.Nf3 Nc6` == `1.Nf3 Nc6 2.e4 e5`) over real Polyglot hashes.

use std::collections::HashSet;

use polywdl::doe::config::{DoeConfig, Order};
use polywdl::doe::evalmap::{load, EvalMap};
use polywdl::doe::expand::{expand, PlanStep, StepStatus};
use polywdl::movegen::{parse_uci_move, Position};
use polywdl::polyglot::encode_move;
use polywdl::weighting::assign_weights;
use polywdl::zobrist::START_POSITION_KEY;

const DIAMOND: &str = concat!(
    r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","evals":[{"pvs":[{"line":"e2e4","cp":30},{"line":"d2d4","cp":25},{"line":"g1f3","cp":22},{"line":"c2c4","cp":20},{"line":"b1c3","cp":18}],"knodes":300,"depth":14}]}"#,
    "\n",
    r#"{"fen":"rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1","evals":[{"pvs":[{"line":"e7e5","cp":-25},{"line":"e7e6","cp":-20},{"line":"c7c5","cp":-15},{"line":"b8c6","cp":-10},{"line":"d7d5","cp":-40}],"knodes":300,"depth":14}]}"#,
    "\n",
    r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq - 1 1","evals":[{"pvs":[{"line":"b8c6","cp":-28},{"line":"g8f6","cp":-22},{"line":"d7d5","cp":-18},{"line":"c7c5","cp":-15},{"line":"e7e6","cp":-10}],"knodes":300,"depth":14}]}"#,
    "\n",
    r#"{"fen":"rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2","evals":[{"pvs":[{"line":"g1f3","cp":20},{"line":"b1c3","cp":18},{"line":"d2d4","cp":15},{"line":"f1c4","cp":12},{"line":"f2f4","cp":-50}],"knodes":300,"depth":14}]}"#,
    "\n",
    r#"{"fen":"r1bqkbnr/pppppppp/2n5/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 2 2","evals":[{"pvs":[{"line":"e2e4","cp":30},{"line":"d2d4","cp":25},{"line":"c2c4","cp":20},{"line":"b1c3","cp":18},{"line":"g2g3","cp":12}],"knodes":300,"depth":14}]}"#,
    "\n",
    r#"{"fen":"rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2","evals":[{"pvs":[{"line":"b8c6","cp":-22},{"line":"d7d6","cp":-15},{"line":"g8f6","cp":-12},{"line":"b8a6","cp":-5},{"line":"f8c5","cp":-30}],"knodes":300,"depth":14}]}"#,
    "\n",
    r#"{"fen":"r1bqkbnr/pppppppp/2n5/8/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 0 2","evals":[{"pvs":[{"line":"e7e5","cp":-25},{"line":"e7e6","cp":-20},{"line":"c7c5","cp":-15},{"line":"d7d5","cp":-40},{"line":"g8f6","cp":-10}],"knodes":300,"depth":14}]}"#,
    "\n",
    r#"{"fen":"r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3","evals":[{"pvs":[{"line":"f1b5","cp":10},{"line":"f1c4","cp":5},{"line":"d2d4","cp":0},{"line":"b1c3","cp":-5},{"line":"d2d3","cp":-20}],"knodes":300,"depth":14}]}"#,
    "\n"
);

fn key_after(moves: &str) -> u64 {
    let mut pos = Position::start();
    for token in moves.split_whitespace() {
        pos = pos.apply_uci(token).unwrap();
    }
    pos.zobrist()
}

fn mv_of(uci: &str) -> u16 {
    let mv = parse_uci_move(uci).unwrap();
    encode_move(mv.from, mv.to, mv.promo as u16)
}

/// Book probability `q(m | position)` of a kept move in the fixture.
fn q(map: &EvalMap, cfg: &DoeConfig, at: &str, uci: &str) -> f64 {
    let rec = map.get(key_after(at)).expect("record");
    let out = assign_weights(rec.material, &rec.candidates, &cfg.weight);
    let w = out
        .moves
        .iter()
        .find(|m| m.mv == mv_of(uci))
        .expect("kept move")
        .weight;
    w as f64 / cfg.weight.quant_sum as f64
}

#[test]
fn diamond_reach_merges_both_paths_and_evaluates_the_key_once() {
    let map = load(DIAMOND.as_bytes(), 5).unwrap();
    let cfg = DoeConfig::default();
    let (report, dag) = expand(&map, &cfg).unwrap();
    let x = key_after("e2e4 e7e5 g1f3 b8c6");
    assert_eq!(x, key_after("g1f3 b8c6 e2e4 e7e5"));
    let via_e4 = q(&map, &cfg, "", "e2e4")
        * q(&map, &cfg, "e2e4", "e7e5")
        * q(&map, &cfg, "e2e4 e7e5", "g1f3")
        * q(&map, &cfg, "e2e4 e7e5 g1f3", "b8c6");
    let via_nf3 = q(&map, &cfg, "", "g1f3")
        * q(&map, &cfg, "g1f3", "b8c6")
        * q(&map, &cfg, "g1f3 b8c6", "e2e4")
        * q(&map, &cfg, "g1f3 b8c6 e2e4", "e7e5");
    let node = &dag.nodes[&x];
    assert_eq!(node.ply, 4);
    assert!(
        (node.r - (via_e4 + via_nf3)).abs() < 1e-12,
        "{} vs {}",
        node.r,
        via_e4 + via_nf3
    );
    assert!(node.r > via_e4 && node.r > via_nf3, "both legs contribute");
    let steps_x: Vec<&PlanStep> = report
        .steps
        .iter()
        .filter(|s| s.key == x && s.status == StepStatus::Evaluated)
        .collect();
    assert_eq!(steps_x.len(), 1, "the diamond is evaluated exactly once");
    let evaluated: HashSet<u64> = report
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Evaluated)
        .map(|s| s.key)
        .collect();
    assert_eq!(evaluated.len(), report.summary.evaluated);
    assert_eq!(report.summary.transposition_edges, 1);
    assert_eq!(
        report.summary.reused_evaluated + report.summary.frontier_merges,
        1
    );
    assert!((report.summary.reach_by_ply[1] - 1.0).abs() < 1e-12);
    assert!(!report.summary.budget_exhausted);
}

#[test]
fn priority_pops_the_root_then_the_highest_reach_child() {
    let map = load(DIAMOND.as_bytes(), 5).unwrap();
    let cfg = DoeConfig::default();
    let report = polywdl::doe::expand::run_plan(&map, &cfg).unwrap();
    assert_eq!(report.steps[0].key, START_POSITION_KEY);
    assert_eq!(report.steps[0].ply, 0);
    assert!(report.steps[0].status == StepStatus::Evaluated);
    assert_eq!(report.steps[1].key, key_after("e2e4"));
    for step in report
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Evaluated)
    {
        assert_eq!(step.priority, cfg.priority(step.r_dag, step.ply));
    }
}

#[test]
fn eval_budget_stops_the_run_and_lists_pending_tasks_in_priority_order() {
    let map = load(DIAMOND.as_bytes(), 5).unwrap();
    let cfg = DoeConfig {
        max_evals: Some(2),
        max_tasks: 3,
        ..DoeConfig::default()
    };
    let report = polywdl::doe::expand::run_plan(&map, &cfg).unwrap();
    assert_eq!(report.summary.evaluated, 2);
    assert!(report.summary.budget_exhausted);
    let pending: Vec<&PlanStep> = report
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Pending)
        .collect();
    assert_eq!(pending.len(), 3);
    assert!(pending.windows(2).all(|w| w[0].priority >= w[1].priority));
    assert!(report
        .steps
        .iter()
        .enumerate()
        .all(|(i, s)| s.rank == i + 1));
}

#[test]
fn pending_tasks_never_pass_the_max_ply_boundary() {
    let map = load(DIAMOND.as_bytes(), 5).unwrap();
    let cfg = DoeConfig {
        max_ply: 2,
        max_evals: Some(3),
        max_tasks: 100,
        ..DoeConfig::default()
    };
    let report = polywdl::doe::expand::run_plan(&map, &cfg).unwrap();
    assert_eq!(report.summary.evaluated, 3);
    assert!(report.summary.budget_exhausted);
    let pending: Vec<&PlanStep> = report
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Pending)
        .collect();
    assert!(!pending.is_empty());
    // A position at max_ply is never expanded by build-book pass 2, so it
    // cannot become a book position and must not be listed as a task.
    assert!(
        pending.iter().all(|s| s.ply < 2),
        "boundary node leaked: {:?}",
        pending.iter().map(|s| s.ply).collect::<Vec<_>>()
    );
    assert_eq!(pending.len(), report.tasks.len());
    assert!(report.tasks.iter().all(|t| t.ply < 2));
}

#[test]
fn bfs_order_is_layerwise_and_every_run_is_deterministic() {
    let map = load(DIAMOND.as_bytes(), 5).unwrap();
    let cfg = DoeConfig {
        order: Order::Bfs,
        ..DoeConfig::default()
    };
    let a = polywdl::doe::expand::run_plan(&map, &cfg).unwrap();
    let b = polywdl::doe::expand::run_plan(&map, &cfg).unwrap();
    assert_eq!(a, b);
    let plies: Vec<u32> = a
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Evaluated)
        .map(|s| s.ply)
        .collect();
    assert!(plies.windows(2).all(|w| w[0] <= w[1]), "{plies:?}");
    let doe = polywdl::doe::expand::run_plan(&map, &DoeConfig::default()).unwrap();
    assert_eq!(doe.summary.evaluated, a.summary.evaluated);
}

#[test]
fn gamma_discounts_deeper_priorities_by_gamma_to_the_ply() {
    let map = load(DIAMOND.as_bytes(), 5).unwrap();
    let cfg = DoeConfig {
        gamma: 0.25,
        ..DoeConfig::default()
    };
    let report = polywdl::doe::expand::run_plan(&map, &cfg).unwrap();
    for step in report
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Evaluated)
    {
        let base = step.r_dag * cfg.b_hat / cfg.cost();
        assert!((step.priority - base * 0.25f64.powi(step.ply as i32)).abs() <= base * 1e-12);
    }
    let deep = report.steps.iter().find(|s| s.ply > 0).unwrap();
    let root = &report.steps[0];
    assert!(deep.priority < root.priority);
}
