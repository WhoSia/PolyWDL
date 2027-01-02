# WDL temperature: derivation of `tau`

`tau` is the softmax temperature of `src/weighting.rs`, measured in WDL
expected-score points (`u`). This file is the derivation behind the
`adaptive` profile value (tau 5.0 for SF19): why the production default 1.0
over-sharpened opening books, what tau is in Elo terms, why one tau cannot
serve two engines, and which calibrations are still open.
[`WDL_TAU_ADAPTIVE.md`](WDL_TAU_ADAPTIVE.md) records the measurement that chose
5.0 and the per-engine scale table; this file holds the maths.

Every number below is recomputed from `src/wdl.rs` (the SF19 and SF171
coefficients, `ab(material)`, `wdl_cp`) and `src/weighting.rs`
(`assign_weights`); no book is needed to reproduce them.

## 1. What tau multiplies

For each candidate move `i` (side-to-move centipawns `cp_i`):

```text
u_i = 100 * (W(cp_i) + D(cp_i) / 2)          WDL expected score, 0..100
p_i ∝ exp((u_i - u_max) / tau) * (f_i + eps)^beta
```

`u` is the only scale tau sees. The Stockfish fit is nonlinear in `cp`, so a
fixed centipawn gap is not a fixed `u` gap. SF19 at starting material
(mat 78: m = 78/58 = 1.3448, a = 283.33, b = 71.20):

| cp | W % | D % | L % | u | du/dcp (pt/cp) |
|---:|---:|---:|---:|---:|---:|
| -200 | 0.00 | 1.83 | 98.17 | 0.92 | 0.0359 |
| -100 | 0.03 | 49.97 | 50.00 | 25.02 | 0.4981 |
| -50 | 0.25 | 87.72 | 12.03 | 44.11 | 0.2156 |
| -25 | 0.69 | 94.50 | 4.81 | 47.94 | 0.1047 |
| 0 | 1.83 | 96.33 | 1.83 | 50.00 | 0.0717 |
| 25 | 4.81 | 94.50 | 0.69 | 52.06 | 0.1047 |
| 50 | 12.03 | 87.72 | 0.25 | 55.89 | 0.2156 |
| 100 | 50.00 | 49.97 | 0.03 | 74.98 | 0.4981 |
| 200 | 98.17 | 1.83 | 0.00 | 99.08 | 0.0359 |

- `cp = 0` is an even position: W = L = 1.83 %, D = 96.33 %, u = 50.00.
- The slope `du/dcp` changes threefold over the first 50 cp: 0.0717 at
  `cp = 0`, 0.1047 at -25, 0.2156 at -50 pt/cp. It peaks near +/-100 cp
  (0.4981) and flattens again as the score saturates.
- The curve is symmetric: `u(-cp) = 100 - u(cp)`.
