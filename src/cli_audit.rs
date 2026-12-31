//! `spot-check plan` draws the positions; `spot-check verify` judges them.

use std::path::Path;

use polywdl::audit_check::audit;
use polywdl::audit_header::{header_path, Header};
use polywdl::audit_sample::AuditParams;
use polywdl::shard_ban::record_failure;
use polywdl::shard_manifest::Grid;

pub fn cmd_spot_check(args: &[String]) -> Result<(), String> {
    let (action, rest) = args
        .split_first()
        .ok_or("spot-check needs plan or verify")?;
    let (mut root, mut shard, mut name, mut out) = (".", "", "", "");
    let mut p = AuditParams {
        seed: String::new(),
        epsilon_permille: 20,
        gap_cp: 150,
        blunder_cp: 150,
    };
    let mut i = 0;
    while i < rest.len() {
        let flag = rest[i].as_str();
        let value = crate::next_arg(rest, &mut i)?;
        let cp = || value.parse::<i64>().map_err(|_| format!("bad {flag}"));
        match flag {
            "--root" => root = value,
            "--shard" => shard = value,
            "--submission" => name = value,
            "-o" => out = value,
            "--seed" => p.seed = value.to_string(),
            "--gap-cp" => p.gap_cp = cp()?,
            "--blunder-cp" => p.blunder_cp = cp()?,
            "--epsilon" => {
                let e: f64 = value.parse().map_err(|_| "bad --epsilon")?;
                p.epsilon_permille = (e * 1000.0).round() as i64;
            }
            other => return Err(format!("unknown argument '{other}'")),
        }
        i += 1;
    }
    if shard.len() != 5 || !shard.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("--shard must look like s0001".to_string());
    }
    let grid = Grid::open(Path::new(root))?;
    match action.as_str() {
        "plan" => crate::cli_audit_plan::plan(&grid, shard, name, p, out),
        "verify" => verify(&grid, shard),
        other => Err(format!("unknown spot-check action '{other}'")),
    }
}

fn verify(grid: &Grid, shard: &str) -> Result<(), String> {
    let name = Header::read(&header_path(&grid.root, shard))?.submission;
    let found = audit(grid, shard, &name)?.ok_or("the plan is for another shard")?;
    println!(
        "{shard}: sampled={} mismatches={} inconclusive={}",
        found.sample.keys().len(),
        found.mismatches.len(),
        found.inconclusive
    );
    for key in &found.mismatches {
        println!("mismatch {key:016x}");
    }
    if !found.mismatches.is_empty() {
        record_failure(&grid.root, &name, found.mismatches.len())?;
    }
    match found.passed() {
        true => Ok(()),
        false => Err(format!("{shard}: spot-check did not pass")),
    }
}
