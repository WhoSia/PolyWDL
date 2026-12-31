# v0.9: drop-out expansion (`plan-doe`), DAG reach merging and the Tier presets

`plan-doe` turns an eval JSONL stream into an ordered evaluation queue. The
frontier max-heap pops the position with the highest

```text
I(v) = R_dag(v) * B(v) / C(v) * gamma^ply(v)
```

| term | meaning | default |
|---|---|---|
| `R_dag(v)` | reach probability of the position in the book DAG (normalized probability sum, below) | root = 1.0 |
| `B` | expected new entries per evaluation (`--b`) | 4.23 (mean kept moves) |
| `C` | expected Stockfish 19 cost per evaluation: bench median nodes at `--depth 14|16|18` (`--c` overrides) | d14 302,321 · d16 560,586 · d18 1,163,353 nodes |
| `gamma` | optional depth discount per ply (`--gamma`, 1.0 = off) | 1.0 |

Ties break on lower `ply`, then lower Polyglot `key`, so every run is
deterministic. `--order bfs` keeps the same engine, weighting and DAG merge
but orders the heap by `-ply` (layer by layer, key ascending) — the baseline
that the v0.2 `build-book` BFS pass corresponds to.

## Transposition DAG: reach merge and `evaluated_keys`

The expansion graph is a DAG layered by ply (every kept move goes from ply
`d` to `d+1`). A position key is created once. When a second edge arrives at
the same key on the same ply (a transposition, e.g. `1.e4 e5 2.Nf3 Nc6` and
`1.Nf3 Nc6 2.e4 e5`), its probability contribution `delta = R(parent) * q(m)`
is **merged** into `R_dag`:

```text
R_dag(v) = sum over book paths to v of product of q(m | parent)     (normalized probability sum)
```

It is not the independent-events `1 - prod(1 - p_i)`: two paths that rejoin
below a shared node are not independent and `1 - prod` would double count
them. With `q = weight / quant_sum` the mass of a fully expanded layer sums
to 1.

- If the node is still on the frontier, `R_dag` rises and a refreshed heap
  snapshot is pushed (the old snapshot is skipped lazily) — `frontier_merges`.
- If the node was **already evaluated** (`evaluated_keys`), the delta is
  propagated through its stored edges to its descendants at **cost 0** — the
  position is never evaluated twice — `reused_evaluated`.
- An edge into a key that already exists on a *different* ply is a repetition
  cycle: it is skipped (`repetition_edges`), which keeps propagation finite.
  The start position reached again after `1.Nf3 Nf6 2.Ng1 Ng8` is such a case.

## CLI

```sh
# ordered evaluation queue for an eval stream (plan lines on stdout, or -o)
polywdl plan-doe evals.jsonl --max-evals 500 --max-tasks 20 -o plan.jsonl --summary summary.json
# same engine in BFS layer order (baseline)
polywdl plan-doe evals.jsonl --order bfs --max-evals 500
# Tier S rule and depth 14 cost from the preset
polywdl plan-doe evals.jsonl --profile tier-s --max-evals 200
```

| option | meaning |
|---|---|
| `--max-evals N` | stop after N positions were evaluated (`budget_exhausted` is then true) |
| `--max-tasks N` | after the run, append up to N pending frontier positions (no eval record, or left by the budget) in priority order |
| `--depth 14|16|18`, `--b`, `--gamma`, `--c` | the `C`, `B`, `gamma^ply` and override terms above |
| `--order doe|bfs` | priority queue or the BFS layer baseline |
