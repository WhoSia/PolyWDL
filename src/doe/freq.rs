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
