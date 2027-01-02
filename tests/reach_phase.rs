//! Reach-phase tests: the pure reach/tunnel/phase API through the public
//! crate, the `plan-lanes` CLI, and the legacy invariance guard (default
//! `build-book` / `plan-doe` output hashes are unchanged).

use std::fs;
use std::process::Command;

use polywdl::sha256::sha256_hex;

use polywdl::doe::config::{DoeConfig, Mode};
use polywdl::doe::dag::{ChildEdge, DagNode, NodeStatus, ReachDag};
use polywdl::doe::evalmap::{load, EvalMap, EvalRecord};
use polywdl::doe::freq::FreqTable;
use polywdl::polyglot::move_to_uci;
use polywdl::reach::{
    log_reach, log_score, log_sum_exp, plan_lanes, sharpness, tunnel_from, wdl_gap_u, LaneConfig,
    Phase, PhaseCounts, TaskReason, TaskSource, TunnelConfig, OPENING_MAX_PLY,
};
use polywdl::reach_json::tunnel_task_count;
use polywdl::weighting::{expected_score_u, Candidate, WeightConfig};
use polywdl::zobrist::hash_fen_str;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/fixtures/lichess_v02_sample.jsonl"
);
const LINE_TSV: &str = include_str!("../fixtures/capture_line.tsv");

/// SHA-256 of the default `build-book` output on the v0.2 fixture, recorded
/// from the v0.9.5 code before the reach-phase work.
const LEGACY_BOOK_SHA: &str = "d9630c0feac063b2cdc864b42f9c9a55bf9e4c9e7ad5a5814f03610ae053c809";
/// SHA-256 of the default `plan-doe --max-tasks 50` plan and summary. The
/// summary embeds the crate version, so its hash is taken with the version
/// token masked (see `mask_version`); a release bump never breaks the guard.
const LEGACY_PLAN_SHA: &str = "334afb2090fc89940cb93867ddb6f072d60e8d38e32397efd2da12b1bb040b90";
const LEGACY_SUMMARY_SHA: &str = "6f5f6645f6d2353d57cdc7fed9ed706ee1eca53c402a335431d13656dfc0e22b";

/// Replace the value of the top-level `"version"` token with `x` so the
/// summary hash pins everything except the crate version.
fn mask_version(text: &str) -> String {
    let needle = "\"version\": \"";
    let Some(start) = text.find(needle) else {
        return text.to_string();
    };
    let from = start + needle.len();
    let Some(len) = text[from..].find('"') else {
        return text.to_string();
    };
    format!("{}x{}", &text[..from], &text[from + len..])
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("polywdl_{tag}_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Eval JSONL of the capture line: the line move (cp 0) plus the quiet
/// alternative (cp -20), converted to White point of view.
fn write_line_evals(path: &std::path::Path, last_ply: u32) {
    let mut text = String::new();
    for line in LINE_TSV
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let ply: u32 = f[0].parse().unwrap();
        if ply > last_ply {
            continue;
        }
        let white = f[1].split_whitespace().nth(1) == Some("w");
        let mut pvs = vec![format!("{{\"line\":\"{}\",\"cp\":0}}", f[2])];
        if f[3] != "-" {
            let cp = if white { -20 } else { 20 };
            pvs.push(format!("{{\"line\":\"{}\",\"cp\":{cp}}}", f[3]));
        }
        text.push_str(&format!(
            "{{\"fen\":\"{} 0 1\",\"evals\":[{{\"pvs\":[{}],\"knodes\":100,\"depth\":14}}]}}\n",
            f[1],
            pvs.join(",")
        ));
    }
    fs::write(path, text).unwrap();
}

#[test]
fn legacy_build_book_hash_is_unchanged() {
    let dir = temp_dir("legacy_book");
    let book = dir.join("book.bin");
    let manifest = dir.join("book.manifest.json");
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .args(["build-book", FIXTURE, "-o"])
        .arg(&book)
        .arg("--manifest")
        .arg(&manifest)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = fs::read(&book).unwrap();
    assert_eq!(sha256_hex(&bytes), LEGACY_BOOK_SHA);
    assert_eq!(bytes.len(), 2080);
}

#[test]
fn legacy_plan_doe_plan_and_summary_hashes_are_unchanged() {
    let dir = temp_dir("legacy_plan");
    let plan = dir.join("plan.jsonl");
    let summary = dir.join("summary.json");
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .args(["plan-doe", FIXTURE, "--max-tasks", "50", "-o"])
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
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("plan-doe: order=doe mode=doe"));
    assert_eq!(sha256_hex(&fs::read(&plan).unwrap()), LEGACY_PLAN_SHA);
    let summary_text = fs::read_to_string(&summary).unwrap();
    let masked = mask_version(&summary_text);
    assert_ne!(masked, summary_text, "summary has no version token");
    assert_eq!(sha256_hex(masked.as_bytes()), LEGACY_SUMMARY_SHA);
}

