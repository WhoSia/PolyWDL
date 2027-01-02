//! Adaptive width/depth planning from Lichess game statistics (`polywdl.adaptive.v1`).
//!
//! The planner reads an offline cache of Lichess Opening Explorer answers
//! (`polywdl.lichess_stats.v1`, built by `scripts/lichess_fetch.py`) and turns
//! every frontier task into a value-of-information plan:
//!
//! ```text
//! P_reach(s)   = total(s) / root_total            games reaching s / all games
//! Ambiguity(s) = 1 - max_m share(m | s)           practical spread of the moves
//! VOI(s)       = P_reach(s) * Ambiguity(s)        expected value of an eval here
//! ```
//!
//! `VOI` picks the search depth from the profile's depth ladder and the
//! practically played moves pick the width: a core position (ply <= core ply,
//! a reach above `reach_high`, or many played moves) is planned wide
//! (MultiPV 8, top-k up to 8), a rare or forced one narrow (MultiPV 2, top-k
//! 2). The planner never lets the early game fall below `early_min_top_k`, so
//! a fixed top-2 cap can no longer cut a main line such as the Najdorf
//! `6. Bg5` out of the book.
//!
//! Both the statistics cache and the profile JSON accept more than one shape:
//! the stats cache reads a Lichess Explorer response (`white/draws/black` plus
//! `moves:[{uci,white,draws,black}]`), the `polywdl.freq.v1` shape
//! (`total` and `moves:{uci:games}`), or the enriched cache line with `key`.

use std::collections::HashMap;
use std::io::BufRead;

use crate::json::Json;
use crate::json_fields::{self, Object};
use crate::polyglot::parse_uci;
use crate::zobrist::{hash_fen_str, START_POSITION_KEY};

/// Schema of the offline Lichess statistics cache written by `lichess_fetch.py`.
pub const STATS_SCHEMA: &str = "polywdl.lichess_stats.v1";
/// Schema of `profiles/adaptive_profiles.json`.
pub const PROFILE_SCHEMA: &str = "polywdl.adaptive.v1";

/// One position's practical-play statistics.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatsRecord {
    /// Games reaching the position.
    pub total: u64,
    /// `(Polyglot move code, games played)` in file order.
    pub moves: Vec<(u16, u64)>,
}

/// Lichess statistics keyed by Polyglot hash, with ingest counters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatsTable {
    pub records: HashMap<u64, StatsRecord>,
    pub lines: usize,
    pub skipped: usize,
    pub duplicates: usize,
    pub max_total: u64,
    /// Games in the start position when the table holds it, else `max_total`.
    pub root_total: u64,
}

fn games(value: &Json) -> Option<u64> {
    match value {
        Json::Int(n) if *n > 0 => Some(*n as u64),
        _ => None,
    }
}

fn side_total(map: &Object) -> u64 {
    ["white", "draws", "black"]
        .iter()
        .filter_map(|name| map.get(*name).and_then(games))
        .sum()
}

fn parse_move_list(items: &[Json]) -> Vec<(u16, u64)> {
    let mut out = Vec::new();
    for item in items {
        let Json::Obj(map) = item else { continue };
        let Some(Json::Str(uci)) = map.get("uci") else {
            continue;
        };
        let Ok(mv) = parse_uci(uci) else { continue };
        let played = map.get("games").and_then(games).or_else(|| {
            let sum = side_total(map);
            (sum > 0).then_some(sum)
        });
        if let Some(n) = played {
            out.push((mv, n));
        }
    }
    out
}

fn parse_key(obj: &Object) -> Option<u64> {
    if let Some(Json::Str(s)) = obj.get("key") {
        let hex = s.trim().strip_prefix("0x").unwrap_or(s.trim());
        if let Ok(key) = u64::from_str_radix(hex, 16) {
            return Some(key);
        }
    }
    match obj.get("fen") {
        Some(Json::Str(fen)) => hash_fen_str(fen).ok(),
        _ => None,
    }
}

