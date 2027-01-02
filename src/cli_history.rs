//! `history-append` and `history-materialize`: the append-only eval ledger.
//!
//! `history-append -o LEDGER IN...` adds every pass of the input files
//! (Lichess-schema eval lines or existing ledger lines) to the ledger without
//! rewriting what is already there; a pass whose fingerprint is already in the
//! ledger or earlier in the batch is counted as a duplicate and skipped.
//! `history-materialize LEDGER -o OUT.jsonl` writes the `build-book` view:
//! the strongest pass of each position, or with `--consensus` the
//! depth/knodes weighted consensus of its passes, plus the agreement report.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use polywdl::history::{report_json, HistoryRecord, Ledger};

/// The current UTC time as `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc_now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, m, d) = civil_from_days((secs / 86_400) as i64);
    let rem = secs % 86_400;
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Days since 1970-01-01 to (year, month, day) (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// `polywdl history-append -o <LEDGER.jsonl> <IN.jsonl>... [--source L]
/// [--sf-ver L] [--ts ISO]`
pub fn cmd_history_append(args: &[String]) -> Result<(), String> {
    let mut out: Option<String> = None;
    let mut source = "unknown".to_string();
    let mut sf_ver = "unknown".to_string();
    let mut ts: Option<String> = None;
    let mut inputs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => out = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--source" => source = crate::next_arg(args, &mut i)?.to_string(),
            "--sf-ver" => sf_ver = crate::next_arg(args, &mut i)?.to_string(),
            "--ts" => ts = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => inputs.push(other.to_string()),
        }
        i += 1;
    }
    let out = out.ok_or("history-append needs -o <LEDGER.jsonl>")?;
    if inputs.is_empty() {
        return Err("history-append needs at least one input file".to_string());
    }
    let ts = ts.unwrap_or_else(utc_now_iso);
    let mut seen: HashSet<String> = HashSet::new();
    let (mut before, mut bad_ledger) = (0usize, 0usize);
    if let Ok(file) = fs::File::open(&out) {
        for line in BufReader::new(file).lines() {
            let line = line.map_err(|e| format!("{out}: {e}"))?;
            let text = line.trim();
            if text.is_empty() {
                continue;
            }
            match HistoryRecord::from_json(text) {
                Ok(rec) => {
                    seen.insert(rec.fingerprint());
                    before += 1;
                }
                Err(_) => bad_ledger += 1,
            }
        }
    }
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&out)
        .map_err(|e| format!("{out}: {e}"))?;
    let mut writer = BufWriter::new(file);
    let (mut lines, mut appended, mut duplicates, mut skipped) = (0usize, 0usize, 0usize, 0usize);
    for path in &inputs {
        let input = fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
        for line in BufReader::new(input).lines() {
            let line = line.map_err(|e| format!("{path}: {e}"))?;
            let text = line.trim();
            if text.is_empty() {
                continue;
            }
            lines += 1;
            let rec = if text.contains("polywdl.history.v1") {
                HistoryRecord::from_json(text)
            } else {
                HistoryRecord::from_eval_line(text, &source, &sf_ver, &ts)
            };
            match rec {
                Ok(rec) => {
                    if seen.insert(rec.fingerprint()) {
                        writeln!(writer, "{}", rec.to_json()).map_err(|e| format!("{out}: {e}"))?;
                        appended += 1;
                    } else {
                        duplicates += 1;
                    }
                }
                Err(_) => skipped += 1,
            }
        }
    }
    writer.flush().map_err(|e| format!("{out}: {e}"))?;
    println!(
        "history-append: inputs={} ledger_before={before} (unreadable_lines={bad_ledger}) \
         records={lines} appended={appended} duplicates={duplicates} skipped={skipped} \
         ledger_after={} -> {out}",
        inputs.len(),
        before + appended
    );
    Ok(())
}

/// `polywdl history-materialize <LEDGER.jsonl> -o <OUT.jsonl> [--report R.json]
/// [--consensus] [--depth-window N] [--max-lines N]`
pub fn cmd_history_materialize(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut out: Option<String> = None;
    let mut report: Option<String> = None;
    let mut consensus = false;
    let mut depth_window: i32 = 0;
    let mut max_lines: usize = 8;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => out = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--report" => report = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--consensus" => consensus = true,
            "--depth-window" => depth_window = crate::parse_opt(args, &mut i, "--depth-window")?,
            "--max-lines" => max_lines = crate::parse_opt(args, &mut i, "--max-lines")?,
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => {
                if input.is_some() {
                    return Err("history-materialize takes one ledger file".to_string());
                }
                input = Some(other.to_string());
            }
        }
        i += 1;
    }
    let input = input.ok_or("history-materialize needs <LEDGER.jsonl>")?;
    let out = out.ok_or("history-materialize needs -o <OUT.jsonl>")?;
    if depth_window < 0 || max_lines == 0 {
        return Err("--depth-window must be >= 0 and --max-lines >= 1".to_string());
    }
    let file = fs::File::open(&input).map_err(|e| format!("{input}: {e}"))?;
    let ledger = Ledger::load(BufReader::new(file))?;
    let (records, rep) = if consensus {
        ledger.consensus(depth_window, max_lines)
    } else {
        ledger.select()
    };
    let mut writer = BufWriter::new(fs::File::create(&out).map_err(|e| format!("{out}: {e}"))?);
    for rec in &records {
        writeln!(writer, "{}", rec.to_eval_json()).map_err(|e| format!("{out}: {e}"))?;
    }
    writer.flush().map_err(|e| format!("{out}: {e}"))?;
    let text = report_json(&rep, consensus);
    if let Some(path) = &report {
        fs::write(path, &text).map_err(|e| format!("{path}: {e}"))?;
    }
    println!(
        "history-materialize: ledger_records={} keys={} out_records={} multi_pass={} \
         unanimous={} split={} agreement_mean={:.3} cp_spread_mean={:.1} cp_spread_max={} \
         consensus={consensus} -> {out}",
        rep.records,
        rep.keys,
        records.len(),
        rep.multi_pass_keys,
        rep.unanimous_keys,
        rep.split_keys,
        rep.agreement_mean,
        rep.cp_spread_mean,
        rep.cp_spread_max
    );
    Ok(())
}
