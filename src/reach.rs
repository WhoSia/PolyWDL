//! Reach-phase planning (v1.0): log-space reach, sharpness, phases and the
//! endgame tunnel.
//!
//! [`plan_lanes`] reuses the v0.9 transposition DAG ([`expand_with`]) and adds
//! what the flat `plan-doe` frontier lacks:
//!
//! * `log_r(s)` — `ln R(s)`, the book reach probability summed over every path
//!   in log space ([`log_sum_exp`]), so a deep node never underflows to 0.
//! * `sharp(s)` — `1 / (1 + gap(s) / gap_scale)` from the WDL expected-score
//!   gap between the best and the second-best move: a small gap (a sharp
//!   contest) raises the priority `R * sharp`.
//! * [`Phase`] — `endgame` (pieces <= endgame_pieces, material first), else
//!   `opening` (ply <= 24), else `middlegame`.
//! * [`tunnel_from`] — the **endgame tunnel**: a beam descent from a
//!   high-reach middlegame anchor that prefers captures, then the top PV, and
//!   stops at a position with at most `endgame_pieces` pieces. A position
//!   missing from the master (or evaluated shallower than `min_depth`) stops
//!   the path and becomes a tunnel task.
//!
//! The plan returns three task lanes — opening (ordered by the `plan-doe`
//! priority), middlegame (ordered by `R * sharp`) and endgame (tunnel tasks
//! first, then endgame frontier by priority).

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::doe::config::{piece_count, DoeConfig};
use crate::doe::dag::{NodeStatus, ReachDag};
use crate::doe::evalmap::{EvalMap, EvalRecord};
use crate::doe::expand::{expand_with, PlanReport};
use crate::doe::freq::FreqTable;
use crate::fen::Fen;
use crate::movegen::Position;
use crate::weighting::{assign_weights, expected_score_u, WeightConfig};
use crate::zobrist::START_POSITION_KEY;

/// Last ply that still counts as the opening (`ply <= 24`).
pub const OPENING_MAX_PLY: u32 = 24;
/// Default material threshold of the endgame phase and the tunnel goal.
pub const DEFAULT_ENDGAME_PIECES: u32 = 12;
/// Default scale of the gap term in WDL `u` points: `sharp = 1/(1+gap/scale)`.
pub const DEFAULT_GAP_SCALE: f64 = 1.0;
/// Default beam width of the endgame tunnel descent.
pub const DEFAULT_TUNNEL_BEAM: usize = 2;
/// Default cap on tunnel steps from one anchor (safety bound).
pub const DEFAULT_TUNNEL_MAX_STEPS: usize = 128;
/// Default number of tunnel anchors (highest-reach middlegame nodes).
pub const DEFAULT_TUNNEL_ANCHORS: usize = 8;
/// Default cap on the tasks kept in one lane list.
pub const DEFAULT_MAX_TASKS: usize = 500;

/// Game phase of a position: material decides first, then the ply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Phase {
    Opening,
    Middlegame,
    Endgame,
}

impl Phase {
    pub const ALL: [Phase; 3] = [Phase::Opening, Phase::Middlegame, Phase::Endgame];

    /// `endgame` when `pieces <= endgame_pieces` (material decides), else
    /// `opening` when `ply <= OPENING_MAX_PLY`, else `middlegame`.
    /// `endgame_pieces == 0` switches the endgame class off.
    pub fn classify(ply: u32, pieces: u32, endgame_pieces: u32) -> Phase {
        if endgame_pieces > 0 && pieces > 0 && pieces <= endgame_pieces {
            Phase::Endgame
        } else if ply <= OPENING_MAX_PLY {
            Phase::Opening
        } else {
            Phase::Middlegame
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Phase::Opening => "opening",
            Phase::Middlegame => "middlegame",
            Phase::Endgame => "endgame",
        }
    }
}

/// Counts of positions by phase.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhaseCounts {
    pub opening: usize,
    pub middlegame: usize,
    pub endgame: usize,
}