#[test]
fn cli_plan_lanes_writes_lanes_tunnels_and_the_phase_summary() {
    let dir = temp_dir("plan_lanes");
    let master = dir.join("master.jsonl");
    write_line_evals(&master, 46);
    let plan = dir.join("lanes.json");
    let summary = dir.join("lanes.summary.json");
    let out = Command::new(env!("CARGO_BIN_EXE_polywdl"))
        .arg("plan-lanes")
        .arg(&master)
        .arg("--out")
        .arg(&plan)
        .arg("--summary")
        .arg(&summary)
        .args([
            "--mode",
            "freq-novelty",
            "--max-ply",
            "50",
            "--endgame-pieces",
            "12",
            "--endgame-max-ply",
            "120",
            "--endgame-boost",
            "2.0",
            "--tunnel-anchors",
            "3",
            "--tunnel-beam",
            "2",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout
        .lines()
        .find(|l| l.starts_with("plan-lanes:"))
        .unwrap();
    assert!(line.contains("mode=freq-novelty"), "{line}");

    let plan_text = fs::read_to_string(&plan).unwrap();
    assert!(plan_text.starts_with("{\n \"schema\":\"polywdl.lanes.v1\""));
    for lane in ["opening", "middlegame", "endgame"] {
        assert!(plan_text.contains(&format!("{lane}\":")), "{lane}");
        let reported: usize = line
            .split(&format!("{lane}="))
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(reported > 0, "{lane} lane is empty: {line}");
        assert_eq!(
            plan_text.matches(&format!("\"lane\":\"{lane}\"")).count(),
            reported,
            "{lane} task count"
        );
    }
    assert!(plan_text.contains("\"reached\":true"));
    assert!(plan_text.contains("\"capture\":true"));

    let summary_text = fs::read_to_string(&summary).unwrap();
    assert!(summary_text.contains("\"schema\": \"polywdl.lanes.v1\""));
    assert!(
        summary_text.contains("\"phase_counts\":{\"opening\":48,\"middlegame\":25,\"endgame\":21}")
    );
    assert!(summary_text.contains("\"min_pieces\":11"));
    assert!(summary_text.contains("\"max_ply_seen\":47"));
    assert!(summary_text.contains("\"tunnels\":{\"anchors\":3,\"reached\":3,\"tasks\":0}"));
}

#[test]
fn cli_plan_lanes_rejects_bad_options() {
    let dir = temp_dir("plan_lanes_bad");
    let master = dir.join("master.jsonl");
    write_line_evals(&master, 30);
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_polywdl"))
            .arg("plan-lanes")
            .arg(&master)
            .args(args)
            .output()
            .unwrap()
    };
    let out = run(&["--tunnel-beam", "0"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--tunnel-beam"));
    let out = run(&["--gap-scale", "0"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--gap-scale"));
    let out = run(&["--mode", "doe", "--freq", "x.jsonl"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--freq needs --mode freq-novelty"));
    let out = run(&["--bogus"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown argument '--bogus'"));
}

// ---- reach core: log reach, gap/sharpness, phases, tunnel, plan_lanes ----

#[derive(Clone, Debug)]
struct LineRow {
    ply: u32,
    fen: String,
    mv: String,
    alt: String,
    white: bool,
}

fn line_rows() -> Vec<LineRow> {
    LINE_TSV
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let fen = f[1].to_string();
            let white = fen.split_whitespace().nth(1) == Some("w");
            LineRow {
                ply: f[0].parse().unwrap(),
                fen,
                mv: f[2].to_string(),
                alt: f[3].to_string(),
                white,
            }
        })
        .collect()
}

/// One Lichess-schema eval line; `moves` are side-to-move centipawns.
fn eval_record(fen: &str, white: bool, moves: &[(&str, i32)], depth: i32) -> String {
    let pvs: Vec<String> = moves
        .iter()
        .map(|(m, cp)| {
            let wcp = if white { *cp } else { -*cp };
            format!("{{\"line\":\"{m}\",\"cp\":{wcp}}}")
        })
        .collect();
    format!(
        "{{\"fen\":\"{fen} 0 1\",\"evals\":[{{\"pvs\":[{}],\"knodes\":100,\"depth\":{depth}}}]}}",
        pvs.join(",")
    )
}

/// Eval map of the given line rows: the line move (cp 0) and optionally
/// the quiet alternative (cp -20), both from the side to move.
fn chain_map(rows: &[LineRow], with_alt: bool, depth: i32) -> EvalMap {
    let mut text = String::new();
    for r in rows {
        let mut moves: Vec<(&str, i32)> = vec![(r.mv.as_str(), 0)];
        if with_alt && r.alt != "-" {
            moves.push((r.alt.as_str(), -20));
        }
        text.push_str(&eval_record(&r.fen, r.white, &moves, depth));
        text.push('\n');
    }
    load(text.as_bytes(), 5).expect("eval map")
}

fn chain_map_range(rows: &[LineRow], lo: u32, hi: u32, with_alt: bool, depth: i32) -> EvalMap {
    let seed: Vec<LineRow> = rows
        .iter()
        .filter(|r| (lo..=hi).contains(&r.ply))
        .cloned()
        .collect();
    chain_map(&seed, with_alt, depth)
}

fn key_of(fen: &str) -> u64 {
    hash_fen_str(fen).expect("fen hashes")
}

fn doe_cfg() -> DoeConfig {
    DoeConfig {
        mode: Mode::FreqNovelty,
        max_ply: 50,
        endgame_pieces: 12,
        endgame_max_ply: 120,
        endgame_boost: 2.0,
        ..DoeConfig::default()
    }
}

#[test]
fn phase_classifies_material_first_then_opening_by_ply() {
    assert_eq!(Phase::classify(0, 32, 12), Phase::Opening);
    assert_eq!(Phase::classify(24, 13, 12), Phase::Opening);
    assert_eq!(Phase::classify(25, 13, 12), Phase::Middlegame);
    assert_eq!(Phase::classify(25, 12, 12), Phase::Endgame);
    assert_eq!(Phase::classify(10, 8, 12), Phase::Endgame);
    assert_eq!(Phase::classify(30, 32, 0), Phase::Middlegame);
    assert_eq!(Phase::classify(10, 8, 0), Phase::Opening);
    let mut c = PhaseCounts::default();
    c.add(Phase::Opening);
    c.add(Phase::Middlegame);
    c.add(Phase::Endgame);
    c.add(Phase::Endgame);
    assert_eq!(
        (c.opening, c.middlegame, c.endgame, c.total()),
        (1, 1, 2, 4)
    );
    assert_eq!(c.get(Phase::Endgame), 2);
    assert_eq!(
        Phase::ALL.map(Phase::name),
        ["opening", "middlegame", "endgame"]
    );
}

#[test]
fn wdl_gap_is_best_minus_second_and_sharpness_prefers_small_gaps() {
    let weight = WeightConfig::default();
    let rec = EvalRecord {
        fen: String::new(),
        material: 78,
        depth: 14,
        candidates: vec![
            Candidate::new(1, 19),
            Candidate::new(2, 15),
            Candidate::new(3, 14),
        ],
    };
    let gap = wdl_gap_u(&rec, &weight).unwrap();
    let expect = expected_score_u(19, 78, weight.model) - expected_score_u(15, 78, weight.model);
    assert!((gap - expect).abs() < 1e-12);
    assert!(gap > 0.0);
    let shuffled = EvalRecord {
        candidates: vec![
            Candidate::new(3, 14),
            Candidate::new(1, 19),
            Candidate::new(2, 15),
        ],
        ..rec.clone()
    };
    assert!((wdl_gap_u(&shuffled, &weight).unwrap() - gap).abs() < 1e-12);
    let forced = EvalRecord {
        candidates: vec![Candidate::new(1, 19)],
        ..rec.clone()
    };
    assert_eq!(wdl_gap_u(&forced, &weight), None);

    let tight = sharpness(Some(0.0), 1.0);
    let mid = sharpness(Some(gap), 1.0);
    let loose = sharpness(Some(5.0), 1.0);
    assert_eq!(tight, 1.0);
    assert!(tight > mid && mid > loose && loose > 0.0);
    assert_eq!(sharpness(None, 1.0), 0.0);
    assert_eq!(sharpness(Some(f64::NAN), 1.0), 0.0);

    assert_eq!(log_score(-1.0, 0.0), f64::NEG_INFINITY);
    assert_eq!(log_score(f64::NEG_INFINITY, 0.5), f64::NEG_INFINITY);
    assert_eq!(log_score(-1.0, 1.0), -1.0);
    assert!(log_score(-1.0, mid) > log_score(-2.0, mid));
}

#[test]
fn log_sum_exp_never_underflows_and_is_the_log_of_the_sum() {
    assert_eq!(log_sum_exp(f64::NEG_INFINITY, -3.0), -3.0);
    assert_eq!(log_sum_exp(-3.0, f64::NEG_INFINITY), -3.0);
    let expect = ((-1.0f64).exp() + (-2.0f64).exp()).ln();
    assert!((log_sum_exp(-1.0, -2.0) - expect).abs() < 1e-12);
    assert!((log_sum_exp(-2.0, -1.0) - expect).abs() < 1e-12);
    assert!((log_sum_exp(-2000.0, -2000.0) - (-2000.0 + 2.0f64.ln())).abs() < 1e-9);
    assert!(log_sum_exp(-40000.0, -40000.0).is_finite());
}

fn dag_node(key: u64, ply: u32, status: NodeStatus, edges: Vec<ChildEdge>) -> DagNode {
    DagNode {
        key,
        ply,
        r: 0.0,
        version: 0,
        status,
        no_record: false,
        edges,
        freq_total: 0,
        pop: 0.0,
        branch: false,
        mismatch: 0.0,
        pieces: 0,
    }
}

fn edge(mv: u16, key: u64, q: f64) -> ChildEdge {
    ChildEdge { mv, key, q }
}

#[test]
fn log_reach_merges_transpositions_in_log_space() {
    let mut dag = ReachDag::new();
    // root -> 10 (0.6), root -> 20 (0.4); 10 -> 30 (0.5), 10 -> 31 (0.5);
    // 20 -> 30 (0.8), 20 -> 32 (0.2): R(30) = 0.3 + 0.32 = 0.62.
    dag.nodes.insert(
        1,
        dag_node(
            1,
            0,
            NodeStatus::Expanded,
            vec![edge(1, 10, 0.6), edge(2, 20, 0.4)],
        ),
    );
    dag.nodes.insert(
        10,
        dag_node(
            10,
            1,
            NodeStatus::Expanded,
            vec![edge(3, 30, 0.5), edge(4, 31, 0.5)],
        ),
    );
    dag.nodes.insert(
        20,
        dag_node(
            20,
            1,
            NodeStatus::Expanded,
            vec![edge(5, 30, 0.8), edge(6, 32, 0.2)],
        ),
    );
    for key in [30u64, 31, 32] {
        dag.nodes
            .insert(key, dag_node(key, 2, NodeStatus::Frontier, Vec::new()));
    }
    let lr = log_reach(&dag, 1);
    assert_eq!(lr[&1], 0.0);
    assert!((lr[&10] - 0.6f64.ln()).abs() < 1e-12);
    assert!((lr[&20] - 0.4f64.ln()).abs() < 1e-12);
    assert!((lr[&30] - 0.62f64.ln()).abs() < 1e-12);
    assert!((lr[&31] - 0.3f64.ln()).abs() < 1e-12);
    assert!((lr[&32] - 0.08f64.ln()).abs() < 1e-12);
    assert!((lr[&30].exp() - 0.62).abs() < 1e-12);
}

#[test]
fn log_reach_stays_finite_where_the_linear_product_underflows() {
    let mut dag = ReachDag::new();
    let depth = 400u32;
    for ply in 0..depth {
        dag.nodes.insert(
            u64::from(ply) + 1,
            dag_node(
                u64::from(ply) + 1,
                ply,
                NodeStatus::Expanded,
                vec![edge(1, u64::from(ply) + 2, 1e-4)],
            ),
        );
    }
    dag.nodes.insert(
        u64::from(depth) + 1,
        dag_node(401, depth, NodeStatus::Frontier, Vec::new()),
    );
    assert_eq!(
        1e-4f64.powi(depth as i32),
        0.0,
        "the linear product underflows"
    );
    let lr = log_reach(&dag, 1);
    let deep = lr[&401];
    assert!(deep.is_finite());
    let expect = f64::from(depth) * 1e-4f64.ln();
    assert!((deep - expect).abs() < 1e-6);
    assert_eq!(deep.exp(), 0.0);
}

#[test]
fn tunnel_descends_capture_first_to_the_endgame() {
    let rows = line_rows();
    let map = chain_map_range(&rows, 25, 36, false, 14);
    let anchor = &rows[25];
    let anchor_key = key_of(&anchor.fen);
    let cfg = TunnelConfig {
        endgame_pieces: 12,
        beam: 2,
        max_steps: 64,
        min_depth: 0,
    };
    let t = tunnel_from(
        &map,
        &WeightConfig::default(),
        anchor_key,
        &anchor.fen,
        anchor.ply,
        -1.5,
        &cfg,
    );
    assert!(t.reached, "the chain ends at 12 pieces");
    assert!(t.tasks.is_empty());
    assert_eq!(
        (t.anchor_key, t.anchor_ply, t.anchor_pieces),
        (anchor_key, 25, 19)
    );
    assert_eq!(t.path.first().unwrap().key, anchor_key);
    assert_eq!(t.path.first().unwrap().log_r, -1.5);
    let pieces: Vec<u32> = t.path.iter().map(|s| s.pieces).collect();
    assert!(
        pieces.windows(2).all(|w| w[1] <= w[0]),
        "pieces must not rise: {pieces:?}"
    );
    assert_eq!(pieces.first(), Some(&19));
    assert_eq!(pieces.last(), Some(&12));
    assert!(t.path.iter().filter(|s| s.capture).count() >= 5);
    assert!(t
        .path
        .windows(2)
        .all(|w| w[1].ply == w[0].ply + 1 && w[1].mv.is_some()));
    assert_eq!(t.path.len(), 13, "plies 25..37 inclusive");
}

#[test]
fn tunnel_prefers_a_capture_over_a_higher_weighted_quiet_move() {
    let rows = line_rows();
    // Ply 36 (white, 13 pieces): the capture f2e3 drops to 12 pieces but a
    // quiet move is the better-scored PV1. The tunnel still takes the capture.
    let r = &rows[36];
    let white = r.white;
    let text = eval_record(
        &r.fen,
        white,
        &[(r.alt.as_str(), 30), (r.mv.as_str(), 0)],
        14,
    );
    let map = load(text.as_bytes(), 5).unwrap();
    let cfg = TunnelConfig {
        endgame_pieces: 12,
        beam: 1,
        max_steps: 8,
        min_depth: 0,
    };
    let t = tunnel_from(
        &map,
        &WeightConfig::default(),
        key_of(&r.fen),
        &r.fen,
        r.ply,
        0.0,
        &cfg,
    );
    assert!(t.reached);
    assert_eq!(t.path.len(), 2);
    let step = t.path.last().unwrap();
    assert!(step.capture);
    assert_eq!(step.pieces, 12);
    assert_eq!(move_to_uci(step.mv.unwrap()), r.mv);
}

#[test]
fn tunnel_tasks_are_the_deepest_blocked_positions_and_respect_the_beam() {
    let rows = line_rows();
    // Records stop at ply 35: the descent from ply 25 blocks at ply 36.
    let map = chain_map_range(&rows, 25, 35, false, 14);
    let anchor = &rows[25];
    let anchor_key = key_of(&anchor.fen);
    let narrow = TunnelConfig {
        endgame_pieces: 12,
        beam: 1,
        max_steps: 64,
        min_depth: 0,
    };
    let t = tunnel_from(
        &map,
        &WeightConfig::default(),
        anchor_key,
        &anchor.fen,
        anchor.ply,
        0.0,
        &narrow,
    );
    assert!(!t.reached);
    assert_eq!(t.tasks.len(), 1);
    assert_eq!(t.tasks[0].ply, 36);
    assert_eq!(t.tasks[0].pieces, 13);
    assert_eq!(t.tasks[0].reason, TaskReason::Missing);
    assert_eq!(t.path.last().unwrap().key, t.tasks[0].key);
    assert_eq!(t.path.len(), 12, "plies 25..36");

    // Two kept moves per node and beam 2: the quiet alternative of ply 35
    // is the second task; both are the children of the deepest position.
    let wide_map = chain_map_range(&rows, 25, 35, true, 14);
    let wide = TunnelConfig { beam: 2, ..narrow };
    let t2 = tunnel_from(
        &wide_map,
        &WeightConfig::default(),
        anchor_key,
        &anchor.fen,
        anchor.ply,
        0.0,
        &wide,
    );
    assert!(!t2.reached);
    assert_eq!(t2.tasks.len(), 2);
    assert!(t2
        .tasks
        .iter()
        .all(|x| x.ply == 36 && x.reason == TaskReason::Missing));
    assert_eq!(t2.path.len(), 12);
    assert_eq!(t2.tasks[0].key, t2.path.last().unwrap().key);
    assert_ne!(t2.tasks[0].key, t2.tasks[1].key);
}

#[test]
fn a_shallow_record_is_a_reevaluation_task_and_stops_the_tunnel() {
    let rows = line_rows();
    let map = chain_map_range(&rows, 25, 36, false, 10);
    let anchor = &rows[25];
    let cfg = TunnelConfig {
        endgame_pieces: 12,
        beam: 2,
        max_steps: 64,
        min_depth: 16,
    };
    let t = tunnel_from(
        &map,
        &WeightConfig::default(),
        key_of(&anchor.fen),
        &anchor.fen,
        anchor.ply,
        0.0,
        &cfg,
    );
    assert!(!t.reached);
    assert_eq!(t.tasks.len(), 1);
    assert_eq!(t.tasks[0].reason, TaskReason::Shallow);
    assert_eq!(t.tasks[0].key, key_of(&anchor.fen));
    assert_eq!(t.path.len(), 1, "the path stops at the anchor itself");
}

#[test]
fn plan_lanes_fills_all_three_lanes_and_counts_phases() {
    let rows = line_rows();
    let map = chain_map_range(&rows, 0, 46, true, 14);
    let lc = LaneConfig {
        tunnel_anchors: 3,
        tunnel_beam: 2,
        ..LaneConfig::default()
    };
    let plan = plan_lanes(&map, &doe_cfg(), &FreqTable::default(), &lc).unwrap();
    let p = &plan.phase_counts;
    assert!(p.opening > 0 && p.middlegame > 0 && p.endgame > 0, "{p:?}");
    assert_eq!(p.total(), plan.nodes);
    assert_eq!(plan.min_pieces, 11, "ply 47 follows the ply-46 capture");
    assert_eq!(plan.max_ply_seen, 47);
    assert!(!plan.opening.is_empty());
    assert!(!plan.middlegame.is_empty());
    assert!(!plan.endgame.is_empty());
    assert!(plan.opening.iter().all(|t| t.ply <= OPENING_MAX_PLY));
    assert!(plan
        .middlegame
        .iter()
        .all(|t| t.ply > OPENING_MAX_PLY && t.pieces > 12));
    assert!(plan.endgame.iter().any(|t| t.phase == Phase::Endgame));
    assert!(plan
        .opening
        .windows(2)
        .all(|w| w[0].priority >= w[1].priority));
    assert!(plan.middlegame.windows(2).all(|w| w[0].score >= w[1].score));
    assert_eq!(plan.anchors, 3);
    assert_eq!(plan.tunnels.len(), 3);
    assert!(plan.tunnels.iter().all(|t| t.reached));
    assert_eq!(plan.tunnels_reached, 3);
    assert!(plan
        .endgame
        .iter()
        .all(|t| t.source == TaskSource::Frontier));
}

#[test]
fn plan_lanes_routes_tunnel_tasks_to_the_endgame_lane() {
    let rows = line_rows();
    // The chain stops at ply 35 (13 pieces): no endgame node exists yet.
    let map = chain_map_range(&rows, 0, 35, true, 14);
    let lc = LaneConfig {
        tunnel_anchors: 2,
        tunnel_beam: 2,
        ..LaneConfig::default()
    };
    let plan = plan_lanes(&map, &doe_cfg(), &FreqTable::default(), &lc).unwrap();
    assert_eq!(plan.phase_counts.endgame, 0);
    assert!(!plan.tunnels.is_empty());
    assert!(plan
        .tunnels
        .iter()
        .all(|t| !t.reached && !t.tasks.is_empty()));
    assert!(plan.endgame.iter().any(|t| t.source == TaskSource::Tunnel));
    let first = &plan.endgame[0];
    assert_eq!(first.source, TaskSource::Tunnel);
    assert!(first.anchor_key.is_some());
    assert_eq!(first.ply, 36);
    assert_eq!(
        plan.endgame.len(),
        2,
        "the two anchors share two blocked positions"
    );
    assert!(
        plan.tunnels.iter().all(|t| t.tasks.len() == 2),
        "per-tunnel tasks stay"
    );
    assert_eq!(plan.tunnels_reached, 0);
}

#[test]
fn tunnel_tasks_are_deduped_across_anchors() {
    let rows = line_rows();
    // Eight anchors, beam 2: every anchor blocks on the same two positions.
    let map = chain_map_range(&rows, 0, 35, true, 14);
    let lc = LaneConfig {
        tunnel_anchors: 8,
        tunnel_beam: 2,
        ..LaneConfig::default()
    };
    let plan = plan_lanes(&map, &doe_cfg(), &FreqTable::default(), &lc).unwrap();
    assert_eq!(plan.tunnels.len(), 8);
    assert!(plan.tunnels.iter().all(|t| t.tasks.len() == 2));
    let keys: std::collections::HashSet<u64> = plan.endgame.iter().map(|t| t.key).collect();
    assert_eq!(
        plan.endgame.len(),
        2,
        "one endgame task per distinct blocked position"
    );
    assert_eq!(keys.len(), 2);
    assert!(plan.endgame.iter().all(|t| t.source == TaskSource::Tunnel));
    assert_eq!(
        tunnel_task_count(&plan),
        2,
        "summary.tunnels.tasks is the distinct count"
    );
}

#[test]
fn min_pieces_follows_the_tunnel_frontier_past_the_ply_cap() {
    let rows = line_rows();
    let map = chain_map_range(&rows, 0, 35, true, 14);
    let mut cfg = doe_cfg();
    cfg.max_ply = 30; // the DAG stops at ply 30 (16+ pieces); the tunnel goes on
    let lc = LaneConfig {
        tunnel_anchors: 8,
        tunnel_beam: 2,
        ..LaneConfig::default()
    };
    let plan = plan_lanes(&map, &cfg, &FreqTable::default(), &lc).unwrap();
    assert_eq!(plan.max_ply_seen, 30);
    assert_eq!(plan.phase_counts.endgame, 0);
    assert_eq!(plan.endgame.len(), 2);
    assert!(plan.endgame.iter().all(|t| t.ply == 36 && t.pieces == 13));
    assert_eq!(
        plan.min_pieces, 13,
        "tunnel tasks lower min_pieces past the DAG cap"
    );
}
