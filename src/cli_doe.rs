//! `plan-doe` and `tiers` subcommands (v0.9).

use std::fs;
use std::io::{self, BufReader};

use polywdl::build::BuildConfig;
use polywdl::doe::config::{DoeConfig, Mode, Order};
use polywdl::doe::evalmap::load;
use polywdl::doe::expand::{run_plan_with, StepStatus};
use polywdl::doe::freq::FreqTable;
use polywdl::doe::report::{plan_jsonl, summary_json, summary_line, tasks_jsonl};
use polywdl::doe::tier::{tier_profiles_json, TierPreset, TIER_PRESETS};
use polywdl::profile::BookProfile;
use polywdl::wdl::WdlModel;

/// Apply `--profile` (a tier preset or a book profile) to a DOE config.
pub fn apply_profile(cfg: &mut DoeConfig, name: &str) -> Result<(), String> {
    if let Ok(tier) = TierPreset::parse(name) {
        tier.apply(cfg);
        return Ok(());
    }
    let profile = BookProfile::parse(name)?;
    let mut book = BuildConfig {
        weight: cfg.weight.clone(),
        multipv: cfg.multipv,
        max_ply: cfg.max_ply,
        ..BuildConfig::default()
    };
    profile.apply(&mut book);
    cfg.weight = book.weight;
    cfg.multipv = book.multipv;
    cfg.max_ply = book.max_ply;
    Ok(())
}

fn opt_text<T: std::fmt::Display>(v: Option<T>) -> String {
    match v {
        Some(x) => x.to_string(),
        None => "none".to_string(),
    }
}

