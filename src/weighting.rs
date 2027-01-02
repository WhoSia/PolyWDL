//! Position weights: Stockfish WDL expected-score softmax and `u16` quantization.
//!
//! For each candidate move `i` (side-to-move centipawns `cp_i`):
//!
//! ```text
//! u_i = 100 * (W(cp_i) + D(cp_i) / 2)                 WDL expected-score points, 0..100
//! keep i if u_max - u_i <= 5.0 AND cp_max - cp_i <= 150 (the best move is always kept)
//! p_i ∝ exp((u_i - u_max) / tau) * (f_i + eps)^beta   only among kept moves
//! ```
//!
//! Probabilities are quantized so that every position sums to `quant_sum`
//! (default 65,000: headroom under the 16-bit 65,535 limit), every kept move
//! gets weight >= 1 (no dead `w = 0` entries), and the rounding remainder goes
//! to the best move.

use crate::wdl::WdlModel;

/// Softmax temperature in WDL expected-score points (`u`).
pub const DEFAULT_TAU: f64 = 1.0;
/// Drop a move when it is more than this many `u` points below the best move.
pub const DEFAULT_CUTOFF_DELTA_U: f64 = 5.0;
/// Drop a move when it is more than this many centipawns below the best move.
pub const DEFAULT_CUTOFF_DELTA_CP: i32 = 150;
/// Popularity-prior exponent (0.0 = pure WDL, no frequency bias).
pub const DEFAULT_BETA: f64 = 0.0;
/// MultiPV lines read per position in the production build.
pub const DEFAULT_MULTIPV: usize = 5;
/// Maximum tree depth in plies for the production build (BFS expansion, v0.2).
pub const DEFAULT_MAX_PLY: u32 = 30;

/// Ply limit rule. Every position may expand to `max_ply` plies; a position with
/// at most `endgame_pieces` pieces may expand to `endgame_max_ply` instead.
/// Endgames branch narrowly, so a deeper cap there costs few evaluations.
/// `endgame_pieces == 0` switches the rule off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlyRule {
    pub max_ply: u32,
    pub endgame_pieces: u32,
    pub endgame_max_ply: u32,
}

impl PlyRule {
    /// The rule with no endgame exception.
    pub fn flat(max_ply: u32) -> Self {
        Self {
            max_ply,
            endgame_pieces: 0,
            endgame_max_ply: 0,
        }
    }

    /// Ply cap for a position with `pieces` pieces on the board (0 = unknown).
    pub fn cap(&self, pieces: usize) -> u32 {
        if self.endgame_pieces > 0 && pieces > 0 && pieces as u32 <= self.endgame_pieces {
            self.endgame_max_ply.max(self.max_ply)
        } else {
            self.max_ply
        }
    }
}
/// Quantized weight sum per position (headroom below 65,535).
pub const QUANT_SUM: u32 = 65_000;
/// Largest per-position weight sum that fits the 16-bit convention.
pub const MAX_POSITION_WEIGHT_SUM: u32 = 65_535;
/// Centipawn value used for mate scores.
pub const MATE_CP: i32 = 10_000;
/// Positive offset in the popularity prior `(f_i + eps)^beta`.
pub const PRIOR_EPS: f64 = 1e-9;

/// Score space of the softmax utility. `Linear` (default) is `u = 100 (W + D/2)`
/// points; `Logit` is `ln(s / (1 - s))` with `s = W + D/2`, in nats. Both are
/// monotone in cp, so they rank the candidates identically; only the spacing differs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScoreSpace {
    #[default]
    Linear,
    Logit,
}

impl ScoreSpace {
    pub fn parse(s: &str) -> Result<ScoreSpace, String> {
        match s {
            "linear" => Ok(ScoreSpace::Linear),
            "logit" => Ok(ScoreSpace::Logit),
            _ => Err(format!(
                "unknown score space '{s}' (expected linear or logit)"
            )),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ScoreSpace::Linear => "linear",
            ScoreSpace::Logit => "logit",
        }
    }
}

/// Softmax utility of `cp` in the chosen score space.
pub fn utility(cp: i32, material: u32, model: WdlModel, space: ScoreSpace) -> f64 {
    match space {
        ScoreSpace::Linear => expected_score_u(cp, material, model),
        ScoreSpace::Logit => {
            let s = (model.wdl_cp(cp, material).score()).clamp(1e-9, 1.0 - 1e-9);
            (s / (1.0 - s)).ln()
        }
    }
}

