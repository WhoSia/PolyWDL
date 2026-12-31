//! Tier S / Tier M / Tier L presets of the v0.9 blueprint.
//!
//! The numbers are the expected values of the Q260 blueprint (SF19 bench
//! medians × target position counts); a real Tier build must confirm them
//! with `audit_book.py` and `book-stats`. `profiles/tier_profiles.json` is the
//! published copy of [`tier_profiles_json`] and a test keeps both identical.

use crate::doe::config::DoeConfig;
use crate::profile::BookProfile;

/// One official tier preset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TierPreset {
    pub name: &'static str,
    pub label: &'static str,
    pub tau: f64,
    pub cutoff_delta_u: f64,
    pub cutoff_delta_cp: i32,
    pub top_k: usize,
    pub multipv: usize,
    pub max_ply: u32,
    pub eval_depth: u32,
    pub positions: u32,
    pub entries: u32,
    pub target_bytes: u32,
    pub mean_kept: f64,
    pub core_hours: f64,
    pub shards_at_300: u32,
    pub multi_branch_positions_est: u32,
}

pub const TIER_S: TierPreset = TierPreset {
    name: "tier-s",
    label: "Tier S (Compact)",
    tau: 1.0,
    cutoff_delta_u: 1.5,
    cutoff_delta_cp: 150,
    top_k: 2,
    multipv: 5,
    max_ply: 30,
    eval_depth: 14,
    positions: 295_000,
    entries: 499_231,
    target_bytes: 8_000_000,
    mean_kept: 1.692,
    core_hours: 24.1,
    shards_at_300: 984,
    multi_branch_positions_est: 250_000,
};

pub const TIER_M: TierPreset = TierPreset {
    name: "tier-m",
    label: "Tier M (Flagship)",
    tau: 1.0,
    cutoff_delta_u: 5.0,
    cutoff_delta_cp: 150,
    top_k: 3,
    multipv: 5,
    max_ply: 30,
    eval_depth: 16,
    positions: 500_000,
    entries: 1_384_615,
    target_bytes: 22_150_000,
    mean_kept: 2.769,
    core_hours: 75.7,
    shards_at_300: 1_667,
    multi_branch_positions_est: 461_500,
};

pub const TIER_L: TierPreset = TierPreset {
    name: "tier-l",
    label: "Tier L (Community)",
    tau: 1.0,
    cutoff_delta_u: 5.0,
    cutoff_delta_cp: 150,
    top_k: 3,
    multipv: 5,
    max_ply: 30,
    eval_depth: 16,
    positions: 1_500_000,
    entries: 4_153_846,
    target_bytes: 66_460_000,
    mean_kept: 2.769,
    core_hours: 227.1,
    shards_at_300: 5_000,
    multi_branch_positions_est: 1_380_000,
};

/// Every official tier, in order.
pub const TIER_PRESETS: [TierPreset; 3] = [TIER_S, TIER_M, TIER_L];

impl TierPreset {
    /// Look up a tier (`tier-s`, `tiers`, `TIER_M`, ... are all accepted).
    pub fn parse(text: &str) -> Result<&'static TierPreset, String> {
        let key: String = text
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        TIER_PRESETS
            .iter()
            .find(|t| key == t.name.replace('-', ""))
            .ok_or_else(|| format!("unknown tier '{text}' (expected tier-s, tier-m or tier-l)"))
    }

    /// Apply the preset's rule and evaluation depth to a `plan-doe` config.
    pub fn apply(&self, cfg: &mut DoeConfig) {
        cfg.weight.tau = self.tau;
        cfg.weight.cutoff_delta_u = self.cutoff_delta_u;
        cfg.weight.cutoff_delta_cp = self.cutoff_delta_cp;
        cfg.weight.top_k = Some(self.top_k);
        cfg.multipv = self.multipv;
        cfg.max_ply = self.max_ply;
        cfg.depth = self.eval_depth;
    }

    /// The `build-book --profile` entry carrying the same rule.
    pub fn book_profile(&self) -> BookProfile {
        BookProfile::parse(self.name).expect("tier profile is registered in profile.rs")
    }
}

