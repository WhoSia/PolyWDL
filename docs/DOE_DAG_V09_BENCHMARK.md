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