/// Weighting configuration. `Default` is the v0.2 production build default.
#[derive(Clone, Debug, PartialEq)]
pub struct WeightConfig {
    pub model: WdlModel,
    /// Softmax score space; `Linear` keeps the production behaviour.
    pub score_space: ScoreSpace,
    pub tau: f64,
    pub cutoff_delta_u: f64,
    pub cutoff_delta_cp: i32,
    pub beta: f64,
    pub quant_sum: u32,
    /// Keep at most this many moves after the cutoff (`None` = no cap).
    pub top_k: Option<usize>,
}

impl Default for WeightConfig {
    fn default() -> Self {
        Self {
            model: WdlModel::Sf19,
            score_space: ScoreSpace::Linear,
            tau: DEFAULT_TAU,
            cutoff_delta_u: DEFAULT_CUTOFF_DELTA_U,
            cutoff_delta_cp: DEFAULT_CUTOFF_DELTA_CP,
            beta: DEFAULT_BETA,
            quant_sum: QUANT_SUM,
            top_k: None,
        }
    }
}

impl WeightConfig {
    /// The confirmed v0.2 production build defaults.
    pub fn production() -> Self {
        Self::default()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.tau <= 0.0 || self.tau.is_nan() {
            return Err(format!("tau must be > 0 (got {})", self.tau));
        }
        if self.cutoff_delta_u < 0.0 {
            return Err(format!(
                "cutoff_delta_u must be >= 0 (got {})",
                self.cutoff_delta_u
            ));
        }
        if self.cutoff_delta_cp < 0 {
            return Err(format!(
                "cutoff_delta_cp must be >= 0 (got {})",
                self.cutoff_delta_cp
            ));
        }
        if self.beta < 0.0 || self.beta.is_nan() {
            return Err(format!("beta must be >= 0 (got {})", self.beta));
        }
        if self.quant_sum == 0 || self.quant_sum > MAX_POSITION_WEIGHT_SUM {
            return Err(format!(
                "quant_sum must be in 1..={MAX_POSITION_WEIGHT_SUM} (got {})",
                self.quant_sum
            ));
        }
        if self.top_k == Some(0) {
            return Err("top_k must be >= 1 (got 0)".to_string());
        }
        Ok(())
    }
}

/// One candidate move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    /// Polyglot move code (see [`crate::polyglot`]).
    pub mv: u16,
    /// Evaluation in centipawns from the side-to-move point of view.
    pub cp: i32,
    /// Relative frequency prior in `[0, 1]`; only used when `beta > 0`.
    pub popularity: f64,
}

impl Candidate {
    pub fn new(mv: u16, cp: i32) -> Self {
        Self {
            mv,
            cp,
            popularity: 0.0,
        }
    }
}

/// A kept move with its weight and WDL utility.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeightedMove {
    pub mv: u16,
    pub cp: i32,
    pub u: f64,
    pub weight: u16,
}

/// Why the blunder cutoff removed a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropReason {
    DeltaU,
    DeltaCp,
    Both,
    Cap,
}

/// A move removed by the blunder cutoff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DroppedMove {
    pub mv: u16,
    pub cp: i32,
    pub u: f64,
    pub reason: DropReason,
}

/// Kept moves (weight descending, then move code ascending) and dropped moves.
#[derive(Clone, Debug, PartialEq)]
pub struct WeightOutcome {
    pub moves: Vec<WeightedMove>,
    pub dropped: Vec<DroppedMove>,
}

/// WDL expected score in points (`0..100`) for `cp` at the given material.
pub fn expected_score_u(cp: i32, material: u32, model: WdlModel) -> f64 {
    model.wdl_cp(cp, material).u()
}

