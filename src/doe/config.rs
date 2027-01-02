//! Configuration and priority formula of the v0.9 drop-out expansion planner.
//!
//! `I(v) = R_dag(v) * B(v) / C(v) * gamma^ply(v)` — the reach probability in
//! the transposition DAG times the expected number of new entries `B` per
//! evaluation, divided by the expected Stockfish evaluation cost `C`, with an
//! optional per-ply discount `gamma` (1.0 = off).
//!
//! The opt-in `freq-novelty` mode ([`Mode::FreqNovelty`]) multiplies that
//! priority by a real-game frequency factor and a novelty bonus (see
//! [`DoeConfig::score`]); the default `doe` mode keeps the formula above.

use crate::weighting::WeightConfig;

/// Median SF19 MultiPV5 nodes per position at depth 14 (13-position bench).
pub const BENCH_NODES_D14: f64 = 302_321.0;
/// Median SF19 MultiPV5 nodes per position at depth 16.
pub const BENCH_NODES_D16: f64 = 560_586.0;
/// Median SF19 MultiPV5 nodes per position at depth 18.
pub const BENCH_NODES_D18: f64 = 1_163_353.0;
/// Expected new entries per evaluation (mean kept moves, default rule).
pub const DEFAULT_B_HAT: f64 = 4.23;
/// Depth discount per ply (1.0 = no discount).
pub const DEFAULT_GAMMA: f64 = 1.0;

/// Expansion order: the DOE priority queue or the layer-by-layer BFS baseline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Doe,
    Bfs,
}

impl Order {
    pub fn parse(text: &str) -> Result<Order, String> {
        match text.trim().to_ascii_lowercase().as_str() {
            "doe" => Ok(Order::Doe),
            "bfs" => Ok(Order::Bfs),
            other => Err(format!("unknown order '{other}' (expected doe or bfs)")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Order::Doe => "doe",
            Order::Bfs => "bfs",
        }
    }
}

/// Frontier scoring mode: the v0.9 DOE priority, or the opt-in frequency +
/// novelty blend (`--mode freq-novelty`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Doe,
    FreqNovelty,
}

impl Mode {
    pub fn parse(text: &str) -> Result<Mode, String> {
        match text.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "doe" => Ok(Mode::Doe),
            "freq-novelty" => Ok(Mode::FreqNovelty),
            other => Err(format!(
                "unknown mode '{other}' (expected doe or freq-novelty)"
            )),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Doe => "doe",
            Mode::FreqNovelty => "freq-novelty",
        }
    }
}

/// Signals of one frontier node for the freq-novelty score, all in `[0, 1]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeSignal {
    /// A frequency table is loaded (the global switch of the frequency terms).
    pub freq_loaded: bool,
    /// The node has a frequency record (`total(v) > 0`).
    pub has_freq: bool,
    /// `ln(1+total(v)) / ln(1+max_total)` from the frequency table.
    pub pop: f64,
    /// The eval record keeps >= 2 moves after weighting (not single-move).
    pub branch: bool,
    /// Max over incoming edges of `|q(m|p) - h(m|p)|` (book vs human share).
    pub mismatch: f64,
    /// Pieces on the board of the node's FEN (kings included); 0 = unknown.
    pub pieces: u32,
}

/// Settings of one `plan-doe` run. `Default` is the v0.2 production weighting
/// (tau 1.0, Δu ≤ 5, Δcp ≤ 150, MultiPV 5, max_ply 30) at depth 14.
#[derive(Clone, Debug, PartialEq)]
pub struct DoeConfig {
    pub weight: WeightConfig,
    pub multipv: usize,
    pub max_ply: u32,
    /// Stop after this many positions were evaluated (`None` = no limit).
    pub max_evals: Option<usize>,
    /// Pending evaluation tasks to list after the run (0 = none).
    pub max_tasks: usize,
    /// Evaluation depth used to look up `C` in the SF19 bench table.
    pub depth: u32,
    pub b_hat: f64,
    pub gamma: f64,
    /// Explicit `C` override (relative or absolute cost; `None` = bench).
    pub c_override: Option<f64>,
    pub order: Order,
    /// `doe` (default) or the opt-in `freq-novelty` blend.
    pub mode: Mode,
    /// Frequency blend in `[0, 1]`: `F = (1 - alpha) + alpha * popularity`.
    pub freq_alpha: f64,
    /// Novelty bonus weight: `N = 1 + lambda * (branch + mismatch + unexplored) / 3`.
    pub novelty_lambda: f64,
    /// Endgame boost: positions with at most this many pieces get `endgame_boost`
    /// times the priority (0 = off, the default).
    pub endgame_pieces: u32,
    pub endgame_boost: f64,
    /// Ply cap for positions with at most `endgame_pieces` pieces (0 = same as `max_ply`).
    pub endgame_max_ply: u32,
}

