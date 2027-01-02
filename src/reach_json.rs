//! JSON documents of the `plan-lanes` reach-phase planner (`polywdl.lanes.v1`).
//!
//! [`plan_json`] is the plan: the three lane task lists (each a JSON array in
//! planning order) and the tunnels (path FEN chains plus their blocked tasks).
//! [`summary_json`] is the phase statistics document: `phase_counts`,
//! `min_pieces`, `max_ply_seen`, lane counts and tunnel counts. Both embed the
//! same `summary` object ([`summary_body`]).

use crate::doe::config::DoeConfig;
use crate::polyglot::move_to_uci;
use crate::reach::{LaneConfig, LanePlan, LaneTask, Tunnel};

/// Schema identifier of the plan and summary documents.
pub const LANES_SCHEMA: &str = "polywdl.lanes.v1";

fn num(x: f64) -> String {
    if x.is_finite() {
        crate::build::json_f64(x)
    } else {
        "null".to_string()
    }
}

fn opt_num(x: Option<f64>) -> String {
    match x {
        Some(v) => num(v),
        None => "null".to_string(),
    }
}

fn anchor_text(t: &LaneTask) -> String {
    match t.anchor_key {
        Some(k) => format!("\"{k:016x}\""),
        None => "null".to_string(),
    }
}

/// One lane task: key, FEN, ply, pieces, phase, source, reach, gap and score.
pub fn task_json(t: &LaneTask, lane: &str) -> String {
    format!(
        "{{\"key\":\"{:016x}\",\"fen\":\"{}\",\"ply\":{},\"pieces\":{},\"phase\":\"{}\",\
         \"lane\":\"{}\",\"source\":\"{}\",\"log_r\":{},\"r\":{},\"gap_u\":{},\
         \"sharpness\":{},\"score\":{},\"priority\":{},\"anchor_key\":{}}}",
        t.key,
        t.fen,
        t.ply,
        t.pieces,
        t.phase.name(),
        lane,
        t.source.name(),
        num(t.log_r),
        num(t.log_r.exp()),
        opt_num(t.gap_u),
        num(t.sharpness),
        num(t.score),
        num(t.priority),
        anchor_text(t)
    )
}

/// A lane task list as a JSON array, in planning order.
pub fn lane_json(tasks: &[LaneTask], lane: &str) -> String {
    let items: Vec<String> = tasks.iter().map(|t| task_json(t, lane)).collect();
    format!("[{}]", items.join(","))
}

/// One tunnel: anchor, path steps (with the move and capture flag) and tasks.
pub fn tunnel_json(t: &Tunnel) -> String {
    let steps: Vec<String> = t
        .path
        .iter()
        .map(|s| {
            let mv = match s.mv {
                Some(m) => format!("\"{}\"", move_to_uci(m)),
                None => "null".to_string(),
            };
            format!(
                "{{\"key\":\"{:016x}\",\"fen\":\"{}\",\"ply\":{},\"pieces\":{},\
                 \"mv\":{},\"capture\":{},\"log_r\":{}}}",
                s.key,
                s.fen,
                s.ply,
                s.pieces,
                mv,
                s.capture,
                num(s.log_r)
            )
        })
        .collect();
    let tasks: Vec<String> = t
        .tasks
        .iter()
        .map(|x| {
            format!(
                "{{\"key\":\"{:016x}\",\"fen\":\"{}\",\"ply\":{},\"pieces\":{},\
                 \"reason\":\"{}\",\"log_r\":{}}}",
                x.key,
                x.fen,
                x.ply,
                x.pieces,
                x.reason.name(),
                num(x.log_r)
            )
        })
        .collect();
    format!(
        "{{\"anchor_key\":\"{:016x}\",\"anchor_ply\":{},\"anchor_pieces\":{},\
         \"anchor_log_r\":{},\"reached\":{},\"path\":[{}],\"tasks\":[{}]}}",
        t.anchor_key,
        t.anchor_ply,
        t.anchor_pieces,
        num(t.anchor_log_r),
        t.reached,
        steps.join(","),
        tasks.join(",")
    )
}

fn tunnel_task_count(plan: &LanePlan) -> usize {
    plan.tunnels.iter().map(|t| t.tasks.len()).sum()
}

/// The compact `summary` object shared by the plan and the summary document.
pub fn summary_body(plan: &LanePlan, cfg: &DoeConfig, lc: &LaneConfig) -> String {
    let p = &plan.phase_counts;
    format!(
        "{{\"phase_counts\":{{\"opening\":{},\"middlegame\":{},\"endgame\":{}}},\
         \"min_pieces\":{},\"max_ply_seen\":{},\"nodes\":{},\"evaluated\":{},\
         \"pending_tasks\":{},\"lane_counts\":{{\"opening\":{},\"middlegame\":{},\
         \"endgame\":{}}},\"tunnels\":{{\"anchors\":{},\"reached\":{},\"tasks\":{}}},\
         \"max_ply\":{},\"endgame_pieces\":{},\"gap_scale\":{},\"tunnel_anchors\":{},\
         \"tunnel_beam\":{},\"tunnel_min_depth\":{}}}",
        p.opening,
        p.middlegame,
        p.endgame,
        plan.min_pieces,
        plan.max_ply_seen,
        plan.nodes,
        plan.evaluated,
        plan.pending_tasks,
        plan.opening.len(),
        plan.middlegame.len(),
        plan.endgame.len(),
        plan.anchors,
        plan.tunnels_reached,
        tunnel_task_count(plan),
        cfg.max_ply,
        lc.endgame_pieces,
        num(lc.gap_scale),
        lc.tunnel_anchors,
        lc.tunnel_beam,
        lc.tunnel_min_depth
    )
}

