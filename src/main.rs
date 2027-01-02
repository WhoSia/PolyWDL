//! `polywdl` command line interface.
//!
//! Commands: `wdl`, `hash`, `stats`, `build-sample`, `build-book`,
//! `seed-openings`, `plan-stockfish`, `coverage`.

mod cli_adaptive;
mod cli_audit;
mod cli_audit_plan;
mod cli_book;
mod cli_check;
mod cli_coverage;
mod cli_doe;
mod cli_grid_audit;
mod cli_history;
mod cli_inspect;
mod cli_lanes;
mod cli_openings;
mod cli_shards;
mod cli_sources_json;
mod cli_v08;

use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter};
use std::path::Path;
use std::process::ExitCode;

use polywdl::book::{read_book_bytes, BinaryBook};
use polywdl::build::{build_book_from_jsonl, manifest_json, write_manifest, BuildConfig};
use polywdl::eval::build_book_from_jsonl as build_sample_from_jsonl;
use polywdl::fen::Fen;
use polywdl::polyglot::{is_castling_encoding, move_promotion, move_to_uci};
use polywdl::popularity;
use polywdl::profile::BookProfile;
use polywdl::sidecar::{sidecar_json, sidecar_path};
use polywdl::wdl::WdlModel;
use polywdl::weighting::{WeightConfig, DEFAULT_MAX_PLY, DEFAULT_MULTIPV};
use polywdl::zobrist::{hash_fen, START_POSITION_KEY};

const USAGE: &str = "\
polywdl — Stockfish WDL-weighted Polyglot (.bin) opening book tools

