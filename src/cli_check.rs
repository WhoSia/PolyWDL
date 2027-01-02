//! `check-evals`: validate an incoming evaluation JSONL before it is merged into a master file.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader};

use polywdl::eval::{parse_eval_line, select_block};
use polywdl::fen::Fen;
use polywdl::movegen::Position;

use polywdl::doe::config::piece_count;

/// Counters and samples of one file.
#[derive(Default)]
pub struct Report {
    pub lines: usize,
    pub ok: usize,
    pub rejected: usize,
    pub samples: Vec<String>,
    pub duplicate_keys: usize,
    pub depth_min: Option<i32>,
    pub depth_max: Option<i32>,
    pub below_depth: usize,
    pub pieces_min: Option<u32>,
    pub pieces_max: Option<u32>,
    pub endgame_le7: usize,
    pub pieces_hist: BTreeMap<u32, usize>,
}

/// Check every non-blank line; `min_depth` is the depth below which a record is counted.
pub fn check<R: BufRead>(reader: R, min_depth: i32) -> Result<Report, String> {
    let mut rep = Report::default();
    let mut seen = HashSet::new();
    for (n, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| format!("read error at line {}: {e}", n + 1))?;
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        rep.lines += 1;
        let fail = |rep: &mut Report, why: String| {
            rep.rejected += 1;
            if rep.samples.len() < 5 {
                rep.samples.push(format!("line {}: {why}", n + 1));
            }
        };
        let rec = match parse_eval_line(text) {
            Ok(r) => r,
            Err(e) => {
                fail(&mut rep, e);
                continue;
            }
        };
        let fen = match Fen::parse(&rec.fen) {
            Ok(f) => f,
            Err(e) => {
                fail(&mut rep, format!("bad FEN: {e}"));
                continue;
            }
        };
        let pos = Position::from_fen(&fen);
        if !seen.insert(pos.zobrist()) {
            rep.duplicate_keys += 1;
        }
        let Some(block) = select_block(&rec.evals) else {
            fail(&mut rep, "no eval block".to_string());
            continue;
        };
        rep.ok += 1;
        rep.depth_min = Some(rep.depth_min.map_or(block.depth, |d| d.min(block.depth)));
        rep.depth_max = Some(rep.depth_max.map_or(block.depth, |d| d.max(block.depth)));
        if block.depth < min_depth {
            rep.below_depth += 1;
        }
        let pieces = piece_count(&rec.fen);
        rep.pieces_min = Some(rep.pieces_min.map_or(pieces, |p| p.min(pieces)));
        rep.pieces_max = Some(rep.pieces_max.map_or(pieces, |p| p.max(pieces)));
        if pieces <= 7 {
            rep.endgame_le7 += 1;
        }
        *rep.pieces_hist.entry(pieces).or_insert(0) += 1;
    }
    Ok(rep)
}

/// `polywdl check-evals <EVAL.jsonl> [--min-depth 14] [--json <OUT.json>]`
pub fn cmd_check_evals(args: &[String]) -> Result<(), String> {
    let (mut input, mut min_depth, mut json) = (None, 14i32, None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--min-depth" => min_depth = crate::parse_opt(args, &mut i, "--min-depth")?,
            "--json" => json = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => input = Some(other.to_string()),
        }
        i += 1;
    }
    let input = input.ok_or("check-evals needs <EVAL.jsonl>")?;
    let file = fs::File::open(&input).map_err(|e| format!("{input}: {e}"))?;
    let rep = check(BufReader::new(file), min_depth)?;
    println!(
        "check-evals: lines={} ok={} rejected={} duplicate_keys={}",
        rep.lines, rep.ok, rep.rejected, rep.duplicate_keys
    );
    println!(
        "depth: min={} max={} below_{min_depth}={}",
        fmt_opt(rep.depth_min),
        fmt_opt(rep.depth_max),
        rep.below_depth
    );
    println!(
        "pieces: min={} max={} endgame_le7={}",
        fmt_opt(rep.pieces_min.map(|p| p as i32)),
        fmt_opt(rep.pieces_max.map(|p| p as i32)),
        rep.endgame_le7
    );
    for s in &rep.samples {
        println!("rejected {s}");
    }
    if let Some(path) = json {
        fs::write(&path, report_json(&rep, min_depth)).map_err(|e| format!("{path}: {e}"))?;
        println!("json: {path}");
    }
    Ok(())
}

