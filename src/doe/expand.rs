//! The v0.9 `plan-doe` expansion loop: pop the highest-priority frontier
//! position, weight its eval record, emit its kept entries and push the
//! children through the transposition DAG (reach merge, no re-evaluation).

use std::collections::HashSet;

use crate::doe::config::{DoeConfig, Mode};
use crate::doe::dag::{ChildEdge, DagNode, NodeStatus, ReachDag};
use crate::doe::evalmap::EvalMap;
use crate::doe::freq::FreqTable;
use crate::doe::heap::{DoeHeap, FrontierItem};
use crate::fen::Fen;
use crate::movegen::Position;
use crate::weighting::{assign_weights, WeightConfig};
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

/// One pending frontier position as an evaluation task (FEN included).
#[derive(Clone, Debug, PartialEq)]
pub struct TaskRow {
    pub key: u64,
    pub fen: String,
    pub ply: u32,
    pub priority: f64,
    pub r_dag: f64,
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
    /// Frequency table records loaded (0 in the default `doe` mode).
    pub freq_records: usize,
    /// DAG nodes that have a frequency record.
    pub freq_nodes: usize,
    /// Expanded nodes whose weighted eval record keeps >= 2 moves.
    pub branch_nodes: usize,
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
    /// The pending steps with their FEN, in the same order (frontier tasks).
    pub tasks: Vec<TaskRow>,
    pub summary: PlanSummary,
}

/// Run the expansion and return the report together with the final DAG.
pub fn expand(map: &EvalMap, cfg: &DoeConfig) -> Result<(PlanReport, ReachDag), String> {
    expand_with(map, cfg, &FreqTable::default())
}

/// `expand` with a real-game frequency table (used by `--mode freq-novelty`).
pub fn expand_with(
    map: &EvalMap,
    cfg: &DoeConfig,
    freq: &FreqTable,
) -> Result<(PlanReport, ReachDag), String> {
    cfg.validate()?;
    let novel = cfg.mode == Mode::FreqNovelty;
    let mut dag = ReachDag::new();
    if novel {
        dag.freq = freq.clone();
        dag.branches = branch_keys(map, &cfg.weight);
    }
    let mut heap = DoeHeap::new();
    dag.set_fen(START_POSITION_KEY, Position::start().to_fen_fields());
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
        let fen = Fen::parse(&rec.fen).map_err(|e| format!("stored FEN: {e}"))?;
        let position = Position::from_fen(&fen);
        if item.ply >= cfg.ply_rule().cap(position.piece_count()) {
            dag.mark_leaf(item.key, false);
            beyond_max_ply += 1;
            continue;
        }
        let outcome = assign_weights(rec.material, &rec.candidates, &cfg.weight);
        let mut edges: Vec<ChildEdge> = Vec::with_capacity(outcome.moves.len());
        for m in &outcome.moves {
            match position.apply_polyglot(m.mv) {
                Ok(child) => {
                    let key = child.zobrist();
                    dag.set_fen(key, child.to_fen_fields());
                    edges.push(ChildEdge {
                        mv: m.mv,
                        key,
                        q: m.weight as f64 / cfg.weight.quant_sum as f64,
                    });
                }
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
            let mismatch = if novel {
                freq.move_share(item.key, e.mv)
                    .map_or(0.0, |h| (e.q - h).abs())
            } else {
                0.0
            };
            dag.add_edge(e.key, child_ply, r_dag * e.q, mismatch, &mut heap, cfg);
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
    let tasks: Vec<TaskRow> = pending
        .iter()
        .take(cfg.max_tasks)
        .map(|item| TaskRow {
            key: item.key,
            fen: dag.fen(item.key).unwrap_or_default().to_string(),
            ply: item.ply,
            priority: item.priority,
            r_dag: dag.nodes.get(&item.key).map(|n| n.r).unwrap_or(0.0),
        })
        .collect();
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
        PlanReport {
            config: cfg.clone(),
            steps,
            tasks,
            summary,
        },
        dag,
    ))
}

/// The plan only.
pub fn run_plan(map: &EvalMap, cfg: &DoeConfig) -> Result<PlanReport, String> {
    expand(map, cfg).map(|(report, _)| report)
}

