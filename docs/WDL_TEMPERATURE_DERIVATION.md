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

## 3. Bradley-Terry / Elo reading of tau

Take the Elo expected score

```text
E(D) = 1 / (1 + 10^(-D / 400))            D = Elo difference
```

Near `D = 0`, `dE/dD = ln(10) / 1600 = 1.4391e-3` per Elo, so with `u = 100 E`
the utility slope is `du/dD = 100 ln(10) / 1600 = ln(10)/16 = 0.14391` pt per
Elo. Write the softmax in base 10 and match it to a Bradley-Terry model in
Elo form, `p_i ∝ 10^(D_i / T)`:

```text
exp(du / tau) = 10^(du / (tau ln 10)) = 10^(D / T)
=>  T = tau ln(10) / (ln(10)/16) = 16 tau     (T in Elo)
    tau = T / 16 = 0.0625 T
```

`T` is the Elo gap that changes a move's relative odds by 10x. The gap that
doubles the odds is `T log10 2 = 4.82 tau` Elo, the gap that changes the odds
e-fold is `T / ln 10 = 6.95 tau` Elo, and the half-life `tau ln 2` is the same
4.82 tau Elo.

| tau (pt) | T (Elo per 10x odds) | odds x2 (Elo) | odds xe (Elo) | half-life (pt) |
|---:|---:|---:|---:|---:|
| 1.0 | 16 | 4.8 | 6.95 | 0.693 |
| 2.0 | 32 | 9.6 | 13.9 | 1.386 |
| 2.5 | 40 | 12.0 | 17.4 | 1.733 |
| 3.0 | 48 | 14.5 | 20.8 | 2.079 |
| 5.0 | 80 | 24.1 | 34.7 | 3.466 |
| 25.0 | 400 | 120.4 | 173.7 | 17.33 |

- The Elo expected-score curve itself is `T = 400`, i.e. **tau 25 pt**. So
  tau 1.0 is a 16-Elo scale, 25x sharper than Elo's own expectation odds, and
  tau 5.0 is 80 Elo: still 5x sharper.
- Check on the 25 cp pair: 2.06 pt is 14.3 Elo, an Elo odds ratio of 1.086
  (52.06 % vs 47.94 %). The softmax gives 7.87 : 1 at tau 1 (7.2x the Elo
  odds) and 1.51 : 1 at tau 5 (1.39x). In log-odds the overstatement is
  exactly 25 / tau, because `d logit(E)/dE = 4` at `E = 0.5` gives
  `d logit(E) = du / 25` near balance.
- This is a reading of the scale, not a claim that move choice follows Elo
  expectations; it puts "tau 5" in a unit chess players already use.

## 4. Engine-specific scale: one tau cannot serve every engine

`u` comes from a WDL fit (`a(m), b(m)`) that belongs to an engine version.
SF19 and SF17.1 have different fits, so the same cp gap buys a different `u`:

| Material | SF19 a | SF19 b | SF19 du(0 -> 25) | SF171 a | SF171 b | SF171 du(0 -> 25) |
|---:|---:|---:|---:|---:|---:|---:|
| 78 | 283.33 | 71.20 | 2.06 | 378.49 | 106.48 | 2.67 |
| 58 | 304.16 | 60.61 | 1.04 | 377.43 | 70.94 | 0.84 |
| 38 | 311.71 | 57.98 | 0.81 | 376.47 | 64.83 | 0.60 |
| 17 | 343.77 | 62.17 | 0.73 | 379.21 | 64.13 | 0.55 |

- At mat 78 the same tau 1 gives SF17.1 `exp(2.67)` = 14.4 : 1 for a 25 cp gap
  against SF19's 7.9 : 1: 1.8x sharper on the same book.
- At mat 17 the order reverses: 25 cp is 2.07 : 1 on SF19 and 1.74 : 1 on
  SF17.1. The curves cross, so no single rescaling serves both engines at
  every material.
