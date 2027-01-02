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

/// Distinct tunnel (or shallow) tasks in the endgame lane: the plan dedupes
/// blocked positions across anchors, so this is what the lane carries.
pub fn tunnel_task_count(plan: &LanePlan) -> usize {
    plan.endgame
        .iter()
        .filter(|t| t.anchor_key.is_some())
        .count()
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

/// The whole plan: schema, summary, the three lanes and the tunnels.
pub fn plan_json(plan: &LanePlan, cfg: &DoeConfig, lc: &LaneConfig) -> String {
    let tunnels: Vec<String> = plan.tunnels.iter().map(tunnel_json).collect();
    format!(
        "{{\n \"schema\":\"{schema}\",\n \"tool\":\"polywdl\",\n \"version\":\"{version}\",\n\
         \x20\"summary\":{summary},\n \"lanes\":{{\n  \
         \"opening\":{opening},\n  \"middlegame\":{middlegame},\n  \"endgame\":{endgame}\n }},\n\
         \x20\"tunnels\":[{tunnels}]\n}}\n",
        schema = LANES_SCHEMA,
        version = env!("CARGO_PKG_VERSION"),
        summary = summary_body(plan, cfg, lc),
        opening = lane_json(&plan.opening, "opening"),
        middlegame = lane_json(&plan.middlegame, "middlegame"),
        endgame = lane_json(&plan.endgame, "endgame"),
        tunnels = tunnels.join(",")
    )
}

/// The phase statistics document (`--summary`).
pub fn summary_json(plan: &LanePlan, cfg: &DoeConfig, lc: &LaneConfig) -> String {
    let w = &cfg.weight;
    format!(
        "{{\n \x20\"schema\": \"{schema}\",\n \x20\"tool\": \"polywdl\",\n \x20\"version\": \"{version}\",\n\
         \x20\"params\": {{\n   \"mode\": \"{mode}\",\n   \"wdl_model\": \"{model}\",\n   \
         \"tau\": {tau},\n   \"cutoff_delta_u\": {cutu},\n   \"cutoff_delta_cp\": {cutcp},\n   \
         \"multipv\": {multipv},\n   \"max_ply\": {maxply},\n   \"endgame_max_ply\": {egply},\n   \
         \"endgame_boost\": {egboost},\n   \"endgame_pieces\": {egpieces},\n   \
         \"gap_scale\": {scale},\n   \"tunnel_anchors\": {anchors},\n   \"tunnel_beam\": {beam},\n   \
         \"tunnel_min_depth\": {mindepth},\n   \"tunnel_max_steps\": {maxsteps},\n   \
         \"max_tasks\": {maxtasks}\n \x20}},\n \x20\"summary\": {body}\n}}\n",
        schema = LANES_SCHEMA,
        version = env!("CARGO_PKG_VERSION"),
        mode = cfg.mode.name(),
        model = w.model.name(),
        tau = num(w.tau),
        cutu = num(w.cutoff_delta_u),
        cutcp = w.cutoff_delta_cp,
        multipv = cfg.multipv,
        maxply = cfg.max_ply,
        egply = cfg.endgame_max_ply,
        egboost = num(cfg.endgame_boost),
        egpieces = lc.endgame_pieces,
        scale = num(lc.gap_scale),
        anchors = lc.tunnel_anchors,
        beam = lc.tunnel_beam,
        mindepth = lc.tunnel_min_depth,
        maxsteps = lc.tunnel_max_steps,
        maxtasks = lc.max_tasks,
        body = summary_body(plan, cfg, lc)
    )
}