/// `polywdl plan-doe <EVAL.jsonl|-> [-o <PLAN.jsonl>] [--summary <OUT.json>]`
pub fn cmd_plan_doe(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut out: Option<String> = None;
    let mut summary_path: Option<String> = None;
    let mut tasks_path: Option<String> = None;
    let mut freq_path: Option<String> = None;
    let mut cfg = DoeConfig::default();
    if let Some(pos) = args.iter().position(|a| a == "--profile") {
        let name = args.get(pos + 1).ok_or("--profile needs a profile name")?;
        apply_profile(&mut cfg, name)?;
    }
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => out = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--summary" => summary_path = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--tasks" => tasks_path = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--profile" => {
                crate::next_arg(args, &mut i)?;
            }
            "--tau" => cfg.weight.tau = crate::parse_opt(args, &mut i, "--tau")?,
            "--cutoff-u" => {
                cfg.weight.cutoff_delta_u = crate::parse_opt(args, &mut i, "--cutoff-u")?
            }
            "--cutoff-cp" => {
                cfg.weight.cutoff_delta_cp = crate::parse_opt(args, &mut i, "--cutoff-cp")?
            }
            "--beta" => cfg.weight.beta = crate::parse_opt(args, &mut i, "--beta")?,
            "--quant-sum" => cfg.weight.quant_sum = crate::parse_opt(args, &mut i, "--quant-sum")?,
            "--top-k" => cfg.weight.top_k = Some(crate::parse_opt(args, &mut i, "--top-k")?),
            "--model" => cfg.weight.model = WdlModel::parse(crate::next_arg(args, &mut i)?)?,
            "--multipv" => cfg.multipv = crate::parse_opt(args, &mut i, "--multipv")?,
            "--max-ply" => cfg.max_ply = crate::parse_opt(args, &mut i, "--max-ply")?,
            "--depth" => cfg.depth = crate::parse_opt(args, &mut i, "--depth")?,
            "--b" => cfg.b_hat = crate::parse_opt(args, &mut i, "--b")?,
            "--gamma" => cfg.gamma = crate::parse_opt(args, &mut i, "--gamma")?,
            "--c" => cfg.c_override = Some(crate::parse_opt(args, &mut i, "--c")?),
            "--max-evals" => cfg.max_evals = Some(crate::parse_opt(args, &mut i, "--max-evals")?),
            "--max-tasks" => cfg.max_tasks = crate::parse_opt(args, &mut i, "--max-tasks")?,
            "--order" => cfg.order = Order::parse(crate::next_arg(args, &mut i)?)?,
            "--mode" => cfg.mode = Mode::parse(crate::next_arg(args, &mut i)?)?,
            "--freq" => freq_path = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--alpha" => cfg.freq_alpha = crate::parse_opt(args, &mut i, "--alpha")?,
            "--lambda" => cfg.novelty_lambda = crate::parse_opt(args, &mut i, "--lambda")?,
            "--endgame-pieces" => {
                cfg.endgame_pieces = crate::parse_opt(args, &mut i, "--endgame-pieces")?
            }
            "--endgame-max-ply" => {
                cfg.endgame_max_ply = crate::parse_opt(args, &mut i, "--endgame-max-ply")?
            }
            "--endgame-boost" => {
                cfg.endgame_boost = crate::parse_opt(args, &mut i, "--endgame-boost")?
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown argument '{other}'"))
            }
            other => {
                if input.is_some() {
                    return Err("plan-doe takes one input JSONL (or - for stdin)".to_string());
                }
                input = Some(other.to_string());
            }
        }
        i += 1;
    }
    cfg.validate()?;
    if cfg.mode == Mode::Doe && freq_path.is_some() {
        return Err("--freq needs --mode freq-novelty".to_string());
    }
    if tasks_path.is_some() && cfg.max_tasks == 0 {
        return Err("--tasks needs --max-tasks N (how many pending frontier tasks)".to_string());
    }
    let input = input.unwrap_or_else(|| "-".to_string());
    let reader: Box<dyn io::BufRead> = if input == "-" {
        Box::new(BufReader::new(io::stdin()))
    } else {
        Box::new(BufReader::new(
            fs::File::open(&input).map_err(|e| format!("{input}: {e}"))?,
        ))
    };
    let map = load(reader, cfg.multipv)?;
    let freq = match &freq_path {
        Some(path) => {
            let file = fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
            FreqTable::load(BufReader::new(file))?
        }
        None => FreqTable::default(),
    };
    let report = run_plan_with(&map, &cfg, &freq)?;
    let w = &cfg.weight;
    println!(
        "plan-doe: order={} mode={} model={} tau={} cutoff_u={} cutoff_cp={} beta={} top_k={} multipv={} \
         max_ply={} depth={} b={} gamma={} alpha={} lambda={} c={} max_evals={} max_tasks={}",
        cfg.order.name(),
        cfg.mode.name(),
        w.model.name(),
        w.tau,
        w.cutoff_delta_u,
        w.cutoff_delta_cp,
        w.beta,
        opt_text(w.top_k),
        cfg.multipv,
        cfg.max_ply,
        cfg.depth,
        cfg.b_hat,
        cfg.gamma,
        cfg.freq_alpha,
        cfg.novelty_lambda,
        cfg.cost(),
        opt_text(cfg.max_evals),
        cfg.max_tasks
    );
    println!(
        "input: lines={} skipped={} duplicates={} records={}",
        map.lines,
        map.skipped,
        map.duplicates,
        map.records.len()
    );
    if cfg.mode == Mode::FreqNovelty {
        println!(
            "freq: lines={} records={} duplicates={} skipped={} max_total={}",
            freq.lines,
            freq.len(),
            freq.duplicates,
            freq.skipped,
            freq.max_total
        );
    }
    println!("{}", summary_line(&report));
    let evaluated = report
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Evaluated)
        .count();
    println!(
        "steps: {evaluated} evaluated, {} pending",
        report.steps.len() - evaluated
    );
    let text = plan_jsonl(&report);
    match out {
        Some(path) => {
            fs::write(&path, &text).map_err(|e| format!("{path}: {e}"))?;
            println!("plan: {path} ({} lines)", report.steps.len());
        }
        None => print!("{text}"),
    }
    if let Some(path) = summary_path {
        fs::write(&path, summary_json(&report, &map)).map_err(|e| format!("{path}: {e}"))?;
        println!("summary: {path}");
    }
    if let Some(path) = tasks_path {
        fs::write(&path, tasks_jsonl(&report)).map_err(|e| format!("{path}: {e}"))?;
        println!("tasks: {path} ({} lines)", report.tasks.len());
    }
    Ok(())
}

/// `polywdl tiers [--json]`
pub fn cmd_tiers(args: &[String]) -> Result<(), String> {
    if let Some(arg) = args.first() {
        if arg == "--json" && args.len() == 1 {
            print!("{}", tier_profiles_json());
            return Ok(());
        }
        return Err(format!("unknown argument '{arg}'"));
    }
    for t in TIER_PRESETS {
        println!(
            "{}  {}  positions={} entries={} target_bytes={} mean_kept={} depth={} delta_u={} \
             delta_cp={} top_k={} multipv={} max_ply={} core_hours={} shards_at_300={}",
            t.name,
            t.label,
            t.positions,
            t.entries,
            t.target_bytes,
            t.mean_kept,
            t.eval_depth,
            t.cutoff_delta_u,
            t.cutoff_delta_cp,
            t.top_k,
            t.multipv,
            t.max_ply,
            t.core_hours,
            t.shards_at_300
        );
    }
    Ok(())
}
