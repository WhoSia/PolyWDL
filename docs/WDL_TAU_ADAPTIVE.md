# adaptive tau: measurement and the per-engine scale

Status: the `adaptive` build profile uses tau 5.0 (`src/profile.rs`,
`profiles/adaptive_profiles.json`). The production default stays tau 1.0.

## Model numbers (computed, not a book measurement)

`u = 100 * (W + D/2)` from the SF19 material fit (`src/wdl.rs`), at material 78.

- Utility change for Δcp = 25 at material 78: Δu = 2.063.
  At tau 1 that is a weight ratio of e^2.063 ≈ 7.9. The request's "~27×" for
  Δcp = 25 is not reproduced by this formula. The 27× is the -20 cp vs -45 cp
  pair (Δu = 3.31); the 0 cp vs -25 cp pair gives Δu = 2.06, the 7.9× above.
  Derivation, Elo reading and per-engine scale:
  [WDL_TEMPERATURE_DERIVATION.md](WDL_TEMPERATURE_DERIVATION.md).
- The request's Nc6 91.6 % vs Nf6 7.3 % implies Δu = ln(91.6/7.3) = 2.530.
  Applying tau to that pair gives the table below. At tau 1 it returns 7.38 %,
  matching the 7.3 % in the request, so the implied Δu is consistent.

| tau | Nf6 share of the pair (Δu 2.53) | best-move share at Δu 28 |
|---|---|---|
| 1 | 7.38 % | 100.000 % |
| 3 | 30.09 % | 99.991 % |
| 5 | 37.62 % | 99.632 % |
| 8 | 42.16 % | 97.069 % |

Acceptance bars from the request: the pair's second move at least 15 %, and the
best move at least 99 % for a large gap. Tau 5 meets both. Tau 8 misses the
second (97 % < 99 %). Tau 3 gives the best move 99.99 % but keeps the second
move at 30 %. Tau 5 is the choice that meets both bars.

## Not yet verified

- A real SF19 book (e4 e5 2.Nf3 and the d6 share) was not built. It needs an
  SF19-evaluated book and a `build-book --profile adaptive` run. Run it before
  relying on the bars above.

## Per-engine scale

`src/wdl.rs` `ENGINE_SCALES`:

| engine | WDL fit | adaptive tau | state |
|---|---|---|---|
| sf19 | SF19 | 5.0 | measured (model numbers above) |
| sf171 | SF171 | 1.0 | not re-measured, keeps production tau |
| lc0 | none | 1.0 | reserved slot, `model_for_engine` errors |

## sf171 reference tau [추정]

[추정] Not measured. SF171 gives a steeper utility change per cp at material 78
(Δu for Δcp 25 = 2.670, against 2.063 for SF19). Keeping the same cp sensitivity as
the measured SF19 tau 5 gives tau_sf171 ≈ 5 × 2.670 / 2.063 ≈ 6.5. This is a model
estimate, not a book measurement. `ENGINE_SCALES` keeps sf171 at 1.0 until a real
SF171 book is measured, so no production or adaptive output changes.
