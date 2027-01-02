//! `plan-lanes` — the v1.0 reach-phase lane planner.
//!
//! Reads the eval master JSONL, runs the v0.9 DAG expansion (with the same
//! `--mode`, `--freq` and ply-rule flags as `plan-doe`) and writes the three
//! task lanes (`opening`, `middlegame`, `endgame`), the endgame tunnels and
//! the phase statistics.

use std::fs;
use std::io::{self, BufReader};

use polywdl::doe::config::{DoeConfig, Mode};
use polywdl::doe::evalmap::load;
use polywdl::doe::freq::FreqTable;
use polywdl::reach::{plan_lanes, LaneConfig};
use polywdl::reach_json::{plan_json, summary_json};

/// The parsed and validated `plan-lanes` arguments.
pub struct LaneArgs {
    pub input: Option<String>,
    pub out: Option<String>,
    pub summary_path: Option<String>,
    pub freq_path: Option<String>,
    pub cfg: DoeConfig,
    pub lc: LaneConfig,
}

/// Parse and validate the `plan-lanes` flags.
pub fn parse_lanes_args(args: &[String]) -> Result<LaneArgs, String> {
    let mut a = LaneArgs {
        input: None,
        out: None,
        summary_path: None,
        freq_path: None,
        cfg: DoeConfig::default(),
        lc: LaneConfig::default(),
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => a.out = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--summary" => a.summary_path = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--mode" => a.cfg.mode = Mode::parse(crate::next_arg(args, &mut i)?)?,
            "--freq" => a.freq_path = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--alpha" => a.cfg.freq_alpha = crate::parse_opt(args, &mut i, "--alpha")?,
            "--lambda" => a.cfg.novelty_lambda = crate::parse_opt(args, &mut i, "--lambda")?,
            "--depth" => a.cfg.depth = crate::parse_opt(args, &mut i, "--depth")?,
            "--multipv" => a.cfg.multipv = crate::parse_opt(args, &mut i, "--multipv")?,
            "--max-ply" => a.cfg.max_ply = crate::parse_opt(args, &mut i, "--max-ply")?,
            "--endgame-pieces" => {
                a.cfg.endgame_pieces = crate::parse_opt(args, &mut i, "--endgame-pieces")?
            }
            "--endgame-max-ply" => {
                a.cfg.endgame_max_ply = crate::parse_opt(args, &mut i, "--endgame-max-ply")?
            }
            "--endgame-boost" => {
                a.cfg.endgame_boost = crate::parse_opt(args, &mut i, "--endgame-boost")?
            }
            "--gap-scale" => a.lc.gap_scale = crate::parse_opt(args, &mut i, "--gap-scale")?,
            "--tunnel-anchors" => {
                a.lc.tunnel_anchors = crate::parse_opt(args, &mut i, "--tunnel-anchors")?
            }
            "--tunnel-beam" => a.lc.tunnel_beam = crate::parse_opt(args, &mut i, "--tunnel-beam")?,
            "--tunnel-min-depth" => {
                a.lc.tunnel_min_depth = crate::parse_opt(args, &mut i, "--tunnel-min-depth")?
            }
            "--tunnel-max-steps" => {
                a.lc.tunnel_max_steps = crate::parse_opt(args, &mut i, "--tunnel-max-steps")?
            }
            "--tunnel-max-tasks" => {
                a.lc.tunnel_max_tasks = crate::parse_opt(args, &mut i, "--tunnel-max-tasks")?
            }
            "--max-tasks" => a.lc.max_tasks = crate::parse_opt(args, &mut i, "--max-tasks")?,
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown argument '{other}'"))
            }
            other => {
                if a.input.is_some() {
                    return Err("plan-lanes takes one input JSONL (or - for stdin)".to_string());
                }
                a.input = Some(other.to_string());
            }
        }
        i += 1;
    }
    a.cfg.validate()?;
    if a.cfg.mode == Mode::Doe && a.freq_path.is_some() {
        return Err("--freq needs --mode freq-novelty".to_string());
    }
    if a.lc.gap_scale <= 0.0 || !a.lc.gap_scale.is_finite() {
        return Err(format!("--gap-scale must be > 0 (got {})", a.lc.gap_scale));
    }
    if a.lc.tunnel_beam == 0 {
        return Err("--tunnel-beam must be >= 1".to_string());
    }
    if a.lc.tunnel_min_depth < 0 {
        return Err("--tunnel-min-depth must be >= 0".to_string());
    }
    if a.lc.tunnel_max_steps == 0 {
        return Err("--tunnel-max-steps must be >= 1".to_string());
    }
    a.lc.endgame_pieces = a.cfg.endgame_pieces;
    Ok(a)
}

/// `polywdl plan-lanes [<EVAL.jsonl>|-] [--out <PLAN.json>] [--summary <OUT.json>]`
pub fn cmd_plan_lanes(args: &[String]) -> Result<(), String> {
    let a = parse_lanes_args(args)?;
    let input = a.input.clone().unwrap_or_else(|| "-".to_string());
    let reader: Box<dyn io::BufRead> = if input == "-" {
        Box::new(BufReader::new(io::stdin()))
    } else {
        Box::new(BufReader::new(
            fs::File::open(&input).map_err(|e| format!("{input}: {e}"))?,
        ))
    };
    let map = load(reader, a.cfg.multipv)?;
    let freq = match &a.freq_path {
        Some(path) => {
            let file = fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
            FreqTable::load(BufReader::new(file))?
        }
        None => FreqTable::default(),
    };
    let plan = plan_lanes(&map, &a.cfg, &freq, &a.lc)?;
    let text = plan_json(&plan, &a.cfg, &a.lc);
    match &a.out {
        Some(path) => fs::write(path, &text).map_err(|e| format!("{path}: {e}"))?,
        None => print!("{text}"),
    }
    if let Some(path) = &a.summary_path {
        fs::write(path, summary_json(&plan, &a.cfg, &a.lc)).map_err(|e| format!("{path}: {e}"))?;
    }
    let p = &plan.phase_counts;
    let out = match &a.out {
        Some(path) => path.as_str(),
        None => "stdout",
    };
    println!(
        "plan-lanes: input_records={} mode={} evaluated={} nodes={} pending={} | lanes: opening={} \
         middlegame={} endgame={} | phases: opening={} middlegame={} endgame={} min_pieces={} \
         max_ply_seen={} | tunnels: anchors={} reached={} tasks={} | max_ply={} endgame_pieces={} \
         gap_scale={} tunnel_beam={} tunnel_min_depth={} out={}",
        map.records.len(),
        a.cfg.mode.name(),
        plan.evaluated,
        plan.nodes,
        plan.pending_tasks,
        plan.opening.len(),
        plan.middlegame.len(),
        plan.endgame.len(),
        p.opening,
        p.middlegame,
        p.endgame,
        plan.min_pieces,
        plan.max_ply_seen,
        plan.anchors,
        plan.tunnels_reached,
        plan.tunnels.iter().map(|t| t.tasks.len()).sum::<usize>(),
        a.cfg.max_ply,
        a.lc.endgame_pieces,
        a.lc.gap_scale,
        a.lc.tunnel_beam,
        a.lc.tunnel_min_depth,
        out
    );
    Ok(())
}

