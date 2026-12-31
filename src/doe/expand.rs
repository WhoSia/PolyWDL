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
    let mut heap = DoeHeap::new();
    heap.push(dag.insert_root(START_POSITION_KEY, cfg));
    let mut steps: Vec<PlanStep> = Vec::new();
    let mut evaluated = 0usize;
    let mut entries_emitted = 0usize;
    let mut beyond_max_ply = 0usize;
    let mut illegal_dropped = 0usize;
    let mut ply_sum_evaluated = 0u64;
    let mut budget_exhausted = false;
    loop {
        if cfg.max_evals.is_some_and(|m| evaluated >= m) {
            budget_exhausted = true;
            break;
        }
        let Some(item) = heap.pop() else {
            break;
        };
        if !dag.is_current(&item) {
            continue; // stale snapshot: a later merge refreshed the priority
        }
        let Some(rec) = map.records.get(&item.key) else {
            dag.mark_leaf(item.key, true);
            continue;
        };
        if item.ply >= cfg.max_ply {
            dag.mark_leaf(item.key, false);
            beyond_max_ply += 1;
            continue;
        }
        let fen = Fen::parse(&rec.fen).map_err(|e| format!("stored FEN: {e}"))?;
        let position = Position::from_fen(&fen);
        let outcome = assign_weights(rec.material, &rec.candidates, &cfg.weight);
        let mut edges: Vec<ChildEdge> = Vec::with_capacity(outcome.moves.len());
        for m in &outcome.moves {
            match position.apply_polyglot(m.mv) {
                Ok(child) => edges.push(ChildEdge {
                    mv: m.mv,
                    key: child.zobrist(),
                    q: m.weight as f64 / cfg.weight.quant_sum as f64,
                }),
                Err(_) => illegal_dropped += 1,
            }
        }
        let r_dag = dag.nodes[&item.key].r;
        let entries = edges.len();
        let child_ply = item.ply + 1;
        dag.mark_expanded(item.key, edges.clone());
        evaluated += 1;
        entries_emitted += entries;
        ply_sum_evaluated += u64::from(item.ply);
        steps.push(PlanStep {
            rank: steps.len() + 1,
            key: item.key,
            ply: item.ply,
            r_dag,
            priority: item.priority,
            status: StepStatus::Evaluated,
            entries,
        });
        for e in &edges {
            dag.add_edge(e.key, child_ply, r_dag * e.q, &mut heap, cfg);
        }
    }
    let pending = pending_items(&mut dag, &mut heap, cfg);
    for item in pending.iter().take(cfg.max_tasks) {
        let r_dag = dag.nodes.get(&item.key).map(|n| n.r).unwrap_or(0.0);
        steps.push(PlanStep {
            rank: steps.len() + 1,
            key: item.key,
            ply: item.ply,
            r_dag,
            priority: item.priority,
            status: StepStatus::Pending,
            entries: 0,
        });
    }
    let summary = summarize(
        &dag,
        cfg,
        Counts {
            evaluated,
            entries_emitted,
            beyond_max_ply,
            illegal_dropped,
            ply_sum_evaluated,
            budget_exhausted,
        },
    );
    Ok((