impl PhaseCounts {
    pub fn add(&mut self, phase: Phase) {
        match phase {
            Phase::Opening => self.opening += 1,
            Phase::Middlegame => self.middlegame += 1,
            Phase::Endgame => self.endgame += 1,
        }
    }

    pub fn get(&self, phase: Phase) -> usize {
        match phase {
            Phase::Opening => self.opening,
            Phase::Middlegame => self.middlegame,
            Phase::Endgame => self.endgame,
        }
    }

    pub fn total(&self) -> usize {
        self.opening + self.middlegame + self.endgame
    }
}

/// WDL expected-score gap `u1 - u2` (u points) between the two best
/// candidates of a record; `None` with fewer than two candidates (forced).
pub fn wdl_gap_u(record: &EvalRecord, cfg: &WeightConfig) -> Option<f64> {
    if record.candidates.len() < 2 {
        return None;
    }
    let (mut best, mut second) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for c in &record.candidates {
        let u = expected_score_u(c.cp, record.material, cfg.model);
        if u > best {
            second = best;
            best = u;
        } else if u > second {
            second = u;
        }
    }
    Some((best - second).max(0.0))
}

/// `1 / (1 + gap / gap_scale)` in `(0, 1]`; `0.0` for a forced move (no gap).
/// A smaller gap (a sharper contest) means a higher sharpness.
pub fn sharpness(gap_u: Option<f64>, gap_scale: f64) -> f64 {
    match gap_u {
        Some(g) if g.is_finite() => 1.0 / (1.0 + g.max(0.0) / gap_scale.max(1e-9)),
        _ => 0.0,
    }
}

/// `ln(R * sharp)` — the reach x sharpness priority in log space (`-inf` when
/// the sharpness is 0 or the reach is unknown).
pub fn log_score(log_r: f64, sharp: f64) -> f64 {
    if sharp <= 0.0 || !log_r.is_finite() {
        f64::NEG_INFINITY
    } else {
        log_r + sharp.ln()
    }
}

/// `ln(e^a + e^b)` in log space; `-inf` is the additive zero and two very
/// small terms never underflow.
pub fn log_sum_exp(a: f64, b: f64) -> f64 {
    if a == f64::NEG_INFINITY {
        return b;
    }
    if b == f64::NEG_INFINITY {
        return a;
    }
    let m = a.max(b);
    m + ((a - m).exp() + (b - m).exp()).ln()
}

/// `ln R(s)` for every node reachable from `root_key` through kept edges.
/// Paths merge with [`log_sum_exp`], so a deep node never underflows to 0 the
/// way the linear `r_dag` product can. Nodes are visited in `(ply, key)` order
/// (the DAG is layered ply by ply), which makes the sums deterministic.
pub fn log_reach(dag: &ReachDag, root_key: u64) -> HashMap<u64, f64> {
    let mut order: Vec<(u32, u64)> = dag.nodes.values().map(|n| (n.ply, n.key)).collect();
    order.sort_unstable();
    let mut log_r: HashMap<u64, f64> = HashMap::new();
    log_r.insert(root_key, 0.0);
    for (_, key) in order {
        let Some(&lr) = log_r.get(&key) else {
            continue;
        };
        let Some(node) = dag.nodes.get(&key) else {
            continue;
        };
        if node.status != NodeStatus::Expanded {
            continue;
        }
        for e in &node.edges {
            if !e.q.is_finite() || e.q <= 0.0 {
                continue;
            }
            let contribution = lr + e.q.ln();
            let merged = match log_r.get(&e.key) {
                Some(&cur) => log_sum_exp(cur, contribution),
                None => contribution,
            };
            log_r.insert(e.key, merged);
        }
    }
    log_r
}

