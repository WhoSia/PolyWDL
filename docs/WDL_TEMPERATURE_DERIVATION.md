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

## 2. Why tau = 1.0 over-sharpened the opening book

The shipped `laptop_adaptive_v011.bin` (29,910 positions, 147,840 entries,
2027-01-02) was built with `--profile adaptive` while the profile still carried
the production tau 1.0 (the adaptive tau was raised to 5.0 after the book).
Its measured distributions at the top of the tree:

| Line | Measured shares (tau 1.0) | Weight ratio | Implied du |
|---|---|---:|---:|
| `1.` (start) | Nf3 31.53 % · e4 11.60 % | 2.72 | 1.00 |
| `1. e4` | c6 36.15 % · c5 13.04 % | 2.77 | 1.02 |
| `1. e4 e5 2. Nf3` | Nc6 91.57 % · Nf6 7.29 % · d6 1.13 % | 12.56 | 2.53 |

`du = tau * ln(ratio)`: the ratios are exactly what the softmax produces at
tau 1. A ratio of 2.72 is `du` = 1.00 pt, of 12.56 is 2.53 pt.

### 2.1 A half-life of 0.693 u points

At tau 1 a move `du` below the best keeps weight `exp(-du)`, so it halves at
`du = tau * ln 2 = 0.693 pt`. On the SF19 mat 78 curve that is 9.5 cp of eval
near `cp = 0` and 3.1 cp near -50: about a tenth of a pawn below the best
already halves a move's weight.

### 2.2 The evaluation noise is as large as the temperature

The laptop ledger (`eval_history.jsonl`, 32,739 pass records) holds 2,154
positions with more than one pass: 1,416 unanimous, 738 split (34.3 %), mean
top-move agreement 0.833. The mean top-cp spread of a multi-pass position
(max - min over its passes) is 8.7 cp.

Converted on the same SF19 mat 78 slope: 8.7 cp is 0.62 pt of `u` near
`cp = 0` and 1.88 pt near -50 (a range, not an SD: `cp_spread_mean` is a
max - min spread). The tau 1 half-life of 0.693 pt sits inside that band
(0.37-1.11 x the spread), so a re-search of the same position alone can
double a move's weight at the low end and move it by `exp(1.88)` = 6.5x at the
high end. At tau 5 the half-life is 3.47 pt, 1.85-5.55 x the same spread:
weights survive ordinary pass-to-pass jitter.

### 2.3 What concentration is right

Some of the concentration is correct: a forced or theory-only reply (the
Berlin 4...Nxe4, ...d6 in the Ruy Lopez after Re1) should stand near 100 %.
Those measured shares (87.0 % and 99.8 % in the tau 1 build) are right in
ordering. What tau 1 gets wrong is the size of the ratio: 2.06 pt of `u`
already gives 7.9 : 1 (88.7 % / 11.3 %), and 2.53 pt gives 12.6 : 1, so a
merely quieter move is pushed into single digits.

### 2.4 The delta-cp = 25 arithmetic: the baseline matters

Because `du/dcp` rises below zero, the `du` of a 25 cp gap depends on where
the pair sits. Both rows are SF19 mat 78, at tau 1 and tau 5:

| Pair | du | Weight ratio at tau 1 | at tau 5 |
|---|---:|---:|---:|
| 0 cp vs -25 cp | 2.06 | 7.87 (88.7 % / 11.3 %) | 1.51 |
| -20 cp vs -45 cp | 3.31 | 27.43 (96.5 % / 3.5 %) | 1.94 |

So "25 cp is about 27x at tau 1" holds only for the second pair; for the
first it is 7.9x. A centipawn gap has no single weight ratio: state the
baseline pair.
