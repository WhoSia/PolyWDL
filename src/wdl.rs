//! Stockfish WDL (win/draw/loss) model.
//!
//! Transcribed from Stockfish `src/uci.cpp` (`win_rate_params` /
//! `win_rate_model`). Stockfish 17.1 and later use a material-based fit:
//!
//! ```text
//! material = P + 3N + 3B + 5R + 9Q          (both sides)
//! m        = clamp(material, 17, 78) / 58
//! a(m)     = ((as0*m + as1)*m + as2)*m + as3
//! b(m)     = ((bs0*m + bs1)*m + bs2)*m + bs3
//! v        = cp * a / 100                   (cp -> internal Value)
//! W(v)     = 1 / (1 + exp((a - v) / b))
//! L(v)     = W(-v),  D(v) = 1 - W(v) - L(v)
//! ```
//!
//! With this normalization `cp = +100` is exactly `W = 0.50`.

/// A coefficient set for the material-based WDL fit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coeffs {
    pub as_: [f64; 4],
    pub bs: [f64; 4],
}

/// Stockfish 19 (current master as of 2026-12): `uci.cpp` master / `sf_19`.
pub const SF19: Coeffs = Coeffs {
    as_: [-142.72052667, 372.35176398, -340.71073572, 415.23490212],
    bs: [5.93832785, 15.61267078, -30.57816876, 69.63866711],
};

/// Stockfish 17.1 coefficients (`sf_17.1` tag).
pub const SF171: Coeffs = Coeffs {
    as_: [-13.50030198, 40.92780883, -36.82753545, 386.83004070],
    bs: [96.53354896, -165.79058388, 90.89679019, 49.29561889],
};

/// Per-engine WDL scale: the fit used for that engine and the temperature of
/// the `adaptive` profile. `model: None` is a reserved slot with no calibration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineScale {
    pub engine: &'static str,
    pub model: Option<WdlModel>,
    pub adaptive_tau: f64,
}

/// Engine scales. `sf19` carries the measured `adaptive` tau (see docs/WDL_TAU_ADAPTIVE.md).
/// `sf171` keeps the production tau 1.0 because it was not re-measured.
/// `lc0` is a reserved slot for a future WDL fit.
pub const ENGINE_SCALES: [EngineScale; 3] = [
    EngineScale {
        engine: "sf19",
        model: Some(WdlModel::Sf19),
        adaptive_tau: 5.0,
    },
    EngineScale {
        engine: "sf171",
        model: Some(WdlModel::Sf171),
        adaptive_tau: 1.0,
    },
    EngineScale {
        engine: "lc0",
        model: None,
        adaptive_tau: 1.0,
    },
];

/// The scale registered for `engine`; unknown engines are an error.
pub fn engine_scale(engine: &str) -> Result<EngineScale, String> {
    ENGINE_SCALES
        .iter()
        .copied()
        .find(|s| s.engine == engine)
        .ok_or_else(|| format!("unknown engine '{engine}' (expected sf19, sf171 or lc0)"))
}

/// The calibrated WDL model for `engine`; the reserved `lc0` slot is an error.
pub fn model_for_engine(engine: &str) -> Result<WdlModel, String> {
    engine_scale(engine)?
        .model
        .ok_or_else(|| format!("engine '{engine}' has a reserved WDL slot, not calibrated yet"))
}

/// WDL model selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WdlModel {
    Sf19,
    Sf171,
}

impl WdlModel {
    pub fn coeffs(self) -> &'static Coeffs {
        match self {
            WdlModel::Sf19 => &SF19,
            WdlModel::Sf171 => &SF171,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            WdlModel::Sf19 => "sf19",
            WdlModel::Sf171 => "sf171",
        }
    }

    pub fn parse(s: &str) -> Result<WdlModel, String> {
        match s {
            "sf19" | "19" | "master" => Ok(WdlModel::Sf19),
            "sf171" | "17.1" => Ok(WdlModel::Sf171),
            _ => Err(format!("unknown WDL model '{s}' (expected sf19 or sf171)")),
        }
    }

    /// `(a, b)` for a position with the given total material count.
    pub fn ab(self, material: u32) -> (f64, f64) {
        let m = material.clamp(17, 78) as f64 / 58.0;
        let c = self.coeffs();
        let a = ((c.as_[0] * m + c.as_[1]) * m + c.as_[2]) * m + c.as_[3];
        let b = ((c.bs[0] * m + c.bs[1]) * m + c.bs[2]) * m + c.bs[3];
        (a, b)
    }

    /// Win / draw / loss probabilities for `cp` from the side to move.
    pub fn wdl_cp(self, cp: i32, material: u32) -> Wdl {
        let (a, b) = self.ab(material);
        let v = cp as f64 * a / 100.0;
        let w = 1.0 / (1.0 + ((a - v) / b).exp());
        let l = 1.0 / (1.0 + ((a + v) / b).exp());
        let d = (1.0 - w - l).max(0.0);
        Wdl { w, d, l }
    }
}

