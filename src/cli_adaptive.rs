//! `plan-adaptive`: turn frontier tasks into adaptive width/depth todo rows.
//!
//! Reads a task JSONL (`plan-doe --tasks` rows or any `{key?, fen, ply?}`
//! rows) and a Lichess statistics cache, plans every task with
//! [`polywdl::adaptive::plan_position`], and writes todo rows that
//! `scripts/run_stockfish_todo.py` accepts directly: `multipv` and `min_depth`
//! are the planned evaluation width and depth, next to `target_depth`,
//! `target_multipv` and the `voi_score` that ordered them. There is no top-k
//! cap: the book keeps every line the plan evaluates.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, BufRead, BufReader, BufWriter, Write};

use polywdl::adaptive::{plan_position, AdaptiveProfile, Plan, StatsTable};
use polywdl::build::json_f64;
use polywdl::fen::{Color, Fen};
use polywdl::json_fields::{self, Object};
use polywdl::zobrist::hash_fen_str;

pub const TODO_SCHEMA: &str = "polywdl.adaptive_todo.v1";
pub const SUMMARY_SCHEMA: &str = "polywdl.adaptive_summary.v1";

struct Task {
    key: u64,
    fen: String,
    ply: u32,
    pieces: u32,
    priority: Option<f64>,
    order: usize,
}

struct Row {
    task: Task,
    plan: Plan,
}

/// `ply` of the task row, else derived from the FEN counters (0 when absent).
pub fn ply_of(fen: &Fen, given: Option<u32>) -> u32 {
    if let Some(p) = given {
        return p;
    }
    match fen.fullmove {
        Some(n) => 2 * n.saturating_sub(1) + u32::from(fen.turn == Color::Black),
        None => 0,
    }
}

fn parse_task(text: &str, order: usize) -> Result<Task, String> {
    let map: Object = json_fields::object(text)?;
    let fen_text = json_fields::text(&map, "fen")?.to_string();
    let key = match map.get("key") {
        Some(polywdl::json::Json::Str(s)) => {
            let hex = s.trim().strip_prefix("0x").unwrap_or(s.trim());
            u64::from_str_radix(hex, 16).map_err(|_| format!("bad key '{s}'"))?
        }
        _ => hash_fen_str(&fen_text)?,
    };
    let fen = Fen::parse(&fen_text)?;
    let given = match map.get("ply") {
        Some(polywdl::json::Json::Int(n)) if *n >= 0 => Some(*n as u32),
        _ => None,
    };
    let priority = json_fields::opt_number(&map, "priority")?;
    Ok(Task {
        key,
        fen: fen_text,
        ply: ply_of(&fen, given),
        pieces: fen.squares.iter().flatten().count() as u32,
        priority,
        order,
    })
}

/// One todo row: `run_stockfish_todo.py` reads `multipv` and `min_depth`.
fn row_json(r: &Row) -> String {
    let t = &r.task;
    let p = &r.plan;
    let mut out = format!(
        "{{\"schema\":\"{TODO_SCHEMA}\",\"key\":\"{:016x}\",\"fen\":\"{}\",\"ply\":{},\
         \"pieces\":{},\"multipv\":{},\"min_depth\":{},\"target_depth\":{},\"target_multipv\":{},\
         \"class\":\"{}\",\"exact\":{},\"bridge\":{},\"voi_score\":{},\"p_reach\":{},\"total\":{},\
         \"k_practical\":{},\"max_share\":{},\"ambiguity\":{}",
        t.key,
        t.fen,
        t.ply,
        t.pieces,
        p.multipv,
        p.depth,
        p.depth,
        p.multipv,
        p.class.name(),
        p.exact,
        p.bridge,
        json_f64(p.voi),
        json_f64(p.p_reach),
        p.total,
        p.k_practical,
        json_f64(p.max_share),
        json_f64(p.ambiguity)
    );
    if let Some(priority) = t.priority {
        out.push_str(&format!(",\"priority\":{}", json_f64(priority)));
    }
    out.push('}');
    out
}

/// Engine-cost model used for the saving estimate: `multipv * depth^2`.
pub fn cost_units(multipv: usize, depth: u32) -> u64 {
    multipv as u64 * depth as u64 * depth as u64
}

fn hist_json(hist: &BTreeMap<u32, usize>) -> String {
    let parts: Vec<String> = hist.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
    format!("{{{}}}", parts.join(","))
}

