//! Synthetic shard records.

use polywdl::movegen::Position;

pub const BIN_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

pub fn position(moves: &str) -> Position {
    moves
        .split_whitespace()
        .fold(Position::start(), |p, m| p.apply_uci(m).unwrap())
}

/// A record; `source` "pinned_sf" or "lichess_cloud" (then with nulls).
pub fn record(source: &str, moves: &str, best: &str, depth: i64, nodes: i64) -> String {
    let pos = position(moves);
    let second = if moves.is_empty() { "a2a3" } else { "a7a6" };
    let pinned = source == "pinned_sf";
    let or_null = |v: String| if pinned { v } else { "null".to_string() };
    let wdl = or_null("[500,400,100]".to_string());
    format!(
        "{{\"schema\":\"polywdl.eval_shard.v1\",\"shard_id\":{},\"key\":\"{:016x}\",\
         \"fen\":\"{}\",\"source\":\"{source}\",\"engine_name\":{},\"engine_version\":{},\
         \"engine_sha256\":{},\"depth\":{depth},\"multipv\":2,\"nodes\":{},\"hash_mb\":{},\
         \"threads\":{},\"contributor\":{},\"timestamp\":\"2026-12-31T00:00:00+00:00\",\
         \"pvs\":[{{\"move\":\"{best}\",\"cp\":0,\"eval_wdl\":{wdl}}},\
         {{\"move\":\"{second}\",\"cp\":0,\"eval_wdl\":{wdl}}}]}}",
        or_null("\"s0001\"".to_string()),
        pos.zobrist(),
        pos.to_fen_fields(),
        or_null("\"Mock\"".to_string()),
        or_null("\"1\"".to_string()),
        or_null(format!("\"{BIN_SHA}\"")),
        or_null(nodes.to_string()),
        or_null("16".to_string()),
        or_null("1".to_string()),
        or_null("\"tester\"".to_string()),
    )
}
