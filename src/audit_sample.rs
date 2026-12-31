//! Which positions of a submission are re-evaluated (quorum 2).

use std::collections::{BTreeMap, BTreeSet};

use crate::sha256::sha256_hex;
use crate::shard_record::Record;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditParams {
    /// Chosen by the maintainer after the commitment is public.
    pub seed: String,
    /// Share of each ply stratum drawn at random, in permille.
    pub epsilon_permille: i64,
    /// Best minus second line from which a position is suspicious.
    pub gap_cp: i64,
    /// Absolute best score from which a position is suspicious.
    pub blunder_cp: i64,
}

impl AuditParams {
    pub fn validate(&self) -> Result<(), String> {
        let hex = self.seed.chars().all(|c| c.is_ascii_hexdigit());
        if self.seed.len() < 32 || !hex {
            return Err("seed must be at least 32 hex digits".to_string());
        }
        if !(10..=1000).contains(&self.epsilon_permille) {
            return Err("epsilon must be between 0.01 and 1".to_string());
        }
        if self.gap_cp < 0 || self.blunder_cp < 0 {
            return Err("thresholds must not be negative".to_string());
        }
        Ok(())
    }
}

/// A mate among the two best lines, a lone outstanding move, or a lopsided
/// score in what should be an opening position.
pub fn suspicious(r: &Record, p: &AuditParams) -> bool {
    let top = &r.pvs[..r.pvs.len().min(2)];
    if top.iter().any(|pv| pv.1 == "mate") {
        return true;
    }
    let gap = top.len() == 2 && top[0].2.abs_diff(top[1].2) >= p.gap_cp as u64;
    gap || top[0].2.unsigned_abs() >= p.blunder_cp as u64
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sample {
    pub stratified: BTreeSet<u64>,
    pub suspicious: BTreeSet<u64>,
}

impl Sample {
    pub fn keys(&self) -> BTreeSet<u64> {
        self.stratified.union(&self.suspicious).copied().collect()
    }
}

/// Strata are plies 0-9, 10-19 and 20 on; each non-empty one gets
/// `ceil(epsilon * size)` draws. The order depends only on the seed, shard,
/// commitment and key.
pub fn select(
    records: &[Record],
    plies: &BTreeMap<u64, i64>,
    shard: &str,
    commitment: &str,
    p: &AuditParams,
) -> Sample {
    let mut strata: BTreeMap<i64, Vec<(String, u64)>> = BTreeMap::new();
    let mut out = Sample::default();
    for r in records {
        let ply = plies.get(&r.key).copied().unwrap_or(0);
        let draw = format!("{}:{shard}:{commitment}:{:016x}", p.seed, r.key);
        let stratum = strata.entry((ply / 10).min(2)).or_default();
        stratum.push((sha256_hex(draw.as_bytes()), r.key));
        if suspicious(r, p) {
            out.suspicious.insert(r.key);
        }
    }
    for stratum in strata.values_mut() {
        stratum.sort();
        let take = (stratum.len() as i64 * p.epsilon_permille + 999) / 1000;
        let drawn = stratum.iter().take(take as usize);
        out.stratified.extend(drawn.map(|d| d.1));
    }
    out
}
