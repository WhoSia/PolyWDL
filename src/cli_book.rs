//! `book-diff` and `book-report`: compare books and audit a book's evaluation data.

use std::collections::BTreeMap;
use std::fs;

use polywdl::book::read_book_bytes;
use polywdl::book_diff::{diff, diff_json, summary_line as diff_line, BookDiff};
use polywdl::book_stats::{book_stats, stats_json, summary_line, BookStats};
use polywdl::build::{build_book_from_jsonl, BuildConfig};
use polywdl::eval::{parse_eval_line, select_block};
use polywdl::polyglot::Entry;

/// Read a `.bin` book, naming the file in any error.
pub(crate) fn load_book(path: &str) -> Result<Vec<Entry>, String> {
    let data = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    read_book_bytes(&data).map_err(|e| format!("{path}: {e}"))
}

/// `polywdl book-diff <OLD.bin> <NEW.bin> [--json <OUT.json>]`
pub fn cmd_book_diff(args: &[String]) -> Result<(), String> {
    let (mut books, mut json) = (Vec::new(), None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => books.push(other.to_string()),
        }
        i += 1;
    }
    let [old, new] = books.as_slice() else {
        return Err("book-diff needs <OLD.bin> <NEW.bin>".to_string());
    };
    let d = diff(&load_book(old)?, &load_book(new)?);
    println!("{old} -> {new}");
    println!("{}", diff_line(&d));
    if let Some(path) = json {
        fs::write(&path, diff_json(&d)).map_err(|e| format!("{path}: {e}"))?;
        println!("json: {path}");
    }
    Ok(())
}

/// `polywdl book-report <BOOK.bin> [--eval <EVAL.jsonl>] [--json <OUT.json>]`
///
/// Prints the book's diagnostics. With `--eval` it also shows how the
/// evaluation data is distributed (depth, MultiPV) and how far the book moves
/// when tau is halved or doubled, rebuilt from the same evaluations.
pub fn cmd_book_report(args: &[String]) -> Result<(), String> {
    let (mut book, mut eval, mut json) = (None, None, None);
    let mut factors = DEFAULT_FACTORS.to_vec();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--factors" => factors = parse_factors(crate::next_arg(args, &mut i)?)?,
            "--eval" => eval = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--json" => json = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other if book.is_none() => book = Some(other.to_string()),
            _ => return Err("book-report takes a single book path".to_string()),
        }
        i += 1;
    }
    let book = book.ok_or("book-report needs <BOOK.bin>")?;
    let stats = book_stats(&load_book(&book)?, None);
    println!("{book}");
    println!("{}", summary_line(&stats));
    if let Some(path) = eval {
        let bytes = fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
        let text = String::from_utf8(bytes).map_err(|e| format!("{path}: {e}"))?;
        let dist = eval_distribution(&text);
        print_distribution(&dist);
        let rows = tau_sensitivity(text.as_bytes(), &factors)?;
        for (tau, d) in &rows {
            println!("sensitivity: tau={tau:.2} {}", diff_line(d));
        }
        if let Some(out) = json {
            fs::write(&out, report_json(&stats, &dist, &rows))
                .map_err(|e| format!("{out}: {e}"))?;
            println!("json: {out}");
        }
    } else if let Some(out) = json {
        fs::write(&out, stats_json(&stats)).map_err(|e| format!("{out}: {e}"))?;
        println!("json: {out}");
    }
    Ok(())
}

/// Depth and MultiPV of the selected eval block of each position.
#[derive(Default)]
struct Distribution {
    depth: BTreeMap<i32, usize>,
    multipv: BTreeMap<usize, usize>,
    positions: usize,
    skipped: usize,
}

fn eval_distribution(text: &str) -> Distribution {
    let mut d = Distribution::default();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let block = parse_eval_line(line)
            .ok()
            .and_then(|p| select_block(&p.evals).cloned());
        match block {
            Some(b) => {
                d.positions += 1;
                *d.depth.entry(b.depth).or_insert(0) += 1;
                *d.multipv.entry(b.pvs.len()).or_insert(0) += 1;
            }
            None => d.skipped += 1,
        }
    }
    d
}

