# v1.0: frequency + novelty frontier planning (`plan-doe --mode freq-novelty`)

`plan-doe` chooses which position Stockfish evaluates next. Its v0.9 priority
is pure book reach per unit cost:

```text
I(v) = R_dag(v) * B / C * gamma^ply
```

| term | source in the code | meaning |
|---|---|---|
| `R_dag(v)` | `doe/dag.rs` reach merge | probability sum of all book paths to `v`, `sum prod q(m\|parent)` |
| `q(m\|v)` | `weighting.rs` `assign_weights` | SF19 WDL softmax weight / `quant_sum` (65,000), Δu ≤ 5, Δcp ≤ 150, optional `--top-k` |
| `B` (`b_hat`) | `doe/config.rs` | expected new entries per evaluation (4.23) |
| `C` (`cost`) | `doe/config.rs` | SF19 bench nodes at `--depth` (14: 302,321) |
| `gamma^ply` | `doe/config.rs` | optional depth discount (1.0 = off) |
| tie-break | `doe/heap.rs` | higher priority, then lower ply, then lower key |

Every term comes from the book's own WDL DAG: the planner has **no** term for
how often humans actually reach a position, how contested its move choice is,
or how far it sits from known theory. `--mode freq-novelty` adds those three
signals as an opt-in multiplier. **The default `doe` mode is unchanged** —
the plan JSONL of `plan-doe --profile tier-s` is byte-identical to v0.9.

## The score

```text
score(v) = I(v) * F(v) * N(v)

F(v) = (1 - alpha) + alpha * pop(v)                         frequency factor
       pop(v) = ln(1 + total(v)) / ln(1 + max_total)        in [0, 1]
N(v) = 1 + lambda * (branch(v) + mismatch(v) + unexplored(v)) / 3   novelty bonus
```

| signal | definition | where it comes from |
|---|---|---|
| `pop(v)` | log-scaled share of games reaching `v` vs the busiest table row | `--freq` table (`total`) |
| `branch(v)` | 1 when the position's weighted eval record keeps **≥ 2 moves** (a real choice, not a single-move recital under the active rule) | eval JSONL + active weighting |
| `mismatch(v)` | `max` over incoming edges `p --m--> v` of `abs(q(m\|p) - h(m\|p))`: book share `q` vs human share `h` of the move that reached `v` | eval JSONL + `--freq` `moves` |
| `unexplored(v)` | 1 when a frequency table is loaded and `v` has no row (`total(v) = 0`) | `--freq` table |

- Defaults: `--alpha 0.5`, `--lambda 1.0`. `--alpha 0` drops frequency,
  `--lambda 0` drops novelty; with no `--freq` table `F(v) = 1` and
  `mismatch = unexplored = 0`, so only `branch(v)` remains.
- `--mode freq-novelty` requires `--order doe` (`--order bfs` stays the raw
  layer-by-layer baseline and is refused with the new mode).
- The frontier task schema (`key`, `fen`, `ply`, `r_dag`, `priority`) is
  unchanged: `--tasks` rows still feed `frontier_todo.py` and
  `plan_shards.py` as-is; `priority` is simply the new score.

## The frequency table (`polywdl.freq.v1`)

One JSON object per line. `key` (16 hex digits) or `fen` identifies the
position; `total` is the games that reached it (sum of `moves` when omitted);
`moves` maps UCI moves to the games played from the position (optional).

```json
{"key":"463b96181691fc9c","total":65000,"moves":{"e2e4":28473,"d2d4":23145,"g1f3":7543}}
```

The table is **never committed**: it is an opt-in file read at planning time.
`scripts/make_freq_table.py` builds it from two lightweight sources:

```sh
# a frequency-scale Polyglot book (e.g. Lucas Chess GMopenings.bin)
python3 scripts/make_freq_table.py --book GMopenings.bin -o gm.freq.jsonl
# a Lichess Opening Explorer cache (JSONL with "fen" or "key" + "moves")
python3 scripts/make_freq_table.py --explorer explorer_cache.jsonl -o lichess.freq.jsonl
```

- A Polyglot book yields `total = sum of the position's weights` and
  `moves = weight per move`. GMopenings weights are game-frequency counts
  (rescaled books keep the ratios), so this is a relative popularity proxy.
- Explorer rows accept `{"fen", "moves":[{"uci","white","draws","black"}]}`
  (the `fen` form is hashed with `python-chess` when installed) or already
  keyed rows.
- A **PolyWDL WDL book is not a frequency source**: its weights are
  evaluation probabilities, not game counts.

## CLI

```sh
# default v0.9 planner (unchanged)
polywdl plan-doe evals.jsonl --profile tier-s --max-evals 500 --tasks tasks.jsonl

# frequency + novelty frontier: GMopenings-derived table, 60/40 blend
polywdl plan-doe evals.jsonl --profile tier-s --max-evals 500 \
    --mode freq-novelty --freq gm.freq.jsonl --alpha 0.5 --lambda 1.0 \
    --tasks tasks.jsonl --summary plan.json
```

```powershell
# PowerShell wave loop (same pipeline, one flag added)
.\target\release\polywdl.exe plan-doe $Master --profile tier-s --max-ply 50 `
    --max-evals 100000 --max-tasks 3000 --mode freq-novelty --freq "$Base\gm.freq.jsonl" `
    --tasks "$Base\tasks_w.jsonl" --summary "$Base\plan_w.json"
```

Stdout gains `mode=...`, `alpha=...`, `lambda=...` on the `plan-doe:` line and
a `freq: lines= records= duplicates= skipped= max_total=` line in the new
mode. The summary JSON (`polywdl.doe.v1`) adds `params.mode`,
`params.freq_alpha`, `params.novelty_lambda`, `summary.freq_records`,
`summary.freq_nodes` (DAG nodes with a table row) and `summary.branch_nodes`
(expanded nodes that keep ≥ 2 moves).

## Measured check (fixture, 48 records)

`fixtures/lichess_v02_sample.jsonl` with `--profile tier-s`, default mode
versus `--mode freq-novelty --freq` built from the closed GMopenings book
(277,015 records, `max_total` 65,000):

| run | evaluated | freq_nodes | branch_nodes | pending order (ranks 9–10) |
|---|---:|---:|---:|---|
| `doe` | 8 | 0 | 0 | `f552ee…` (r 0.2490), `1297b2…` (r 0.2210) |
| `freq-novelty` | 8 | 9 | 7 | `1297b2…`, `f552ee…` |

The two runs evaluate the same book (pure reach never changes); the
freq-novelty score reorders which frontier positions a wave asks Stockfish
for first. The default run is byte-identical to the v0.9 plan JSONL.

## What it does not do

- It does not change `build-book` weights: the `.bin` still stores SF19 WDL
  softmax probabilities, not frequency counts.
- `mismatch` is an absolute per-edge difference, not a KL divergence; `pop`
  is log-scaled and capped at 1; the three novelty terms have equal weight.
- No external database is downloaded or committed: the table is a local
  input, so its quality depends on the source you convert.

## Tests

`src/doe/freq.rs` (table parse, shares, popularity), `src/doe/config.rs`
(mode parse, score factors), `src/doe/dag.rs` (node signals, mismatch max),
`tests/freq_novelty.rs` (default mode unchanged, frequency reorder, branch
novelty reorder, CLI flags and refusals),
`scripts/test_make_freq_table.py` (book and explorer converters).
