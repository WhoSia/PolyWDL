//! v0.2 `build-book` pipeline: streaming Lichess eval JSONL → BFS-pruned
//! Polyglot book + deterministic SHA-256 manifest.
//!
//! The build is two passes over an in-memory node map:
//!
//! **Pass 1 — filter & accumulate.** Lines are streamed from the reader
//! (stdin or a file) and hashed on the fly with SHA-256. For every record
//! that passes the optional thresholds (`min_depth`, `min_knodes`,
//! `min_material`, `min_pieces`) the highest-`depth` eval block is selected,
//! the first `multipv` PV moves are converted to side-to-move centipawns,
//! checked for legality in the record's FEN, and weighted with the same
//! `assign_weights` model as `build-sample` (SF19 WDL, tau, Δu/Δcp cutoff,
//! quantized sum). The first accepted record for a Zobrist key wins.
//!
//! **Pass 2 — BFS from the starting position (`max_ply`).** The node map is
//! walked breadth-first from `startpos` through the kept Polyglot moves.
//! Every move is applied to a real [`Position`] (castling, en passant,
//! promotions, legality) and the child's Polyglot Zobrist hash is recomputed,
//! so transpositions merge on one key and cycles are visited once. Only keys
//! reached at depth `< max_ply` emit entries; every unreachable key is
//! dropped, which guarantees **100% reachability** (0 orphan keys) in the
//! emitted book. Entries are sorted (key asc, weight desc, move asc) and
//! validated before writing.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::io::{BufRead, Write};
use std::time::Instant;

use crate::book::{validate_entries, write_book};
use crate::book_stats::{book_stats, BookStats};
use crate::eval::{parse_eval_line, pv_score_side_to_move, select_block};
use crate::fen::{Color, Fen};
use crate::movegen::Position;
use crate::polyglot::{Entry, ENTRY_SIZE};
use crate::sha256::{sha256_hex, Sha256};
use crate::sidecar::{SearchHonesty, SearchInfo};
use crate::weighting::PlyRule;
use crate::weighting::{
    assign_weights, Candidate, DropReason, WeightConfig, DEFAULT_MAX_PLY, DEFAULT_MULTIPV,
};
use crate::zobrist::hash_fen;

/// Schema identifier written into `manifest.json`.
pub const MANIFEST_SCHEMA: &str = "polywdl.manifest.v1";

/// One accepted position: `(Polyglot move, weight)` pairs sorted by weight
/// descending, then move code ascending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub moves: Vec<(u16, u16)>,
    /// Search effort of the eval block the weights came from.
    pub search: SearchInfo,
    /// PV candidates the blunder cutoff removed.
    pub cut: CutCounts,
}

/// Cutoff removals by the limit a move exceeded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CutCounts {
    pub delta_u_only: u32,
    pub delta_cp_only: u32,
    pub both: u32,
    pub cap: u32,
}

/// Pass-1 truncation reasons over the positions emitted in the book.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TruncationSummary {
    pub positions_with_cutoff: usize,
    pub delta_u_only: u64,
    pub delta_cp_only: u64,
    pub both: u64,
    pub cap_only: u64,
    pub short_multipv_positions: usize,
}

/// Summarize the blunder-cutoff removals and the short MultiPV lines of the
/// emitted book positions.
pub fn summarize_truncation(nodes: &HashMap<u64, Node>, keys: &[u64]) -> TruncationSummary {
    let mut s = TruncationSummary::default();
    for key in keys {
        let Some(node) = nodes.get(key) else { continue };
        let c = node.cut;
        s.delta_u_only += c.delta_u_only as u64;
        s.delta_cp_only += c.delta_cp_only as u64;
        s.both += c.both as u64;
        s.cap_only += c.cap as u64;
        if c.delta_u_only + c.delta_cp_only + c.both + c.cap > 0 {
            s.positions_with_cutoff += 1;
        }
        if node.search.short_of_lines {
            s.short_multipv_positions += 1;
        }
    }
    s
}

/// Configuration of a `build-book` run. `Default` is the confirmed v0.2
/// production build: tau 1.0, cutoff Δu 5.0 AND Δcp 150, beta 0.0,
/// MultiPV 5, max_ply 30, quant sum 65,000, no pass-1 filter.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildConfig {
    pub weight: WeightConfig,
    pub multipv: usize,
    pub max_ply: u32,
    /// Positions with at most this many pieces may expand to `endgame_max_ply` (0 = off).
    pub endgame_pieces: u32,
    pub endgame_max_ply: u32,
    /// Reject records whose selected eval block is shallower than this.
    pub min_depth: i32,
    /// Reject records whose selected eval block used fewer knodes.
    pub min_knodes: i64,
    /// Reject positions with less total material (`P+3N+3B+5R+9Q`).
    pub min_material: u32,
    /// Reject positions with fewer pieces on the board.
    pub min_pieces: u32,
    /// Name of the `--profile` preset that seeded the tuning, if any.
    pub profile: Option<String>,
    /// Masters popularity per move (`--freq`); required when `weight.beta > 0`.
    pub popularity: Option<crate::popularity::Popularity>,
    /// Forced tablebase entries (`--tb7-override`), applied after pruning.
    pub tb7_override: Option<Vec<crate::polyglot::Entry>>,
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            weight: WeightConfig::default(),
            multipv: DEFAULT_MULTIPV,
            max_ply: DEFAULT_MAX_PLY,
            endgame_pieces: 0,
            endgame_max_ply: 0,
            min_depth: 0,
            min_knodes: 0,
            min_material: 0,
            min_pieces: 0,
            profile: None,
            popularity: None,
            tb7_override: None,
        }
    }
}