/// One position on a tunnel path.
#[derive(Clone, Debug, PartialEq)]
pub struct TunnelStep {
    pub key: u64,
    pub fen: String,
    pub ply: u32,
    pub pieces: u32,
    /// Polyglot move code from the previous step (`None` at the anchor).
    pub mv: Option<u16>,
    /// The move reduced the piece count of the position.
    pub capture: bool,
    /// `ln R` of the position along the path (anchor `log_r` + `ln q` moves).
    pub log_r: f64,
}

/// Why the tunnel stopped at a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskReason {
    Missing,
    Shallow,
}

impl TaskReason {
    pub fn name(self) -> &'static str {
        match self {
            TaskReason::Missing => "missing",
            TaskReason::Shallow => "shallow",
        }
    }
}

/// A position that stops the tunnel: no master record, or a shallow one.
#[derive(Clone, Debug, PartialEq)]
pub struct TunnelTask {
    pub key: u64,
    pub fen: String,
    pub ply: u32,
    pub pieces: u32,
    pub reason: TaskReason,
    pub log_r: f64,
}

/// Result of one beam descent from an anchor.
#[derive(Clone, Debug, PartialEq)]
pub struct Tunnel {
    pub anchor_key: u64,
    pub anchor_ply: u32,
    pub anchor_pieces: u32,
    pub anchor_log_r: f64,
    /// A path reached `pieces <= endgame_pieces`.
    pub reached: bool,
    /// The main line: the successful path, or the preferred blocked path.
    pub path: Vec<TunnelStep>,
    /// Missing (or too shallow) positions that stop the descent.
    pub tasks: Vec<TunnelTask>,
}

/// Tuning of one tunnel descent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TunnelConfig {
    pub endgame_pieces: u32,
    /// Paths kept per depth (1 = greedy single descent).
    pub beam: usize,
    /// Maximum steps from the anchor (safety bound).
    pub max_steps: usize,
    /// Records shallower than this are re-evaluation candidates (0 = off).
    pub min_depth: i32,
}

impl Default for TunnelConfig {
    fn default() -> Self {
        Self {
            endgame_pieces: DEFAULT_ENDGAME_PIECES,
            beam: DEFAULT_TUNNEL_BEAM,
            max_steps: DEFAULT_TUNNEL_MAX_STEPS,
            min_depth: 0,
        }
    }
}

/// Rank of a tunnel path: lower last-step material first, then the shorter
/// path, then the lexicographically lower key sequence (deterministic).
fn path_order(a: &[TunnelStep], b: &[TunnelStep]) -> Ordering {
    let pa = a.last().map_or(0, |s| s.pieces);
    let pb = b.last().map_or(0, |s| s.pieces);
    pa.cmp(&pb)
        .then(a.len().cmp(&b.len()))
        .then_with(|| a.iter().map(|s| s.key).cmp(b.iter().map(|s| s.key)))
}

/// One child of a tunnel position: move, weight, capture flag and position.
struct TunnelChild {
    capture: bool,
    weight: u16,
    mv: u16,
    child: Position,
}

/// The kept moves of `pos` ordered capture first, then higher weight (the top
/// PV), then lower move code; at most `beam` children.
fn ordered_children(
    pos: &Position,
    rec: &EvalRecord,
    weight: &WeightConfig,
    beam: usize,
) -> Vec<TunnelChild> {
    let outcome = assign_weights(rec.material, &rec.candidates, weight);
    let mut kids: Vec<TunnelChild> = Vec::new();
    for m in &outcome.moves {
        let Ok(child) = pos.apply_polyglot(m.mv) else {
            continue;
        };
        let capture = child.piece_count() < pos.piece_count();
        kids.push(TunnelChild {
            capture,
            weight: m.weight,
            mv: m.mv,
            child,
        });
    }
    kids.sort_by(|a, b| {
        b.capture
            .cmp(&a.capture)
            .then(b.weight.cmp(&a.weight))
            .then(a.mv.cmp(&b.mv))
    });
    kids.truncate(beam);
    kids
}