USAGE:
    polywdl wdl --cp <CP> --material <MATERIAL> [--model sf19|sf171]
    polywdl hash --fen '<FEN>'
    polywdl stats <BOOK.bin> [--top <N>]
    polywdl build-sample [<EVAL.jsonl>|-] -o <BOOK.bin> [options]
        [--tau 1.0] [--cutoff-u 5.0] [--cutoff-cp 150] [--beta 0.0]
        [--quant-sum 65000] [--multipv 5] [--model sf19|sf171]
    polywdl build-book [<EVAL.jsonl>|-] -o <BOOK.bin> [--manifest <MANIFEST.json>]
        [--sidecar]  (also write <BOOK.bin>.polywdl.json)
        [--tau 1.0] [--cutoff-u 5.0] [--cutoff-cp 150] [--beta 0.0]
        [--quant-sum 65000] [--multipv 5] [--max-ply 30] [--model sf19|sf171]
        [--min-depth 0] [--min-knodes 0] [--min-material 0] [--min-pieces 0]
        [--top-k N]
        [--profile balanced|sharp|wide|tournament|tier-s|tier-m|tier-l]
    polywdl plan-doe [<EVAL.jsonl>|-] [-o <PLAN.jsonl>] [--summary <OUT.json>]
        [--order doe|bfs] [--mode doe|freq-novelty] [--freq <FREQ.jsonl>]
        [--alpha 0.5] [--lambda 1.0]
        [--depth 14|16|18] [--b 4.23] [--gamma 1.0] [--c <F>]
        [--max-evals N] [--max-tasks N] [--tasks <TASKS.jsonl>] [--profile <NAME>]
        [build-book tuning flags]
    polywdl tiers [--json]
    polywdl plan-adaptive <TASKS.jsonl|-> --stats <STATS.jsonl> -o <TODO.jsonl>
        [--summary <OUT.json>] [--max-ply N] [--limit N]
    polywdl plan-lanes [<EVAL.jsonl>|-] [--out <PLAN.json>] [--summary <OUT.json>]
        [--mode doe|freq-novelty] [--freq <FREQ.jsonl>] [--alpha 0.5] [--lambda 1.0]
        [--depth 14] [--multipv 5] [--max-ply 50] [--endgame-pieces 12]
        [--endgame-max-ply 120] [--endgame-boost 2.0] [--gap-scale 1.0]
        [--tunnel-anchors 8] [--tunnel-beam 2] [--tunnel-min-depth 0]
        [--tunnel-max-steps 128] [--tunnel-max-tasks 0] [--max-tasks 500]
    polywdl book-diff OLD.bin NEW.bin [--json <OUT.json>]
    polywdl book-inspect BOOK.bin --fen <FEN> [--json <OUT.json>]
    polywdl check-evals <EVAL.jsonl> [--min-depth 14] [--json <OUT.json>]
    polywdl merge-evals -o <OUT.jsonl> <IN.jsonl>...
    polywdl history-append -o <LEDGER.jsonl> <IN.jsonl>... [--source L] [--sf-ver L] [--ts ISO]
    polywdl history-materialize <LEDGER.jsonl> -o <OUT.jsonl> [--report <REPORT.json>]
        [--consensus] [--depth-window N] [--max-lines N]
    polywdl book-report BOOK.bin [--eval EVAL.jsonl] [--factors 0.5,2.0] [--json <OUT.json>]
    polywdl build-book --shards <ROOT> [--shards <ROOT>...] -o <BOOK.bin> [--selected-out <FILE>]
        [--source-mode pinned-only|pinned-plus-lichess-prior] [--require-spot-check]
        [--quarantine-contributor]
    polywdl spot-check plan --root <ROOT> --shard <ID> --submission <NAME>
        --seed <HEX32+> -o <TASKS.jsonl> [--epsilon 0.02] [--gap-cp 150] [--blunder-cp 150]
    polywdl spot-check verify --root <ROOT> --shard <ID>
    polywdl grid-audit --shards <ROOT> [--shards <ROOT>...] [--book <BOOK.bin>]
        [--source-mode pinned-only|pinned-plus-lichess-prior] [--require-spot-check]
        [--quarantine-contributor] [build-book tuning flags]
    polywdl book-stats <BOOK.bin> [--json <OUT.json>]
    polywdl close <BOOK.bin> -o <OUT.bin> [--max-ply N] [--json <STATS.json>]
    polywdl seed-openings <ECO.tsv>... -o <QUEUE.jsonl> [--max-ply 30]
    polywdl plan-stockfish <ECO.tsv>... --db <EVAL.jsonl|-> -o <TODO.jsonl>
        [--reuse <REUSE.jsonl>] [--min-depth 14] [--multipv 5] [--max-ply 30]
    polywdl coverage <ECO.tsv>... --db <EVAL.jsonl> --book <BOOK.bin> [-o <ROWS.jsonl>]
        [--seed-max-ply N] [the build-book tuning flags used for the book]

`build-book` is the v0.2 production builder: pass 1 streams the JSONL and
accumulates weighted positions; pass 2 walks breadth-first from the starting
position up to `max_ply`, merges transpositions on the Polyglot Zobrist key,
drops every unreachable key (100% reachability) and writes the `.bin` plus a
deterministic `manifest.json` (default: <book>.manifest.json).

Defaults (v0.2 production build): tau=1.0 u-points, cutoff delta-u=5.0 and
delta-cp=150, beta=0.0 (no popularity prior), MultiPV=5, max_ply=30,
weight sum 65000 per position.

EXAMPLES:
    polywdl wdl --cp 19 --material 78
    polywdl stats book.bin
    zstd -dc lichess_db_eval.jsonl.zst | polywdl build-book -o book.bin
    polywdl build-book fixtures/lichess_v02_sample.jsonl -o sample.bin
