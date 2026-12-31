# v0.9 DOE DAG benchmark: `plan-doe` (DOE) vs BFS, and the Tier S/M/L targets against GMopenings

Measured 2026-12-31 with the v0.9.0 release binary (`polywdl plan-doe`).

## Data and commands

- Eval set: the 7,974 records of the v0.8 real build — Stockfish 19 (`sf_19`,
  Threads 1, Hash 128) MultiPV 5 depth 14 over the 3,865
  `lichess-org/chess-openings` lines (`max_ply 30`, Lichess eval JSONL
  schema). The same input produced the v0.8 `polywdl_v08_real.bin`
  (203,744 B, 3,260 positions, 12,734 entries).
- Weighting in both orders is the v0.2 production default: SF19 WDL,
  tau 1.0, Δu ≤ 5 AND Δcp ≤ 150, beta 0.0, MultiPV 5, quant sum 65,000,
  max_ply 30, no top-k cap. Only the expansion order changes.
- `--depth 14` puts `C = 302,321` (SF19 bench median nodes per position at
  MultiPV 5 d14); `B = 4.23`, `gamma = 1.0`. With a constant `C`, `I(v)` is
  ordered by `R_dag(v)`.

```sh
# DOE: I(v) = R_dag(v) * B * gamma^ply / C
polywdl plan-doe evals.jsonl --order doe --max-evals 500 -o doe_500.plan.jsonl --summary doe_500.summary.json
# BFS baseline: same engine, priority -ply (layer order, key ascending tie-break)
polywdl plan-doe evals.jsonl --order bfs --max-evals 500 -o bfs_500.plan.jsonl --summary bfs_500.summary.json
```

Budget `K` (`--max-evals K`) is the number of positions evaluated (expanded
from their eval record); `all` = no budget.

## Metrics (read from the `polywdl.doe.v1` summary JSON)

| metric | meaning |
|---|---|
| `evaluated` | positions popped and expanded (one evaluation each) |
| `entries_emitted` | kept moves emitted over the evaluated positions |
| `max_ply_reached` | deepest evaluated ply |
| `mean_eval_ply` | mean ply of the evaluated positions |
| `expected_book_ply` | Σ_{ply ≥ 1} Σ_{v at ply} R_dag(v): expected book plies played when both sides follow the book distribution `q = weight / 65,000` |
| `transposition_edges` | direct edges that arrived at an existing key on the same ply (diamond merges) |
| `frontier_merges` | deltas merged into a frontier node (its priority was refreshed) |
| `reused_evaluated` | deltas merged into an already expanded node (direct or propagated) — the node is not evaluated again |
| `leaf_merges` | deltas merged into a terminal leaf (no record, or `max_ply`) |
| `dedup_rate` | `transposition_edges / entries_emitted` |

`R_dag` is the normalized probability sum over all book paths to the key,
`R(v) = Σ_paths Π q(m | parent)` — not the independent-events
`1 − Π(1 − p_i)`, which would double count paths that rejoin below the
transposed node. An edge into a key that already exists on another ply is a
repetition cycle and is skipped (`repetition_edges = 2` on this eval set).

## Anchor checks (before comparing)

1. **BFS, no budget**: `evaluated 3,260`, `entries 12,734`, `illegal 0`,
   `unique_keys 12,205` — the same 3,260 positions and 12,734 entries as the
   v0.8 `build-book` output on this eval set.
2. **DOE, no budget**: the same `evaluated 3,260`, `entries 12,734`,
   `unique_keys 12,205`, `transposition_edges 528`, `expected_book_ply
   6.415766` — the fully expanded book is independent of the expansion order.
3. **No duplicate evaluation**: in all 14 plan files (7 budgets × 2 orders)
   every `evaluated` key appears exactly once (duplicate count 0).
4. `tests/doe_diamond.rs` on the real diamond `1.e4 e5 2.Nf3 Nc6` ==
   `1.Nf3 Nc6 2.e4 e5`: `R_dag` = sum of both path probabilities, the key is
   evaluated once (`transposition_edges = 1`, `frontier_merges = 1`), and the
   layer-1 reach mass is 1.0.

