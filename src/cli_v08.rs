//! `close` and `book-stats` subcommands (v0.8).

use std::fs;
use std::path::Path;

use polywdl::book::{read_book_bytes, write_book_file};
use polywdl::book_stats::{book_stats, stats_json, summary_line};
use polywdl::closure::{close_book, ClosureStats};
use polywdl::polyglot::ENTRY_SIZE;

/// JSON document of a closure run.
pub fn closure_stats_json(s: &ClosureStats) -> String {
    format!(
        "{{\n  \"schema\": \"polywdl.closure.v1\",\n  \"input_entries\": {},\n  \
         \"input_positions\": {},\n  \"output_entries\": {},\n  \"output_positions\": {},\n  \
         \"dropped_unreachable_positions\": {},\n  \"dropped_unreachable_entries\": {},\n  \
         \"dropped_beyond_max_ply_positions\": {},\n  \"dropped_beyond_max_ply_entries\": {},\n  \
         \"dropped_illegal_entries\": {},\n  \"dropped_illegal_positions\": {},\n  \
         \"merged_duplicate_entries\": {},\n  \"rescaled_positions\": {},\n  \
         \"transposition_edges\": {},\n  \"max_depth\": {}\n}}\n",
        s.input_entries,
        s.input_positions,
        s.output_entries,
        s.output_positions,
        s.dropped_unreachable_positions,
        s.dropped_unreachable_entries,
        s.dropped_beyond_max_ply_positions,
        s.dropped_beyond_max_ply_entries,
        s.dropped_illegal_entries,
        s.dropped_illegal_positions,
        s.merged_duplicate_entries,
        s.rescaled_positions,
        s.transposition_edges,
        s.max_depth,
    )
}

fn load_book(path: &str) -> Result<Vec<polywdl::polyglot::Entry>, String> {
    let data = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    read_book_bytes(&data).map_err(|e| format!("{path}: {e}"))
}

fn hist_text<K: std::fmt::Display>(hist: &[(K, usize)]) -> String {
    hist.iter()
        .map(|(k, v)| format!("{k}:{v}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `polywdl close <BOOK.bin> -o <OUT.bin> [--max-ply N] [--json <STATS.json>]`
pub fn cmd_close(args: &[String]) -> Result<(), String> {
    let mut book: Option<String> = None;
    let mut out: Option<String> = None;
    let mut max_ply: Option<u32> = None;
    let mut json: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => out = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--max-ply" => max_ply = Some(crate::parse_opt(args, &mut i, "--max-ply")?),
            "--json" => json = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => {
                if book.is_some() {
                    return Err("close takes a single book path".to_string());
                }
                book = Some(other.to_string());
            }
        }
        i += 1;
    }
    let book = book.ok_or("close needs <BOOK.bin>")?;
    let out = out.ok_or("close needs -o <OUT.bin>")?;
    let entries = load_book(&book)?;
    let (closed, s) = close_book(&entries, max_ply);
    write_book_file(Path::new(&out), &closed).map_err(|e| format!("{out}: {e}"))?;
    println!(
        "close: positions {} -> {} | entries {} -> {}",
        s.input_positions, s.output_positions, s.input_entries, s.output_entries
    );
    println!(
        "dropped: unreachable_positions={} unreachable_entries={} beyond_max_ply_positions={} \
         beyond_max_ply_entries={} illegal_entries={} illegal_positions={}",
        s.dropped_unreachable_positions,
        s.dropped_unreachable_entries,
        s.dropped_beyond_max_ply_positions,
        s.dropped_beyond_max_ply_entries,
        s.dropped_illegal_entries,
        s.dropped_illegal_positions
    );
    println!(
        "normalized: merged_duplicate_entries={} rescaled_positions={} transposition_edges={} max_depth={}",
        s.merged_duplicate_entries, s.rescaled_positions, s.transposition_edges, s.max_depth
    );
    println!("output: bytes={} -> {out}", closed.len() * ENTRY_SIZE);
    if let Some(path) = json {
        fs::write(&path, closure_stats_json(&s)).map_err(|e| format!("{path}: {e}"))?;
        println!("json: {path}");
    }
    Ok(())
}

/// `polywdl book-stats <BOOK.bin> [--json <OUT.json>]`
pub fn cmd_book_stats(args: &[String]) -> Result<(), String> {
    let mut book: Option<String> = None;
    let mut json: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = Some(crate::next_arg(args, &mut i)?.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => {
                if book.is_some() {
                    return Err("book-stats takes a single book path".to_string());
                }
                book = Some(other.to_string());
            }
        }
        i += 1;
    }
    let book = book.ok_or("book-stats needs <BOOK.bin>")?;
    let entries = load_book(&book)?;
    let s = book_stats(&entries, None);
    println!("{book}");
    println!("{}", summary_line(&s));
    println!(
        "reachability: reachable_positions={} reachable_with_entries={} unreachable_positions={} \
         transposition_edges={} illegal_moves={} max_depth={}",
        s.reachable_positions,
        s.reachable_with_entries,
        s.unreachable_positions,
        s.transposition_edges,
        s.illegal_moves,
        s.max_depth
    );
    println!(
        "branching: mean={:.3} mean_ge2={:.3} max={} single_move={} ({:.2}%)",
        s.branching_mean,
        s.branching_mean_ge2,
        s.max_branch,
        s.single_move_positions,
        s.single_move_pct
    );
    println!(
        "entropy: mean_all={:.4} bits mean_branching={:.4} bits max={:.4} bits",
        s.entropy_mean_all, s.entropy_mean_branching, s.entropy_max
    );
    println!("branching_histogram: {}", hist_text(&s.branching_histogram));
    println!("depth_histogram: {}", hist_text(&s.depth_histogram));
    if let Some(path) = json {
        fs::write(&path, stats_json(&s)).map_err(|e| format!("{path}: {e}"))?;
        println!("json: {path}");
    }
    Ok(())
}