";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if matches!(args[0].as_str(), "-V" | "--version") {
        println!("polywdl {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let result = match args[0].as_str() {
        "wdl" => cmd_wdl(&args[1..]),
        "hash" => cmd_hash(&args[1..]),
        "stats" => cmd_stats(&args[1..]),
        "build-sample" => cmd_build_sample(&args[1..]),
        "build-book" => cmd_build_book(&args[1..]),
        "seed-openings" => cli_openings::cmd_seed_openings(&args[1..]),
        "plan-stockfish" => cli_openings::cmd_plan_stockfish(&args[1..]),
        "coverage" => cli_coverage::cmd_coverage(&args[1..]),
        "spot-check" => cli_audit::cmd_spot_check(&args[1..]),
        "close" => cli_v08::cmd_close(&args[1..]),
        "book-stats" => cli_v08::cmd_book_stats(&args[1..]),
        "plan-doe" => cli_doe::cmd_plan_doe(&args[1..]),
        "plan-lanes" => cli_lanes::cmd_plan_lanes(&args[1..]),
        "plan-adaptive" => cli_adaptive::cmd_plan_adaptive(&args[1..]),
        "tiers" => cli_doe::cmd_tiers(&args[1..]),
        "grid-audit" => cli_grid_audit::cmd_grid_audit(&args[1..]),
        "book-diff" => cli_book::cmd_book_diff(&args[1..]),
        "book-inspect" => cli_inspect::cmd_book_inspect(&args[1..]),
        "check-evals" => cli_check::cmd_check_evals(&args[1..]),
        "merge-evals" => cli_check::cmd_merge_evals(&args[1..]),
        "history-append" => cli_history::cmd_history_append(&args[1..]),
        "history-materialize" => cli_history::cmd_history_materialize(&args[1..]),
        "book-report" => cli_book::cmd_book_report(&args[1..]),
        other => Err(format!("unknown command '{other}' (try --help)")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("polywdl: {msg}");
            ExitCode::from(2)
        }
    }
}

fn next_arg<'a>(args: &'a [String], i: &mut usize) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(|s| s.as_str())
        .ok_or_else(|| "missing option value".to_string())
}

fn cmd_wdl(args: &[String]) -> Result<(), String> {
    let mut cp: Option<i32> = None;
    let mut material: Option<u32> = None;
    let mut model = WdlModel::Sf19;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cp" => {
                cp = Some(
                    next_arg(args, &mut i)?
                        .parse()
                        .map_err(|_| "bad --cp".to_string())?,
                )
            }
            "--material" => {
                material = Some(
                    next_arg(args, &mut i)?
                        .parse()
                        .map_err(|_| "bad --material".to_string())?,
                )
            }
            "--model" => model = WdlModel::parse(next_arg(args, &mut i)?)?,
            other => return Err(format!("unknown argument '{other}'")),
        }
        i += 1;
    }
    let cp = cp.ok_or("wdl needs --cp <centipawns>")?;
    let material = material.ok_or("wdl needs --material <count>")?;
    let (a, b) = model.ab(material);
    let wdl = model.wdl_cp(cp, material);
    println!(
        "model={} material={} a={a:.4} b={b:.4}",
        model.name(),
        material
    );
    println!(
        "cp={cp} W={:.6} D={:.6} L={:.6} score={:.6} u={:.4}",
        wdl.w,
        wdl.d,
        wdl.l,
        wdl.score(),
        wdl.u()
    );
    Ok(())
}

fn cmd_hash(args: &[String]) -> Result<(), String> {
    let mut fen: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--fen" => fen = Some(next_arg(args, &mut i)?.to_string()),
            other => return Err(format!("unknown argument '{other}'")),
        }
        i += 1;
    }
    let fen = fen.ok_or("hash needs --fen '<FEN>'")?;
    let parsed = Fen::parse(&fen)?;
    println!("0x{:016x}", hash_fen(&parsed));
    Ok(())
}

