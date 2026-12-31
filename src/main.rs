//! `polywdl` command line interface.
//!
//! Commands: `wdl`, `hash`, `stats`, `build-sample`.

use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter};
use std::path::Path;
use std::process::ExitCode;

use polywdl::book::{read_book_bytes, BinaryBook};
use polywdl::eval::build_book_from_jsonl;
use polywdl::fen::Fen;
use polywdl::polyglot::{is_castling_encoding, move_promotion, move_to_uci};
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

Defaults (v0.2 production build): tau=1.0 u-points, cutoff delta-u=5.0 and
delta-cp=150, beta=0.0 (no popularity prior), MultiPV=5, max_ply=30 (the
depth limit is applied by the v0.2 BFS expansion), weight sum 65000 per
position.

EXAMPLES:
    polywdl wdl --cp 19 --material 78
    polywdl stats book.bin
    zstd -dc lichess_db_eval.jsonl.zst | polywdl build-sample -o book.bin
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
    let report = build_book_from_jsonl(reader, writer, &cfg, multipv)?;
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
