//! Plan JSONL lines and the summary JSON document of `plan-doe` (v0.9).

use crate::doe::evalmap::EvalMap;
use crate::doe::expand::{PlanReport, PlanStep, StepStatus, TaskRow};

/// Schema identifier of the summary document.
pub const DOE_SCHEMA: &str = "polywdl.doe.v1";

fn status_name(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Evaluated => "evaluated",
        StepStatus::Pending => "pending",
    }
}

/// Shortest scientific notation that round-trips a numeric JSON value.
pub fn e10(x: f64) -> String {
    format!("{x:.10e}")
}

fn plain(x: f64) -> String {
    crate::build::json_f64(x)
}

fn arr(values: &[f64]) -> String {
    let items: Vec<String> = values.iter().map(|&x| e10(x)).collect();
    format!("[{}]", items.join(","))
}

/// One plan line (JSON object, newline terminated).
pub fn plan_line(step: &PlanStep) -> String {
    format!(
        "{{\"rank\":{},\"status\":\"{}\",\"key\":\"0x{:016x}\",\"ply\":{},\
         \"r_dag\":{},\"priority\":{},\"entries\":{}}}\n",
        step.rank,
        status_name(step.status),
        step.key,
        step.ply,
        e10(step.r_dag),
        e10(step.priority),
        step.entries
    )
}

/// All plan lines in rank order.
pub fn plan_jsonl(report: &PlanReport) -> String {
    report.steps.iter().map(plan_line).collect()
}

/// One frontier task line: a pending position ready for `plan_shards.py`.
pub fn task_line(task: &TaskRow) -> String {
    format!(
        "{{\"key\":\"{:016x}\",\"fen\":\"{}\",\"ply\":{},\"r_dag\":{},\"priority\":{}}}\n",
        task.key,
        task.fen,
        task.ply,
        e10(task.r_dag),
        e10(task.priority)
    )
}

/// All pending frontier tasks in plan order.
pub fn tasks_jsonl(report: &PlanReport) -> String {
    report.tasks.iter().map(task_line).collect()
}