- **Lc0** prints (W, D, L) straight from its value head, so `u = 100 (W + D/2)`
  needs no `cp -> WDL` fit and the SF19 (a, b) mapping and its calibrated tau
  do not carry over. Its slot stays reserved until an Lc0 measurement exists.

`src/wdl.rs` `ENGINE_SCALES` states the contract:

| engine | WDL fit | adaptive tau | state |
|---|---|---:|---|
| `sf19` | SF19 | 5.0 | measured ([`WDL_TAU_ADAPTIVE.md`](WDL_TAU_ADAPTIVE.md)) |
| `sf171` | SF171 | 1.0 | not re-measured, keeps the production tau |
| `lc0` | none | 1.0 | reserved: `model_for_engine("lc0")` errors |

`engine_scale()` rejects unknown engines, and `--profile adaptive` pins its
tau to `engine_scale("sf19").adaptive_tau` (a test ties the two). Every pass of
the ledger (`polywdl.history.v1`) records `sf_ver` and `source`, so passes
from different engines can be told apart and must not share one tau. Not wired
yet: `build-book` still takes `--tau` by hand, and there is no automatic
`sf_ver -> ENGINE_SCALES` lookup (ledger tags read `sf_19`; the model keys
are `sf19`).

## 5. Why mean entropy cannot set the temperature

`book-stats` reports a mean Shannon entropy over the book. It cannot identify
tau:

- **One number over 29,910 positions.** In `laptop_adaptive_v011.bin`,
  `entropy_mean` is 1.2355 bits against a uniform ceiling of
  `log2(4.943) = 2.3054` bits (53.6 %). The mean over all positions and the
  mean over branching positions differ by only 0.12 % (35 of the 29,910
  positions are single-move: `1 - 35/29,910 = 99.88 %`), so the statistic is
  one mixture, not two independent checks.
- **The bulk barely moves with tau.** At the start position (SF19, 19 / 15 /
  14 cp) H is 1.5585 bits at tau 1 and 1.5839 at tau 5 (ceiling 1.5849), a
  0.025-bit shift while the top share moves from 42.4 % to 35.1 %. Positions
  with small `du` gaps (most of the book) sit near their ceiling at any tau;
  only the few sharp positions (`du` 2.06, 2.53) carry the change.
- **Not identifiable.** Any tau can be matched to a target mean entropy by a
  different gap distribution, because the distribution of `du` over the
  position set is not known and itself changes with tau.

So tau is not fitted to entropy. It is bracketed from outside: the multi-pass
noise (`sigma_u`) is the floor, since a half-life inside the noise makes
weights noise-driven (section 2), and the Lichess Masters move distribution is
the reference to minimise divergence against (section 6).

## 6. Implemented, and what is still open

### In the tree (main, 2027-01-02)

- **adaptive tau 5.0** — `src/profile.rs`, `profiles/adaptive_profiles.json`;
  the production default stays 1.0.
- **Per-engine scale registry** — `ENGINE_SCALES` in `src/wdl.rs` (section 4).
  `WDL_TAU_ADAPTIVE.md` also carries an [estimate] of tau ~6.5 for SF171 from
  the slope ratio (2.670 / 2.063); the registry keeps sf171 at 1.0 until a
  real SF171 book is measured.
- **Masters prior** — `p_i ∝ exp((u_i - u_max)/tau) * (f_i + eps)^beta`
  (`src/weighting.rs`) is fed by `build-book --freq <masters_cache.jsonl>
  --beta <b>`. `src/popularity.rs` reads the cache: `share(key, uci)` is that
  move's games over the games of all listed moves of the key (0 when absent,
  floored by `PRIOR_EPS = 1e-9`); `beta > 0` without `--freq` fails
  validation; quantised weights stay >= 1.