impl BuildConfig {
    /// The ply limit rule for this configuration.
    pub fn ply_rule(&self) -> PlyRule {
        PlyRule {
            max_ply: self.max_ply,
            endgame_pieces: self.endgame_pieces,
            endgame_max_ply: self.endgame_max_ply,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        self.weight.validate()?;
        // `multipv == 0` keeps every PV line of the record (no truncation).
        if self.min_depth < 0 {
            return Err(format!("min_depth must be >= 0 (got {})", self.min_depth));
        }
        if self.min_knodes < 0 {
            return Err(format!("min_knodes must be >= 0 (got {})", self.min_knodes));
        }
        if self.weight.beta > 0.0 && self.popularity.is_none() {
            return Err("beta > 0 needs --freq <masters_cache.jsonl> (Masters popularity)".into());
        }
        Ok(())
    }
}

/// Pass 1 counters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pass1Report {
    pub lines_read: usize,
    pub blank_lines: usize,
    pub lines_skipped: usize,
    pub records_filtered_out: usize,
    pub positions_accepted: usize,
    pub duplicate_positions_skipped: usize,
    pub illegal_pv_moves: usize,
    pub positions_without_candidates: usize,
}

/// Pass 2 counters. `unreachable_dropped_positions` were never reached from
/// the start position; `beyond_max_ply_dropped_positions` were reached only
/// at depth `max_ply` and are therefore not expanded. Both are dropped from
/// the book, and the sum plus `book_positions` equals pass 1's accepted count.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BfsReport {
    pub visited_positions: usize,
    pub book_positions: usize,
    pub entries: usize,
    pub illegal_moves_dropped: usize,
    pub unreachable_dropped_positions: usize,
    pub beyond_max_ply_dropped_positions: usize,
    pub dropped_entries: usize,
    pub max_ply_reached: u32,
    pub depth_histogram: Vec<(u32, usize)>,
}

/// Output of pass 2: sorted book entries and the BFS report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrunedBook {
    pub entries: Vec<Entry>,
    pub report: BfsReport,
}

/// Everything the manifest records about a build.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildReport {
    pub params: BuildConfig,
    pub pass1: Pass1Report,
    pub pass2: BfsReport,
    pub input_sha256: String,
    pub bytes: usize,
    pub book_sha256: String,
    /// Effort behind the emitted positions; `None` for an empty book.
    pub search_honesty: Option<SearchHonesty>,
    /// Truncation reasons (Δu / Δcp cutoff, short MultiPV) over the book.
    pub truncation: TruncationSummary,
    /// Diagnostics of the emitted book (branching, entropy, depth).
    pub stats: BookStats,
    pub wall_time_ms: u64,
}

/// Most PV lines read per record: `multipv == 0` means every line the record has.
pub fn pv_limit(multipv: usize) -> usize {
    if multipv == 0 {
        usize::MAX
    } else {
        multipv
    }
}

/// Pass 1: stream JSONL lines, hash the raw input, and accumulate weighted
/// nodes keyed by Polyglot Zobrist hash.
pub fn accumulate<R: BufRead>(
    mut reader: R,
    cfg: &BuildConfig,
    sha: &mut Sha256,
) -> Result<(HashMap<u64, Node>, Pass1Report), String> {
    let mut nodes: HashMap<u64, Node> = HashMap::new();
    let mut report = Pass1Report::default();
    let mut buf: Vec<u8> = Vec::with_capacity(1024);
    loop {
        buf.clear();
        let n = reader
            .read_until(b'\n', &mut buf)
            .map_err(|e| format!("read error: {e}"))?;
        if n == 0 {
            break;
        }
        sha.update(&buf);
        let Ok(text) = std::str::from_utf8(&buf) else {
            report.lines_read += 1;
            report.lines_skipped += 1;
            continue;
        };
        let text = text.trim();
        if text.is_empty() {
            report.blank_lines += 1;
            continue;
        }
        report.lines_read += 1;
        ingest_line(text, cfg, &mut report, &mut nodes);
    }
    Ok((nodes, report))
}

fn ingest_line(
    line: &str,
    cfg: &BuildConfig,
    report: &mut Pass1Report,
    nodes: &mut HashMap<u64, Node>,
) {
    let pos_eval = match parse_eval_line(line) {
        Ok(p) => p,
        Err(_) => {
            report.lines_skipped += 1;
            return;
        }
    };
    let block = match select_block(&pos_eval.evals) {
        Some(b) => b,
        None => {
            report.lines_skipped += 1;
            return;
        }
    };
    if block.depth < cfg.min_depth || block.knodes < cfg.min_knodes {
        report.records_filtered_out += 1;
        return;
    }
    let fen = match Fen::parse(&pos_eval.fen) {
        Ok(f) => f,
        Err(_) => {
            report.lines_skipped += 1;
            return;
        }
    };
    let material = fen.material();
    let pieces = fen.squares.iter().flatten().count() as u32;
    if material < cfg.min_material || pieces < cfg.min_pieces {
        report.records_filtered_out += 1;
        return;
    }
    let key = hash_fen(&fen);
    if nodes.contains_key(&key) {
        // First accepted record for a position key wins.
        report.duplicate_positions_skipped += 1;
        return;
    }
    let position = Position::from_fen(&fen);
    let white_to_move = fen.turn == Color::White;
    let mut candidates: Vec<Candidate> = Vec::new();
    for pv in block.pvs.iter().take(pv_limit(cfg.multipv)) {
        let Some(first) = pv.line.split_whitespace().next() else {
            continue;
        };
        let Some(cp) = pv_score_side_to_move(pv, white_to_move) else {
            continue;
        };
        let Some(legal) = position.legal_move_from_uci(first) else {
            report.illegal_pv_moves += 1;
            continue;
        };
        let mv = position.encode_polyglot(legal);
        if candidates.iter().any(|c| c.mv == mv) {
            continue; // duplicate PV first move
        }
        let mut candidate = Candidate::new(mv, cp);
        candidate.popularity = cfg.popularity.as_ref().map_or(0.0, |p| p.share(key, first));
        candidates.push(candidate);
    }
    if candidates.is_empty() {
        report.positions_without_candidates += 1;
        return;
    }
    let search = SearchInfo {
        depth: block.depth,
        pv_lines: candidates.len(),
        short_of_lines: candidates.len() < position.legal_moves().len()
            && (cfg.multipv == 0 || candidates.len() < cfg.multipv),
    };
    let outcome = assign_weights(material, &candidates, &cfg.weight);
    if outcome.moves.is_empty() {
        report.positions_without_candidates += 1;
        return;
    }
    let moves = outcome.moves.iter().map(|m| (m.mv, m.weight)).collect();
    let mut cut = CutCounts::default();
    for dropped in &outcome.dropped {
        match dropped.reason {
            DropReason::DeltaU => cut.delta_u_only += 1,
            DropReason::DeltaCp => cut.delta_cp_only += 1,
            DropReason::Both => cut.both += 1,
            DropReason::Cap => cut.cap += 1,
        }
    }
    nodes.insert(key, Node { moves, search, cut });
    report.positions_accepted += 1;
}

