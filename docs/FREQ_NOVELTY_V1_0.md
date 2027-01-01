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

