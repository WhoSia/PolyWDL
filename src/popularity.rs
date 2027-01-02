//! Lichess Masters popularity prior for `build-book --freq` (used when `beta > 0`).
//!
//! Input is `data/masters_cache.jsonl` from `scripts/fetch_lichess_masters_cache.py`:
//! one object per position with `key` (16 hex digits, Polyglot) and `moves`
//! (`uci`, `white`, `draws`, `black`). A move's share is its games divided by
//! the games of all listed moves of that position. A move not in the cache has
//! share 0, and the weighting floors it with `PRIOR_EPS`.

use std::collections::HashMap;
use std::io::BufRead;

use crate::json::Json;
use crate::json_fields::{self, Object};

/// Move shares per Polyglot position key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Popularity {
    shares: HashMap<u64, HashMap<String, f64>>,
    /// SHA-256 of the file, set by `load` (recorded in the build manifest).
    sha256: Option<String>,
}

impl Popularity {
    /// Read a masters cache. A repeated key keeps its first line.
    pub fn from_reader<R: BufRead>(reader: R) -> Result<Self, String> {
        let mut shares = HashMap::new();
        for (number, line) in reader.lines().enumerate() {
            let line = line.map_err(|e| format!("line {}: {e}", number + 1))?;
            if line.trim().is_empty() {
                continue;
            }
            let (key, moves) =
                parse_line(&line).map_err(|e| format!("line {}: {e}", number + 1))?;
            shares.entry(key).or_insert(moves);
        }
        Ok(Self {
            shares,
            sha256: None,
        })
    }

    pub fn load(path: &str) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
        let mut table = Self::from_reader(&bytes[..])?;
        table.sha256 = Some(crate::sha256::sha256_hex(&bytes));
        Ok(table)
    }

    pub fn sha256(&self) -> Option<&str> {
        self.sha256.as_deref()
    }

    /// Share of `uci` among the cached moves of `key`; 0 when unknown.
    pub fn share(&self, key: u64, uci: &str) -> f64 {
        self.shares
            .get(&key)
            .and_then(|m| m.get(uci))
            .copied()
            .unwrap_or(0.0)
    }

    pub fn positions(&self) -> usize {
        self.shares.len()
    }
}

fn parse_line(line: &str) -> Result<(u64, HashMap<String, f64>), String> {
    let obj: Object = json_fields::object(line)?;
    let key = u64::from_str_radix(json_fields::text(&obj, "key")?, 16)
        .map_err(|_| "'key' must be 16 hex digits".to_string())?;
    let rows = match obj.get("moves") {
        Some(Json::Arr(rows)) => rows,
        _ => return Err("'moves' must be an array".to_string()),
    };
    let mut games = Vec::with_capacity(rows.len());
    for row in rows {
        let Json::Obj(mv) = row else {
            return Err("each move must be an object".to_string());
        };
        let total = json_fields::int(mv, "white")?
            + json_fields::int(mv, "draws")?
            + json_fields::int(mv, "black")?;
        games.push((json_fields::text(mv, "uci")?.to_string(), total as f64));
    }
    let sum: f64 = games.iter().map(|(_, n)| n).sum();
    let shares = games
        .into_iter()
        .map(|(uci, n)| (uci, if sum > 0.0 { n / sum } else { 0.0 }))
        .collect();
    Ok((key, shares))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zobrist::hash_fen_str;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    fn line(key: &str, moves: &str) -> String {
        format!("{{\"key\":\"{key}\",\"fen\":\"x\",\"moves\":[{moves}]}}")
    }

    #[test]
    fn start_position_key_matches_the_polyglot_key_the_cache_uses() {
        assert_eq!(hash_fen_str(START).unwrap(), 0x463b_9618_1691_fc9c);
    }

    #[test]
    fn shares_are_games_over_listed_games_of_the_position() {
        let text = line(
            "463b96181691fc9c",
            "{\"uci\":\"e2e4\",\"white\":50,\"draws\":25,\"black\":25},\
             {\"uci\":\"d2d4\",\"white\":20,\"draws\":0,\"black\":0}",
        );
        let pop = Popularity::from_reader(text.as_bytes()).unwrap();
        let key = hash_fen_str(START).unwrap();
        // 100 and 20 games of 120 listed games.
        assert!((pop.share(key, "e2e4") - 100.0 / 120.0).abs() < 1e-12);
        assert!((pop.share(key, "d2d4") - 20.0 / 120.0).abs() < 1e-12);
    }

    #[test]
    fn a_move_not_in_the_cache_has_share_zero() {
        let text = line(
            "463b96181691fc9c",
            "{\"uci\":\"e2e4\",\"white\":1,\"draws\":0,\"black\":0}",
        );
        let pop = Popularity::from_reader(text.as_bytes()).unwrap();
        let key = hash_fen_str(START).unwrap();
        assert_eq!(pop.share(key, "a2a3"), 0.0);
        assert_eq!(pop.share(0, "e2e4"), 0.0);
    }

    #[test]
    fn repeated_key_keeps_the_first_line_and_bad_lines_fail_loudly() {
        let first = line(
            "463b96181691fc9c",
            "{\"uci\":\"e2e4\",\"white\":3,\"draws\":0,\"black\":0}",
        );
        let second = line(
            "463b96181691fc9c",
            "{\"uci\":\"d2d4\",\"white\":9,\"draws\":0,\"black\":0}",
        );
        let pop = Popularity::from_reader(format!("{first}\n{second}\n").as_bytes()).unwrap();
        assert_eq!(pop.positions(), 1);
        assert_eq!(pop.share(hash_fen_str(START).unwrap(), "d2d4"), 0.0);
        assert!(Popularity::from_reader("{\"key\":\"zz\",\"moves\":[]}\n".as_bytes()).is_err());
        assert!(Popularity::from_reader("{\"key\":\"463b96181691fc9c\"}\n".as_bytes()).is_err());
    }
}