/// Pass 2: breadth-first walk from the starting position over the kept book
/// moves up to `max_ply` plies. Returns the sorted, reachable-only entries.
pub fn prune_bfs(nodes: &HashMap<u64, Node>, max_ply: u32) -> PrunedBook {
    prune_bfs_rule(nodes, &PlyRule::flat(max_ply))
}

/// [`prune_bfs`] with a per-position ply cap from `rule`.
pub fn prune_bfs_rule(nodes: &HashMap<u64, Node>, rule: &PlyRule) -> PrunedBook {
    let start = Position::start();
    let start_key = start.zobrist();
    let mut visited: HashSet<u64> = HashSet::with_capacity(nodes.len().min(1 << 20));
    visited.insert(start_key);
    let mut expanded: HashSet<u64> = HashSet::new();
    let mut queue: VecDeque<(Position, u32)> = VecDeque::new();
    queue.push_back((start, 0));
    let mut entries: Vec<Entry> = Vec::new();
    let mut report = BfsReport::default();
    let mut depth_hist: BTreeMap<u32, usize> = BTreeMap::new();
    depth_hist.insert(0, 1);

    while let Some((pos, depth)) = queue.pop_front() {
        if depth >= rule.cap(pos.piece_count()) {
            continue;
        }
        let key = pos.zobrist();
        let Some(node) = nodes.get(&key) else {
            continue; // leaf: reachable but no eval record
        };
        if node.moves.is_empty() || !expanded.insert(key) {
            continue;
        }
        report.book_positions += 1;
        for &(mv, weight) in &node.moves {
            match pos.apply_polyglot(mv) {
                Ok(child) => {
                    entries.push(Entry::new(key, mv, weight));
                    report.entries += 1;
                    let child_key = child.zobrist();
                    if visited.insert(child_key) {
                        let d = depth + 1;
                        *depth_hist.entry(d).or_insert(0) += 1;
                        if d > report.max_ply_reached {
                            report.max_ply_reached = d;
                        }
                        queue.push_back((child, d));
                    }
                }
                Err(_) => {
                    report.illegal_moves_dropped += 1;
                }
            }
        }
    }

    report.visited_positions = visited.len();
    let mut unreachable = 0usize;
    let mut boundary = 0usize;
    let mut dropped_entries = 0usize;
    for (key, node) in nodes {
        if expanded.contains(key) {
            continue;
        }
        dropped_entries += node.moves.len();
        if visited.contains(key) {
            boundary += 1;
        } else {
            unreachable += 1;
        }
    }
    report.unreachable_dropped_positions = unreachable;
    report.beyond_max_ply_dropped_positions = boundary;
    report.dropped_entries = dropped_entries;
    report.depth_histogram = depth_hist.into_iter().collect();

    entries.sort_by(|a, b| {
        a.key
            .cmp(&b.key)
            .then(b.weight.cmp(&a.weight))
            .then(a.mv.cmp(&b.mv))
    });
    PrunedBook { entries, report }
}

/// Run the full two-pass build: stream JSONL, BFS-prune, validate, and write
/// the Polyglot book to `writer`.
pub fn build_book_from_jsonl<R: BufRead, W: Write>(
    reader: R,
    mut writer: W,
    cfg: &BuildConfig,
) -> Result<BuildReport, String> {
    cfg.validate()?;
    let started = Instant::now();
    let mut sha = Sha256::new();
    let (nodes, pass1) = accumulate(reader, cfg, &mut sha)?;
    let input_sha256 = sha.finalize_hex();
    let mut pruned = prune_bfs_rule(&nodes, &cfg.ply_rule());
    if let Some(forced) = &cfg.tb7_override {
        pruned.entries = crate::tb7_override::apply_tb7_override(&pruned.entries, forced);
        pruned.report.entries = pruned.entries.len();
    }
    validate_entries(&pruned.entries).map_err(|e| e.to_string())?;
    let mut bytes: Vec<u8> = Vec::with_capacity(pruned.entries.len() * ENTRY_SIZE);
    write_book(&mut bytes, &pruned.entries).map_err(|e| e.to_string())?;
    let book_sha256 = sha256_hex(&bytes);
    writer
        .write_all(&bytes)
        .map_err(|e| format!("write error: {e}"))?;
    writer.flush().map_err(|e| format!("flush error: {e}"))?;
    let mut keys: Vec<u64> = pruned.entries.iter().map(|e| e.key).collect();
    keys.dedup();
    // Tablebase-only keys (from --tb7-override) have no search node; they add no search effort.
    let search_honesty =
        SearchHonesty::summarize(keys.iter().filter_map(|k| nodes.get(k)).map(|n| n.search));
    let truncation = summarize_truncation(&nodes, &keys);
    let stats = book_stats(&pruned.entries, Some(cfg.max_ply));
    Ok(BuildReport {
        params: cfg.clone(),
        pass1,
        pass2: pruned.report,
        input_sha256,
        bytes: bytes.len(),
        book_sha256,
        search_honesty,
        truncation,
        stats,
        wall_time_ms: started.elapsed().as_millis() as u64,
    })
}