/// One beam descent from an anchor position (4-field FEN at `ply`).
///
/// Children are ordered capture first, then higher weight (the top PV), then
/// lower move code; the beam keeps the `beam` lowest-material paths per depth.
/// A position reaching `<= endgame_pieces` wins (`reached`, `path`); a missing
/// or too-shallow record blocks the path (`tasks`, deepest blocked first).
pub fn tunnel_from(
    map: &EvalMap,
    weight: &WeightConfig,
    anchor_key: u64,
    anchor_fen: &str,
    anchor_ply: u32,
    anchor_log_r: f64,
    cfg: &TunnelConfig,
) -> Tunnel {
    let anchor_pieces = piece_count(anchor_fen);
    let mut tunnel = Tunnel {
        anchor_key,
        anchor_ply,
        anchor_pieces,
        anchor_log_r,
        reached: false,
        path: Vec::new(),
        tasks: Vec::new(),
    };
    let Ok(fen) = Fen::parse(anchor_fen) else {
        return tunnel;
    };
    let anchor = TunnelStep {
        key: anchor_key,
        fen: anchor_fen.to_string(),
        ply: anchor_ply,
        pieces: anchor_pieces,
        mv: None,
        capture: false,
        log_r: anchor_log_r,
    };
    let beam = cfg.beam.max(1);
    let mut frontier: Vec<(Vec<TunnelStep>, Position)> =
        vec![(vec![anchor], Position::from_fen(&fen))];
    let mut blocked: Vec<(Vec<TunnelStep>, TaskReason)> = Vec::new();
    let mut success: Option<Vec<TunnelStep>> = None;
    for _ in 0..cfg.max_steps.max(1) {
        let mut next: Vec<(Vec<TunnelStep>, Position)> = Vec::new();
        for (steps, pos) in frontier.drain(..) {
            let last = steps.last().expect("frontier paths are never empty");
            if cfg.endgame_pieces > 0 && last.pieces <= cfg.endgame_pieces {
                if success
                    .as_ref()
                    .is_none_or(|best| path_order(&steps, best) == Ordering::Less)
                {
                    success = Some(steps);
                }
                continue;
            }
            let Some(rec) = map.get(last.key) else {
                blocked.push((steps, TaskReason::Missing));
                continue;
            };
            if cfg.min_depth > 0 && rec.depth < cfg.min_depth {
                blocked.push((steps, TaskReason::Shallow));
                continue;
            }
            for kid in ordered_children(&pos, rec, weight, beam) {
                let q = f64::from(kid.weight) / weight.quant_sum as f64;
                let mut path = steps.clone();
                path.push(TunnelStep {
                    key: kid.child.zobrist(),
                    fen: kid.child.to_fen_fields(),
                    ply: last.ply + 1,
                    pieces: kid.child.piece_count() as u32,
                    mv: Some(kid.mv),
                    capture: kid.capture,
                    log_r: last.log_r + q.ln(),
                });
                next.push((path, kid.child));
            }
        }
        if next.is_empty() {
            break;
        }
        next.sort_by(|a, b| path_order(&a.0, &b.0));
        next.truncate(beam);
        frontier = next;
    }
    match success {
        Some(best) => {
            tunnel.reached = true;
            tunnel.path = best;
        }
        None => {
            let (path, tasks) = blocked_result(blocked, frontier, beam);
            tunnel.path = path;
            tunnel.tasks = tasks;
        }
    }
    tunnel
}

