//! Opening seed positions from `lichess-org/chess-openings` TSV files (CC0).
//!
//! Every line is replayed from the start position; positions at ply
//! `< max_ply` are merged on the Polyglot Zobrist key.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::movegen::Position;
use crate::san::{movetext_tokens, resolve_san};

/// One unique position reached by at least one opening line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seed {
    pub key: u64,
    /// Four-field FEN of the first visit.
    pub fen: String,
    /// Shortest ply at which any line reaches the position.
    pub ply: u32,
    /// Number of opening lines that pass through (a proxy, not game frequency).
    pub lines: u32,
    /// Label of the first line that reached the position.
    pub eco: String,
    pub name: String,
    pub legal_moves: usize,
}

/// Seeds merged across any number of TSV inputs.
#[derive(Clone, Debug, Default)]
pub struct SeedSet {
    seeds: BTreeMap<u64, Seed>,
    /// `(parent key, Polyglot move, child key)` between seeds.
    edges: BTreeSet<(u64, u16, u64)>,
    pub opening_lines: usize,
}

impl SeedSet {
    /// Add one TSV document (`eco<TAB>name<TAB>pgn`). `#` comments, blank
    /// lines and the header row are ignored; any other bad row is an error.
    pub fn add_tsv(&mut self, text: &str, max_ply: u32) -> Result<(), String> {
        for (number, row) in text.lines().enumerate() {
            if row.is_empty() || row.starts_with('#') || row.starts_with("eco\t") {
                continue;
            }
            let fields: Vec<&str> = row.split('\t').collect();
            let [eco, name, pgn] = fields[..] else {
                return Err(format!("line {}: expected eco, name, pgn", number + 1));
            };
            self.add_line(eco, name, pgn, max_ply)
                .map_err(|e| format!("line {}: {e}", number + 1))?;
            self.opening_lines += 1;
        }
        Ok(())
    }

    fn add_line(&mut self, eco: &str, name: &str, pgn: &str, max_ply: u32) -> Result<(), String> {
        let mut pos = Position::start();
        let mut tokens = movetext_tokens(pgn);
        let mut seen = HashSet::new();
        let mut came_from = None;
        for ply in 0..max_ply {
            let key = pos.zobrist();
            if let Some((parent, mv)) = came_from {
                self.edges.insert((parent, mv, key));
            }
            if seen.insert(key) {
                let seed = self.seeds.entry(key).or_insert_with(|| Seed {
                    key,
                    fen: pos.to_fen_fields(),
                    ply,
                    lines: 0,
                    eco: eco.to_string(),
                    name: name.to_string(),
                    legal_moves: pos.legal_moves().len(),
                });
                seed.ply = seed.ply.min(ply);
                seed.lines += 1;
            }
            let Some(san) = tokens.next() else { break };
            let mv = resolve_san(&pos, san)?;
            came_from = Some((key, pos.encode_polyglot(mv)));
            pos = pos.apply(mv);
        }
        Ok(())
    }

    /// Moves played between seeds, in key order.
    pub fn edges(&self) -> impl Iterator<Item = (u64, u16, u64)> + '_ {
        self.edges.iter().copied()
    }

    /// Priority queue: more lines first, then shallower ply, then key.
    /// Positions without a legal move are left out.
    pub fn queue(&self) -> Vec<&Seed> {
        let mut queue: Vec<&Seed> = self.seeds.values().filter(|s| s.legal_moves > 0).collect();
        queue.sort_by(|a, b| {
            b.lines
                .cmp(&a.lines)
                .then(a.ply.cmp(&b.ply))
                .then(a.key.cmp(&b.key))
        });
        queue
    }
}
