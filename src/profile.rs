//! `book_profile` presets: named build parameter sets for `build-book`.
//!
//! Each preset fixes the weighting temperature, the blunder cutoffs, the
//! popularity prior, the optional top-k cap, MultiPV and the BFS depth.
//! `balanced` is the v0.2 production default unchanged; `sharp`, `wide` and
//! `tournament` trade diversity against concentration; `tier-s`, `tier-m`
//! and `tier-l` are the legacy v0.9 Tier rules (see `doe::tier`, kept for
//! reproduction only - their fixed top-k cap cuts main lines); `adaptive` is
//! the recommended full-sigmoid profile: no top-k cap and no blunder cut, so
//! every evaluated line is kept and only its WDL sigmoid weight (quantized to
//! `u16`, minimum 1) compresses it.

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
    pub top_k: Option<usize>,
    pub multipv: usize,
    pub max_ply: u32,
}

/// Every profile `--profile` accepts, in display order.
pub const PROFILES: [BookProfile; 8] = [
    BookProfile {
        name: "balanced",
        description: "v0.2 production default: tau 1.0, delta-u 5, delta-cp 150, MultiPV 5, max_ply 30",
        tau: 1.0,
        cutoff_delta_u: 5.0,
        cutoff_delta_cp: 150,
        beta: 0.0,
        top_k: None,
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
        top_k: None,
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
        top_k: None,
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
        top_k: None,
        multipv: 5,
        max_ply: 24,
    },
    BookProfile {
        name: "tier-s",
        description: "Tier S compact: delta-u 1.5, delta-cp 150, top-2 cap, tau 1.0, MultiPV 5, max_ply 30 (eval depth 14)",
        tau: 1.0,
        cutoff_delta_u: 1.5,
        cutoff_delta_cp: 150,
        beta: 0.0,
        top_k: Some(2),
        multipv: 5,
        max_ply: 30,
    },
    BookProfile {
        name: "tier-m",
        description: "Tier M flagship: delta-u 5, delta-cp 150, top-3 cap, tau 1.0, MultiPV 5, max_ply 30 (eval depth 16)",
        tau: 1.0,
        cutoff_delta_u: 5.0,
        cutoff_delta_cp: 150,
        beta: 0.0,
        top_k: Some(3),
        multipv: 5,
        max_ply: 30,
    },
    BookProfile {
        name: "tier-l",
        description: "Tier L community: same rule as tier-m (delta-u 5, top-3), eval depth 16 -> 18, distributed grid",
        tau: 1.0,
        cutoff_delta_u: 5.0,
        cutoff_delta_cp: 150,
        beta: 0.0,
        top_k: Some(3),
        multipv: 5,
        max_ply: 30,
    },
    BookProfile {
        name: "adaptive",
        description: "Adaptive full-sigmoid (recommended): no top-k cap, every PV line of each record kept (delta-u 100, delta-cp 10000, multipv 0 = all lines), max_ply 50, tau 5.0 (SF19 measurement, docs/WDL_TAU_ADAPTIVE.md)",
        tau: 5.0,
        cutoff_delta_u: 100.0,
        cutoff_delta_cp: 10_000,
        beta: 0.0,
        top_k: None,
        multipv: 0,
        max_ply: 50,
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
        cfg.weight.top_k = self.top_k;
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
            assert_eq!(cfg.weight.top_k, p.top_k);
            assert_eq!(cfg.multipv, p.multipv);
            assert_eq!(cfg.max_ply, p.max_ply);
            assert!(cfg.validate().is_ok(), "{} invalid", p.name);
        }
    }

    #[test]
    fn tier_profiles_carry_the_top_k_cap_and_the_other_profiles_do_not() {
        let s = BookProfile::parse("tier-s").unwrap();
        assert_eq!(
            (s.cutoff_delta_u, s.cutoff_delta_cp, s.top_k),
            (1.5, 150, Some(2))
        );
        let m = BookProfile::parse("tier-m").unwrap();
        assert_eq!(
            (m.cutoff_delta_u, m.cutoff_delta_cp, m.top_k),
            (5.0, 150, Some(3))
        );
        let l = BookProfile::parse("tier-l").unwrap();
        assert_eq!((l.cutoff_delta_u, l.top_k), (5.0, Some(3)));
        for name in ["balanced", "sharp", "wide", "tournament"] {
            assert_eq!(BookProfile::parse(name).unwrap().top_k, None);
        }
        let mut cfg = BuildConfig::default();
        s.apply(&mut cfg);
        assert_eq!(cfg.weight.top_k, Some(2));
        assert_eq!(cfg.weight.cutoff_delta_u, 1.5);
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

    #[test]
    fn adaptive_is_the_full_sigmoid_profile_without_a_top_k_cap() {
        let a = BookProfile::parse("adaptive").unwrap();
        assert_eq!(a.top_k, None);
        assert_eq!(a.beta, 0.0);
        // multipv 0 = every PV line of a record (no silent truncation).
        assert_eq!((a.multipv, a.max_ply), (0, 50));
        // delta-u 100 = the whole 0..100 WDL range, so no evaluated line is cut.
        assert!(a.cutoff_delta_u >= 100.0);
        assert!(a.cutoff_delta_cp >= 10_000);
        // tau 5 is the measured SF19 adaptive temperature; the production default stays 1.0.
        assert_eq!(
            a.tau,
            crate::wdl::engine_scale("sf19").unwrap().adaptive_tau
        );
        assert_eq!(BuildConfig::default().weight.tau, 1.0);
        let mut cfg = BuildConfig::default();
        a.apply(&mut cfg);
        assert!(cfg.validate().is_ok());
        assert_eq!(cfg.weight.top_k, None);
        // The legacy narrow tiers stay available but are not the default.
        assert_eq!(BookProfile::parse("tier-s").unwrap().top_k, Some(2));
        assert_eq!(BuildConfig::default().weight.top_k, None);
    }
}