/// The plan only, with the frequency table of `--mode freq-novelty`.
pub fn run_plan_with(
    map: &EvalMap,
    cfg: &DoeConfig,
    freq: &FreqTable,
) -> Result<PlanReport, String> {
    expand_with(map, cfg, freq).map(|(report, _)| report)
}

/// Keys whose weighted eval record keeps >= 2 moves (the branch hot spots).
fn branch_keys(map: &EvalMap, weight: &WeightConfig) -> HashSet<u64> {
    map.records
        .iter()
        .filter(|(_, rec)| {
            assign_weights(rec.material, &rec.candidates, weight)
                .moves
                .len()
                >= 2
        })
        .map(|(&key, _)| key)
        .collect()
}

struct Counts {
    evaluated: usize,
    entries_emitted: usize,
    beyond_max_ply: usize,
    illegal_dropped: usize,
    ply_sum_evaluated: u64,
    budget_exhausted: bool,
}

/// Frontier nodes and `no_record` leaves, highest priority first.
fn pending_items(dag: &mut ReachDag, heap: &mut DoeHeap, cfg: &DoeConfig) -> Vec<FrontierItem> {
    let mut items: Vec<FrontierItem> = Vec::new();
    let freq_loaded = !dag.freq.is_empty();
    while let Some(item) = heap.pop() {
        // build-book pass 2 never expands a position at max_ply, so evaluating
        // one yields no entry; a node there is not a frontier task.
        let cap = cfg
            .ply_rule()
            .cap(dag.nodes.get(&item.key).map_or(0, |n| n.pieces as usize));
        if dag.is_current(&item) && item.ply < cap {
            items.push(item);
        }
    }
    let rule = cfg.ply_rule();
    for node in dag.nodes.values() {
        if node.status == NodeStatus::Leaf
            && node.no_record
            && node.ply < rule.cap(node.pieces as usize)
        {
            items.push(ReachDag::snapshot(node, cfg, freq_loaded));
        }
    }
    items.sort_by(|a, b| b.cmp(a));
    items
}

fn summarize(dag: &ReachDag, cfg: &DoeConfig, c: Counts) -> PlanSummary {
    // Key order keeps every floating-point sum bit-for-bit deterministic.
    let mut nodes: Vec<&DagNode> = dag.nodes.values().collect();
    nodes.sort_by_key(|n| n.key);
    let mut max_ply_seen = 0u32;
    let mut frontier_nodes = 0usize;
    let mut no_record_leaves = 0usize;
    let mut max_ply_reached = 0u32;
    let mut freq_nodes = 0usize;
    let mut branch_nodes = 0usize;
    for node in &nodes {
        max_ply_seen = max_ply_seen.max(node.ply);
        if node.freq_total > 0 {
            freq_nodes += 1;
        }
        if node.branch && node.status == NodeStatus::Expanded {
            branch_nodes += 1;
        }
        match node.status {
            NodeStatus::Frontier => frontier_nodes += 1,
            NodeStatus::Expanded => max_ply_reached = max_ply_reached.max(node.ply),
            NodeStatus::Leaf => {
                if node.no_record && node.ply < cfg.max_ply {
                    no_record_leaves += 1;
                }
            }
        }
    }
    let mut reach_by_ply = vec![0.0f64; max_ply_seen as usize + 1];
    let mut expected_book_ply = 0.0;
    for node in &nodes {
        reach_by_ply[node.ply as usize] += node.r;
        if node.ply >= 1 {
            expected_book_ply += node.r;
        }
    }
    PlanSummary {
        evaluated: c.evaluated,
        entries_emitted: c.entries_emitted,
        unique_keys: dag.nodes.len(),
        frontier_nodes,
        no_record_leaves,
        beyond_max_ply: c.beyond_max_ply,
        transposition_edges: dag.counts.transposition_edges,
        repetition_edges: dag.counts.repetition_edges,
        frontier_merges: dag.counts.frontier_merges,
        reused_evaluated: dag.counts.reused_evaluated,
        leaf_merges: dag.counts.leaf_merges,
        illegal_dropped: c.illegal_dropped,
        max_ply_reached,
        ply_sum_evaluated: c.ply_sum_evaluated,
        expected_book_ply,
        reach_by_ply,
        budget_exhausted: c.budget_exhausted,
        freq_records: dag.freq.records.len(),
        freq_nodes,
        branch_nodes,
    }
}