fn cmd_stats(args: &[String]) -> Result<(), String> {
    let mut path: Option<String> = None;
    let mut top: usize = 5;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--top" => {
                top = next_arg(args, &mut i)?
                    .parse()
                    .map_err(|_| "bad --top".to_string())?
            }
            other if other.starts_with('-') => return Err(format!("unknown argument '{other}'")),
            other => {
                if path.is_some() {
                    return Err("stats takes a single book path".to_string());
                }
                path = Some(other.to_string());
            }
        }
        i += 1;
    }
    let path = path.ok_or("stats needs <BOOK.bin>")?;
    let data = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
    let entries = read_book_bytes(&data).map_err(|e| e.to_string())?;
    let n = entries.len();

    let mut sorted = true;
    let mut first_unsorted: Option<usize> = None;
    for k in 1..n {
        if entries[k].key < entries[k - 1].key {
            sorted = false;
            first_unsorted = Some(k);
            break;
        }
    }

    let mut seen: HashSet<u64> = HashSet::new();
    let mut non_contiguous = 0usize;
    let mut duplicate_moves = 0usize;
    let mut weight_zero = 0usize;
    let mut learn_nonzero = 0usize;
    let mut move_zero = 0usize;
    let mut move_high_bits = 0usize;
    let mut castling = 0usize;
    let mut promotion = 0usize;
    let mut weight_order_violations = 0usize;
    let mut groups = 0usize;
    let mut sum_max: u32 = 0;
    let mut sum_max_key: u64 = 0;
    let mut over_65535 = 0usize;
    let mut over_65000 = 0usize;
    let mut single_move = 0usize;
    let mut max_branch = 0usize;
    let mut weights: Vec<u16> = Vec::with_capacity(n);
    let mut group_sums: Vec<(u32, u64)> = Vec::new();

    let mut idx = 0usize;
    while idx < n {
        let key = entries[idx].key;
        let mut j = idx;
        let mut sum: u32 = 0;
        let mut prev_w: Option<u16> = None;
        let mut moves: Vec<u16> = Vec::new();
        while j < n && entries[j].key == key {
            let e = &entries[j];
            if e.mv == 0 {
                move_zero += 1;
            }
            if e.mv >> 15 != 0 {
                move_high_bits += 1;
            }
            if move_promotion(e.mv) != 0 {
                promotion += 1;
            }
            if is_castling_encoding(e.mv) {
                castling += 1;
            }
            if e.weight == 0 {
                weight_zero += 1;
            }
            if e.learn != 0 {
                learn_nonzero += 1;
            }
            if prev_w.is_some_and(|p| e.weight > p) {
                weight_order_violations += 1;
            }
            prev_w = Some(e.weight);
            if moves.contains(&e.mv) {
                duplicate_moves += 1;
            }
            moves.push(e.mv);
            sum += e.weight as u32;
            weights.push(e.weight);
            j += 1;
        }
        let branch = j - idx;
        if branch == 1 {
            single_move += 1;
        }
        max_branch = max_branch.max(branch);
        if sum > sum_max {
            sum_max = sum;
            sum_max_key = key;
        }
        if sum > 65_535 {
            over_65535 += 1;
        }
        if sum > 65_000 {
            over_65000 += 1;
        }
        group_sums.push((sum, key));
        if !seen.insert(key) {
            non_contiguous += 1;
        }
        groups += 1;
        idx = j;
    }

    weights.sort_unstable();
    let (w_min, w_max, w_med, w_mean) = if n == 0 {
        (0, 0, 0, 0.0)
    } else {
        let mean = weights.iter().map(|&w| w as f64).sum::<f64>() / n as f64;
        (weights[0], weights[n - 1], weights[n / 2], mean)
    };
    let w1 = weights.iter().filter(|&&w| w == 1).count();

    println!("file: {path}");
    println!("bytes: {} (mod 16 = {})", data.len(), data.len() % 16);
    println!("entries: {n}");
    println!(
        "positions: {} (non-contiguous key groups: {non_contiguous})",
        seen.len()
    );
    println!(
        "key_order: ascending={sorted} first_violation={:?} duplicate_key_move={duplicate_moves}",
        first_unsorted
    );
    println!(
        "entry_checks: weight_zero={weight_zero} learn_nonzero={learn_nonzero} \
         within_key_weight_violations={weight_order_violations} move_zero={move_zero} \
         move_high_bits={move_high_bits}"
    );
    println!("weight_stats: min={w_min} max={w_max} mean={w_mean:.3} median={w_med} weight_1={w1}");
    println!(
        "position_weight_sum: max={sum_max} (key={sum_max_key:#018x}) over_65535={over_65535} over_65000={over_65000}"
    );
    if groups > 0 {
        println!(
            "branching: max={max_branch} mean={:.3} single_move={:.2}% ({} of {})",
            n as f64 / groups as f64,
            100.0 * single_move as f64 / groups as f64,
            single_move,
            groups
        );
    }
    println!("castling_entries: {castling} promotion_entries: {promotion}");

    group_sums.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    if top > 0 && !group_sums.is_empty() {
        let rows: Vec<String> = group_sums
            .iter()
            .take(top)
            .map(|(s, k)| format!("{s}@{k:#018x}"))
            .collect();
        println!("top_weight_sums: {}", rows.join(" "));
    }

    let mut reader = BinaryBook::open(Path::new(&path)).map_err(|e| e.to_string())?;
    let root = reader
        .lookup(START_POSITION_KEY)
        .map_err(|e| e.to_string())?;
    if root.is_empty() {
        println!("root_key: {START_POSITION_KEY:#018x} not present");
    } else {
        let total: u32 = root.iter().map(|e| e.weight as u32).sum();
        println!("root_key: {START_POSITION_KEY:#018x} sum={total}");
        for e in &root {
            println!(
                "  {:<5} weight={:<6} {:6.2}%",
                move_to_uci(e.mv),
                e.weight,
                100.0 * e.weight as f64 / total as f64
            );
        }
    }
    Ok(())
}