/// The main path and the tasks of a blocked tunnel: deepest blocked paths
/// first (the next step toward the endgame), at most `beam` tasks.
fn blocked_result(
    mut blocked: Vec<(Vec<TunnelStep>, TaskReason)>,
    frontier: Vec<(Vec<TunnelStep>, Position)>,
    beam: usize,
) -> (Vec<TunnelStep>, Vec<TunnelTask>) {
    blocked.sort_by(|a, b| {
        b.0.len()
            .cmp(&a.0.len())
            .then_with(|| path_order(&a.0, &b.0))
    });
    let path = blocked
        .first()
        .map(|(steps, _)| steps.clone())
        .or_else(|| frontier.into_iter().next().map(|(steps, _)| steps))
        .unwrap_or_default();
    let mut tasks: Vec<TunnelTask> = Vec::new();
    let mut seen: HashSet<u64> = HashSet::new();
    for (steps, reason) in &blocked {
        if tasks.len() >= beam {
            break;
        }
        if let Some(last) = steps.last() {
            if seen.insert(last.key) {
                tasks.push(TunnelTask {
                    key: last.key,
                    fen: last.fen.clone(),
                    ply: last.ply,
                    pieces: last.pieces,
                    reason: *reason,
                    log_r: last.log_r,
                });
            }
        }
    }
    (path, tasks)
}

/// Where a lane task came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskSource {
    Frontier,
    Tunnel,
    Shallow,
}

impl TaskSource {
    pub fn name(self) -> &'static str {
        match self {
            TaskSource::Frontier => "frontier",
            TaskSource::Tunnel => "tunnel",
            TaskSource::Shallow => "shallow",
        }
    }
}

/// One planned evaluation task of a lane.
#[derive(Clone, Debug, PartialEq)]
pub struct LaneTask {
    pub key: u64,
    pub fen: String,
    pub ply: u32,
    pub pieces: u32,
    pub phase: Phase,
    pub source: TaskSource,
    /// `ln R` of the task position (book reach in log space).
    pub log_r: f64,
    /// WDL `u` gap of the parent position (the decision that led here).
    pub gap_u: Option<f64>,
    /// `1 / (1 + gap_u / gap_scale)` of the parent (0 when forced).
    pub sharpness: f64,
    /// `log_r + ln(sharpness)` — the reach x sharpness priority.
    pub score: f64,
    /// The `plan-doe` priority (frequency/novelty weighted when enabled).
    pub priority: f64,
    /// Tunnel anchor of a tunnel/shallow task.
    pub anchor_key: Option<u64>,
}

/// Tuning of a `plan_lanes` run.
#[derive(Clone, Debug, PartialEq)]
pub struct LaneConfig {
    /// Material threshold of the endgame phase / tunnel goal.
    pub endgame_pieces: u32,
    pub gap_scale: f64,
    /// Highest-reach middlegame nodes to tunnel from.
    pub tunnel_anchors: usize,
    pub tunnel_beam: usize,
    pub tunnel_min_depth: i32,
    pub tunnel_max_steps: usize,
    /// Cap on tunnel tasks over all anchors (`0` = no cap).
    pub tunnel_max_tasks: usize,
    /// Most tasks kept in each lane list.
    pub max_tasks: usize,
}

impl Default for LaneConfig {
    fn default() -> Self {
        Self {
            endgame_pieces: DEFAULT_ENDGAME_PIECES,
            gap_scale: DEFAULT_GAP_SCALE,
            tunnel_anchors: DEFAULT_TUNNEL_ANCHORS,
            tunnel_beam: DEFAULT_TUNNEL_BEAM,
            tunnel_min_depth: 0,
            tunnel_max_steps: DEFAULT_TUNNEL_MAX_STEPS,
            tunnel_max_tasks: 0,
            max_tasks: DEFAULT_MAX_TASKS,
        }
    }
}

/// The three task lanes, the tunnels and the phase statistics.
#[derive(Clone, Debug, PartialEq)]
pub struct LanePlan {
    pub opening: Vec<LaneTask>,
    pub middlegame: Vec<LaneTask>,
    pub endgame: Vec<LaneTask>,
    pub tunnels: Vec<Tunnel>,
    pub phase_counts: PhaseCounts,
    /// Lightest material among DAG nodes and tunnel tasks.
    pub min_pieces: u32,
    pub max_ply_seen: u32,
    pub nodes: usize,
    pub evaluated: usize,
    pub pending_tasks: usize,
    pub anchors: usize,
    pub tunnels_reached: usize,
}

