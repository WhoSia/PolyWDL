//! Plan JSONL lines and the summary JSON document of `plan-doe` (v0.9).

use crate::doe::evalmap::EvalMap;
use crate::doe::expand::{PlanReport, PlanStep, StepStatus};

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
         \x20   \"cost\": {cost},\n\
         \x20   \"max_evals\": {max_evals},\n\
         \x20   \"max_tasks\": {maxtasks}\n\
         \x20 }},\n\
         \x20 \"input\": {{ \"lines\": {lines}, \"skipped\": {skipped}, \
         \"duplicates\": {dups}, \"records\": {records} }},\n\
         \x20 \"summary\": {{\n\
