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

