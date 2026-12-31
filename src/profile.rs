//! `book_profile` presets: named build parameter sets for `build-book`.
//!
//! Each preset fixes the weighting temperature, the blunder cutoffs, the
//! popularity prior, MultiPV and the BFS depth. `balanced` is the v0.2
//! production default unchanged; `sharp`, `wide` and `tournament` trade
//! diversity against concentration.

use crate::build::BuildConfig;
use crate::weighting::{DEFAULT_MAX_PLY, DEFAULT_MULTIPV};

/// One named build profile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BookProfile {
    pub name: &'static str,
    pub description: &'static str,
    pub tau: f64,
    pub cutoff_delta_u: f64,
    pub cutoff_delta_cp: i32,
    pub beta: f64,
    pub multipv: usize,
    pub max_ply: u32,
}

/// Every profile `--profile` accepts, in display order.
pub const PROFILES: [BookProfile; 4] = [
    BookProfile {
        name: "balanced",
        description: "v0.2 production default: tau 1.0, delta-u 5, delta-cp 150, MultiPV 5, max_ply 30",
        tau: 1.0,
        cutoff_delta_u: 5.0,
        cutoff_delta_cp: 150,
        beta: 0.0,
        multipv: DEFAULT_MULTIPV,
        max_ply: DEFAULT_MAX_PLY,
    },
    BookProfile {
        name: "sharp",
        description: "narrow: the top move dominates (tau 0.35, delta-u 2, delta-cp 60, MultiPV 5, max_ply 30)",
        tau: 0.35,
        cutoff_delta_u: 2.0,
        cutoff_delta_cp: 60,
        beta: 0.0,
        multipv: 5,
        max_ply: 30,
    },
    BookProfile {
        name: "wide",
        description: "broad: more candidates and deeper (tau 1.5, delta-u 8, delta-cp 220, MultiPV 8, max_ply 36)",
        tau: 1.5,
        cutoff_delta_u: 8.0,
        cutoff_delta_cp: 220,
        beta: 0.0,
        multipv: 8,
        max_ply: 36,
    },
    BookProfile {
        name: "tournament",
        description: "low-variance: near-best moves only (tau 0.5, delta-u 2.5, delta-cp 80, MultiPV 5, max_ply 24)",
        tau: 0.5,
        cutoff_delta_u: 2.5,
        cutoff_delta_cp: 80,
        beta: 0.0,
        multipv: 5,
        max_ply: 24,
    },
];

impl BookProfile {
    /// Look up a profile by name (case-insensitive).
    pub fn parse(name: &str) -> Result<BookProfile, String> {
        let key = name.trim().to_ascii_lowercase();
        PROFILES
            .iter()
            .copied()
            .find(|p| p.name == key)
            .ok_or_else(|| {
                let names: Vec<&str> = PROFILES.iter().map(|p| p.name).collect();
                format!(
                    "unknown book profile '{name}' (expected one of: {})",
                    names.join(", ")
                )
            })
    }

    /// Apply the profile to a build configuration.
    pub fn apply(&self, cfg: &mut BuildConfig) {
        cfg.weight.tau = self.tau;
        cfg.weight.cutoff_delta_u = self.cutoff_delta_u;
        cfg.weight.cutoff_delta_cp = self.cutoff_delta_cp;
        cfg.weight.beta = self.beta;
        cfg.multipv = self.multipv;
        cfg.max_ply = self.max_ply;
    }

    /// `(name, description)` pairs for help text.
    pub fn catalogue() -> Vec<(&'static str, &'static str)> {
        PROFILES.iter().map(|p| (p.name, p.description)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_is_the_unchanged_v0_2_production_default() {
        let mut cfg = BuildConfig::default();
        BookProfile::parse("balanced").unwrap().apply(&mut cfg);
        assert_eq!(cfg, BuildConfig::default());
        assert_eq!(cfg.weight, crate::weighting::WeightConfig::production());
    }

    #[test]
    fn parse_accepts_every_profile_name_case_insensitively() {
        for p in PROFILES {
            assert_eq!(BookProfile::parse(p.name).unwrap(), p);
            assert_eq!(BookProfile::parse(&p.name.to_ascii_uppercase()).unwrap(), p);
            assert_eq!(BookProfile::parse(&format!(" {} ", p.name)).unwrap(), p);
        }
        assert_eq!(BookProfile::catalogue().len(), PROFILES.len());
    }

    #[test]
    fn parse_rejects_unknown_names_with_the_list() {
        let err = BookProfile::parse("hyper").unwrap_err();
        assert!(err.contains("unknown book profile 'hyper'"));
        for p in PROFILES {
            assert!(err.contains(p.name));
        }
    }

    #[test]
    fn every_profile_applies_and_validates() {
        for p in PROFILES {
            let mut cfg = BuildConfig::default();
            p.apply(&mut cfg);
            assert_eq!(cfg.weight.tau, p.tau);
            assert_eq!(cfg.weight.cutoff_delta_u, p.cutoff_delta_u);
            assert_eq!(cfg.weight.cutoff_delta_cp, p.cutoff_delta_cp);
            assert_eq!(cfg.weight.beta, p.beta);
            assert_eq!(cfg.multipv, p.multipv);
            assert_eq!(cfg.max_ply, p.max_ply);
            assert!(cfg.validate().is_ok(), "{} invalid", p.name);
        }
    }

    #[test]
    fn sharp_is_narrower_and_wide_is_broader_than_balanced() {
        let b = BookProfile::parse("balanced").unwrap();
        let s = BookProfile::parse("sharp").unwrap();
        let w = BookProfile::parse("wide").unwrap();
        let t = BookProfile::parse("tournament").unwrap();
        assert!(s.tau < b.tau && s.cutoff_delta_u < b.cutoff_delta_u);
        assert!(s.cutoff_delta_cp < b.cutoff_delta_cp);
        assert!(w.tau > b.tau && w.cutoff_delta_u > b.cutoff_delta_u);
        assert!(w.cutoff_delta_cp > b.cutoff_delta_cp && w.multipv > b.multipv);
        assert!(w.max_ply > b.max_ply);
        assert!(t.tau < b.tau && t.cutoff_delta_u < b.cutoff_delta_u);
        assert!(t.max_ply <= b.max_ply);
    }
}
