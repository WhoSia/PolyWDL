//! `coverage` subcommand: seed survival in a built `.bin`.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};

use polywdl::book::read_book_bytes;
use polywdl::build::{accumulate, prune_bfs, BuildConfig};
use polywdl::coverage::{classify, Evidence, Fate};
use polywdl::eval::{parse_eval_line, pv_score_side_to_move, select_block};
use polywdl::fen::{Color, Fen};
use polywdl::movegen::Position;
use polywdl::openings::SeedSet;
use polywdl::sha256::Sha256;
use polywdl::zobrist::hash_fen;

fn open(path: &str) -> Result<BufReader<File>, String> {
    Ok(BufReader::new(
        File::open(path).map_err(|e| format!("{path}: {e}"))?,
    ))
}

/// PV first moves of the record the build used for each wanted key.
fn evidence(
    path: &str,
    wanted: &HashSet<u64>,
    cfg: &BuildConfig,
) -> Result<HashMap<u64, Evidence>, String> {
    let mut found: HashMap<u64, Evidence> = HashMap::new();
    for line in open(path)?.split(b'\n') {
        let line = line.map_err(|e| format!("{path}: {e}"))?;
        let Some(record) = std::str::from_utf8(&line)
            .ok()
            .and_then(|t| parse_eval_line(t.trim()).ok())
        else {
            continue;
        };
        let Ok(fen) = Fen::parse(&record.fen) else {
            continue;
        };
        let key = hash_fen(&fen);
        let Some(block) = select_block(&record.evals) else {
            continue;
        };
        if !wanted.contains(&key) {
            continue;
        }
        let slot = found.entry(key).or_default();
        if !slot.pv_moves.is_empty() || block.depth < cfg.min_depth || block.knodes < cfg.min_knodes
        {
            continue;
        }
        let position = Position::from_fen(&fen);
        slot.pv_moves = block
            .pvs
            .iter()
            .take(cfg.multipv)
            .filter(|pv| pv_score_side_to_move(pv, fen.turn == Color::White).is_some())
            .filter_map(|pv| position.legal_move_from_uci(pv.line.split_whitespace().next()?))
            .map(|mv| position.encode_polyglot(mv))
            .collect();
    }
    Ok(found)
}

pub fn cmd_coverage(args: &[String]) -> Result<(), String> {
    let (mut inputs, mut db, mut book, mut out) = (Vec::new(), None, None, None);
    let mut cfg = BuildConfig::default();
    let mut seed_max_ply = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => db = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--book" => book = Some(crate::next_arg(args, &mut i)?.to_string()),
            "-o" | "--out" => out = Some(crate::next_arg(args, &mut i)?.to_string()),
            "--seed-max-ply" => {
                seed_max_ply = Some(crate::parse_opt(args, &mut i, "--seed-max-ply")?)
            }
            flag if crate::parse_build_flag(&mut cfg, args, &mut i, flag)? => {}
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => inputs.push(other.to_string()),
        }
        i += 1;
    }
    cfg.validate()?;
    let db = db.ok_or("coverage needs --db <EVAL.jsonl>")?;
    let book = book.ok_or("coverage needs --book <BOOK.bin>")?;
    if inputs.is_empty() {
        return Err("needs at least one opening TSV".to_string());
    }
    let mut seeds = SeedSet::default();
    for path in &inputs {
        let text = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        seeds
            .add_tsv(&text, seed_max_ply.unwrap_or(cfg.max_ply))
            .map_err(|e| format!("{path}: {e}"))?;
    }
    let bytes = fs::read(&book).map_err(|e| format!("{book}: {e}"))?;
    let entries = read_book_bytes(&bytes).map_err(|e| format!("{book}: {e}"))?;

    // Causes are only meaningful for the book this stream and config produce.
    let (nodes, _) = accumulate(open(&db)?, &cfg, &mut Sha256::new())?;
    if prune_bfs(&nodes, cfg.max_ply).entries != entries {
        return Err(format!(
            "{book} was not built from {db} with these parameters"
        ));
    }
    let queue = seeds.queue();
    let wanted: HashSet<u64> = queue.iter().map(|s| s.key).collect();
    let mut found = evidence(&db, &wanted, &cfg)?;
    for (key, slot) in &mut found {
        slot.accepted = nodes.contains_key(key);
    }
    let outcomes = classify(&seeds, &entries, &found, cfg.max_ply);

    let mut rows = String::new();
    let mut plies: Vec<(usize, usize)> = Vec::new();
    for seed in &queue {
        let o = outcomes[&seed.key];
        let ply = seed.ply as usize;
        plies.resize(plies.len().max(ply + 1), (0, 0));
        plies[ply].0 += usize::from(o.fate == Fate::InBook);
        plies[ply].1 += 1;
        rows.push_str(&format!(
            "{{\"key\":\"{:016x}\",\"fen\":\"{}\",\"seed_ply\":{},\"lines\":{},\"fate\":\"{}\",\
             \"reachable\":{},\"stop_ply\":{},\"has_accepted_eval\":{}}}\n",
            seed.key,
            seed.fen,
            seed.ply,
            seed.lines,
            o.fate.name(),
            o.reachable,
            o.stop_ply,
            nodes.contains_key(&seed.key)
        ));
    }
    if let Some(path) = &out {
        fs::write(path, rows).map_err(|e| format!("{path}: {e}"))?;
    }
    let count = |f: &dyn Fn(u64) -> bool| queue.iter().filter(|s| f(s.key)).count();
    let kept = count(&|k| outcomes[&k].fate == Fate::InBook);
    println!(
        "coverage: seeds={} in_book={kept} lost={} orphans_with_eval={}",
        queue.len(),
        queue.len() - kept,
        count(&|k| !outcomes[&k].reachable && nodes.contains_key(&k))
    );
    // Moves of the positions the book emits (not only seeds).
    let mut keys: Vec<u64> = entries.iter().map(|e| e.key).collect();
    keys.dedup();
    let (mut du, mut dcp, mut both) = (0, 0, 0);
    for cut in keys.iter().map(|k| nodes[k].cut) {
        du += cut.delta_u_only;
        dcp += cut.delta_cp_only;
        both += cut.both;
    }
    println!(
        "book_moves: entries={} cut={} delta_u_only={du} delta_cp_only={dcp} both={both}",
        entries.len(),
        du + dcp + both
    );
    println!("fate           reachable  orphan");
    for fate in Fate::ALL {
        let split = |r| count(&|k| outcomes[&k].fate == fate && outcomes[&k].reachable == r);
        println!("{:<14} {:>9} {:>7}", fate.name(), split(true), split(false));
    }
    println!("seed_ply  in_book/seeds");
    for (ply, (hit, total)) in plies.iter().enumerate() {
        println!("{ply:>8}  {hit}/{total}");
    }
    Ok(())
}