## Sweep results (measured)

| budget K | order | evaluated | entries | max ply | mean eval ply | expected book ply | Δ vs BFS | dedup rate | frontier merges | reused (cost 0) |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | DOE | 100 | 422 | 10 | 4.29 | 5.0273 | +1.0699 (+27.0%) | 0.0498 | 51 | 9 |
| 100 | BFS | 100 | 444 | 4 | 2.87 | 3.9574 |  | 0.1149 | 51 | 0 |
| 250 | DOE | 250 | 1065 | 13 | 5.37 | 5.8198 | +0.9131 (+18.6%) | 0.0563 | 362 | 110 |
| 250 | BFS | 250 | 1085 | 5 | 3.88 | 4.9067 |  | 0.1069 | 116 | 0 |
| 500 | DOE | 500 | 2032 | 17 | 6.48 | 6.1875 | +0.6802 (+12.4%) | 0.0600 | 846 | 241 |
| 500 | BFS | 500 | 2114 | 7 | 4.84 | 5.5073 |  | 0.0979 | 207 | 0 |
| 1000 | DOE | 1000 | 4021 | 20 | 7.54 | 6.3620 | +0.3363 (+5.6%) | 0.0542 | 1498 | 417 |
| 1000 | BFS | 1000 | 4155 | 9 | 6.23 | 6.0256 |  | 0.0739 | 307 | 0 |
| 2000 | DOE | 2000 | 7768 | 22 | 9.17 | 6.4138 | +0.0699 (+1.1%) | 0.0499 | 2444 | 752 |
| 2000 | BFS | 2000 | 8038 | 12 | 8.28 | 6.3439 |  | 0.0549 | 441 | 0 |
| 3000 | DOE | 3000 | 11701 | 27 | 10.57 | 6.4158 | +0.0040 (+0.1%) | 0.0434 | 3082 | 1059 |
| 3000 | BFS | 3000 | 11855 | 18 | 10.33 | 6.4118 |  | 0.0440 | 522 | 0 |
| all | DOE | 3260 | 12734 | 29 | 11.12 | 6.4158 | +0.0000 (+0.0%) | 0.0415 | 3188 | 1108 |
| all | BFS | 3260 | 12734 | 29 | 11.12 | 6.4158 |  | 0.0415 | 528 | 0 |

## What the numbers say

- **Same budget, deeper book.** DOE beats BFS at every budget below
  saturation: +27.0% expected book ply at 100 evaluations, +18.6% at 250,
  +12.4% at 500, +5.6% at 1000, +1.1% at 2000, equal once the eval set is
  exhausted (3,260 positions). Deepest evaluated ply at 500 evaluations: 17
  (DOE) vs 7 (BFS); at 1000: 20 vs 9.
- **Half the evaluations for the same depth.** DOE at K passes BFS at 2K for
  every K in 100..2000: DOE 250 = 5.8198 > BFS 500 = 5.5073, DOE 500 =
  6.1875 > BFS 1000 = 6.0256, DOE 1000 = 6.3620 > BFS 2000 = 6.3439; DOE 100
  = 5.0273 already exceeds BFS 250 = 4.9067.
- **Transposition duplicates are merged, never re-evaluated.** The full book
  merges 528 transposition edges in both orders (`dedup_rate` 0.0415). BFS
  meets every one of them while the target is still on the frontier
  (528 frontier merges, 0 reuses — layer order expands all parents before the
  child). DOE frequently meets a transposition after the target was already
  evaluated; the delta then propagates through the stored edges at cost 0
  (`reused_evaluated` 1,108, plus 731 leaf merges), and the evaluated key
  never repeats (check 3). At partial budgets DOE also emits fewer duplicate
  edges (122 vs 207 at 500), so its `dedup_rate` is lower — the remaining
  transpositions have not been reached yet, they are not lost.

## Tier S / M / L targets against GMopenings

