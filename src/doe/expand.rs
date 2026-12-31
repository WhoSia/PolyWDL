//! The v0.9 `plan-doe` expansion loop: pop the highest-priority frontier
//! position, weight its eval record, emit its kept entries and push the
//! children through the transposition DAG (reach merge, no re-evaluation).

use crate::doe::config::DoeConfig;
use crate::doe::dag::{ChildEdge, DagNode, NodeStatus, ReachDag};
use crate::doe::evalmap::EvalMap;
use crate::doe::heap::{DoeHeap, FrontierItem};
use crate::fen::Fen;
use crate::movegen::Position;
use crate::weighting::assign_weights;
use crate::zobrist::START_POSITION_KEY;

/// Why a position is listed in the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    /// Popped and evaluated (its entries are in the book).
    Evaluated,
    /// Left in the frontier for the next Stockfish wave.
    Pending,
}

/// One line of the plan, in processing order.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanStep {
    pub rank: usize,
    pub key: u64,
    pub ply: u32,
    pub r_dag: f64,
    pub priority: f64,
    pub status: StepStatus,
    pub entries: usize,
}

/// Whole-run counters and reach diagnostics.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanSummary {
    pub evaluated: usize,
    pub entries_emitted: usize,
    pub unique_keys: usize,
    pub frontier_nodes: usize,
    pub no_record_leaves: usize,
    pub beyond_max_ply: usize,
    pub transposition_edges: usize,
    pub repetition_edges: usize,
    pub frontier_merges: usize,
    pub reused_evaluated: usize,
    pub leaf_merges: usize,
    pub illegal_dropped: usize,
    pub max_ply_reached: u32,
    pub ply_sum_evaluated: u64,
    /// `sum_{ply >= 1} sum_{v at ply} R_dag(v)`: expected book plies played.
    pub expected_book_ply: f64,
    /// Reach probability mass located at each ply.
    pub reach_by_ply: Vec<f64>,
    pub budget_exhausted: bool,
}

impl PlanSummary {
    pub fn mean_eval_ply(&self) -> f64 {
        if self.evaluated == 0 {
            0.0
        } else {
            self.ply_sum_evaluated as f64 / self.evaluated as f64
        }
    }

    /// Share of emitted edges that were transposition duplicates.
    pub fn dedup_rate(&self) -> f64 {
        if self.entries_emitted == 0 {
            0.0
        } else {
            self.transposition_edges as f64 / self.entries_emitted as f64
        }
    }
}

/// The plan: ordered steps plus the summary.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanReport {
    pub config: DoeConfig,
    pub steps: Vec<PlanStep>,
    pub summary: PlanSummary,
}

/// Run the expansion and return the report together with the final DAG.
pub fn expand(map: &EvalMap, cfg: &DoeConfig) -> Result<(PlanReport, ReachDag), String> {
    cfg.validate()?;
    let mut dag = ReachDag::new();
