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

use std::collections::{HashMap, HashSet};

use crate::doe::config::{piece_count, DoeConfig, NodeSignal};
use crate::doe::freq::FreqTable;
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
    /// Real-game games reaching the position (0 = absent from the table).
    pub freq_total: u64,
    /// Normalized popularity in `[0, 1]` from the frequency table.
    pub pop: f64,
    /// The weighted eval record of this position keeps >= 2 moves.
    pub branch: bool,
    /// Max `|q(m|p) - h(m|p)|` over the incoming edges of the node.
    pub mismatch: f64,
    /// Pieces of the node's FEN (0 when no FEN was recorded).
    pub pieces: u32,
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
    /// Four-field FEN of a node first seen as a child, for frontier task export.
    pub fens: HashMap<u64, String>,
    /// Real-game frequency table (empty unless `--freq` is loaded).
    pub freq: FreqTable,
    /// Keys whose weighted eval record keeps >= 2 moves.
    pub branches: HashSet<u64>,
}

impl ReachDag {
    pub fn new() -> Self {
        Self::default()
    }

    /// The frontier snapshot of `node` under `cfg` (scored with `freq_loaded`).
    pub fn snapshot(node: &DagNode, cfg: &DoeConfig, freq_loaded: bool) -> FrontierItem {
        let signal = NodeSignal {
            freq_loaded,
            has_freq: node.freq_total > 0,
            pop: node.pop,
            branch: node.branch,
            mismatch: node.mismatch,
            pieces: node.pieces,
        };
        FrontierItem {
            priority: cfg.score(node.r, node.ply, &signal),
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
            freq_total: self.freq.total(key),
            pop: self.freq.popularity(key),
            branch: self.branches.contains(&key),
            mismatch: 0.0,
            pieces: self.fens.get(&key).map_or(0, |f| piece_count(f)),
        };
        let item = Self::snapshot(&node, cfg, !self.freq.is_empty());
        self.nodes.insert(key, node);
        self.counts.created_nodes += 1;
        item
    }