/// The summary document (`polywdl.adaptive_summary.v1`).
fn summary_json(profile: &str, rows: &[Row], tasks: usize, missing: usize) -> String {
    let mut classes = BTreeMap::new();
    let mut depths = BTreeMap::new();
    let mut multipvs = BTreeMap::new();
    let (mut cost, mut depth_sum, mut multipv_sum) = (0u64, 0u64, 0u64);
    for r in rows {
        *classes.entry(r.plan.class.name()).or_insert(0usize) += 1;
        *depths.entry(r.plan.depth).or_insert(0usize) += 1;
        *multipvs.entry(r.plan.multipv as u32).or_insert(0usize) += 1;
        cost += cost_units(r.plan.multipv, r.plan.depth);
        depth_sum += r.plan.depth as u64;
        multipv_sum += r.plan.multipv as u64;
    }
    let n = rows.len() as f64;
    let baseline = rows.len() as u64 * cost_units(5, 14);
    let ratio = if baseline > 0 {
        cost as f64 / baseline as f64
    } else {
        0.0
    };
    let class_parts: Vec<String> = classes
        .iter()
        .map(|(k, v)| format!("\"{k}\":{v}"))
        .collect();
    format!(
        "{{\"schema\":\"{SUMMARY_SCHEMA}\",\"profile\":\"{}\",\"tasks\":{},\"planned\":{},\
         \"missing_stats\":{},\"classes\":{{{}}},\"depth_hist\":{},\"multipv_hist\":{},\
         \"mean_depth\":{},\"mean_multipv\":{},\"cost\":{{\"model\":\"multipv*depth^2\",\
         \"total\":{},\"baseline_depth\":14,\"baseline_multipv\":5,\"baseline_total\":{},\
         \"ratio\":{},\"saving_pct\":{}}}}}\n",
        profile,
        tasks,
        rows.len(),
        missing,
        class_parts.join(","),
        hist_json(&depths),
        hist_json(&multipvs),
        json_f64(if n > 0.0 { depth_sum as f64 / n } else { 0.0 }),
        json_f64(if n > 0.0 { multipv_sum as f64 / n } else { 0.0 }),
        cost,
        baseline,
        json_f64(ratio),
        json_f64(100.0 * (1.0 - ratio))
    )
}

/// `polywdl plan-adaptive <TASKS.jsonl|-> --stats <STATS.jsonl> -o <TODO.jsonl>`
/// `[--summary <OUT.json>] [--max-ply N] [--limit N]`
pub fn cmd_plan_adaptive(args: &[String]) -> Result<(), String> {
    let (mut input, mut stats_path, mut out, mut summary) = (None, None, None, None);
    let (mut max_ply, mut limit) = (None::<u32>, 0usize);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--stats" => stats_path = Some(crate::next_arg(args, &mut i)?.to_string()),
            "-o" | "--out" => out = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--summary" => summary = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--max-ply" => max_ply = Some(crate::parse_opt(args, &mut i, "--max-ply")?),
            "--limit" => limit = crate::parse_opt(args, &mut i, "--limit")?,
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown argument '{other}'"))
            }
            other => {
                if input.is_some() {
                    return Err("plan-adaptive takes one task JSONL (or - for stdin)".to_string());
                }
                input = Some(other.to_string());
            }
        }
        i += 1;
    }
    let stats_path = stats_path.ok_or("plan-adaptive needs --stats <STATS.jsonl>")?;
    let out = out.ok_or("plan-adaptive needs -o <TODO.jsonl>")?;
    let profile = AdaptiveProfile::builtin("adaptive-v1")?;
    let stats_file = fs::File::open(&stats_path).map_err(|e| format!("{stats_path}: {e}"))?;
    let table = StatsTable::load(BufReader::new(stats_file))?;
    let input = input.unwrap_or_else(|| "-".to_string());
    let reader: Box<dyn BufRead> = if input == "-" {
        Box::new(BufReader::new(io::stdin()))
    } else {
        Box::new(BufReader::new(
            fs::File::open(&input).map_err(|e| format!("{input}: {e}"))?,
        ))
    };
    let (mut rows, mut tasks, mut missing, mut dropped_ply) = (Vec::new(), 0usize, 0usize, 0usize);
    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| format!("{input}: {e}"))?;
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        let task = parse_task(text, index).map_err(|e| format!("{input}:{}: {e}", index + 1))?;
        tasks += 1;
        if max_ply.is_some_and(|cap| task.ply >= cap) {
            dropped_ply += 1;
            continue;
        }
        let rec = table.get(task.key);
        if rec.is_none() {
            missing += 1;
        }
        let plan = plan_position(&profile, task.ply, task.pieces, rec, table.root_total);
        rows.push(Row { task, plan });
    }
    rows.sort_by(|a, b| {
        b.plan
            .voi
            .total_cmp(&a.plan.voi)
            .then(a.task.order.cmp(&b.task.order))
    });
    if limit > 0 && rows.len() > limit {
        rows.truncate(limit);
    }
    let mut writer = BufWriter::new(fs::File::create(&out).map_err(|e| format!("{out}: {e}"))?);
    for row in &rows {
        writeln!(writer, "{}", row_json(row)).map_err(|e| format!("{out}: {e}"))?;
    }
    writer.flush().map_err(|e| format!("{out}: {e}"))?;
    let text = summary_json("adaptive-v1", &rows, tasks, missing);
    if let Some(path) = &summary {
        fs::write(path, &text).map_err(|e| format!("{path}: {e}"))?;
    }
    let cost: u64 = rows
        .iter()
        .map(|r| cost_units(r.plan.multipv, r.plan.depth))
        .sum();
    let baseline = rows.len() as u64 * cost_units(5, 14);
    let saving = if baseline > 0 {
        100.0 * (1.0 - cost as f64 / baseline as f64)
    } else {
        0.0
    };
    let mean_depth = if rows.is_empty() {
        0.0
    } else {
        rows.iter().map(|r| r.plan.depth as f64).sum::<f64>() / rows.len() as f64
    };
    println!(
        "plan-adaptive: profile=adaptive-v1 tasks={tasks} planned={} dropped_ply={dropped_ply} \
         missing_stats={missing} mean_depth={mean_depth:.2} cost_units={cost} \
         baseline={baseline} saving_pct={saving:.1} stats_records={} root_total={} -> {out}",
        rows.len(),
        table.len(),
        table.root_total
    );
    Ok(())
}