fn cmd_build_sample(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut cfg = WeightConfig::default();
    let mut multipv = DEFAULT_MULTIPV;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => output = Some(next_arg(args, &mut i)?.to_string()),
            "--tau" => {
                cfg.tau = next_arg(args, &mut i)?
                    .parse()
                    .map_err(|_| "bad --tau".to_string())?
            }
            "--cutoff-u" => {
                cfg.cutoff_delta_u = next_arg(args, &mut i)?
                    .parse()
                    .map_err(|_| "bad --cutoff-u".to_string())?
            }
            "--cutoff-cp" => {
                cfg.cutoff_delta_cp = next_arg(args, &mut i)?
                    .parse()
                    .map_err(|_| "bad --cutoff-cp".to_string())?
            }
            "--beta" => {
                cfg.beta = next_arg(args, &mut i)?
                    .parse()
                    .map_err(|_| "bad --beta".to_string())?
            }
            "--quant-sum" => {
                cfg.quant_sum = next_arg(args, &mut i)?
                    .parse()
                    .map_err(|_| "bad --quant-sum".to_string())?
            }
            "--multipv" => {
                multipv = next_arg(args, &mut i)?
                    .parse()
                    .map_err(|_| "bad --multipv".to_string())?
            }
            "--model" => cfg.model = WdlModel::parse(next_arg(args, &mut i)?)?,
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown argument '{other}'"))
            }
            other => {
                if input.is_some() {
                    return Err("build-sample takes one input JSONL (or - for stdin)".to_string());
                }
                input = Some(other.to_string());
            }
        }
        i += 1;
    }
    let output = output.ok_or("build-sample needs -o <BOOK.bin>")?;
    cfg.validate()?;
    if multipv == 0 {
        return Err("--multipv must be >= 1".to_string());
    }
    let input = input.unwrap_or_else(|| "-".to_string());
    let reader: Box<dyn BufRead> = if input == "-" {
        Box::new(BufReader::new(io::stdin()))
    } else {
        Box::new(BufReader::new(
            File::open(&input).map_err(|e| format!("{input}: {e}"))?,
        ))
    };
    let writer = BufWriter::new(File::create(&output).map_err(|e| format!("{output}: {e}"))?);
    let report = build_sample_from_jsonl(reader, writer, &cfg, multipv)?;
    println!(
        "build-sample: model={} tau={} cutoff_u={} cutoff_cp={} beta={} multipv={} quant_sum={} \
         max_ply={} (v0.2 BFS default; v0.1 does not expand the tree)",
        cfg.model.name(),
        cfg.tau,
        cfg.cutoff_delta_u,
        cfg.cutoff_delta_cp,
        cfg.beta,
        multipv,
        cfg.quant_sum,
        DEFAULT_MAX_PLY,
    );
    println!(
        "lines={} skipped={} positions={} duplicates={} entries={} bytes={} -> {}",
        report.lines_read,
        report.lines_skipped,
        report.positions_built,
        report.duplicate_positions_skipped,
        report.entries,
        report.bytes,
        output
    );
    Ok(())
}