/// Deterministic summary JSON (`polywdl.doe.v1`).
pub fn summary_json(report: &PlanReport, map: &EvalMap) -> String {
    let c = &report.config;
    let w = &c.weight;
    let s = &report.summary;
    let top_k = match w.top_k {
        Some(k) => k.to_string(),
        None => "null".to_string(),
    };
    let max_evals = match c.max_evals {
        Some(m) => m.to_string(),
        None => "null".to_string(),
    };
    format!(
        "{{\n\
         \x20 \"schema\": \"{schema}\",\n\
         \x20 \"tool\": \"polywdl\",\n\
         \x20 \"version\": \"{version}\",\n\
         \x20 \"params\": {{\n\
         \x20   \"order\": \"{order}\",\n\
         \x20   \"mode\": \"{mode}\",\n\
         \x20   \"wdl_model\": \"{model}\",\n\
         \x20   \"tau\": {tau},\n\
         \x20   \"cutoff_delta_u\": {cutu},\n\
         \x20   \"cutoff_delta_cp\": {cutcp},\n\
         \x20   \"beta\": {beta},\n\
         \x20   \"top_k\": {top_k},\n\
         \x20   \"multipv\": {multipv},\n\
         \x20   \"max_ply\": {maxply},\n\
         \x20   \"depth\": {depth},\n\
         \x20   \"b_hat\": {bhat},\n\
         \x20   \"gamma\": {gamma},\n\
         \x20   \"freq_alpha\": {alpha},\n\
         \x20   \"novelty_lambda\": {lambda},\n\
         \x20   \"cost\": {cost},\n\
         \x20   \"max_evals\": {max_evals},\n\
         \x20   \"max_tasks\": {maxtasks}\n\
         \x20 }},\n\
         \x20 \"input\": {{ \"lines\": {lines}, \"skipped\": {skipped}, \
         \"duplicates\": {dups}, \"records\": {records} }},\n\
         \x20 \"summary\": {{\n\
         \x20   \"evaluated\": {evaluated},\n\
         \x20   \"entries_emitted\": {entries},\n\
         \x20   \"unique_keys\": {unique},\n\
         \x20   \"frontier_nodes\": {frontier},\n\
         \x20   \"no_record_leaves\": {no_rec},\n\
         \x20   \"beyond_max_ply\": {beyond},\n\
         \x20   \"transposition_edges\": {trans},\n\
         \x20   \"repetition_edges\": {rep},\n\
         \x20   \"frontier_merges\": {fmerge},\n\
         \x20   \"reused_evaluated\": {reuse},\n\
         \x20   \"leaf_merges\": {lmerge},\n\
         \x20   \"illegal_dropped\": {illegal},\n\
         \x20   \"max_ply_reached\": {maxply_reached},\n\
         \x20   \"mean_eval_ply\": {mean_ply},\n\
         \x20   \"dedup_rate\": {dedup},\n\
         \x20   \"expected_book_ply\": {exp_ply},\n\
         \x20   \"budget_exhausted\": {budget},\n\
         \x20   \"freq_records\": {freq_records},\n\
         \x20   \"freq_nodes\": {freq_nodes},\n\
         \x20   \"branch_nodes\": {branch_nodes},\n\
         \x20   \"reach_by_ply\": {reach}\n\
         \x20 }}\n\
         }}\n",
        schema = DOE_SCHEMA,
        version = env!("CARGO_PKG_VERSION"),
        order = c.order.name(),
        mode = c.mode.name(),
        model = w.model.name(),
        tau = plain(w.tau),
        cutu = plain(w.cutoff_delta_u),
        cutcp = w.cutoff_delta_cp,
        beta = plain(w.beta),
        multipv = c.multipv,
        maxply = c.max_ply,
        depth = c.depth,
        bhat = plain(c.b_hat),
        gamma = plain(c.gamma),
        lambda = plain(c.novelty_lambda),
        alpha = plain(c.freq_alpha),
        cost = plain(c.cost()),
        maxtasks = c.max_tasks,
        lines = map.lines,
        skipped = map.skipped,
        dups = map.duplicates,
        records = map.records.len(),
        evaluated = s.evaluated,
        entries = s.entries_emitted,
        unique = s.unique_keys,
        frontier = s.frontier_nodes,
        no_rec = s.no_record_leaves,
        beyond = s.beyond_max_ply,
        trans = s.transposition_edges,
        rep = s.repetition_edges,
        fmerge = s.frontier_merges,
        reuse = s.reused_evaluated,
        lmerge = s.leaf_merges,
        illegal = s.illegal_dropped,
        maxply_reached = s.max_ply_reached,
        mean_ply = plain(s.mean_eval_ply()),
        dedup = plain(s.dedup_rate()),
        exp_ply = plain(s.expected_book_ply),
        budget = s.budget_exhausted,
        branch_nodes = s.branch_nodes,
        freq_nodes = s.freq_nodes,
        freq_records = s.freq_records,
        reach = arr(&s.reach_by_ply),
    )
}

/// One human-readable progress line.
pub fn summary_line(report: &PlanReport) -> String {
    let s = &report.summary;
    format!(
        "plan-doe: evaluated={} entries={} unique_keys={} frontier={} no_record_leaves={} \
         beyond_max_ply={} | transpositions: edges={} repetition={} frontier_merges={} \
         reused_evaluated={} leaf_merges={} | reach: expected_book_ply={:.6} max_ply_reached={} \
         mean_eval_ply={:.3} dedup_rate={:.4} budget_exhausted={}",
        s.evaluated,
        s.entries_emitted,
        s.unique_keys,
        s.frontier_nodes,
        s.no_record_leaves,
        s.beyond_max_ply,
        s.transposition_edges,
        s.repetition_edges,
        s.frontier_merges,
        s.reused_evaluated,
        s.leaf_merges,
        s.expected_book_ply,
        s.max_ply_reached,
        s.mean_eval_ply(),
        s.dedup_rate(),
        s.budget_exhausted
    )
}