/// Win, draw, loss probabilities (each in `[0, 1]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wdl {
    pub w: f64,
    pub d: f64,
    pub l: f64,
}

impl Wdl {
    /// Expected score `W + D/2` in `[0, 1]`.
    pub fn score(&self) -> f64 {
        self.w + 0.5 * self.d
    }

    /// Expected score in WDL points (`0..100`): the utility used for weighting.
    pub fn u(&self) -> f64 {
        100.0 * self.score()
    }
}

/// Material count `P + 3N + 3B + 5R + 9Q` (both sides), the model's input.
pub fn material_from_counts(
    pawns: u32,
    knights: u32,
    bishops: u32,
    rooks: u32,
    queens: u32,
) -> u32 {
    pawns + 3 * knights + 3 * bishops + 5 * rooks + 9 * queens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() <= tol, "{a} != {b} (tol {tol})");
    }

    #[test]
    fn cp_100_is_exactly_fifty_percent_win() {
        for model in [WdlModel::Sf19, WdlModel::Sf171] {
            for mat in [17, 40, 58, 78, 99] {
                let wdl = model.wdl_cp(100, mat);
                close(wdl.w, 0.5, 1e-12);
            }
        }
    }

    #[test]
    fn probabilities_sum_to_one_and_are_symmetric() {
        let model = WdlModel::Sf19;
        for cp in [-300, -100, -50, 0, 19, 100, 300] {
            let w = model.wdl_cp(cp, 78);
            close(w.w + w.d + w.l, 1.0, 1e-12);
            let n = model.wdl_cp(-cp, 78);
            close(w.w, n.l, 1e-12);
            close(w.l, n.w, 1e-12);
        }
    }

    #[test]
    fn zero_cp_is_an_even_position() {
        let w = WdlModel::Sf19.wdl_cp(0, 78);
        close(w.u(), 50.0, 1e-9);
        close(w.w, 0.0183, 5e-4);
        close(w.d, 0.9633, 5e-4);
    }

    #[test]
    fn sf19_start_material_table() {
        let m = WdlModel::Sf19;
        let (a, b) = m.ab(78);
        close(a, 283.333373356, 1e-6);
        close(b, 71.195992462, 1e-6);
        close(m.wdl_cp(19, 78).u(), 51.4796, 1e-4);
        close(m.wdl_cp(50, 78).u(), 55.8864, 1e-4);
        close(m.wdl_cp(100, 78).u(), 74.9825, 1e-4);
        close(m.wdl_cp(200, 78).u(), 99.0822, 1e-4);
    }

    #[test]
    fn sf171_start_material_table() {
        let m = WdlModel::Sf171;
        let (a, b) = m.ab(78);
        close(a, 378.49, 0.02);
        close(b, 106.48, 0.02);
        let w = m.wdl_cp(50, 78);
        close(w.w, 0.145, 5e-4);
        close(w.d, 0.851, 5e-4);
    }

    #[test]
    fn sf19_coefficients_match_official_uci_cpp() {
        // official-stockfish/Stockfish tag sf_19, src/uci.cpp lines 546-547:
        //   as = {-142.72052667, 372.35176398, -340.71073572, 415.23490212}
        //   bs = {5.93832785, 15.61267078, -30.57816876, 69.63866711}
        // with m = clamp(material, 17, 78) / 58 and P=1, N=3, B=3, R=5, Q=9.
        // (sf_18, sf_17 and the ply-based sf_16 use different fits.)
        assert_eq!(
            SF19.as_,
            [-142.72052667, 372.35176398, -340.71073572, 415.23490212]
        );
        assert_eq!(
            SF19.bs,
            [5.93832785, 15.61267078, -30.57816876, 69.63866711]
        );
        assert_eq!(WdlModel::Sf19.coeffs(), &SF19);
        assert!(WdlModel::parse("sf_19").is_err());
        assert_eq!(WdlModel::parse("19").unwrap(), WdlModel::Sf19);
        assert_eq!(material_from_counts(16, 4, 4, 4, 2), 78);
    }

    #[test]
    fn material_is_clamped_to_17_78() {
        let m = WdlModel::Sf19;
        assert_eq!(m.ab(0), m.ab(17));
        assert_eq!(m.ab(78), m.ab(200));
        assert_eq!(material_from_counts(16, 4, 4, 4, 2), 78);
    }

    #[test]
    fn engine_scales_separate_sf19_sf171_and_the_reserved_lc0_slot() {
        assert_eq!(engine_scale("sf19").unwrap().adaptive_tau, 5.0);
        assert_eq!(engine_scale("sf171").unwrap().adaptive_tau, 1.0);
        assert_eq!(model_for_engine("sf19").unwrap(), WdlModel::Sf19);
        assert_eq!(model_for_engine("sf171").unwrap(), WdlModel::Sf171);
        assert_eq!(engine_scale("lc0").unwrap().model, None);
        assert!(model_for_engine("lc0").unwrap_err().contains("reserved"));
        assert!(engine_scale("stockfish-99").is_err());
    }
}