- **Score space** — `--score-space linear|logit` (`ScoreSpace` in
  `src/weighting.rs`): `linear` is `u = 100 (W + D/2)` (the production
  space); `logit` is `ln(s / (1 - s))` with `s = W + D/2` clamped to
  `[1e-9, 1 - 1e-9]`, in nats. Both are monotone in cp (same ranking); only
  the spacing differs. Near balance `logit(E) ≈ (u - 50) / 25`, so the linear
  tau 5 is about 0.2 nats, and the two spaces separate at large `cp`
  (cp 100: logit 1.098 vs 4(E - 0.5) = 0.999; cp 200: 4.682 vs 1.963).
- **Exact endgames and the override** — `scripts/build_endgame_tb7.py`
  (encoding `tb7_encoding.py`, lookup `tb7_source.py`): at most 7 pieces
  becomes one tablebase move at weight 65,000 (100 %), JSONL and/or `.bin`,
  cached in `data/tb7_cache.json`. `build-book --tb7-override <tb7.jsonl>`
  (`src/tb7_override.rs`) replaces every entry of the same key after
  pruning, after checking the FEN (Zobrist key, legality, <= 7 pieces); two
  different moves for one key are an error. The exact endgame never touches
  the softmax.
- **Manifest** — `src/build.rs` records `score_space`, `engine_model`,
  `freq_sha256`, `freq_positions` and `tb7_override_entries`, so a book
  built with a prior, a space or an override can be traced.
- **Calibration tooling** — `scripts/calibrate_wdl_tau.py`
  (`wdl_model.py`, `wdl_data.py`; tests on synthetic fixtures):
  - without `--masters`: per score space and tau, the mean top-move mass and
    the share of positions with a move at >= 90 %;
  - with `--masters`: grid fit of (`tau`, `beta`, `eps`) per score space by
    mean `KL(masters || p)`, the fixed `T_Elo = 16 tau`, and a fit of the
    material-adaptive rule `tau(m) = k * sigma_u(m)` over a k grid;
  - `sigma_u`: `wdl_data.sigma_by_bin` pools the within-position sd per
    (material bin, depth) from multi-pass rows; the fit in
    `calibrate_wdl_tau.py` currently calls the slope fallback instead
    (`--sigma-cp`, default 10 cp, [estimate]).

### Open: calibration for the next pass

1. **Material-adaptive tau.** Compare `tau(m) = k * sigma_u(model, m)` with a
   fixed Elo reading `T = 16 tau`. A 25 cp gap is `du` = 2.06 at mat 78 but
   0.73 at mat 17 (SF19): a fixed tau in `u` is 7.9 : 1 in the opening and
   2.07 : 1 in the endgame for the same centipawns. Measure the noise per
   material, then compare both rules by KL against Masters on held-out
   positions.
2. **(tau, beta, eps) calibration.** `beta` is implemented but uncalibrated.
   Grid or MLE the pair where `data/masters_cache.jsonl` has shares,
   minimising `KL(masters || p(tau, beta))`; keep `eps` in the fit, because a
   move absent from Masters takes `eps^beta`, not 0.
3. **log-odds vs linear u.** The softmax is linear in `E = W + D/2`. At the
   opening draw rate (D = 96.33 % at cp 0) that is nearly linear in `cp`, but
   it saturates at large `cp` (u = 99.08 at 200 cp, a 98 % won position). Test
   a softmax on `logit(E) = ln(E/(1-E))` instead: near balance
   `logit ≈ du / 25` (the same as tau/25), away from it the two separate
   (cp 100: logit 1.098 vs linear 4(E-0.5) = 0.999; cp 200: 4.682 vs 1.963),
   and at high D(v) the logit is the Bradley-Terry coordinate.
4. **Tablebase exact rows and the 8 -> 7 bridge.** `pieces <= 7`: one exact
   move, weight 65,000, `entries = 1` (`build_endgame_tb7.py`). `pieces == 8`
   is the bridge band (planned; `docs/ADAPTIVE_LICHESS_STAT_V1.md`): a
   position whose child reaches a tablebase verdict must bypass the tau
   softmax rather than be weighted by it.