fn print_distribution(d: &Distribution) {
    println!("eval: positions={} skipped={}", d.positions, d.skipped);
    println!("eval_depth: {}", hist_text(d.depth.iter()));
    println!("eval_multipv: {}", hist_text(d.multipv.iter()));
}

fn build(text: &[u8], cfg: &BuildConfig) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    build_book_from_jsonl(text, &mut out, cfg)?;
    read_book_bytes(&out).map_err(|e| e.to_string())
}

/// The tau multipliers of `book-report` unless `--factors` gives others.
pub(crate) const DEFAULT_FACTORS: [f64; 2] = [0.5, 2.0];

/// At most this many `--factors` values.
const MAX_FACTORS: usize = 16;

/// Comma-separated multipliers: finite, greater than 0, at most `MAX_FACTORS`.
pub(crate) fn parse_factors(text: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for part in text.split(',') {
        let value: f64 = part
            .trim()
            .parse()
            .map_err(|_| format!("--factors: '{part}' is not a number"))?;
        if !value.is_finite() || value <= 0.0 {
            return Err(format!(
                "--factors: {value} must be finite and greater than 0"
            ));
        }
        out.push(value);
    }
    if out.is_empty() || out.len() > MAX_FACTORS {
        return Err(format!("--factors: give 1 to {MAX_FACTORS} values"));
    }
    Ok(out)
}

/// Rebuild from the same evaluations with tau times each factor, and compare
/// each result with the default build.
fn tau_sensitivity(text: &[u8], factors: &[f64]) -> Result<Vec<(f64, BookDiff)>, String> {
    let base = build(text, &BuildConfig::default())?;
    let tau0 = BuildConfig::default().weight.tau;
    let mut rows = Vec::new();
    for &factor in factors {
        let mut cfg = BuildConfig::default();
        cfg.weight.tau = tau0 * factor;
        rows.push((cfg.weight.tau, diff(&base, &build(text, &cfg)?)));
    }
    Ok(rows)
}

fn hist_text<K: std::fmt::Display, V: std::fmt::Display>(
    items: impl Iterator<Item = (K, V)>,
) -> String {
    items
        .map(|(k, v)| format!("{k}:{v}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// JSON document of the report: the book diagnostics plus the evaluation
/// distribution and the tau sensitivity.
fn report_json(s: &BookStats, d: &Distribution, rows: &[(f64, BookDiff)]) -> String {
    let sens: Vec<String> = rows
        .iter()
        .map(|(tau, r)| {
            format!(
                "{{\"tau\": {tau:.2}, \"common_positions\": {}, \"top_move_changed\": {}, \
                 \"mean_tv\": {:.6}, \"max_tv\": {:.6}}}",
                r.common_positions, r.top_move_changed, r.mean_tv, r.max_tv
            )
        })
        .collect();
    format!(
        "{{\n  \"schema\": \"polywdl.bookreport.v1\",\n  \"positions\": {},\n  \
         \"reachable_with_entries\": {},\n  \"entropy_mean_all\": {:.4},\n  \
         \"eval_positions\": {},\n  \"eval_skipped\": {},\n  \"eval_depth\": {{{}}},\n  \
         \"eval_multipv\": {{{}}},\n  \"sensitivity\": [{}]\n}}\n",
        s.positions,
        s.reachable_with_entries,
        s.entropy_mean_all,
        d.positions,
        d.skipped,
        hist_json(d.depth.iter()),
        hist_json(d.multipv.iter()),
        sens.join(", ")
    )
}

/// `"key": value` pairs for a JSON object.
fn hist_json<K: std::fmt::Display, V: std::fmt::Display>(
    items: impl Iterator<Item = (K, V)>,
) -> String {
    items
        .map(|(k, v)| format!("\"{k}\": {v}"))
        .collect::<Vec<_>>()
        .join(", ")
}
