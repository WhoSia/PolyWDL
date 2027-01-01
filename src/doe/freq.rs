//! Real-game frequency table for the `freq-novelty` planner mode (`--freq`).
//!
//! One JSON object per line (schema `polywdl.freq.v1`, produced by
//! `scripts/make_freq_table.py` from a frequency-scale Polyglot book such as
//! GMopenings, a Lichess Opening Explorer cache, or any game count):
//!
//! ```json
//! {"key":"463b96181691fc9c","total":123456,"moves":{"e2e4":54000,"d2d4":43000}}
//! ```
//!
//! `key` (16 hex digits) or `fen` identifies the position; `total` is the
//! number of games that reached it (the sum of `moves` when omitted); `moves`
//! maps UCI moves to the games played from the position (optional). The first
//! record for a key wins, the same rule as the eval map. The table is never
//! committed: it is an opt-in input file read at planning time.

use std::collections::HashMap;
use std::io::BufRead;

use crate::json::Json;
use crate::json_fields::Object;
use crate::polyglot::parse_uci;
use crate::zobrist::hash_fen_str;

/// One position's real-game counts.
#[derive(Clone, Debug, PartialEq)]
pub struct FreqRecord {
    pub total: u64,
    /// Human games per Polyglot move code (`None` when the line had no moves).
    pub moves: Option<HashMap<u16, u64>>,
}

/// Frequency records by Polyglot key plus ingest counters and the max total.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreqTable {
    pub records: HashMap<u64, FreqRecord>,
    pub lines: usize,
    pub skipped: usize,
    pub duplicates: usize,
    pub max_total: u64,
}

impl FreqTable {
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Games reaching the position; 0 when the position is absent.
    pub fn total(&self, key: u64) -> u64 {
        self.records.get(&key).map_or(0, |r| r.total)
    }

    /// Human share `h(m | key)` of one move; `None` without a moves list.
    pub fn move_share(&self, key: u64, mv: u16) -> Option<f64> {
        let rec = self.records.get(&key)?;
        let moves = rec.moves.as_ref()?;
        if rec.total == 0 {
            return None;
        }
        Some(moves.get(&mv).copied().unwrap_or(0) as f64 / rec.total as f64)
    }

    /// Normalized popularity `ln(1+total(v)) / ln(1+max_total)` in `[0, 1]`.
    pub fn popularity(&self, key: u64) -> f64 {
        let t = self.total(key);
        if self.max_total == 0 || t == 0 {
            return 0.0;
        }
        ((1.0 + t as f64).ln() / (1.0 + self.max_total as f64).ln()).min(1.0)
    }

    /// Stream a `polywdl.freq.v1` JSONL file (blank lines ignored).
    pub fn load<R: BufRead>(reader: R) -> Result<FreqTable, String> {
        let mut table = FreqTable::default();
        for line in reader.split(b'\n') {
            let line = line.map_err(|e| format!("read error: {e}"))?;
            let text = std::str::from_utf8(&line).map_err(|_| "invalid UTF-8 line".to_string())?;
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            table.lines += 1;
            match parse_line(text) {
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
        Ok(table)
    }
}

fn positive_u64(obj: &Object, name: &str) -> Option<u64> {
    match obj.get(name) {
        Some(Json::Int(n)) if *n > 0 => Some(*n as u64),
        _ => None,
    }
}

fn parse_key(obj: &Object) -> Option<u64> {
    if let Some(Json::Str(s)) = obj.get("key") {
        let s = s.trim();
        let hex = s.strip_prefix("0x").unwrap_or(s);
        if let Ok(key) = u64::from_str_radix(hex, 16) {
            return Some(key);
        }
    }
    match obj.get("fen") {
        Some(Json::Str(fen)) => hash_fen_str(fen).ok(),
        _ => None,
    }
}

fn parse_moves(obj: &Object) -> Option<HashMap<u16, u64>> {
    let Some(Json::Obj(map)) = obj.get("moves") else {
        return None;
    };
    let mut out = HashMap::new();
    for (uci, value) in map {
        if let (Ok(mv), Json::Int(n)) = (parse_uci(uci), value) {
            if *n > 0 {
                out.insert(mv, *n as u64);
            }
        }
    }
    Some(out)
}

fn parse_line(text: &str) -> Option<(u64, FreqRecord)> {
    let Json::Obj(obj) = Json::parse(text).ok()? else {
        return None;
    };
    let key = parse_key(&obj)?;
    let moves = parse_moves(&obj);
    let total = match positive_u64(&obj, "total") {
        Some(total) => total,
        None => moves.as_ref()?.values().sum(),
    };
    if total == 0 {
        return None;
    }
    Some((key, FreqRecord { total, moves }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zobrist::START_POSITION_KEY;

    const ROOT: &str = r#"{"key":"463b96181691fc9c","total":1000,"moves":{"e2e4":548,"d2d4":452}}"#;

    #[test]
    fn loads_key_records_moves_and_shares() {
        let input = format!(
            "{ROOT}\n\nnot json\n{ROOT}\n{{\"key\":\"0x463b96181691fc9c\",\"total\":5}}\n\
             {{\"key\":\"nothex\",\"total\":9}}\n{{\"key\":\"1\",\"total\":0}}\n"
        );
        let t = FreqTable::load(input.as_bytes()).unwrap();
        assert_eq!(t.lines, 6);
        assert_eq!(t.records.len(), 1);
        assert_eq!(t.duplicates, 2);
        assert_eq!(t.skipped, 3);
        assert_eq!(t.max_total, 1000);
        assert_eq!(t.total(START_POSITION_KEY), 1000);
        assert_eq!(t.total(1), 0);
        let e4 = parse_uci("e2e4").unwrap();
        let nf3 = parse_uci("g1f3").unwrap();
        assert_eq!(t.move_share(START_POSITION_KEY, e4), Some(0.548));
        assert_eq!(t.move_share(START_POSITION_KEY, nf3), Some(0.0));
        assert_eq!(t.move_share(1, e4), None);
        assert!((t.popularity(START_POSITION_KEY) - 1.0).abs() < 1e-12);
        assert_eq!(t.popularity(1), 0.0);
    }

    #[test]
    fn fen_records_and_move_sum_totals_are_accepted() {
        let line = r#"{"fen":"rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1","moves":{"e7e5":30,"e7e6":20}}"#;
        let t = FreqTable::load(line.as_bytes()).unwrap();
        let key =
            hash_fen_str("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1").unwrap();
        assert_eq!(t.total(key), 50);
        assert_eq!(t.max_total, 50);
        assert_eq!(t.move_share(key, parse_uci("e7e5").unwrap()), Some(0.6));
        let fenless = r#"{"moves":{"e2e4":3}}"#;
        assert_eq!(FreqTable::load(fenless.as_bytes()).unwrap().skipped, 1);
    }
}