/// Count every DAG node by phase and take the material / ply bounds.
fn phase_statistics(dag: &ReachDag, endgame_pieces: u32) -> (PhaseCounts, u32, u32) {
    let mut counts = PhaseCounts::default();
    let mut min_pieces = u32::MAX;
    let mut max_ply_seen = 0u32;
    for node in dag.nodes.values() {
        max_ply_seen = max_ply_seen.max(node.ply);
        let phase = if node.pieces > 0 {
            min_pieces = min_pieces.min(node.pieces);
            Phase::classify(node.ply, node.pieces, endgame_pieces)
        } else {
            Phase::classify(node.ply, u32::MAX, endgame_pieces)
        };
        counts.add(phase);
    }
    if min_pieces == u32::MAX {
        min_pieces = 0;
    }
    (counts, min_pieces, max_ply_seen)
}

/// The frontier tasks in the opening lane, the middlegame lane and the
/// endgame frontier list (tunnel tasks are added by [`tunnels_from_anchors`]).
fn frontier_lanes(
    map: &EvalMap,
    dag: &ReachDag,
    report: &PlanReport,
    log_r: &HashMap<u64, f64>,
    weight: &WeightConfig,
    lc: &LaneConfig,
) -> (Vec<LaneTask>, Vec<LaneTask>, Vec<LaneTask>) {
    // First parent of every child key (the expanded node that created the edge).
    let mut parent: HashMap<u64, u64> = HashMap::new();
    for node in dag.nodes.values() {
        if node.status == NodeStatus::Expanded {
            for e in &node.edges {
                parent.entry(e.key).or_insert(node.key);
            }
        }
    }
    let (mut opening, mut middlegame, mut endgame) = (Vec::new(), Vec::new(), Vec::new());
    for row in &report.tasks {
        let pieces = piece_count(&row.fen);
        let phase = Phase::classify(row.ply, pieces, lc.endgame_pieces);
        let lr = log_r.get(&row.key).copied().unwrap_or(f64::NEG_INFINITY);
        let gap = parent
            .get(&row.key)
            .and_then(|pk| map.get(*pk))
            .and_then(|rec| wdl_gap_u(rec, weight));
        let sharp = sharpness(gap, lc.gap_scale);
        let task = LaneTask {
            key: row.key,
            fen: row.fen.clone(),
            ply: row.ply,
            pieces,
            phase,
            source: TaskSource::Frontier,
            log_r: lr,
            gap_u: gap,
            sharpness: sharp,
            score: log_score(lr, sharp),
            priority: row.priority,
            anchor_key: None,
        };
        match phase {
            Phase::Opening => opening.push(task),
            Phase::Middlegame => middlegame.push(task),
            Phase::Endgame => endgame.push(task),
        }
    }
    opening.sort_by(|a, b| b.priority.total_cmp(&a.priority).then(a.key.cmp(&b.key)));
    middlegame.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then(b.priority.total_cmp(&a.priority))
            .then(a.key.cmp(&b.key))
    });
    endgame.sort_by(|a, b| b.priority.total_cmp(&a.priority).then(a.key.cmp(&b.key)));
    (opening, middlegame, endgame)
}

