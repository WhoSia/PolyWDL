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