/// Format a finite `f64` for a JSON document (whole numbers keep one decimal).
pub fn json_f64(x: f64) -> String {
    if x.is_finite() && x == x.trunc() && x.abs() < 1e15 {
        format!("{x:.1}")
    } else {
        format!("{x}")
    }
}

fn histogram_json(hist: &[(u32, usize)]) -> String {
    let mut s = String::from("{");
    for (i, (depth, count)) in hist.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("\"{depth}\":{count}"));
    }
    s.push('}');
    s
}

/// Deterministic manifest JSON (identical across runs except `wall_time_ms`).
/// The engine whose calibrated scale uses this WDL model (`"none"` if unmapped).
fn engine_for_model(model: crate::wdl::WdlModel) -> &'static str {
    crate::wdl::ENGINE_SCALES
        .iter()
        .find(|s| s.model == Some(model))
        .map_or("none", |s| s.engine)
}

pub fn manifest_json(report: &BuildReport) -> String {
    let c = &report.params;
    let w = &c.weight;
    let p1 = &report.pass1;
    let p2 = &report.pass2;
    format!(
        "{{\n\
         \x20 \"schema\": \"{schema}\",\n\
         \x20 \"tool\": \"polywdl\",\n\
         \x20 \"version\": \"{version}\",\n\
         \x20 \"params\": {{\n\
         \x20   \"wdl_model\": \"{model}\",\n\
         \x20   \"tau\": {tau},\n\
         \x20   \"cutoff_delta_u\": {cutu},\n\
         \x20   \"cutoff_delta_cp\": {cutcp},\n\
         \x20   \"beta\": {beta},\n\
         \x20   \"score_space\": \"{score_space}\",\n\
         \x20   \"engine_model\": \"{engine_model}\",\n\
         \x20   \"freq_sha256\": {freq_sha},\n\
         \x20   \"freq_positions\": {freq_positions},\n\
         \x20   \"tb7_override_entries\": {tb7_count},\n\
         \x20   \"top_k\": {top_k},\n\
         \x20   \"multipv\": {multipv},\n\
         \x20   \"max_ply\": {maxply},\n\
         \x20   \"quant_sum\": {quant},\n\
         \x20   \"min_depth\": {mindepth},\n\
         \x20   \"min_knodes\": {minknodes},\n\
         \x20   \"min_material\": {minmat},\n\
         \x20   \"min_pieces\": {minpieces},\n\
         \x20   \"profile\": {profile}\n\
         \x20 }},\n\
         \x20 \"input\": {{\n\
         \x20   \"lines_read\": {lines_read},\n\
         \x20   \"blank_lines\": {blank_lines},\n\
         \x20   \"lines_skipped\": {lines_skipped},\n\
         \x20   \"records_filtered_out\": {filtered},\n\
         \x20   \"sha256\": \"{input_sha}\"\n\
         \x20 }},\n\
         \x20 \"pass1\": {{\n\
         \x20   \"positions_accepted\": {accepted},\n\
         \x20   \"duplicate_positions_skipped\": {dups},\n\
         \x20   \"illegal_pv_moves\": {illegal_pv},\n\
         \x20   \"positions_without_candidates\": {no_cand}\n\
         \x20 }},\n\
         \x20 \"pass2\": {{\n\
         \x20   \"visited_positions\": {visited},\n\
         \x20   \"book_positions\": {bookpos},\n\
         \x20   \"entries\": {entries},\n\
         \x20   \"illegal_moves_dropped\": {illegal_dropped},\n\
         \x20   \"unreachable_dropped_positions\": {unreachable},\n\
         \x20   \"beyond_max_ply_dropped_positions\": {boundary},\n\
         \x20   \"dropped_entries\": {dropped_entries},\n\
         \x20   \"max_ply_reached\": {max_ply_reached},\n\
         \x20   \"depth_histogram\": {hist}\n\
         \x20 }},\n\
         \x20 \"truncation\": {{\n\
         \x20   \"positions_with_cutoff\": {cut_pos},\n\
         \x20   \"delta_u_only\": {cut_u},\n\
         \x20   \"delta_cp_only\": {cut_cp},\n\
         \x20   \"both\": {cut_both},\n\
         \x20   \"cap_only\": {cut_cap},\n\
         \x20   \"short_multipv_positions\": {short_mpv}\n\
         \x20 }},\n\
         \x20 \"output\": {{\n\
         \x20   \"bytes\": {bytes},\n\
         \x20   \"sha256\": \"{book_sha}\"\n\
         \x20 }},\n\
         \x20 \"wall_time_ms\": {wall}\n\
         }}\n",
        schema = MANIFEST_SCHEMA,
        version = env!("CARGO_PKG_VERSION"),
        model = w.model.name(),
        tau = json_f64(w.tau),
        cutu = json_f64(w.cutoff_delta_u),
        cutcp = w.cutoff_delta_cp,
        beta = json_f64(w.beta),
        score_space = w.score_space.name(),
        engine_model = engine_for_model(w.model),
        freq_sha = match c.popularity.as_ref().and_then(|p| p.sha256()) {
            Some(h) => format!("\"{h}\""),
            None => "null".to_string(),
        },
        freq_positions = match &c.popularity {
            Some(p) => p.positions().to_string(),
            None => "null".to_string(),
        },
        tb7_count = match &c.tb7_override {
            Some(v) => v.len().to_string(),
            None => "null".to_string(),
        },
        top_k = match w.top_k {
            Some(k) => k.to_string(),
            None => "null".to_string(),
        },
        multipv = c.multipv,
        maxply = c.max_ply,
        quant = w.quant_sum,
        mindepth = c.min_depth,
        minknodes = c.min_knodes,
        minmat = c.min_material,
        minpieces = c.min_pieces,
        profile = match &c.profile {
            Some(p) => format!("\"{p}\""),
            None => "null".to_string(),
        },
        cut_pos = report.truncation.positions_with_cutoff,
        cut_u = report.truncation.delta_u_only,
        cut_cp = report.truncation.delta_cp_only,
        cut_both = report.truncation.both,
        cut_cap = report.truncation.cap_only,
        short_mpv = report.truncation.short_multipv_positions,
        lines_read = p1.lines_read,
        blank_lines = p1.blank_lines,
        lines_skipped = p1.lines_skipped,
        filtered = p1.records_filtered_out,
        input_sha = report.input_sha256,
        accepted = p1.positions_accepted,
        dups = p1.duplicate_positions_skipped,
        illegal_pv = p1.illegal_pv_moves,
        no_cand = p1.positions_without_candidates,
        visited = p2.visited_positions,
        bookpos = p2.book_positions,
        entries = p2.entries,
        illegal_dropped = p2.illegal_moves_dropped,
        unreachable = p2.unreachable_dropped_positions,
        boundary = p2.beyond_max_ply_dropped_positions,
        dropped_entries = p2.dropped_entries,
        max_ply_reached = p2.max_ply_reached,
        hist = histogram_json(&p2.depth_histogram),
        bytes = report.bytes,
        book_sha = report.book_sha256,
        wall = report.wall_time_ms,
    )
}

