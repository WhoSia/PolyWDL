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
| `--tasks FILE` | write those pending positions as task JSONL with their FEN (`key`, `fen`, `ply`, `r_dag`, `priority`); needs `--max-tasks`. Feed it to `plan_shards.py --keep-order` — see `docs/FRONTIER_TASKS_V0_9_3.md` |
| `--depth 14|16|18`, `--b`, `--gamma`, `--c` | the `C`, `B`, `gamma^ply` and override terms above |
| `--order doe|bfs` | priority queue or the BFS layer baseline |
| `--profile NAME` | `tier-s`, `tier-m`, `tier-l` (rule + depth) or any `build-book` profile (`sharp`, `wide`, ...) |
| `--tau`, `--cutoff-u`, `--cutoff-cp`, `--beta`, `--quant-sum`, `--top-k`, `--multipv`, `--max-ply`, `--model` | the same weighting flags as `build-book`; explicit flags override the profile |

`plan-doe` reads the same record rules as `build-book` pass 1: the deepest
eval block wins, the first `multipv` PVs become side-to-move candidates,
illegal or duplicate first moves are skipped, the first record for a key wins
(`input: lines= skipped= duplicates= records=`).

Plan line (`-o`, JSON object per line, processing order):

```json
{"rank":1,"status":"evaluated","key":"0x463b96181691fc9c","ply":0,"r_dag":1.0000000000e0,"priority":1.3991750490e-5,"entries":5}
```

`status` is `evaluated` (popped and expanded) or `pending` (left for the next
Stockfish wave). The summary JSON (`--summary`) has schema `polywdl.doe.v1`:
`params` (order, model, tau, cutoffs, beta, top_k, multipv, max_ply, depth,
b_hat, gamma, cost, max_evals, max_tasks), `input`, and `summary`
(`evaluated`, `entries_emitted`, `unique_keys`, `frontier_nodes`,
`no_record_leaves`, `beyond_max_ply`, `transposition_edges`,
`repetition_edges`, `frontier_merges`, `reused_evaluated`, `leaf_merges`,
`illegal_dropped`, `max_ply_reached`, `mean_eval_ply`, `dedup_rate`,
`expected_book_ply`, `budget_exhausted`, `reach_by_ply`).

`expected_book_ply` is `sum_{ply >= 1} sum_{v at ply} R_dag(v)`: the expected
number of book plies played when both sides follow the book distribution
`q = weight / 65,000`; `reach_by_ply[d]` is the reach mass at ply `d`.

## Tier S / M / L presets

`profiles/tier_profiles.json` (schema `polywdl.tiers.v1`) is the published
copy of the presets; `polywdl tiers` prints the table and `polywdl tiers --json`
prints the same document. The numbers are expected values from the SF19 bench
(`docs/DOE_DAG_V09_BENCHMARK.md` has the GMopenings comparison) and a real
Tier build must confirm them with `audit_book.py` and `book-stats`.

| tier | rule | depth | positions | entries | target bytes | mean kept | core-h | shards@300 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `tier-s` | Δu ≤ 1.5, Δcp ≤ 150, top-2 cap | 14 | 295,000 | 499,231 | 8.00 MB | 1.692 | 24.1 | 984 |
| `tier-m` | Δu ≤ 5, Δcp ≤ 150, top-3 cap | 16 | 500,000 | 1,384,615 | 22.15 MB | 2.769 | 75.7 | 1,667 |
| `tier-l` | same rule as `tier-m` | 16 (→18) | 1,500,000 | 4,153,846 | 66.46 MB | 2.769 | 227.1 | 5,000 |

The rule is available to `build-book` too: `--profile tier-s|tier-m|tier-l`
(`src/profile.rs`). The new `--top-k N` flag (and the tier profiles) cap the
kept moves after the Δu/Δcp cutoff by rank (u descending, lower move code on
ties; the best move is always kept). Capped moves are counted in the
`truncation` line and manifest as `cap_only`, beside `top_k`; a build without
a cap is byte-identical to v0.8 output.

## Tests

- `src/doe/heap.rs`, `config.rs`, `dag.rs`, `evalmap.rs`, `tier.rs` unit tests:
  heap ordering and ties, priority formula and gamma, diamond reach sum,
  late-delta propagation through an expanded node, repetition skip, layer
  mass = 1, eval ingest rules, published JSON == presets.
- `tests/doe_diamond.rs`: real Polyglot hashes for the `1.e4 e5 2.Nf3 Nc6` ==
  `1.Nf3 Nc6 2.e4 e5` diamond — `R_dag` equals the sum of both path
  probabilities, the key is evaluated once, `transposition_edges = 1`,
  `reused_evaluated + frontier_merges = 1`, pending tasks in priority order,
  BFS layer order, determinism, gamma scaling.
- `tests/cli_plan_doe.rs`: CLI plan lines, summary JSON, determinism, `--order
  bfs`, `--profile tier-s`, `tiers --json`.
- `src/weighting.rs` / `src/build.rs` / `src/profile.rs`: top-k cap, `cap_only`
  truncation and manifest fields, tier profiles.