/// Assign quantized Polyglot weights to the candidate moves of one position.
pub fn assign_weights(
    material: u32,
    candidates: &[Candidate],
    cfg: &WeightConfig,
) -> WeightOutcome {
    if candidates.is_empty() {
        return WeightOutcome {
            moves: Vec::new(),
            dropped: Vec::new(),
        };
    }
    let us: Vec<f64> = candidates
        .iter()
        .map(|c| utility(c.cp, material, cfg.model, cfg.score_space))
        .collect();

    // Best move: highest u; ties broken by lower move code (deterministic).
    let mut best = 0usize;
    for i in 1..candidates.len() {
        let tie = (us[i] - us[best]).abs() <= 1e-12;
        if us[i] > us[best] + 1e-12 || (tie && candidates[i].mv < candidates[best].mv) {
            best = i;
        }
    }
    let u_max = us[best];
    let cp_max = candidates
        .iter()
        .map(|c| c.cp)
        .max()
        .unwrap_or(candidates[best].cp);

    // Hard blunder cutoff: keep only if delta-u <= cutoff AND delta-cp <= cutoff.
    let mut kept: Vec<usize> = Vec::with_capacity(candidates.len());
    let mut dropped = Vec::new();
    for (i, c) in candidates.iter().enumerate() {
        let over_u = u_max - us[i] > cfg.cutoff_delta_u;
        let over_cp = cp_max - c.cp > cfg.cutoff_delta_cp;
        if i != best && (over_u || over_cp) {
            let reason = match (over_u, over_cp) {
                (true, true) => DropReason::Both,
                (true, false) => DropReason::DeltaU,
                (false, true) => DropReason::DeltaCp,
                (false, false) => unreachable!(),
            };
            dropped.push(DroppedMove {
                mv: c.mv,
                cp: c.cp,
                u: us[i],
                reason,
            });
        } else {
            kept.push(i);
        }
    }

    // Optional top-k cap: rank by u descending, ties on the lower move code.
    if let Some(k) = cfg.top_k {
        if kept.len() > k {
            kept.sort_by(|&a, &b| {
                us[b]
                    .total_cmp(&us[a])
                    .then(candidates[a].mv.cmp(&candidates[b].mv))
            });
            for &i in &kept[k..] {
                dropped.push(DroppedMove {
                    mv: candidates[i].mv,
                    cp: candidates[i].cp,
                    u: us[i],
                    reason: DropReason::Cap,
                });
            }
            kept.truncate(k);
        }
    }

    // Softmax over WDL expected score, optional popularity prior.
    let raw: Vec<f64> = kept
        .iter()
        .map(|&i| {
            let base = ((us[i] - u_max) / cfg.tau).exp();
            if cfg.beta > 0.0 {
                base * (candidates[i].popularity.max(0.0) + PRIOR_EPS).powf(cfg.beta)
            } else {
                base
            }
        })
        .collect();
    let total: f64 = raw.iter().sum();
    let n = kept.len();
    let target = cfg.quant_sum.max(n as u32);

    // Quantize: floor(p * target), floor at 1, remainder to the best move.
    let mut weights: Vec<u32> = raw
        .iter()
        .map(|r| ((r / total) * target as f64).floor().max(1.0) as u32)
        .collect();
    let mut sum: u32 = weights.iter().sum();
    let best_pos = kept.iter().position(|&i| i == best).unwrap_or(0);
    if sum < target {
        weights[best_pos] += target - sum;
    } else {
        // Defensive trim (only reachable for tiny quant_sum): never below 1.
        while sum > target {
            let j = largest_weight_index(&weights, &kept, candidates);
            if weights[j] <= 1 {
                break;
            }
            weights[j] -= 1;
            sum -= 1;
        }
    }

    let mut moves: Vec<WeightedMove> = kept
        .iter()
        .enumerate()
        .map(|(k, &i)| WeightedMove {
            mv: candidates[i].mv,
            cp: candidates[i].cp,
            u: us[i],
            weight: weights[k] as u16,
        })
        .collect();
    moves.sort_by(|a, b| b.weight.cmp(&a.weight).then(a.mv.cmp(&b.mv)));
    WeightOutcome { moves, dropped }
}

