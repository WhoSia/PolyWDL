//! `seed-openings` and `plan-stockfish` subcommands.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};

use polywdl::openings::SeedSet;
use polywdl::plan::scan;
use polywdl::plan_json::{queue_row, reuse_row, todo_row};
use polywdl::weighting::{DEFAULT_MAX_PLY, DEFAULT_MULTIPV};

/// Lichess depth below which a stored evaluation is redone.
const DEFAULT_MIN_DEPTH: i32 = 14;

struct Options {
    seeds: SeedSet,
    out: String,
    db: Option<String>,
    reuse: Option<String>,
    multipv: usize,
    min_depth: i32,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let (mut inputs, mut out, mut db, mut reuse) = (Vec::new(), None, None, None);
    let (mut multipv, mut min_depth) = (DEFAULT_MULTIPV, DEFAULT_MIN_DEPTH);
    let mut max_ply = DEFAULT_MAX_PLY;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => out = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--db" => db = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--reuse" => reuse = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--multipv" => multipv = crate::parse_opt(args, &mut i, "--multipv")?,
            "--min-depth" => min_depth = crate::parse_opt(args, &mut i, "--min-depth")?,
            "--max-ply" => max_ply = crate::parse_opt(args, &mut i, "--max-ply")?,
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => inputs.push(other.to_string()),
        }
        i += 1;
    }
    if inputs.is_empty() {
        return Err("needs at least one opening TSV".to_string());
    }
    if multipv == 0 {
        return Err("--multipv must be >= 1".to_string());
    }
    let mut seeds = SeedSet::default();
    for path in &inputs {
        let text = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        seeds
            .add_tsv(&text, max_ply)
            .map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(Options {
        seeds,
        out: out.ok_or("needs -o <OUT.jsonl>")?,
        db,
        reuse,
        multipv,
        min_depth,
    })
}

fn write_lines(path: &str, rows: &[String]) -> Result<(), String> {
    let fail = |e: io::Error| format!("{path}: {e}");
    let mut w = BufWriter::new(File::create(path).map_err(fail)?);
    for row in rows {
        writeln!(w, "{row}").map_err(fail)?;
    }
    w.flush().map_err(fail)
}

pub fn cmd_seed_openings(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    if o.db.is_some() || o.reuse.is_some() {
        return Err("--db and --reuse belong to plan-stockfish".to_string());
    }
    let queue = o.seeds.queue();
    let rows: Vec<String> = queue
        .iter()
        .zip(1..)
        .map(|(s, n)| queue_row(s, n))
        .collect();
    write_lines(&o.out, &rows)?;
    println!(
        "seed-openings: opening_lines={} positions={} -> {}",
        o.seeds.opening_lines,
        rows.len(),
        o.out
    );
    Ok(())
}

pub fn cmd_plan_stockfish(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let db =
        o.db.as_deref()
            .ok_or("plan-stockfish needs --db <EVAL.jsonl|->")?;
    let reader: Box<dyn BufRead> = if db == "-" {
        Box::new(BufReader::new(io::stdin()))
    } else {
        Box::new(BufReader::new(
            File::open(db).map_err(|e| format!("{db}: {e}"))?,
        ))
    };
    let queue = o.seeds.queue();
    let (found, bad) = scan(reader, &queue, o.multipv, o.min_depth)?;
    let (mut todo, mut reused, mut missing) = (Vec::new(), Vec::new(), 0);
    for (seed, priority) in queue.iter().zip(1..) {
        let hit = found.get(&seed.key);
        match hit.and_then(|f| f.reuse.as_ref()) {
            Some((fen, block, _)) => reused.push(reuse_row(fen, block)),
            None => {
                missing += usize::from(hit.is_none());
                todo.push(todo_row(seed, priority, hit, o.multipv, o.min_depth));
            }
        }
    }
    write_lines(&o.out, &todo)?;
    if let Some(path) = &o.reuse {
        write_lines(path, &reused)?;
    }
    println!(
        "plan-stockfish: positions={} reusable={} todo={} (missing={missing} insufficient={}) \
         bad_db_lines={bad} min_depth={} multipv={} -> {}",
        queue.len(),
        reused.len(),
        todo.len(),
        todo.len() - missing,
        o.min_depth,
        o.multipv,
        o.out
    );
    Ok(())
}
