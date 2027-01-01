//! `grid-audit`: preflight of grid roots, then book yield and determinism.

use std::path::Path;

use polywdl::build::BuildConfig;
use polywdl::shard_audit::{audit_roots, check_book, duplicates, RootAudit};
use polywdl::shard_source::SourceReport;

use crate::cli_shards::ShardArgs;

/// `--book` plus the shard flags and the build tuning flags.
fn options(args: &[String]) -> Result<(ShardArgs, BuildConfig, Option<String>), String> {
    let (mut shards, mut cfg, mut book) = (ShardArgs::default(), BuildConfig::default(), None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--book" => book = Some(crate::next_arg(args, &mut i)?.to_string()),
            flag if crate::parse_build_flag(&mut cfg, args, &mut i, flag)? => {}
            flag if shards.flag(args, &mut i, flag)? => {}
            other => return Err(format!("unknown argument '{other}'")),
        }
        i += 1;
    }
    Ok((shards, cfg, book))
}

/// One line per root; missing, quarantined and boundary problems are appended.
fn report_root(a: &RootAudit, report: &SourceReport, max_ply: u32, problems: &mut Vec<String>) {
    let quarantined: Vec<_> = report
        .quarantined
        .iter()
        .filter(|q| q.root == a.index)
        .collect();
    println!(
        "root {}: shards={} receipts={} missing={} quarantined={} tasks={} ply={}..{} boundary={}",
        a.index,
        a.declared,
        a.receipts,
        a.missing.len(),
        quarantined.len(),
        a.tasks(),
        a.ply_min,
        a.ply_max,
        a.boundary
    );
    if !a.missing.is_empty() {
        problems.push(format!(
            "root {}: missing shards {}",
            a.index,
            a.missing.join(" ")
        ));
    }
    for q in quarantined {
        problems.push(format!(
            "root {}: quarantined {}: {}",
            a.index, q.shard_id, q.reason
        ));
    }
    if a.boundary > 0 {
        problems.push(format!(
            "root {}: {} tasks at ply >= {max_ply} (no book entry possible)",
            a.index, a.boundary
        ));
    }
}

/// The total line; duplicate keys and unverified submissions are problems.
fn report_total(audits: &[RootAudit], report: &SourceReport, problems: &mut Vec<String>) {
    let tasks: usize = audits.iter().map(|a| a.tasks()).sum();
    let (dup, cross) = duplicates(audits);
    let records =
        report.pinned_positions + report.pinned_extra_records + report.lichess_prior_positions;
    println!(
        "total: tasks={tasks} records={records} positions={} duplicates={dup} cross_root={cross} \
         unverified_submissions={}",
        report.pinned_positions, report.unverified_submissions
    );
    if dup > 0 {
        problems.push(format!(
            "duplicate task keys: {dup} (in several roots: {cross})"
        ));
    }
    if report.unverified_submissions > 0 {
        problems.push(format!(
            "unverified submissions: {}",
            report.unverified_submissions
        ));
    }
}

/// Rebuild the records and compare with `book`, then report the yield per root.
fn report_book(
    path: &str,
    jsonl: &str,
    audits: &[RootAudit],
    cfg: &BuildConfig,
    problems: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    if jsonl.is_empty() {
        problems.push("book: no verified record to rebuild from".to_string());
        return Ok(());
    }
    let b = check_book(Path::new(path), jsonl, cfg)?;
    println!(
        "book: bytes={} sha256={} reproducible={} rebuild_sha256={}",
        b.bytes,
        b.sha256,
        b.reproducible(),
        b.rebuilt_sha256
    );
    if !b.reproducible() {
        problems.push("book differs from a rebuild of these shards".to_string());
    }
    for a in audits {
        let (hit, zero) = b.yield_of(a);
        let n = a.tasks();
        let pct = if n == 0 {
            0.0
        } else {
            100.0 * hit as f64 / n as f64
        };
        println!("yield root {}: {hit}/{n} ({pct:.2}%)", a.index);
        for (id, len) in zero {
            warnings.push(format!("root {}: zero-yield shard {id} (0/{len})", a.index));
        }
    }
    Ok(())
}

pub fn cmd_grid_audit(args: &[String]) -> Result<(), String> {
    let (shards, cfg, book) = options(args)?;
    let Some((input, mode)) = shards.load_audit()? else {
        return Err("grid-audit needs --shards <ROOT>".to_string());
    };
    let audits = audit_roots(shards.roots(), i64::from(cfg.max_ply))?;
    let report = &input.report;
    let (mut problems, mut warnings): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    println!(
        "grid-audit: roots={} mode={} engine={} {} max_ply={}",
        audits.len(),
        mode.name(),
        report.engine.0,
        report.engine.1,
        cfg.max_ply
    );
    for a in &audits {
        report_root(a, report, cfg.max_ply, &mut problems);
    }
    report_total(&audits, report, &mut problems);
    if let Some(path) = &book {
        report_book(
            path,
            &input.jsonl,
            &audits,
            &cfg,
            &mut problems,
            &mut warnings,
        )?;
    }
    for w in &warnings {
        println!("warning: {w}");
    }
    for p in &problems {
        println!("problem: {p}");
    }
    println!(
        "audit: problems={} warnings={}",
        problems.len(),
        warnings.len()
    );
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!("grid-audit: {} problem(s) found", problems.len()))
    }
}