fn parse_opt<T: std::str::FromStr>(
    args: &[String],
    i: &mut usize,
    name: &str,
) -> Result<T, String> {
    next_arg(args, i)?
        .parse()
        .map_err(|_| format!("bad {name}"))
}

fn default_manifest_path(book: &str) -> String {
    match book.strip_suffix(".bin") {
        Some(stem) => format!("{stem}.manifest.json"),
        None => format!("{book}.manifest.json"),
    }
}

/// Apply one `build-book` tuning flag; `false` if `flag` is not one.
fn parse_build_flag(
    cfg: &mut BuildConfig,
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<bool, String> {
    match flag {
        "--tau" => cfg.weight.tau = parse_opt(args, i, "--tau")?,
        "--cutoff-u" => cfg.weight.cutoff_delta_u = parse_opt(args, i, "--cutoff-u")?,
        "--cutoff-cp" => cfg.weight.cutoff_delta_cp = parse_opt(args, i, "--cutoff-cp")?,
        "--beta" => cfg.weight.beta = parse_opt(args, i, "--beta")?,
        "--freq" => {
            cfg.popularity = Some(popularity::Popularity::load(next_arg(args, i)?)?);
        }
        "--score-space" => {
            cfg.weight.score_space = polywdl::weighting::ScoreSpace::parse(next_arg(args, i)?)?;
        }
        "--tb7-override" => {
            cfg.tb7_override = Some(polywdl::tb7_override::load_file(next_arg(args, i)?)?);
        }
        "--quant-sum" => cfg.weight.quant_sum = parse_opt(args, i, "--quant-sum")?,
        "--top-k" => cfg.weight.top_k = Some(parse_opt(args, i, "--top-k")?),
        "--multipv" => cfg.multipv = parse_opt(args, i, "--multipv")?,
        "--max-ply" => cfg.max_ply = parse_opt(args, i, "--max-ply")?,
        "--endgame-pieces" => cfg.endgame_pieces = parse_opt(args, i, "--endgame-pieces")?,
        "--endgame-max-ply" => cfg.endgame_max_ply = parse_opt(args, i, "--endgame-max-ply")?,
        "--model" => cfg.weight.model = WdlModel::parse(next_arg(args, i)?)?,
        "--min-depth" => cfg.min_depth = parse_opt(args, i, "--min-depth")?,
        "--min-knodes" => cfg.min_knodes = parse_opt(args, i, "--min-knodes")?,
        "--min-material" => cfg.min_material = parse_opt(args, i, "--min-material")?,
        "--min-pieces" => cfg.min_pieces = parse_opt(args, i, "--min-pieces")?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn cmd_build_book(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut manifest: Option<String> = None;
    let mut cfg = BuildConfig::default();
    let mut sidecar = false;
    let mut shard_args = cli_shards::ShardArgs::default();
    if let Some(pos) = args.iter().position(|a| a == "--profile") {
        let name = args.get(pos + 1).ok_or("--profile needs a profile name")?;
        let profile = BookProfile::parse(name)?;
        profile.apply(&mut cfg);
        cfg.profile = Some(profile.name.to_string());
    }
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => output = Some(next_arg(args, &mut i)?.to_string()),
            "--manifest" => manifest = Some(next_arg(args, &mut i)?.to_string()),
            "--sidecar" => sidecar = true,
            "--profile" => {
                next_arg(args, &mut i)?;
            }
            flag if parse_build_flag(&mut cfg, args, &mut i, flag)? => {}
            flag if shard_args.flag(args, &mut i, flag)? => {}
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown argument '{other}'"))
            }
            other => {
                if input.is_some() {
                    return Err("build-book takes one input JSONL (or - for stdin)".to_string());
                }
                input = Some(other.to_string());
            }
        }
        i += 1;
    }
    let output = output.ok_or("build-book needs -o <BOOK.bin>")?;
    cfg.validate()?;
    let manifest_path = manifest.unwrap_or_else(|| default_manifest_path(&output));
    let shards = shard_args.load(input.as_deref())?; // before the output is created
    let sources = shards.as_ref().map(|(s, mode)| (s.report.clone(), *mode));
    let input = input.unwrap_or_else(|| "-".to_string());
    let reader: Box<dyn BufRead> = if let Some((s, _)) = shards {
        Box::new(io::Cursor::new(s.jsonl))
    } else if input == "-" {
        Box::new(BufReader::new(io::stdin()))
    } else {
        Box::new(BufReader::new(
            File::open(&input).map_err(|e| format!("{input}: {e}"))?,
        ))
    };
    let writer = BufWriter::new(File::create(&output).map_err(|e| format!("{output}: {e}"))?);
    let report = build_book_from_jsonl(reader, writer, &cfg)?;
    let manifest_text = cli_sources_json::with_sources(manifest_json(&report), sources.as_ref());
    write_manifest(Path::new(&manifest_path), &manifest_text)?;
    if sidecar {
        let path = sidecar_path(&output);
        let text = cli_sources_json::with_sources(sidecar_json(&report), sources.as_ref());
        std::fs::write(&path, text).map_err(|e| format!("{path}: {e}"))?;
        println!("sidecar: {path}");
    }
    let w = &cfg.weight;
    println!(
        "build-book: model={} tau={} cutoff_u={} cutoff_cp={} beta={} multipv={} max_ply={} \
         quant_sum={} min_depth={} min_knodes={} min_material={} min_pieces={}",
        w.model.name(),
        w.tau,
        w.cutoff_delta_u,
        w.cutoff_delta_cp,
        w.beta,
        cfg.multipv,
        cfg.max_ply,
        w.quant_sum,
        cfg.min_depth,
        cfg.min_knodes,
        cfg.min_material,
        cfg.min_pieces
    );
    let p1 = &report.pass1;
    println!(
        "input: lines={} blank={} skipped={} filtered_out={} sha256={}",
        p1.lines_read,
        p1.blank_lines,
        p1.lines_skipped,
        p1.records_filtered_out,
        report.input_sha256
    );
    println!(
        "pass1: accepted={} duplicates={} illegal_pv={} no_candidates={}",
        p1.positions_accepted,
        p1.duplicate_positions_skipped,
        p1.illegal_pv_moves,
        p1.positions_without_candidates
    );
    let p2 = &report.pass2;
    println!(
        "pass2: visited={} book_positions={} entries={} illegal_dropped={} \
         unreachable_dropped={} beyond_max_ply_dropped={} dropped_entries={} max_ply_reached={}",
        p2.visited_positions,
        p2.book_positions,
        p2.entries,
        p2.illegal_moves_dropped,
        p2.unreachable_dropped_positions,
        p2.beyond_max_ply_dropped_positions,
        p2.dropped_entries,
        p2.max_ply_reached
    );
    println!("{}", polywdl::book_stats::summary_line(&report.stats));
    let t = &report.truncation;
    println!(
        "truncation: positions_with_cutoff={} delta_u_only={} delta_cp_only={} both={} \
         cap_only={} short_multipv_positions={}",
        t.positions_with_cutoff,
        t.delta_u_only,
        t.delta_cp_only,
        t.both,
        t.cap_only,
        t.short_multipv_positions
    );
    println!(
        "output: bytes={} sha256={} -> {}",
        report.bytes, report.book_sha256, output
    );
    println!(
        "manifest: {} (wall_time_ms={})",
        manifest_path, report.wall_time_ms
    );
    Ok(())
}