fn fmt_opt(v: Option<i32>) -> String {
    v.map_or("none".to_string(), |x| x.to_string())
}

/// JSON with schema `polywdl.checkevals.v1`.
pub fn report_json(rep: &Report, min_depth: i32) -> String {
    let hist: Vec<String> = rep
        .pieces_hist
        .iter()
        .map(|(p, n)| format!("\"{p}\":{n}"))
        .collect();
    format!(
        "{{\"schema\":\"polywdl.checkevals.v1\",\"lines\":{},\"ok\":{},\"rejected\":{},\"duplicate_keys\":{},\"min_depth\":{min_depth},\"below_min_depth\":{},\"endgame_le7\":{},\"pieces_hist\":{{{}}}}}\n",
        rep.lines,
        rep.ok,
        rep.rejected,
        rep.duplicate_keys,
        rep.below_depth,
        rep.endgame_le7,
        hist.join(",")
    )
}

/// Merge evaluation JSONL files: one record per position key, the deepest one wins
/// (an equal depth keeps the earlier record). Output order is first-seen order.
pub fn merge_files(inputs: &[String], out: &str) -> Result<MergeReport, String> {
    let mut best: BTreeMap<u64, (i32, usize, String)> = BTreeMap::new();
    let mut rep = MergeReport::default();
    let mut seq = 0usize;
    for path in inputs {
        let file = fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
        for line in BufReader::new(file).lines() {
            let line = line.map_err(|e| format!("{path}: {e}"))?;
            let text = line.trim();
            if text.is_empty() {
                continue;
            }
            rep.lines += 1;
            let Ok(rec) = parse_eval_line(text) else {
                rep.rejected += 1;
                continue;
            };
            let (Ok(fen), Some(block)) = (Fen::parse(&rec.fen), select_block(&rec.evals)) else {
                rep.rejected += 1;
                continue;
            };
            let key = Position::from_fen(&fen).zobrist();
            let depth = block.depth;
            match best.get(&key) {
                None => {
                    best.insert(key, (depth, seq, text.to_string()));
                }
                Some((d, _, _)) if depth > *d => {
                    rep.replaced += 1;
                    let order = best[&key].1;
                    best.insert(key, (depth, order, text.to_string()));
                }
                Some(_) => rep.duplicates += 1,
            }
            seq += 1;
        }
    }
    let mut kept: Vec<&(i32, usize, String)> = best.values().collect();
    kept.sort_by_key(|v| v.1);
    let mut body = String::new();
    for (_, _, line) in &kept {
        body.push_str(line);
        body.push('\n');
    }
    fs::write(out, body).map_err(|e| format!("{out}: {e}"))?;
    rep.unique = kept.len();
    Ok(rep)
}

/// Counters of one merge.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct MergeReport {
    pub lines: usize,
    pub rejected: usize,
    pub unique: usize,
    pub replaced: usize,
    pub duplicates: usize,
}

/// `polywdl merge-evals -o <OUT.jsonl> <IN.jsonl>...`
pub fn cmd_merge_evals(args: &[String]) -> Result<(), String> {
    let (mut out, mut inputs) = (None, Vec::new());
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => out = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => inputs.push(other.to_string()),
        }
        i += 1;
    }
    let out = out.ok_or("merge-evals needs -o <OUT.jsonl>")?;
    if inputs.is_empty() {
        return Err("merge-evals needs at least one input file".to_string());
    }
    let rep = merge_files(&inputs, &out)?;
    println!(
        "merge-evals: lines={} unique={} replaced_by_deeper={} duplicates_dropped={} rejected={} -> {out}",
        rep.lines, rep.unique, rep.replaced, rep.duplicates, rep.rejected
    );
    Ok(())
}
