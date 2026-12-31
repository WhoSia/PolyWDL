//! Configuration and priority formula of the v0.9 drop-out expansion planner.
//!
//! `I(v) = R_dag(v) * B(v) / C(v) * gamma^ply(v)` — the reach probability in
//! the transposition DAG times the expected number of new entries `B` per
//! evaluation, divided by the expected Stockfish evaluation cost `C`, with an
//! optional per-ply discount `gamma` (1.0 = off).

use crate::weighting::WeightConfig;

/// Median SF19 MultiPV5 nodes per position at depth 14 (13-position bench).
pub const BENCH_NODES_D14: f64 = 302_321.0;
/// Median SF19 MultiPV5 nodes per position at depth 16.
pub const BENCH_NODES_D16: f64 = 560_586.0;
/// Median SF19 MultiPV5 nodes per position at depth 18.
pub const BENCH_NODES_D18: f64 = 1_163_353.0;
/// Expected new entries per evaluation (mean kept moves, default rule).
pub const DEFAULT_B_HAT: f64 = 4.23;
/// Depth discount per ply (1.0 = no discount).
pub const DEFAULT_GAMMA: f64 = 1.0;

/// Expansion order: the DOE priority queue or the layer-by-layer BFS baseline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Doe,
    Bfs,
}

impl Order {
    pub fn parse(text: &str) -> Result<Order, String> {
        match text.trim().to_ascii_lowercase().as_str() {
            "doe" => Ok(Order::Doe),
            "bfs" => Ok(Order::Bfs),
            other => Err(format!("unknown order '{other}' (expected doe or bfs)")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Order::Doe => "doe",
            Order::Bfs => "bfs",
        }
    }
}

/// Settings of one `plan-doe` run. `Default` is the v0.2 production weighting
/// (tau 1.0, Δu ≤ 5, Δcp ≤ 150, MultiPV 5, max_ply 30) at depth 14.
#[derive(Clone, Debug, PartialEq)]
pub struct DoeConfig {
    pub weight: WeightConfig,
    pub multipv: usize,
    pub max_ply: u32,
    /// Stop after this many positions were evaluated (`None` = no limit).
    pub max_evals: Option<usize>,
    /// Pending evaluation tasks to list after the run (0 = none).
    pub max_tasks: usize,
    /// Evaluation depth used to look up `C` in the SF19 bench table.
    pub depth: u32,
    pub b_hat: f64,
    pub gamma: f64,
    /// Explicit `C` override (relative or absolute cost; `None` = bench).
    pub c_override: Option<f64>,
    pub order: Order,
}

impl Default for DoeConfig {
    fn default() -> Self {
        Self {
            weight: WeightConfig::default(),
            multipv: crate::weighting::DEFAULT_MULTIPV,
            max_ply: crate::weighting::DEFAULT_MAX_PLY,
            max_evals: None,
            max_tasks: 0,
            depth: 14,
            b_hat: DEFAULT_B_HAT,