fn parse_stats_line(text: &str) -> Option<(u64, StatsRecord)> {
    let obj = json_fields::object(text).ok()?;
    let key = parse_key(&obj)?;
    let moves = match obj.get("moves") {
        Some(Json::Arr(items)) => parse_move_list(items),
        Some(Json::Obj(map)) => map
            .iter()
            .filter_map(|(uci, v)| Some((parse_uci(uci).ok()?, games(v)?)))
            .collect(),
        _ => Vec::new(),
    };
    let given = obj.get("total").and_then(games).unwrap_or(0);
    let sides = side_total(&obj);
    let played: u64 = moves.iter().map(|(_, n)| n).sum();
    let total = [given, sides, played].into_iter().max().unwrap_or(0);
    if total == 0 {
        return None;
    }
    Some((key, StatsRecord { total, moves }))
}

impl StatsTable {
    /// Stream a statistics cache (a `polywdl.lichess_stats.v1`, Explorer or
    /// `polywdl.freq.v1` line per position). The first record of a key wins.
    pub fn load<R: BufRead>(mut reader: R) -> Result<StatsTable, String> {
        let mut table = StatsTable::default();
        let mut buf = Vec::new();
        loop {
            buf.clear();
            let n = reader
                .read_until(b'\n', &mut buf)
                .map_err(|e| format!("read error: {e}"))?;
            if n == 0 {
                break;
            }
            let text = String::from_utf8_lossy(&buf);
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            table.lines += 1;
            match parse_stats_line(text) {
                Some((key, rec)) => {
                    if table.records.contains_key(&key) {
                        table.duplicates += 1;
                        continue;
                    }
                    table.max_total = table.max_total.max(rec.total);
                    table.records.insert(key, rec);
                }
                None => table.skipped += 1,
            }
        }
        table.root_total = match table.records.get(&START_POSITION_KEY) {
            Some(rec) => rec.total,
            None => table.max_total,
        };
        Ok(table)
    }

    pub fn get(&self, key: u64) -> Option<&StatsRecord> {
        self.records.get(&key)
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn loads_the_explorer_master_shape() {
        let line = format!(
            r#"{{"fen":"{ROOT_FEN}","white":958331,"draws":1346565,"black":692516,"moves":[{{"uci":"e2e4","white":431551,"draws":610338,"black":326236}},{{"uci":"d2d4","white":342556,"draws":488326,"black":239633}}]}}"#
        );
        let table = StatsTable::load(line.as_bytes()).unwrap();
        let rec = table.get(START_POSITION_KEY).unwrap();
        assert_eq!(rec.total, 2_997_412);
        assert_eq!(table.root_total, 2_997_412);
        assert_eq!(rec.moves[0], (parse_uci("e2e4").unwrap(), 1_368_125));
        assert_eq!(rec.moves[1], (parse_uci("d2d4").unwrap(), 1_070_515));
    }

    #[test]
    fn loads_freq_shapes_and_reports_skips() {
        let text = format!(
            "{}\n{}\n{{\"fen\":\"{ROOT_FEN}\",\"moves\":{{\"e2e4\":3,\"d2d4\":2}}}}\nnot json\n\
             {{\"key\":\"0000000000000001\",\"moves\":{{\"e2e4\":4}}}}\n{{\"total\":9}}\n",
            r#"{"key":"463b96181691fc9c","total":1000,"moves":{"e2e4":548,"d2d4":452}}"#,
            r#"{"key":"0x463b96181691fc9c","total":5}"#
        );
        let t = StatsTable::load(text.as_bytes()).unwrap();
        assert_eq!(t.lines, 6);
        assert_eq!(t.duplicates, 2);
        assert_eq!(t.skipped, 2);
        assert_eq!(t.len(), 2);
        assert_eq!(t.root_total, 1000);
        assert_eq!(t.get(1).unwrap().total, 4);
        assert_eq!(t.get(START_POSITION_KEY).unwrap().moves.len(), 2);
        assert_eq!(hash_fen_str(ROOT_FEN).unwrap(), START_POSITION_KEY);
    }
}