/// Write the manifest JSON to `path`.
pub fn write_manifest(path: &std::path::Path, json: &str) -> Result<(), String> {
    std::fs::write(path, json).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polyglot::{encode_move, move_from, move_to};
    use crate::zobrist::START_POSITION_KEY;

    const FIXTURE: &str = include_str!("../fixtures/lichess_v02_sample.jsonl");

    fn build_fixture(cfg: &BuildConfig) -> (Vec<Entry>, BuildReport) {
        let mut out = Vec::new();
        let report = build_book_from_jsonl(FIXTURE.as_bytes(), &mut out, cfg).unwrap();
        let entries = crate::book::read_book_bytes(&out).unwrap();
        assert_eq!(out.len(), report.bytes);
        (entries, report)
    }

    #[test]
    fn tb7_only_override_key_does_not_panic_the_build() {
        // A tablebase key absent from the input has no search node; the build must still succeed.
        let fen = "8/8/8/8/8/8/8/K6k w - -";
        let key =
            crate::movegen::Position::from_fen(&crate::fen::Fen::parse(fen).unwrap()).zobrist();
        let forced = crate::polyglot::Entry {
            key,
            mv: 1,
            weight: 65000,
            learn: 0,
        };
        let cfg = BuildConfig {
            tb7_override: Some(vec![forced]),
            ..BuildConfig::default()
        };
        let (entries, report) = build_fixture(&cfg);
        let hit: Vec<_> = entries.iter().filter(|e| e.key == key).collect();
        assert_eq!(hit.len(), 1);
        assert_eq!(hit[0].weight, 65000);
        assert_eq!(report.pass2.entries, entries.len());
    }

    fn key_after(moves: &str) -> u64 {
        let mut pos = Position::start();
        for token in moves.split_whitespace() {
            pos = pos.apply_uci(token).unwrap();
        }
        pos.zobrist()
    }

    fn group(entries: &[Entry], key: u64) -> Vec<Entry> {
        entries.iter().filter(|e| e.key == key).copied().collect()
    }

    #[test]
    fn fixture_build_is_reachable_transposition_merged_and_deterministic() {
        let cfg = BuildConfig::default();
        let (entries, report) = build_fixture(&cfg);
        assert!(validate_entries(&entries).is_ok());

        // Pass 1: 49 lines; the duplicate start record is skipped after the
        // 44 reachable + 4 orphan records are accepted.
        assert_eq!(report.pass1.lines_read, 49);
        assert_eq!(report.pass1.lines_skipped, 0);
        assert_eq!(report.pass1.positions_accepted, 48);
        assert_eq!(report.pass1.duplicate_positions_skipped, 1);
        assert_eq!(report.pass1.illegal_pv_moves, 0);
        assert_eq!(report.pass1.positions_without_candidates, 0);

        // Pass 2: 44 reachable book positions, 4 orphans dropped, 0 illegal.
        assert_eq!(report.pass2.book_positions, 44);
        assert_eq!(report.pass2.unreachable_dropped_positions, 4);
        assert_eq!(report.pass2.beyond_max_ply_dropped_positions, 0);
        assert_eq!(report.pass2.illegal_moves_dropped, 0);
        assert_eq!(report.pass2.max_ply_reached, 17);
        assert_eq!(
            report.pass2.book_positions
                + report.pass2.unreachable_dropped_positions
                + report.pass2.beyond_max_ply_dropped_positions,
            report.pass1.positions_accepted
        );

        // Root: 5 kept moves, sum 65,000, blunder and duplicate record never
        // leak into the book (the duplicate said e2e4 = 999).
        let root = group(&entries, START_POSITION_KEY);
        assert_eq!(root.len(), 5);
        assert_eq!(root.iter().map(|e| e.weight as u32).sum::<u32>(), 65_000);
        // 19 / 15 / 14 / 12 / -28 cp -> 22,162 / 15,666 / 14,426 / 12,284 / 462
        assert_eq!(
            root.iter().map(|e| e.weight).collect::<Vec<_>>(),
            vec![22_162, 15_666, 14_426, 12_284, 462]
        );
        assert_eq!(entries.len(), 130);
        assert_eq!(report.pass2.entries, 130);
        assert_eq!(report.pass2.dropped_entries, 9);

        // After 1.e4 the 250 cp blunder g8h6 is cut off: 4 moves remain.
        let after_e4 = group(&entries, key_after("e2e4"));
        assert_eq!(after_e4.len(), 4);
        assert!(!after_e4.iter().any(|e| e.mv == encode_move(62, 47, 0)));

        // Transposition 1.d4 Nf6 2.c4 == 1.c4 Nf6 2.d4: one key, one group
        // of 4 moves, reached through both paths.
        let transposed = key_after("d2d4 g8f6 c2c4");
        assert_eq!(transposed, key_after("c2c4 g8f6 d2d4"));
        let x = group(&entries, transposed);
        assert_eq!(x.len(), 4);
        assert_eq!(x.iter().map(|e| e.weight as u32).sum::<u32>(), 65_000);

        // Castling is encoded as king-to-rook and promoted moves as 1..4.
        assert!(entries.iter().any(|e| e.mv == encode_move(4, 7, 0))); // e1h1 (O-O)
        assert!(entries.iter().any(|e| e.mv == encode_move(60, 63, 0))); // e8h8 (O-O)
        for promo in [1u16, 2, 3, 4] {
            assert!(entries.iter().any(|e| e.mv == encode_move(49, 56, promo)));
        }
        // En passant capture e5d6 (36 -> 43).
        assert!(entries.iter().any(|e| e.mv == encode_move(36, 43, 0)));

        // Orphan keys and the mate-into-blunder line are not in the book.
        let orphan_keys = [
            key_after("e2e4 e7e5 d2d4"),
            key_after("e2e4 e7e5 d2d4 e5d4"),
            key_after("a2a3 h7h5 b2b3 a7a6"),
            key_after("f2f3 e7e5 g2g4"),
        ];
        for key in orphan_keys {
            assert!(group(&entries, key).is_empty(), "orphan key leaked");
        }
        assert!(!entries.iter().any(|e| e.mv == encode_move(59, 31, 0))); // d8h4

        // Deterministic: a second run yields the same bytes and SHA-256.
        let (entries2, report2) = build_fixture(&cfg);
        assert_eq!(entries, entries2);
        assert_eq!(report.book_sha256, report2.book_sha256);
        assert_eq!(report.input_sha256, report2.input_sha256);
        assert_eq!(report.pass2, report2.pass2);
        assert_eq!(report.pass1, report2.pass1);
        assert_eq!(report.bytes, entries.len() * ENTRY_SIZE);
    }

    #[test]
    fn max_ply_stops_expansion_at_the_boundary() {
        let cfg = BuildConfig {
            max_ply: 4,
            ..BuildConfig::default()
        };
        let (entries, report) = build_fixture(&cfg);
        assert!(validate_entries(&entries).is_ok());
        assert_eq!(report.pass2.max_ply_reached, 4);
        assert!(report.pass2.beyond_max_ply_dropped_positions > 0);
        // Depth 3 node (after 2...Nc6) is expanded; its depth-4 children are
        // visited but not expanded.
        let depth3 = key_after("e2e4 e7e5 g1f3");
        assert_eq!(group(&entries, depth3).len(), 3);
        let depth4 = key_after("e2e4 e7e5 g1f3 b8c6");
        assert!(group(&entries, depth4).is_empty());
        assert_eq!(report.pass2.book_positions, 16);
        assert_eq!(report.pass2.entries, 54);
        assert_eq!(report.pass2.beyond_max_ply_dropped_positions, 6);
        assert_eq!(
            report.pass2.book_positions
                + report.pass2.unreachable_dropped_positions
                + report.pass2.beyond_max_ply_dropped_positions,
            report.pass1.positions_accepted
        );
        // Every depth in the histogram is <= max_ply.
        assert!(report.pass2.depth_histogram.iter().all(|&(d, _)| d <= 4));
        assert_eq!(
            report
                .pass2
                .depth_histogram
                .iter()
                .map(|&(_, n)| n)
                .sum::<usize>(),
            report.pass2.visited_positions
        );
    }

    #[test]
    fn pass1_filters_by_depth_knodes_material_and_pieces() {
        let input = concat!(
            r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","evals":[{"pvs":[{"line":"e2e4","cp":19},{"line":"d2d4","cp":15}],"knodes":50,"depth":10}]}"#,
            "\n",
            r#"{"fen":"rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1","evals":[{"pvs":[{"line":"e7e5","cp":22}],"knodes":500,"depth":40}]}"#,
            "\n"
        );
        // Default: no filter -> both accepted.
        let r =
            build_book_from_jsonl(input.as_bytes(), Vec::new(), &BuildConfig::default()).unwrap();
        assert_eq!(r.pass1.positions_accepted, 2);
        assert_eq!(r.pass1.records_filtered_out, 0);

        // min_depth 20 drops the shallow start record.
        let cfg = BuildConfig {
            min_depth: 20,
            ..BuildConfig::default()
        };
        let r = build_book_from_jsonl(input.as_bytes(), Vec::new(), &cfg).unwrap();
        assert_eq!(r.pass1.records_filtered_out, 1);
        assert_eq!(r.pass1.positions_accepted, 1);

        // min_knodes 100 drops it as well.
        let cfg = BuildConfig {
            min_knodes: 100,
            ..BuildConfig::default()
        };
        let r = build_book_from_jsonl(input.as_bytes(), Vec::new(), &cfg).unwrap();
        assert_eq!(r.pass1.records_filtered_out, 1);

        // min_material 79 drops every record (start material is 78).
        let cfg = BuildConfig {
            min_material: 79,
            ..BuildConfig::default()
        };
        let r = build_book_from_jsonl(input.as_bytes(), Vec::new(), &cfg).unwrap();
        assert_eq!(r.pass1.records_filtered_out, 2);
        assert_eq!(r.pass2.entries, 0);

        // min_pieces 33 drops every record (start has 32 pieces).
        let cfg = BuildConfig {
            min_pieces: 33,
            ..BuildConfig::default()
        };
        let r = build_book_from_jsonl(input.as_bytes(), Vec::new(), &cfg).unwrap();
        assert_eq!(r.pass1.records_filtered_out, 2);
    }

    #[test]
    fn mate_pv_is_the_best_move_and_takes_the_full_weight() {
        // Position after 1.f3 e5 2.g4: Black mates in one (Qh4#).
        // White-POV `mate: -1` becomes +10,000 cp for the side to move.
        let line = r#"{"fen":"rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq g3 0 2","evals":[{"pvs":[{"line":"d8h4","mate":-1},{"line":"b8c6","cp":-150}],"knodes":520000,"depth":46}]}"#;
        let cfg = BuildConfig::default();
        let mut sha = Sha256::new();
        let (nodes, report) = accumulate(line.as_bytes(), &cfg, &mut sha).unwrap();
        assert_eq!(report.positions_accepted, 1);
        let key = key_after("f2f3 e7e5 g2g4");
        let node = nodes.get(&key).expect("mate node accepted in pass 1");
        assert_eq!(node.moves, vec![(encode_move(59, 31, 0), 65_000)]);
        // From the start position this node is an orphan -> dropped in pass 2.
        let pruned = prune_bfs(&nodes, 30);
        assert!(pruned.entries.is_empty());
        assert_eq!(pruned.report.unreachable_dropped_positions, 1);
    }

    #[test]
    fn illegal_and_duplicate_pv_moves_are_skipped_and_bad_lines_counted() {
        let input = concat!(
            "not json\n",
            "\n",
            r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","evals":[{"pvs":[{"line":"e2e5","cp":99},{"line":"e2e4","cp":19},{"line":"e2e4","cp":-50},{"line":"d2d4","cp":15}],"knodes":10,"depth":30}]}"#,
            "\n",
            r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","evals":[{"pvs":[{"line":"g1f3","cp":14}],"knodes":10,"depth":30}]}"#,
            "\n",
            r#"{"fen":"bad fen","evals":[{"pvs":[{"line":"e2e4","cp":19}],"knodes":10,"depth":30}]}"#,
            "\n"
        );
        let cfg = BuildConfig::default();
        let mut out = Vec::new();
        let report = build_book_from_jsonl(input.as_bytes(), &mut out, &cfg).unwrap();
        assert_eq!(report.pass1.lines_read, 4);
        assert_eq!(report.pass1.blank_lines, 1);
        assert_eq!(report.pass1.lines_skipped, 2); // "not json" + bad fen
        assert_eq!(report.pass1.illegal_pv_moves, 1);
        assert_eq!(report.pass1.positions_accepted, 1);
        assert_eq!(report.pass1.duplicate_positions_skipped, 1);
        let entries = crate::book::read_book_bytes(&out).unwrap();
        // Only e2e4 (19) and d2d4 (15); the duplicate e2e4 (-50) is ignored.
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].mv, encode_move(12, 28, 0));
        assert_eq!(entries[0].weight, 38_080);
        assert_eq!(entries[1].mv, encode_move(11, 27, 0));
        assert_eq!(entries[1].weight, 26_920);
        assert_eq!(report.pass2.entries, 2);
        assert_eq!(report.pass2.max_ply_reached, 1);
    }

    #[test]
    fn random_game_fixture_covers_expected_move_kinds() {
        // Sanity check of the fixture itself: exactly one move code per kind
        // (castling, promotion) survives legality + cutoff checks.
        let (entries, _) = build_fixture(&BuildConfig::default());
        let promos: Vec<u16> = entries
            .iter()
            .filter(|e| (e.mv >> 12) & 7 != 0)
            .map(|e| (e.mv >> 12) & 7)
            .collect();
        assert!(promos.contains(&4)); // queen
        assert!(promos.contains(&1)); // knight
        assert!(!entries.iter().any(|e| move_from(e.mv) == move_to(e.mv)));
    }

    #[test]
    fn manifest_json_contains_all_build_fields() {
        let (entries, report) = build_fixture(&BuildConfig::default());
        assert!(entries.len() > 50);
        let json = manifest_json(&report);
        for needle in [
            "\"score_space\": \"linear\"",
            "\"engine_model\": \"sf19\"",
            "\"freq_sha256\": null",
            "\"freq_positions\": null",
            "\"tb7_override_entries\": null",
            "\"schema\": \"polywdl.manifest.v1\"",
            "\"wdl_model\": \"sf19\"",
            "\"tau\": 1.0",
            "\"cutoff_delta_u\": 5.0",
            "\"cutoff_delta_cp\": 150",
            "\"beta\": 0.0",
            "\"multipv\": 5",
            "\"max_ply\": 30",
            "\"quant_sum\": 65000",
            "\"profile\": null",
            "\"truncation\": {",
            "\"short_multipv_positions\": 42",
            "\"lines_read\": 49",
            "\"positions_accepted\": 48",
            "\"book_positions\": 44",
            "\"unreachable_dropped_positions\": 4",
            "\"max_ply_reached\": 17",
            "\"depth_histogram\": {\"0\":1,",
            &format!("\"sha256\": \"{}\"", report.book_sha256),
            &format!("\"sha256\": \"{}\"", report.input_sha256),
            &format!("\"bytes\": {}", report.bytes),
            "\"wall_time_ms\":",
        ] {
            assert!(json.contains(needle), "manifest missing {needle}\n{json}");
        }
        assert!(json.starts_with("{\n") && json.ends_with("}\n"));
        // The input SHA-256 is the SHA-256 of the raw fixture bytes.
        assert_eq!(
            report.input_sha256,
            crate::sha256::sha256_hex(FIXTURE.as_bytes())
        );
    }

    #[test]
    fn top_k_cap_is_counted_in_the_truncation_summary_and_the_manifest() {
        let cfg = BuildConfig {
            weight: crate::weighting::WeightConfig {
                top_k: Some(2),
                ..crate::weighting::WeightConfig::default()
            },
            ..BuildConfig::default()
        };
        let (_entries, report) = build_fixture(&cfg);
        let (_default_entries, base) = build_fixture(&BuildConfig::default());
        assert!(report.truncation.cap_only > 0);
        assert!(report.truncation.positions_with_cutoff > base.truncation.positions_with_cutoff);
        assert!(report.pass2.entries < base.pass2.entries);
        let json = manifest_json(&report);
        assert!(json.contains("\"top_k\": 2"), "{json}");
        assert!(
            json.contains(&format!("\"cap_only\": {}", report.truncation.cap_only)),
            "{json}"
        );
        assert!(manifest_json(&base).contains("\"top_k\": null"));
    }

    #[test]
    fn truncation_summary_stats_and_profile_are_reported() {
        let cfg = BuildConfig {
            profile: Some("balanced".to_string()),
            ..BuildConfig::default()
        };
        let (entries, report) = build_fixture(&cfg);
        let t = report.truncation;
        assert_eq!(t.positions_with_cutoff, 3);
        assert_eq!(t.both, 3);
        assert_eq!(t.delta_u_only, 0);
        assert_eq!(t.delta_cp_only, 0);
        assert_eq!(t.short_multipv_positions, 42);
        assert_eq!(report.stats.positions, 44);
        assert_eq!(report.stats.entries, entries.len());
        assert_eq!(report.stats.unreachable_positions, 0);
        assert_eq!(report.stats.max_depth, 17);
        assert!(report.stats.entropy_mean_all > 0.0);
        let json = manifest_json(&report);
        assert!(json.contains("\"profile\": \"balanced\""), "{json}");
        assert!(json.contains("\"positions_with_cutoff\": 3"), "{json}");
        assert!(json.contains("\"delta_cp_only\": 0"), "{json}");
    }

    #[test]
    fn multipv_truncates_pv_lines_and_zero_keeps_every_one() {
        let line = r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","evals":[{"pvs":[{"line":"e2e4","cp":30},{"line":"d2d4","cp":28},{"line":"g1f3","cp":20},{"line":"c2c4","cp":18},{"line":"g2g3","cp":10},{"line":"b2b3","cp":8},{"line":"b1c3","cp":6}],"knodes":100,"depth":14}]}"#;
        let build = |multipv: usize, top_k: Option<usize>| {
            let mut cfg = BuildConfig {
                multipv,
                ..BuildConfig::default()
            };
            cfg.weight.top_k = top_k;
            let mut out = Vec::new();
            build_book_from_jsonl(line.as_bytes(), &mut out, &cfg).unwrap();
            crate::book::read_book_bytes(&out).unwrap().len()
        };
        assert_eq!(build(5, None), 5);
        assert_eq!(build(0, None), 7);
        assert_eq!(build(0, Some(2)), 2);
        assert_eq!(pv_limit(0), usize::MAX);
    }

    /// Two near-equal PVs in the start position, plus one move the masters cache lacks.
    const POPULARITY_INPUT: &str = r#"{"fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -","evals":[{"pvs":[{"line":"e2e4","cp":30},{"line":"d2d4","cp":25},{"line":"g1f3","cp":20}],"knodes":1000,"depth":20}]}"#;
    const MASTERS: &str = r#"{"key":"463b96181691fc9c","moves":[{"uci":"d2d4","white":90,"draws":0,"black":0},{"uci":"e2e4","white":10,"draws":0,"black":0}]}"#;

    fn weights_for(cfg: &BuildConfig) -> Vec<(u16, u16)> {
        let mut out = Vec::new();
        build_book_from_jsonl(POPULARITY_INPUT.as_bytes(), &mut out, cfg).unwrap();
        let entries = crate::book::read_book_bytes(&out).unwrap();
        let pos = crate::movegen::Position::start();
        let mv = |uci: &str| pos.encode_polyglot(pos.legal_move_from_uci(uci).unwrap());
        [mv("e2e4"), mv("d2d4"), mv("g1f3")]
            .into_iter()
            .map(|m| {
                (
                    m,
                    entries.iter().find(|e| e.mv == m).map_or(0, |e| e.weight),
                )
            })
            .collect()
    }

    #[test]
    fn masters_prior_flips_a_near_tie_toward_the_popular_move() {
        let plain = BuildConfig::default();
        let w0 = weights_for(&plain);
        // Without beta the higher-cp move e2e4 is the heavier one.
        assert!(w0[0].1 > w0[1].1, "{w0:?}");

        let mut cfg = BuildConfig::default();
        cfg.weight.beta = 0.5;
        cfg.popularity =
            Some(crate::popularity::Popularity::from_reader(MASTERS.as_bytes()).unwrap());
        let w1 = weights_for(&cfg);
        // Masters plays d2d4 90 % of the time, so d2d4 now outweighs e2e4.
        assert!(w1[1].1 > w1[0].1, "{w1:?}");
        let total: u32 = w1.iter().map(|w| w.1 as u32).sum();
        assert_eq!(total, 65_000);
    }

    #[test]
    fn a_move_unknown_to_masters_keeps_a_weight_of_at_least_one() {
        let mut cfg = BuildConfig::default();
        cfg.weight.beta = 0.5;
        cfg.popularity =
            Some(crate::popularity::Popularity::from_reader(MASTERS.as_bytes()).unwrap());
        let w1 = weights_for(&cfg);
        assert!(w1[2].1 >= 1, "{w1:?}");
    }

    #[test]
    fn beta_without_a_frequency_table_is_rejected() {
        let mut cfg = BuildConfig::default();
        cfg.weight.beta = 0.5;
        assert!(cfg.validate().is_err());
        cfg.popularity = Some(crate::popularity::Popularity::default());
        assert!(cfg.validate().is_ok());
    }
}