impl Default for DoeConfig {
    fn default() -> Self {
        Self {
            weight: WeightConfig::default(),
            multipv: crate::weighting::DEFAULT_MULTIPV,
            max_ply: crate::weighting::DEFAULT_MAX_PLY,
            max_evals: None,
            max_tasks: 0,
            depth: 14,
            b_hat: DEFAULT_B_HAT,
            gamma: DEFAULT_GAMMA,
            c_override: None,
            order: Order::Doe,
            mode: Mode::Doe,
            freq_alpha: 0.5,
            novelty_lambda: 1.0,
            endgame_pieces: 0,
            endgame_boost: 1.0,
            endgame_max_ply: 0,
        }
    }
}

impl DoeConfig {
    /// Expected evaluation cost `C`: the SF19 bench median for `depth`, or the
    /// explicit override.
    pub fn cost(&self) -> f64 {
        if let Some(c) = self.c_override {
            return c;
        }
        match self.depth {
            14 => BENCH_NODES_D14,
            16 => BENCH_NODES_D16,
            18 => BENCH_NODES_D18,
            _ => 1.0,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        self.weight.validate()?;
        if self.multipv == 0 {
            return Err("multipv must be >= 1".to_string());
        }
        if self.gamma <= 0.0 || self.gamma > 1.0 || self.gamma.is_nan() {
            return Err(format!("gamma must be in (0, 1] (got {})", self.gamma));
        }
        if self.b_hat <= 0.0 || self.b_hat.is_nan() {
            return Err(format!("b must be > 0 (got {})", self.b_hat));
        }
        if self.c_override.is_some_and(|c| c <= 0.0 || c.is_nan()) {
            return Err("c must be > 0".to_string());
        }
        if self.mode == Mode::FreqNovelty && self.order == Order::Bfs {
            return Err("mode freq-novelty needs order doe (bfs is the -ply baseline)".to_string());
        }
        if !(0.0..=1.0).contains(&self.freq_alpha) {
            return Err(format!("alpha must be in [0, 1] (got {})", self.freq_alpha));
        }
        if self.endgame_max_ply > 400 {
            return Err(format!(
                "endgame-max-ply must be 0..=400 (got {})",
                self.endgame_max_ply
            ));
        }
        if self.endgame_pieces > 32 {
            return Err(format!(
                "endgame-pieces must be 0..=32 (got {})",
                self.endgame_pieces
            ));
        }
        if self.endgame_boost <= 0.0 || !self.endgame_boost.is_finite() {
            return Err(format!(
                "endgame-boost must be > 0 and finite (got {})",
                self.endgame_boost
            ));
        }
        if self.novelty_lambda < 0.0 || !self.novelty_lambda.is_finite() {
            return Err(format!(
                "lambda must be >= 0 and finite (got {})",
                self.novelty_lambda
            ));
        }
        Ok(())
    }

    /// `I(v) = R_dag(v) * B * gamma^ply / C`; the BFS baseline orders by `-ply`.
    pub fn priority(&self, r_dag: f64, ply: u32) -> f64 {
        match self.order {
            Order::Bfs => -(ply as f64),
            Order::Doe => r_dag * self.b_hat * self.gamma.powi(ply as i32) / self.cost(),
        }
    }

    /// Frequency factor `(1 - alpha) + alpha * popularity`; 1 when no table is
    /// loaded or outside `freq-novelty` mode. An unseen node has popularity 0.
    pub fn freq_factor(&self, s: &NodeSignal) -> f64 {
        if self.mode != Mode::FreqNovelty || !s.freq_loaded {
            return 1.0;
        }
        (1.0 - self.freq_alpha) + self.freq_alpha * s.pop
    }

    /// Novelty bonus `1 + lambda * (branch + mismatch + unexplored) / 3`.
    pub fn novelty_factor(&self, s: &NodeSignal) -> f64 {
        if self.mode != Mode::FreqNovelty {
            return 1.0;
        }
        let unexplored = s.freq_loaded && !s.has_freq;
        let parts = f64::from(u8::from(s.branch) + u8::from(unexplored)) + s.mismatch;
        1.0 + self.novelty_lambda * (parts / 3.0)
    }

    /// Priority of one frontier node: [`DoeConfig::priority`] times the
    /// freq-novelty factors. Both factors are 1.0 in the default `doe` mode,
    /// so its score is the v0.9 priority unchanged.
    pub fn score(&self, r_dag: f64, ply: u32, s: &NodeSignal) -> f64 {
        self.priority(r_dag, ply)
            * self.freq_factor(s)
            * self.novelty_factor(s)
            * self.endgame_factor(s)
    }

    /// The ply limit rule for this configuration.
    pub fn ply_rule(&self) -> crate::weighting::PlyRule {
        crate::weighting::PlyRule {
            max_ply: self.max_ply,
            endgame_pieces: self.endgame_pieces,
            endgame_max_ply: self.endgame_max_ply,
        }
    }

    /// `endgame_boost` for positions with `1..=endgame_pieces` pieces, else 1.
    pub fn endgame_factor(&self, s: &NodeSignal) -> f64 {
        if self.endgame_pieces > 0 && s.pieces > 0 && s.pieces <= self.endgame_pieces {
            self.endgame_boost
        } else {
            1.0
        }
    }
}

/// Pieces on the board in a FEN's placement field (kings included).
pub fn piece_count(fen: &str) -> u32 {
    let placement = fen.split_whitespace().next().unwrap_or("");
    placement
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_the_v0_2_weighting_at_depth_14() {
        let cfg = DoeConfig::default();
        assert_eq!(cfg.weight, WeightConfig::default());
        assert_eq!(cfg.multipv, 5);
        assert_eq!(cfg.max_ply, 30);
        assert_eq!(cfg.max_evals, None);
        assert_eq!(cfg.max_tasks, 0);
        assert_eq!(cfg.depth, 14);
        assert_eq!(cfg.b_hat, 4.23);
        assert_eq!(cfg.gamma, 1.0);
        assert_eq!(cfg.order, Order::Doe);
        assert_eq!(cfg.cost(), 302_321.0);
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn priority_is_r_times_b_over_c_with_optional_depth_discount() {
        let cfg = DoeConfig::default();
        let i0 = cfg.priority(1.0, 0);
        assert!((i0 - 4.23 / 302_321.0).abs() < 1e-15);
        assert!((cfg.priority(0.5, 2) - 0.5 * i0).abs() < 1e-15);
        let mut discounted = DoeConfig {
            gamma: 0.5,
            ..DoeConfig::default()
        };
        assert!((discounted.priority(1.0, 3) - i0 / 8.0).abs() < 1e-15);
        discounted.gamma = 1.0;
        discounted.c_override = Some(2.0);
        assert!((discounted.priority(1.0, 0) - 4.23 / 2.0).abs() < 1e-15);
        assert_eq!(
            DoeConfig {
                depth: 16,
                ..DoeConfig::default()
            }
            .cost(),
            560_586.0
        );
        assert_eq!(
            DoeConfig {
                depth: 18,
                ..DoeConfig::default()
            }
            .cost(),
            1_163_353.0
        );
    }

    #[test]
    fn bfs_order_ignores_the_priority_and_ranks_shallow_first() {
        let cfg = DoeConfig {
            order: Order::Bfs,
            ..DoeConfig::default()
        };
        assert_eq!(cfg.priority(0.9, 1), -1.0);
        assert_eq!(cfg.priority(0.1, 7), -7.0);
        assert!(cfg.priority(0.1, 2) < cfg.priority(0.1, 1));
        assert_eq!(Order::parse(" BFS ").unwrap(), Order::Bfs);
        assert_eq!(Order::Doe.name(), "doe");
        assert!(Order::parse("greedy").is_err());
    }

    #[test]
    fn invalid_values_are_rejected() {
        assert!(DoeConfig {
            gamma: 0.0,
            ..DoeConfig::default()
        }
        .validate()
        .is_err());
        assert!(DoeConfig {
            gamma: 1.5,
            ..DoeConfig::default()
        }
        .validate()
        .is_err());
        assert!(DoeConfig {
            b_hat: 0.0,
            ..DoeConfig::default()
        }
        .validate()
        .is_err());
        assert!(DoeConfig {
            c_override: Some(0.0),
            ..DoeConfig::default()
        }
        .validate()
        .is_err());
        assert!(DoeConfig {
            multipv: 0,
            ..DoeConfig::default()
        }
        .validate()
        .is_err());
    }

    fn novel(alpha: f64, lambda: f64) -> DoeConfig {
        DoeConfig {
            mode: Mode::FreqNovelty,
            freq_alpha: alpha,
            novelty_lambda: lambda,
            ..DoeConfig::default()
        }
    }

    #[test]
    fn mode_parses_and_defaults_to_doe() {
        assert_eq!(DoeConfig::default().mode, Mode::Doe);
        assert_eq!(Mode::parse(" Freq_Novelty ").unwrap(), Mode::FreqNovelty);
        assert_eq!(Mode::FreqNovelty.name(), "freq-novelty");
        assert!(Mode::parse("novelty").is_err());
        let bfs = DoeConfig {
            mode: Mode::FreqNovelty,
            order: Order::Bfs,
            ..DoeConfig::default()
        };
        assert!(bfs.validate().is_err());
        assert!(novel(1.5, 1.0).validate().is_err());
        assert!(novel(-0.1, 1.0).validate().is_err());
        assert!(novel(0.5, -1.0).validate().is_err());
        assert!(novel(0.5, f64::NAN).validate().is_err());
        assert!(novel(0.0, 0.0).validate().is_ok());
    }

    #[test]
    fn piece_count_counts_the_placement_field_including_kings() {
        let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        assert_eq!(piece_count(start), 32);
        // K+R vs K+R+P style endgame: 2 kings + 2 rooks + 1 pawn = 5 pieces.
        assert_eq!(piece_count("4k3/8/8/8/8/8/4P3/R3K2r w - - 0 1"), 5);
        assert_eq!(piece_count(""), 0);
    }

    #[test]
    fn endgame_boost_applies_only_to_known_positions_at_or_below_the_threshold() {
        let cfg = DoeConfig {
            endgame_pieces: 7,
            endgame_boost: 3.0,
            ..DoeConfig::default()
        };
        let at = |pieces| NodeSignal {
            pieces,
            ..NodeSignal::default()
        };
        assert_eq!(cfg.endgame_factor(&at(7)), 3.0);
        assert_eq!(cfg.endgame_factor(&at(2)), 3.0);
        assert_eq!(cfg.endgame_factor(&at(8)), 1.0);
        assert_eq!(
            cfg.endgame_factor(&at(0)),
            1.0,
            "unknown FEN is not boosted"
        );
        // Off (the default): the score is exactly the v0.9 priority.
        let off = DoeConfig::default();
        assert_eq!(off.endgame_factor(&at(2)), 1.0);
        assert_eq!(cfg.score(0.4, 3, &at(5)), 3.0 * cfg.priority(0.4, 3));
        assert_eq!(off.score(0.4, 3, &at(5)), off.priority(0.4, 3));
    }

    #[test]
    fn endgame_options_are_validated() {
        let bad_boost = DoeConfig {
            endgame_boost: 0.0,
            ..DoeConfig::default()
        };
        assert!(bad_boost.validate().is_err());
        let too_many = DoeConfig {
            endgame_pieces: 33,
            ..DoeConfig::default()
        };
        assert!(too_many.validate().is_err());
        assert!(DoeConfig::default().validate().is_ok());
    }

    #[test]
    fn doe_mode_score_is_the_plain_priority() {
        let cfg = DoeConfig::default();
        let s = NodeSignal {
            freq_loaded: true,
            has_freq: true,
            pop: 1.0,
            branch: true,
            mismatch: 0.9,
            pieces: 0,
        };
        assert_eq!(cfg.freq_factor(&s), 1.0);
        assert_eq!(cfg.novelty_factor(&s), 1.0);
        assert_eq!(cfg.score(0.4, 3, &s), cfg.priority(0.4, 3));
    }

    #[test]
    fn freq_novelty_score_multiplies_frequency_and_novelty() {
        let cfg = novel(0.5, 1.0);
        let base = cfg.priority(0.8, 4);
        // No table loaded: only the branch signal counts.
        let branch_only = NodeSignal {
            branch: true,
            ..NodeSignal::default()
        };
        assert!((cfg.freq_factor(&branch_only) - 1.0).abs() < 1e-15);
        assert!((cfg.novelty_factor(&branch_only) - (1.0 + 1.0 / 3.0)).abs() < 1e-15);
        // Table loaded: frequent branch node vs unseen leaf.
        let hot = NodeSignal {
            freq_loaded: true,
            has_freq: true,
            pop: 1.0,
            branch: true,
            mismatch: 0.6,
            pieces: 0,
        };
        let cold = NodeSignal {
            freq_loaded: true,
            ..NodeSignal::default()
        };
        assert!((cfg.freq_factor(&hot) - 1.0).abs() < 1e-15);
        assert!((cfg.novelty_factor(&hot) - (1.0 + 1.6 / 3.0)).abs() < 1e-15);
        assert!((cfg.freq_factor(&cold) - 0.5).abs() < 1e-15);
        assert!((cfg.novelty_factor(&cold) - (1.0 + 1.0 / 3.0)).abs() < 1e-15);
        let expect_hot = base * 1.0 * (1.0 + 1.6 / 3.0);
        let expect_cold = base * 0.5 * (1.0 + 1.0 / 3.0);
        assert!((cfg.score(0.8, 4, &hot) - expect_hot).abs() <= expect_hot * 1e-12);
        assert!((cfg.score(0.8, 4, &cold) - expect_cold).abs() <= expect_cold * 1e-12);
        // alpha 0 drops popularity; lambda 0 drops novelty.
        let flat = novel(0.0, 0.0);
        assert_eq!(flat.score(0.8, 4, &hot), base);
        assert_eq!(flat.score(0.8, 4, &cold), base);
    }
}
