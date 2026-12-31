//! Configuration and priority formula of the v0.9 drop-out expansion planner.
//!
//! `I(v) = R_dag(v) * B(v) / C(v) * gamma^ply(v)` — the reach probability in
//! the transposition DAG times the expected number of new entries `B` per
//! evaluation, divided by the expected Stockfish evaluation cost `C`, with an
//! optional per-ply discount `gamma` (1.0 = off).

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
        Ok(())
    }

    /// `I(v) = R_dag(v) * B * gamma^ply / C`; the BFS baseline orders by `-ply`.
    pub fn priority(&self, r_dag: f64, ply: u32) -> f64 {
        match self.order {
            Order::Bfs => -(ply as f64),
            Order::Doe => r_dag * self.b_hat * self.gamma.powi(ply as i32) / self.cost(),
        }
    }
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
}