GMopenings numbers are measured (`bench_vs_gmopenings.py`, v0.8): original
`GMopenings.bin` 12,830,384 B, and its reachable-only closure
`gmopenings_closed.bin` 5,064,880 B. Tier values are the **expected** numbers
of the v0.9 blueprint (`profiles/tier_profiles.json`, SF19 bench medians ×
target position counts) — **no real Tier build exists yet**; a real build
must confirm them with `audit_book.py --strict` and `book-stats`.

| metric | GMopenings (file) | GMopenings closed | Tier S (8.00 MB) | Tier M (22.15 MB) | Tier L (66.46 MB) |
|---|---:|---:|---:|---:|---:|
| entries | 801,899 | 316,555 | 499,231 | 1,384,615 | 4,153,846 |
| reachable entries | 316,555 (39.5%) | 316,555 (100%) | 499,231 (100%) | 1,384,615 (100%) | 4,153,846 (100%) |
| positions with entries | 277,015 | 277,015 | 295,000 | 500,000 | 1,500,000 |
| branching ≥ 2 positions | 25,635 | 25,635 | ≈250,000 (9.7×) | ≈461,500 (18×) | ≈1,380,000 (54×) |
| single-move share | 95.72% | 90.75% | ≈15% | ≈8% | ≈8% |
| mean branching | 1.063 | 1.1427 | 1.692 | 2.769 | 2.769 |
| entries per MB | 62,500 | 62,500 | 62,500 | 62,500 | 62,500 |
| reachable entries per MB of file | 24,672 | 62,500 | 62,500 | 62,500 | 62,500 |
| weights | GM frequency | same | SF19 WDL softmax | same | same |
| evaluation | none | none | SF19 MPV5 d14 on 295k positions | d16 on 500k | d16 on 1.5M |
| strict audit | FAIL (2 × Σw > 65,535) | PASS | target PASS (unbuilt) | target | target |

- **Effective coverage.** Tier S is 0.62× the bytes of the GMopenings file
  (8.00 MB vs 12.83 MB) for 1.58× the reachable entries (499,231 vs
  316,555) and 1.065× the positions (295,000 vs 277,015). Against the 5.06 MB
  closure, Tier S costs 1.58× the bytes for 1.58× the entries — entries/MB is
  the same 62,500 for both because a standard Polyglot entry is 16 bytes and
  both books are 100% reachable (the format ceiling of 1,000,000 / 16 =
  62,500 entries per MB). The 10× axis is **choice**: 9.7× the positions
  with at least two kept moves (≈250,000 vs 25,635) and single-move share
  ≈15% vs 90.75–95.72%.
- **What GMopenings cannot give at any size** is the SF19 evaluation: its
  weights are game frequencies with median 2, its d14 MultiPV 5 evaluation
  count is 0. Tier S puts a depth-14 SF19 WDL weight behind every one of its
  295,000 positions (24.1 core-h on the bench medians; Tier M 75.7 core-h).
- **Order does not change this table**: `plan-doe` chooses which positions
  earn the budget first (the §"What the numbers say" saving); the Tier
  presets fix the rule (Δu, Δcp, top-k), depth and target size.

## Limits

- `expected_book_ply` is a structural expectation under the book's own
  distribution `q = weight / 65,000` on both sides; it is not an Elo result
  and the opponent model is not a human or engine population.
- The budget `K` counts evaluations, not seconds; `C` is the SF19 bench
  median (302,321 nodes at d14 from 13 positions) and is the same for every
  node at a fixed depth, so it does not change the order here.
- This eval set is the 3,865 Lichess opening lines at depth 14 (7,974
  records → 3,260 reachable positions, 12,734 entries). It is a real tree but
  far smaller than the Tier targets; the Tier comparison is a blueprint
  calculation, not a build.
- The BFS baseline uses `-ply` with key tie-breaks inside a layer; the set
  of positions expanded per layer is the same as the `build-book` BFS pass
  (anchor check 1).
- Positions reached through a kept move that have no eval record are leaves
  (`no_record_leaves`); they are the pending tasks `--max-tasks` lists.