fn tier_object(t: &TierPreset) -> String {
    format!(
        "  {{\n\
         \x20   \"name\": \"{name}\",\n\
         \x20   \"label\": \"{label}\",\n\
         \x20   \"wdl_model\": \"sf19\",\n\
         \x20   \"tau\": {tau},\n\
         \x20   \"cutoff_delta_u\": {cutu},\n\
         \x20   \"cutoff_delta_cp\": {cutcp},\n\
         \x20   \"top_k\": {topk},\n\
         \x20   \"multipv\": {multipv},\n\
         \x20   \"max_ply\": {maxply},\n\
         \x20   \"eval_depth\": {depth},\n\
         \x20   \"positions\": {positions},\n\
         \x20   \"entries\": {entries},\n\
         \x20   \"target_bytes\": {bytes},\n\
         \x20   \"mean_kept\": {kept},\n\
         \x20   \"core_hours\": {hours},\n\
         \x20   \"shards_at_300\": {shards},\n\
         \x20   \"multi_branch_positions_est\": {multi}\n\
         \x20 }}",
        name = t.name,
        label = t.label,
        tau = crate::build::json_f64(t.tau),
        cutu = crate::build::json_f64(t.cutoff_delta_u),
        cutcp = t.cutoff_delta_cp,
        topk = t.top_k,
        multipv = t.multipv,
        maxply = t.max_ply,
        depth = t.eval_depth,
        positions = t.positions,
        entries = t.entries,
        bytes = t.target_bytes,
        kept = crate::build::json_f64(t.mean_kept),
        hours = crate::build::json_f64(t.core_hours),
        shards = t.shards_at_300,
        multi = t.multi_branch_positions_est,
    )
}

/// The published `profiles/tier_profiles.json` document (deterministic).
pub fn tier_profiles_json() -> String {
    let body: Vec<String> = TIER_PRESETS.iter().map(tier_object).collect();
    format!(
        "{{\n  \"schema\": \"polywdl.tiers.v1\",\n  \
         \"note\": \"expected values from the SF19 bench; confirm with audit_book and book-stats after a real build\",\n  \
         \"tiers\": [\n{}\n  ]\n}}\n",
        body.join(",\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_json_matches_the_presets() {
        let published = include_str!("../../profiles/tier_profiles.json");
        assert_eq!(published, tier_profiles_json());
    }

    #[test]
    fn parse_accepts_every_spelling_and_rejects_others() {
        for t in TIER_PRESETS {
            assert_eq!(TierPreset::parse(t.name).unwrap(), &t);
            assert_eq!(
                TierPreset::parse(&t.name.replace('-', "").to_uppercase()).unwrap(),
                &t
            );
        }
        assert!(TierPreset::parse("tier-xl").is_err());
    }

    #[test]
    fn tiers_follow_the_q260_kpi_order() {
        let s = TierPreset::parse("tier-s").unwrap();
        let m = TierPreset::parse("tier-m").unwrap();
        let l = TierPreset::parse("tier-l").unwrap();
        assert!(s.positions < m.positions && m.positions < l.positions);
        assert!(s.entries < m.entries && m.entries < l.entries);
        assert!(s.target_bytes < m.target_bytes && m.target_bytes < l.target_bytes);
        assert_eq!((s.eval_depth, m.eval_depth, l.eval_depth), (14, 16, 16));
        assert_eq!((s.top_k, m.top_k, l.top_k), (2, 3, 3));
        // entries == positions * mean kept, within rounding
        for t in TIER_PRESETS {
            let expect = t.positions as f64 * t.mean_kept;
            assert!(
                (t.entries as f64 - expect).abs() / expect < 0.01,
                "{}",
                t.name
            );
            let bytes = t.entries as f64 * 16.0;
            assert!(
                (t.target_bytes as f64 - bytes).abs() / bytes < 0.01,
                "{}",
                t.name
            );
        }
    }

    #[test]
    fn every_tier_applies_to_a_doe_config_and_matches_its_book_profile() {
        for t in TIER_PRESETS {
            let mut cfg = DoeConfig::default();
            t.apply(&mut cfg);
            assert!(cfg.validate().is_ok());
            assert_eq!(cfg.weight.top_k, Some(t.top_k));
            assert_eq!(cfg.depth, t.eval_depth);
            assert_eq!(cfg.weight.cutoff_delta_u, t.cutoff_delta_u);
            let p = t.book_profile();
            assert_eq!(p.tau, t.tau);
            assert_eq!(p.cutoff_delta_u, t.cutoff_delta_u);
            assert_eq!(p.cutoff_delta_cp, t.cutoff_delta_cp);
            assert_eq!(p.top_k, Some(t.top_k));
            assert_eq!(p.multipv, t.multipv);
            assert_eq!(p.max_ply, t.max_ply);
        }
    }
}