fn largest_weight_index(weights: &[u32], kept: &[usize], candidates: &[Candidate]) -> usize {
    let mut j = 0usize;
    for k in 1..weights.len() {
        let better = weights[k] > weights[j]
            || (weights[k] == weights[j] && candidates[kept[k]].mv < candidates[kept[j]].mv);
        if better {
            j = k;
        }
    }
    j
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(mv: u16, cp: i32) -> Candidate {
        Candidate::new(mv, cp)
    }

    fn weights(o: &WeightOutcome) -> Vec<(u16, u16)> {
        o.moves.iter().map(|m| (m.mv, m.weight)).collect()
    }

    #[test]
    fn defaults_are_the_confirmed_v0_2_production_values() {
        let cfg = WeightConfig::default();
        assert_eq!(cfg.model, WdlModel::Sf19);
        assert_eq!(cfg.tau, 1.0);
        assert_eq!(cfg.cutoff_delta_u, 5.0);
        assert_eq!(cfg.cutoff_delta_cp, 150);
        assert_eq!(cfg.beta, 0.0);
        assert_eq!(cfg.quant_sum, 65_000);
        assert_eq!(DEFAULT_MULTIPV, 5);
        assert_eq!(DEFAULT_MAX_PLY, 30);
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn startpos_cloud_eval_distribution() {
        // e4 19, d4 15, Nf3 14 cp at material 78 -> 42.4 / 30.0 / 27.6 %
        let out = assign_weights(
            78,
            &[c(1, 19), c(2, 15), c(3, 14)],
            &WeightConfig::default(),
        );
        assert!(out.dropped.is_empty());
        assert_eq!(weights(&out), vec![(1, 27567), (2, 19488), (3, 17945)]);
        assert!((out.moves[0].u - 51.4795768).abs() < 1e-6);
        let sum: u32 = out.moves.iter().map(|m| m.weight as u32).sum();
        assert_eq!(sum, 65_000);
    }

    #[test]
    fn black_reply_distribution_after_1_e4() {
        // 1.e4 black replies, side-to-move cp: e5 -22, c6 -27, c5 -32.
        let out = assign_weights(
            78,
            &[c(4, -22), c(5, -27), c(6, -32)],
            &WeightConfig::default(),
        );
        assert!(out.dropped.is_empty());
        assert_eq!(weights(&out), vec![(4, 33756), (5, 20119), (6, 11125)]);
    }

    #[test]
    fn blunder_cutoff_drops_large_gaps_and_keeps_best() {
        let out = assign_weights(70, &[c(10, 30), c(11, -200)], &WeightConfig::default());
        assert_eq!(out.moves.len(), 1);
        assert_eq!(out.moves[0].mv, 10);
        assert_eq!(out.moves[0].weight, 65_000);
        assert_eq!(out.dropped.len(), 1);
        assert_eq!(out.dropped[0].reason, DropReason::Both);
    }

    #[test]
    fn cutoff_boundaries_use_and_semantics() {
        let cfg = WeightConfig::default();
        // delta-u 4.88 <= 5, delta-cp 45 <= 150 -> kept.
        let out = assign_weights(78, &[c(1, 0), c(2, -45)], &cfg);
        assert_eq!(out.moves.len(), 2);
        // delta-u just above 5 -> dropped by DeltaU.
        let out = assign_weights(78, &[c(1, 0), c(2, -46)], &cfg);
        assert_eq!(out.moves.len(), 1);
        assert_eq!(out.dropped[0].reason, DropReason::DeltaU);
        // delta-cp 151 > 150 while delta-u < 5 -> dropped by DeltaCp.
        let out = assign_weights(78, &[c(1, 500), c(2, 349)], &cfg);
        assert_eq!(out.moves.len(), 1);
        assert_eq!(out.dropped[0].reason, DropReason::DeltaCp);
        // delta-cp 150 but delta-u 6.0 > 5 -> still dropped (DeltaU).
        let out = assign_weights(78, &[c(1, 300), c(2, 150)], &cfg);
        assert_eq!(out.dropped[0].reason, DropReason::DeltaU);
        // delta-cp 150 with saturated scores (delta-u < 5) -> kept.
        let out = assign_weights(78, &[c(1, 500), c(2, 350)], &cfg);
        assert_eq!(out.moves.len(), 2);
    }

    #[test]
    fn best_move_is_never_dropped_wherever_it_is() {
        let out = assign_weights(
            78,
            &[c(1, -300), c(2, 40), c(3, -100)],
            &WeightConfig::default(),
        );
        assert_eq!(out.moves.len(), 1);
        assert_eq!(out.moves[0].mv, 2);
        assert_eq!(out.dropped.len(), 2);
    }

    #[test]
    fn quantization_sums_to_65000_without_zero_weights() {
        let cfg = WeightConfig::default();
        for cps in [
            vec![0, -1, -2, -3],
            vec![19, 15, 14, 12, 10],
            vec![100, 99, 98],
            vec![-5, -6, -7, -8],
        ] {
            let cands: Vec<Candidate> = cps
                .iter()
                .enumerate()
                .map(|(i, &cp)| c(i as u16 + 1, cp))
                .collect();
            let out = assign_weights(78, &cands, &cfg);
            let sum: u32 = out.moves.iter().map(|m| m.weight as u32).sum();
            assert_eq!(sum, 65_000, "cps {cps:?}");
            assert!(out.moves.iter().all(|m| m.weight >= 1));
            for w in out.moves.windows(2) {
                assert!(
                    w[0].weight > w[1].weight || (w[0].weight == w[1].weight && w[0].mv < w[1].mv)
                );
            }
            // deterministic: same input -> same output
            assert_eq!(out, assign_weights(78, &cands, &cfg));
        }
    }

    #[test]
    fn tie_break_is_deterministic_lower_move_code_first() {
        let out = assign_weights(78, &[c(9, 0), c(4, 0), c(7, 0)], &WeightConfig::default());
        // Equal u: the best move (lower move code, 4) gets the remainder.
        assert_eq!(weights(&out), vec![(4, 21668), (7, 21666), (9, 21666)]);
    }

    #[test]
    fn popularity_prior_only_applies_when_beta_is_positive() {
        let cands = [
            Candidate {
                mv: 1,
                cp: 0,
                popularity: 1.0,
            },
            Candidate {
                mv: 2,
                cp: 0,
                popularity: 0.0,
            },
        ];
        // beta = 0 (default): popularity ignored -> equal split.
        let out = assign_weights(78, &cands, &WeightConfig::default());
        assert_eq!(out.moves[0].weight, 32_500);
        assert_eq!(out.moves[1].weight, 32_500);
        // beta = 1: ratio 1.0 : eps -> tiny prior clamps to weight 1.
        let cfg = WeightConfig {
            beta: 1.0,
            ..WeightConfig::default()
        };
        let out = assign_weights(78, &cands, &cfg);
        assert_eq!(weights(&out), vec![(1, 64999), (2, 1)]);
        // beta = 1 with 3:1 popularity -> 48750 : 16250.
        let cands = [
            Candidate {
                mv: 1,
                cp: 0,
                popularity: 0.75,
            },
            Candidate {
                mv: 2,
                cp: 0,
                popularity: 0.25,
            },
        ];
        let out = assign_weights(78, &cands, &cfg);
        assert_eq!(weights(&out), vec![(1, 48750), (2, 16250)]);
    }

    #[test]
    fn tau_controls_sharpness() {
        let cands = [c(1, 19), c(2, 15), c(3, 14)];
        let sharp = assign_weights(
            78,
            &cands,
            &WeightConfig {
                tau: 0.5,
                ..WeightConfig::default()
            },
        );
        let flat = assign_weights(
            78,
            &cands,
            &WeightConfig {
                tau: 2.0,
                ..WeightConfig::default()
            },
        );
        assert_eq!(weights(&sharp), vec![(1, 33793), (2, 16888), (3, 14319)]);
        assert_eq!(weights(&flat), vec![(1, 24552), (2, 20641), (3, 19807)]);
    }

    #[test]
    fn top_k_caps_the_kept_moves_after_the_cutoff() {
        let cfg = WeightConfig {
            top_k: Some(2),
            ..WeightConfig::default()
        };
        let out = assign_weights(78, &[c(1, 19), c(2, 15), c(3, 14), c(4, 12)], &cfg);
        assert_eq!(out.moves.len(), 2);
        assert_eq!(out.moves[0].mv, 1);
        assert_eq!(out.moves[1].mv, 2);
        let capped = out
            .dropped
            .iter()
            .filter(|d| d.reason == DropReason::Cap)
            .count();
        assert_eq!(capped, 2);
        let sum: u32 = out.moves.iter().map(|m| m.weight as u32).sum();
        assert_eq!(sum, 65_000);
        // A cap wider than the kept set changes nothing.
        let loose = assign_weights(
            78,
            &[c(1, 19), c(2, 15)],
            &WeightConfig {
                top_k: Some(5),
                ..WeightConfig::default()
            },
        );
        assert_eq!(
            loose,
            assign_weights(78, &[c(1, 19), c(2, 15)], &WeightConfig::default())
        );
        // The best move is always kept, even with top_k = 1.
        let one = assign_weights(
            78,
            &[c(9, 0), c(4, 10), c(7, 5)],
            &WeightConfig {
                top_k: Some(1),
                ..WeightConfig::default()
            },
        );
        assert_eq!(one.moves.len(), 1);
        assert_eq!((one.moves[0].mv, one.moves[0].weight), (4, 65_000));
    }

    #[test]
    fn invalid_configs_are_rejected() {
        assert!(WeightConfig {
            top_k: Some(0),
            ..WeightConfig::default()
        }
        .validate()
        .is_err());
        assert!(WeightConfig {
            tau: 0.0,
            ..WeightConfig::default()
        }
        .validate()
        .is_err());
        assert!(WeightConfig {
            cutoff_delta_u: -1.0,
            ..WeightConfig::default()
        }
        .validate()
        .is_err());
        assert!(WeightConfig {
            cutoff_delta_cp: -1,
            ..WeightConfig::default()
        }
        .validate()
        .is_err());
        assert!(WeightConfig {
            beta: -0.1,
            ..WeightConfig::default()
        }
        .validate()
        .is_err());
        assert!(WeightConfig {
            quant_sum: 0,
            ..WeightConfig::default()
        }
        .validate()
        .is_err());
        assert!(WeightConfig {
            quant_sum: 65_536,
            ..WeightConfig::default()
        }
        .validate()
        .is_err());
    }
}

#[cfg(test)]
mod ply_rule_tests {
    use super::PlyRule;

    #[test]
    fn flat_rule_caps_every_position_at_max_ply() {
        let r = PlyRule::flat(30);
        assert_eq!(r.cap(0), 30);
        assert_eq!(r.cap(5), 30);
        assert_eq!(r.cap(32), 30);
    }

    #[test]
    fn endgame_cap_applies_only_at_or_below_the_piece_threshold() {
        let r = PlyRule {
            max_ply: 50,
            endgame_pieces: 12,
            endgame_max_ply: 120,
        };
        assert_eq!(r.cap(12), 120);
        assert_eq!(r.cap(3), 120);
        assert_eq!(r.cap(13), 50);
        // unknown piece count (0) never gets the endgame exception
        assert_eq!(r.cap(0), 50);
    }

    #[test]
    fn endgame_cap_never_lowers_the_base_cap() {
        let r = PlyRule {
            max_ply: 50,
            endgame_pieces: 12,
            endgame_max_ply: 20,
        };
        assert_eq!(r.cap(4), 50);
    }

    use super::{assign_weights, utility, Candidate, ScoreSpace, WeightConfig};
    use crate::wdl::WdlModel;

    #[test]
    fn score_space_defaults_to_linear_and_parses_both_names() {
        assert_eq!(WeightConfig::default().score_space, ScoreSpace::Linear);
        assert_eq!(ScoreSpace::parse("logit").unwrap(), ScoreSpace::Logit);
        assert_eq!(ScoreSpace::parse("linear").unwrap().name(), "linear");
        assert!(ScoreSpace::parse("probit").is_err());
    }

    #[test]
    fn logit_and_linear_rank_candidates_identically() {
        let cps = [-120, -40, 0, 15, 60, 300];
        let m = 78;
        let lin: Vec<f64> = cps
            .iter()
            .map(|&c| utility(c, m, WdlModel::Sf19, ScoreSpace::Linear))
            .collect();
        let logit: Vec<f64> = cps
            .iter()
            .map(|&c| utility(c, m, WdlModel::Sf19, ScoreSpace::Logit))
            .collect();
        for i in 1..cps.len() {
            assert!(
                lin[i] > lin[i - 1] && logit[i] > logit[i - 1],
                "monotone at {i}"
            );
        }
    }

    #[test]
    fn logit_spacing_differs_from_linear_near_a_draw() {
        // Near cp 0 the linear gap is about 2 points per 25 cp; logit gives a different scale.
        let lin = utility(25, 78, WdlModel::Sf19, ScoreSpace::Linear)
            - utility(0, 78, WdlModel::Sf19, ScoreSpace::Linear);
        let logit = utility(25, 78, WdlModel::Sf19, ScoreSpace::Logit)
            - utility(0, 78, WdlModel::Sf19, ScoreSpace::Logit);
        assert!((lin - logit).abs() > 0.5, "lin {lin} logit {logit}");
    }

    #[test]
    fn linear_weights_are_unchanged_by_the_new_field() {
        let cands = [Candidate::new(1, 30), Candidate::new(2, 25)];
        let base = assign_weights(78, &cands, &WeightConfig::default());
        let cfg = WeightConfig {
            score_space: ScoreSpace::Linear,
            ..WeightConfig::default()
        };
        assert_eq!(assign_weights(78, &cands, &cfg), base);
    }
}
