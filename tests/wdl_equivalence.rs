//! `Δu` (SF19 WDL) against centipawns, recomputed from the model in use.
//!
//! All figures are measured from an even position (`cp = 0`). The WDL curve is
//! not linear, so the same `Δu` spans a different `Δcp` elsewhere.

use polywdl::wdl::WdlModel;
use polywdl::weighting::{DEFAULT_CUTOFF_DELTA_CP, DEFAULT_CUTOFF_DELTA_U};

/// Multiplier of Lichess's winning-chances curve (scalachess `eval.scala`).
const LICHESS_K: f64 = 0.003_682_08;

/// Smallest `x >= 0` with `f(x) >= target`, for increasing `f`.
fn solve(f: impl Fn(f64) -> f64, target: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 2000.0);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if f(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}

/// SF19 expected score in points at a fractional centipawn value.
fn u(cp: f64, material: u32) -> f64 {
    let (a, b) = WdlModel::Sf19.ab(material);
    let v = cp * a / 100.0;
    let w = 1.0 / (1.0 + ((a - v) / b).exp());
    let l = 1.0 / (1.0 + ((a + v) / b).exp());
    100.0 * (w + (1.0 - w - l) / 2.0)
}

fn cp_for_delta_u(delta: f64, material: u32) -> f64 {
    solve(|cp| u(cp, material), u(0.0, material) + delta)
}

#[test]
fn continuous_helper_matches_the_model_at_whole_centipawns() {
    for material in [17, 40, 78] {
        for cp in [-100, 0, 46, 150] {
            let model = WdlModel::Sf19.wdl_cp(cp, material).u();
            assert!((u(cp as f64, material) - model).abs() < 1e-12);
        }
    }
}

#[test]
fn five_points_is_45_6_to_60_3_cp_from_even() {
    let at = |m| cp_for_delta_u(DEFAULT_CUTOFF_DELTA_U, m);
    assert!((at(78) - 45.6).abs() < 0.05, "{}", at(78));
    assert!((at(17) - 60.3).abs() < 0.05, "{}", at(17));
    for material in 17..=78 {
        assert!(at(material) >= at(78) - 1e-9 && at(material) <= at(17) + 1e-9);
        // So near equality the u cutoff binds well before the cp cutoff.
        assert!(at(material) < DEFAULT_CUTOFF_DELTA_CP as f64);
    }
}

#[test]
fn lichess_win_percent_thresholds_in_cp() {
    let win = |cp: f64| 100.0 / (1.0 + (-LICHESS_K * cp).exp());
    for (delta, cp) in [(5.0, 54.5), (10.0, 110.1), (20.0, 230.1)] {
        let got = solve(win, win(0.0) + delta);
        assert!((got - cp).abs() < 0.05, "{delta}: {got}");
    }
}

#[test]
fn far_from_even_the_cp_cutoff_is_the_one_that_binds() {
    // At +300 cp a move 150 cp worse costs under 5 points of u at full material.
    assert!(u(300.0, 78) - u(150.0, 78) > DEFAULT_CUTOFF_DELTA_U);
    assert!(u(400.0, 78) - u(250.0, 78) < DEFAULT_CUTOFF_DELTA_U);
}