    /// The current frontier item of a node, if it still waits for evaluation.
    pub fn frontier_item(&self, key: u64, cfg: &DoeConfig) -> Option<FrontierItem> {
        let node = self.nodes.get(&key)?;
        (node.status == NodeStatus::Frontier)
            .then(|| Self::snapshot(node, cfg, !self.freq.is_empty()))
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

    /// Remember the FEN of a node the first time an edge reaches it.
    pub fn set_fen(&mut self, key: u64, fen: String) {
        self.fens.entry(key).or_insert(fen);
    }

    /// The FEN recorded for `key`, if the node was seen as a child (or root).
    pub fn fen(&self, key: u64) -> Option<&str> {
        self.fens.get(&key).map(String::as_str)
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
    /// and merge it through the DAG (see the module docs). `mismatch` is the
    /// edge's `|q(m|p) - h(m|p)|`; the node keeps the maximum over its edges.
    pub fn add_edge(
        &mut self,
        child_key: u64,
        child_ply: u32,
        delta: f64,
        mismatch: f64,
        heap: &mut DoeHeap,
        cfg: &DoeConfig,
    ) {
        match self.nodes.get(&child_key).map(|n| n.ply) {
            None => {
                let node = DagNode {
                    key: child_key,
                    ply: child_ply,
                    r: delta,
                    version: 0,
                    status: NodeStatus::Frontier,
                    no_record: false,
                    edges: Vec::new(),
                    freq_total: self.freq.total(child_key),
                    pop: self.freq.popularity(child_key),
                    branch: self.branches.contains(&child_key),
                    mismatch,
                    pieces: self.fens.get(&child_key).map_or(0, |f| piece_count(f)),
                };
                heap.push(Self::snapshot(&node, cfg, !self.freq.is_empty()));
                self.nodes.insert(child_key, node);
                self.counts.created_nodes += 1;
            }
            Some(ply) if ply == child_ply => {
                self.counts.transposition_edges += 1;
                if let Some(node) = self.nodes.get_mut(&child_key) {
                    node.mismatch = node.mismatch.max(mismatch);
                }
                self.propagate(child_key, delta, heap, cfg);
            }
            Some(_) => self.counts.repetition_edges += 1,
        }
    }

    /// Add `delta` to a known node, then to its descendants when expanded.
    fn propagate(&mut self, key: u64, delta: f64, heap: &mut DoeHeap, cfg: &DoeConfig) {
        let freq_loaded = !self.freq.is_empty();
        let Some(node) = self.nodes.get_mut(&key) else {
            return;
        };
        node.r += delta;
        match node.status {
            NodeStatus::Frontier => {
                node.version += 1;
                let item = Self::snapshot(node, cfg, freq_loaded);
                self.counts.frontier_merges += 1;
                heap.push(item);
            }
            NodeStatus::Expanded => {
                let ply = node.ply;
                let edges = node.edges.clone();
                self.counts.reused_evaluated += 1;
                for e in edges {
                    let child_ply = ply + 1;
                    if self.nodes.get(&e.key).is_some_and(|n| n.ply == child_ply) {
                        self.propagate(e.key, delta * e.q, heap, cfg);
                    }
                }
            }
            NodeStatus::Leaf => self.counts.leaf_merges += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doe::config::Order;

    fn cfg() -> DoeConfig {
        DoeConfig::default()
    }

    fn edge(mv: u16, key: u64, q: f64) -> ChildEdge {
        ChildEdge { mv, key, q }
    }

    #[test]
    fn a_child_node_carries_its_piece_count_into_the_endgame_boost() {
        let fen = "4k3/8/8/8/8/8/4P3/R3K2r w - - 0 1"; // 5 pieces
        let key = crate::zobrist::hash_fen_str(fen).unwrap();
        let boosted = DoeConfig {
            endgame_pieces: 7,
            endgame_boost: 3.0,
            ..DoeConfig::default()
        };
        let mut dag = ReachDag::new();
        dag.set_fen(key, fen.to_string());
        let mut heap = DoeHeap::new();
        dag.add_edge(key, 3, 0.1, 0.0, &mut heap, &boosted);
        assert_eq!(dag.nodes[&key].pieces, 5);
        let item = heap.pop().unwrap();
        assert!((item.priority - 3.0 * boosted.priority(0.1, 3)).abs() < 1e-12);

        // A position without a recorded FEN keeps 0 pieces and is not boosted.
        let mut plain = ReachDag::new();
        let mut heap = DoeHeap::new();
        plain.add_edge(key, 3, 0.1, 0.0, &mut heap, &boosted);
        assert_eq!(plain.nodes[&key].pieces, 0);
        assert!((heap.pop().unwrap().priority - boosted.priority(0.1, 3)).abs() < 1e-12);
    }

    #[test]
    fn diamond_paths_sum_and_the_second_edge_is_a_transposition() {
        let cfg = cfg();
        let mut dag = ReachDag::new();
        let mut heap = DoeHeap::new();
        heap.push(dag.insert_root(1, &cfg));
        // root -> a (0.5), root -> b (0.25)
        dag.add_edge(10, 1, 0.5, 0.0, &mut heap, &cfg);
        dag.add_edge(20, 1, 0.25, 0.0, &mut heap, &cfg);
        // a -> x (0.4), b -> x (0.8)  => R(x) = 0.5*0.4 + 0.25*0.8 = 0.40
        dag.add_edge(30, 2, 0.5 * 0.4, 0.0, &mut heap, &cfg);
        dag.add_edge(30, 2, 0.25 * 0.8, 0.0, &mut heap, &cfg);
        assert!((dag.nodes[&30].r - 0.40).abs() < 1e-15);
        assert_eq!(dag.counts.transposition_edges, 1);
        assert_eq!(dag.counts.frontier_merges, 1);
        assert_eq!(dag.counts.created_nodes, 4);
        assert_eq!(dag.nodes[&30].version, 1);
        assert_eq!(heap.len(), 5); // root, a, b, x and the refreshed x snapshot
    }

    #[test]
    fn a_late_delta_propagates_through_an_expanded_node_at_zero_cost() {
        let cfg = cfg();
        let mut dag = ReachDag::new();
        let mut heap = DoeHeap::new();
        dag.insert_root(1, &cfg);
        dag.add_edge(10, 1, 0.5, 0.0, &mut heap, &cfg); // a
        dag.mark_expanded(10, vec![edge(1, 100, 0.6), edge(2, 101, 0.4)]);
        dag.add_edge(100, 2, 0.5 * 0.6, 0.0, &mut heap, &cfg);
        dag.add_edge(101, 2, 0.5 * 0.4, 0.0, &mut heap, &cfg);
        assert!(dag.is_evaluated(10));
        // Second path into the already expanded node a: delta 0.2.
        dag.add_edge(10, 1, 0.2, 0.0, &mut heap, &cfg);
        assert_eq!(dag.counts.reused_evaluated, 1);
        assert!((dag.nodes[&10].r - 0.7).abs() < 1e-15);
        assert!((dag.nodes[&100].r - 0.7 * 0.6).abs() < 1e-15);
        assert!((dag.nodes[&101].r - 0.7 * 0.4).abs() < 1e-15);
        assert_eq!(dag.counts.frontier_merges, 2);
        assert_eq!(dag.nodes[&100].version, 1);
    }

    #[test]
    fn a_same_key_edge_on_another_ply_is_a_skipped_repetition() {
        let cfg = cfg();
        let mut dag = ReachDag::new();
        let mut heap = DoeHeap::new();
        dag.insert_root(1, &cfg);
        dag.add_edge(1, 4, 0.01, 0.0, &mut heap, &cfg); // back to the root key at ply 4
        assert_eq!(dag.counts.repetition_edges, 1);
        assert_eq!(dag.counts.transposition_edges, 0);
        assert_eq!(dag.nodes[&1].r, 1.0);
        assert_eq!(dag.nodes.len(), 1);
    }

    #[test]
    fn layer_mass_sums_to_one_when_every_node_is_expanded() {
        let cfg = cfg();
        let mut dag = ReachDag::new();
        let mut heap = DoeHeap::new();
        dag.insert_root(1, &cfg);
        dag.add_edge(2, 1, 0.6, 0.0, &mut heap, &cfg);
        dag.add_edge(3, 1, 0.4, 0.0, &mut heap, &cfg);
        dag.mark_expanded(2, vec![edge(1, 4, 1.0)]);
        dag.mark_expanded(3, vec![edge(1, 4, 0.5), edge(2, 5, 0.5)]);
        dag.add_edge(4, 2, 0.6 * 1.0, 0.0, &mut heap, &cfg);
        dag.add_edge(4, 2, 0.4 * 0.5, 0.0, &mut heap, &cfg);
        dag.add_edge(5, 2, 0.4 * 0.5, 0.0, &mut heap, &cfg);
        let layer1 = dag.nodes[&2].r + dag.nodes[&3].r;
        let layer2 = dag.nodes[&4].r + dag.nodes[&5].r;
        assert!((layer1 - 1.0).abs() < 1e-15);
        assert!((layer2 - 1.0).abs() < 1e-15);
        assert_eq!(dag.counts.transposition_edges, 1);
    }

    #[test]
    fn bfs_snapshots_order_by_negative_ply() {
        let cfg = DoeConfig {
            order: Order::Bfs,
            ..DoeConfig::default()
        };
        let mut dag = ReachDag::new();
        let mut heap = DoeHeap::new();
        heap.push(dag.insert_root(1, &cfg));
        dag.add_edge(9, 1, 0.1, 0.0, &mut heap, &cfg);
        dag.add_edge(8, 1, 0.9, 0.0, &mut heap, &cfg);
        assert_eq!(heap.pop().unwrap().key, 1);
        assert_eq!(heap.pop().unwrap().key, 8);
        assert_eq!(heap.pop().unwrap().key, 9);
    }

    #[test]
    fn snapshots_carry_frequency_branch_and_mismatch_signals() {
        use crate::doe::config::Mode;
        use crate::doe::freq::{FreqRecord, FreqTable};
        let mut freq = FreqTable::default();
        freq.records.insert(
            1,
            FreqRecord {
                total: 1000,
                moves: None,
            },
        );
        freq.records.insert(
            10,
            FreqRecord {
                total: 100,
                moves: None,
            },
        );
        freq.max_total = 1000;
        let cfg = DoeConfig {
            mode: Mode::FreqNovelty,
            ..DoeConfig::default()
        };
        let mut dag = ReachDag::new();
        dag.freq = freq;
        dag.branches.insert(10);
        let mut heap = DoeHeap::new();
        heap.push(dag.insert_root(1, &cfg));
        dag.add_edge(10, 1, 0.5, 0.2, &mut heap, &cfg);
        dag.add_edge(10, 1, 0.1, 0.7, &mut heap, &cfg);
        dag.add_edge(11, 1, 0.4, 0.1, &mut heap, &cfg);
        let hot = &dag.nodes[&10];
        assert_eq!(hot.freq_total, 100);
        assert!((hot.pop - (101.0f64.ln() / 1001.0f64.ln())).abs() < 1e-15);
        assert!(hot.branch);
        assert_eq!(hot.mismatch, 0.7, "the max over incoming edges");
        let cold = &dag.nodes[&11];
        assert_eq!((cold.freq_total, cold.pop, cold.branch), (0, 0.0, false));
        // The branch + mismatch + popularity hot node outranks the unseen leaf
        // at equal reach, and the default doe config ignores every signal.
        let hot_item = dag.frontier_item(10, &cfg).unwrap();
        let cold_item = dag.frontier_item(11, &cfg).unwrap();
        assert!(hot_item.priority > cold_item.priority);
        let plain = DoeConfig::default();
        let hot_plain = dag.frontier_item(10, &plain).unwrap();
        assert_eq!(hot_plain.priority, plain.priority(hot.r, 1));
    }
}
