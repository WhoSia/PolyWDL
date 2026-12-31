//! `plan-doe` and `tiers` subcommands (v0.9).

use std::fs;
use std::io::{self, BufReader};

use polywdl::build::BuildConfig;
use polywdl::doe::config::{DoeConfig, Order};
use polywdl::doe::evalmap::load;
use polywdl::doe::expand::{run_plan, StepStatus};
use polywdl::doe::report::{plan_jsonl, summary_json, summary_line};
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
    let input = input.unwrap_or_else(|| "-".to_string());