/// Tunnel from the highest-reach evaluated middlegame anchors: the tunnels,
/// their tasks as endgame-lane entries, how many anchors reached the endgame
/// and how many anchors were tried.
fn tunnels_from_anchors(
    map: &EvalMap,
    dag: &ReachDag,
    log_r: &HashMap<u64, f64>,
    weight: &WeightConfig,
    lc: &LaneConfig,
) -> (Vec<Tunnel>, Vec<LaneTask>, usize, usize) {
    let mut anchors: Vec<(u64, u32, f64)> = dag
        .nodes
        .values()
        .filter(|n| {
            n.status == NodeStatus::Expanded
                && n.pieces > 0
                && Phase::classify(n.ply, n.pieces, lc.endgame_pieces) == Phase::Middlegame
        })
        .map(|n| {
            (
                n.key,
                n.ply,
                log_r.get(&n.key).copied().unwrap_or(f64::NEG_INFINITY),
            )
        })
        .collect();
    anchors.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    anchors.truncate(lc.tunnel_anchors);
    let tcfg = TunnelConfig {
        endgame_pieces: lc.endgame_pieces,
        beam: lc.tunnel_beam.max(1),
        max_steps: lc.tunnel_max_steps,
        min_depth: lc.tunnel_min_depth,
    };
    let (mut tunnels, mut tasks, mut reached) = (Vec::new(), Vec::new(), 0usize);
    // Anchors share paths, so their tunnels often block on the same position:
    // emit each blocked position once, so every endgame task is a real one.
    let mut seen: HashSet<u64> = HashSet::new();
    for &(key, ply, anchor_lr) in &anchors {
        let Some(fen) = dag.fen(key) else { continue };
        let tunnel = tunnel_from(map, weight, key, fen, ply, anchor_lr, &tcfg);
        for t in &tunnel.tasks {
            if !seen.insert(t.key) {
                continue;
            }
            tasks.push(LaneTask {
                key: t.key,
                fen: t.fen.clone(),
                ply: t.ply,
                pieces: t.pieces,
                phase: Phase::classify(t.ply, t.pieces, lc.endgame_pieces),
                source: match t.reason {
                    TaskReason::Missing => TaskSource::Tunnel,
                    TaskReason::Shallow => TaskSource::Shallow,
                },
                log_r: t.log_r,
                gap_u: None,
                sharpness: 0.0,
                score: t.log_r,
                priority: 0.0,
                anchor_key: Some(key),
            });
        }
        if tunnel.reached {
            reached += 1;
        }
        tunnels.push(tunnel);
        if lc.tunnel_max_tasks > 0 && tasks.len() >= lc.tunnel_max_tasks {
            break;
        }
    }
    if lc.tunnel_max_tasks > 0 {
        tasks.truncate(lc.tunnel_max_tasks);
    }
    (tunnels, tasks, reached, anchors.len())
}

/// Plan the three reach-phase lanes, the tunnels and the phase statistics.
pub fn plan_lanes(
    map: &EvalMap,
    cfg: &DoeConfig,
    freq: &FreqTable,
    lc: &LaneConfig,
) -> Result<LanePlan, String> {
    cfg.validate()?;
    let mut full = cfg.clone();
    full.max_tasks = usize::MAX; // every pending frontier row; sliced per lane below
    let (report, dag) = expand_with(map, &full, freq)?;
    let log_r = log_reach(&dag, START_POSITION_KEY);
    let (phase_counts, min_pieces, max_ply_seen) = phase_statistics(&dag, lc.endgame_pieces);
    let (mut opening, mut middlegame, endgame_front) =
        frontier_lanes(map, &dag, &report, &log_r, &cfg.weight, lc);
    let (tunnels, tunnel_tasks, tunnels_reached, anchors) =
        tunnels_from_anchors(map, &dag, &log_r, &cfg.weight, lc);
    // `min_pieces` also follows the tunnel frontier, which lies past the
    // DAG's ply cap and would otherwise leave it stuck at the DAG minimum.
    let min_pieces = tunnel_tasks
        .iter()
        .map(|t| t.pieces)
        .fold(min_pieces, u32::min);
    let mut endgame = tunnel_tasks;
    endgame.extend(endgame_front);
    opening.truncate(lc.max_tasks);
    middlegame.truncate(lc.max_tasks);
    endgame.truncate(lc.max_tasks);
    Ok(LanePlan {
        opening,
        middlegame,
        endgame,
        tunnels,
        phase_counts,
        min_pieces,
        max_ply_seen,
        nodes: dag.nodes.len(),
        evaluated: report.summary.evaluated,
        pending_tasks: report.tasks.len(),
        anchors,
        tunnels_reached,
    })
}
