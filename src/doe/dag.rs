//! Transposition DAG reach table with probability merging (v0.9).
//!
//! `R_dag(v)` is the **normalized probability sum** over every book path from
//! the root to `v`: `R(v) = sum_paths prod q(m | parent)`. It is not the
//! independent-events `1 - prod(1 - p_i)` (which would double count two paths
//! that meet again below the shared node). Because every edge goes from ply
//! `d` to ply `d+1` the DAG is acyclic, and when every node of a layer is
//! expanded the reach sums to 1 on each ply.
//!
//! A position key is created once. A second edge into the same key at the same
//! ply is a transposition: it adds a `delta` to the node and (if the node was
//! already expanded) keeps propagating that delta along the stored edges — so
//! an already-evaluated position is never evaluated again (`evaluated_keys`,
//! cost 0). An edge into a key that already exists at a *different* ply is a
//! repetition cycle and is skipped, which keeps propagation finite.

use std::collections::HashMap;

use crate::doe::config::DoeConfig;
use crate::doe::heap::{DoeHeap, FrontierItem};

/// Lifecycle of a position in the expansion DAG.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeStatus {
    /// Waiting in the heap for its evaluation.
    Frontier,
    /// Evaluated; `edges` holds its kept moves and probabilities.
    Expanded,
    /// Terminal: no eval record, or at `max_ply`.
    Leaf,
}

/// One kept move from an expanded position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChildEdge {
    pub mv: u16,
    pub key: u64,
    pub q: f64,
}

/// One position of the DAG.
#[derive(Clone, Debug, PartialEq)]
pub struct DagNode {
    pub key: u64,
    pub ply: u32,
    pub r: f64,
    pub version: u32,
    pub status: NodeStatus,
    pub no_record: bool,
    pub edges: Vec<ChildEdge>,
}

/// Reach-merge and transposition counters of one run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DagCounts {
    pub created_nodes: usize,
    /// Direct edges that met an existing key on the same ply.
    pub transposition_edges: usize,
    /// Direct edges that met an existing key on another ply (cycle, skipped).
    pub repetition_edges: usize,
    /// Deltas merged into a frontier node (its priority was refreshed).
    pub frontier_merges: usize,
    /// Deltas merged into an already expanded node (reuse, cost 0).
    pub reused_evaluated: usize,
    /// Deltas merged into a terminal leaf.
    pub leaf_merges: usize,
}

/// The reach table: nodes by Polyglot key plus its counters.
#[derive(Clone, Debug, Default)]
pub struct ReachDag {
    pub nodes: HashMap<u64, DagNode>,
    pub counts: DagCounts,
}

impl ReachDag {
    pub fn new() -> Self {
        Self::default()
    }

    /// The frontier snapshot of `node` under `cfg`.
    pub fn snapshot(node: &DagNode, cfg: &DoeConfig) -> FrontierItem {
        FrontierItem {
            priority: cfg.priority(node.r, node.ply),
            ply: node.ply,
            key: node.key,
            version: node.version,
        }
    }

    /// Insert the root (ply 0, reach 1.0) and return its frontier item.
    pub fn insert_root(&mut self, key: u64, cfg: &DoeConfig) -> FrontierItem {
        let node = DagNode {
            key,
            ply: 0,
            r: 1.0,
            version: 0,
            status: NodeStatus::Frontier,
            no_record: false,
            edges: Vec::new(),
        };
        let item = Self::snapshot(&node, cfg);
        self.nodes.insert(key, node);
        self.counts.created_nodes += 1;
        item
    }

    /// The current frontier item of a node, if it still waits for evaluation.
    pub fn frontier_item(&self, key: u64, cfg: &DoeConfig) -> Option<FrontierItem> {
        let node = self.nodes.get(&key)?;
        (node.status == NodeStatus::Frontier).then(|| Self::snapshot(node, cfg))
    }

    /// True when `item` is still the node's current frontier snapshot.
    pub fn is_current(&self, item: &FrontierItem) -> bool {
        self.nodes
            .get(&item.key)
            .is_some_and(|n| n.status == NodeStatus::Frontier && n.version == item.version)
    }

    /// True when the position was already evaluated (the `evaluated_keys` cache).
    pub fn is_evaluated(&self, key: u64) -> bool {
        self.nodes
            .get(&key)
            .is_some_and(|n| n.status == NodeStatus::Expanded)
    }

    /// Mark a frontier node as evaluated with these kept-move edges.
    pub fn mark_expanded(&mut self, key: u64, edges: Vec<ChildEdge>) {
        if let Some(node) = self.nodes.get_mut(&key) {
            node.status = NodeStatus::Expanded;
            node.edges = edges;
        }
    }

    /// Mark a frontier node as terminal (`no_record` or `ply >= max_ply`).
    pub fn mark_leaf(&mut self, key: u64, no_record: bool) {
        if let Some(node) = self.nodes.get_mut(&key) {
            node.status = NodeStatus::Leaf;
            node.no_record = no_record;
        }
    }

    /// Add a direct edge contribution `delta` into `child_key` at `child_ply`
    /// and merge it through the DAG (see the module docs).
    pub fn add_edge(
        &mut self,
        child_key: u64,
        child_ply: u32,
        delta: f64,
        heap: &mut DoeHeap,
        cfg: &DoeConfig,
    ) {
        match self.nodes.get(&child_key).map(|n| n.ply) {
