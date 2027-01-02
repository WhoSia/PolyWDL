# Reach-phase planning (v1.0): three lanes, successive halving, endgame tunnel

`plan-doe` ranks the whole frontier by one score. On the deep-50 master that
score stayed in the middlegame: every cycle spent its budget on shallow
middlegame branches, no frontier position ever had `<= 12` pieces (so
`--endgame-boost` never fired), there was no phase statistic to see this, the
book was rebuilt every cycle, and a broken merge could overwrite the master.
This guide describes the v1.0 additions:

- `polywdl plan-lanes` — log reach, sharpness, phases, the endgame tunnel and
  three task lanes (`opening`, `middlegame`, `endgame`).
- `scripts/auto_frontier.py --policy reach-phase` — a 3-lane budget split,
  2-stage depth (screen then promote), a rolling `master.bak`, a build policy
  and phase statistics in `state.json`.

The default `plan-doe`, `build-book` and `--policy legacy` behaviour is
unchanged; `tests/reach_phase.rs` pins the default output hashes.

## `polywdl plan-lanes`

```sh
polywdl plan-lanes master.jsonl --out lanes.json --summary lanes.summary.json \
    --mode freq-novelty --freq gm.freq.jsonl \
    --max-ply 50 --endgame-pieces 12 --endgame-max-ply 120 --endgame-boost 2.0 \
    --gap-scale 1.0 --tunnel-anchors 8 --tunnel-beam 2 --tunnel-min-depth 0 \
    --max-tasks 500
```

It reads the eval master JSONL and runs the v0.9 DAG expansion (same
`--mode`, `--freq`, `--alpha`, `--lambda`, `--depth`, `--multipv` and ply-rule
flags as `plan-doe`), then adds:

| Flag | Default | Meaning |
|---|---:|---|
| `--gap-scale` | 1.0 | scale (WDL `u` points) of `sharp = 1/(1+gap/scale)` |
| `--tunnel-anchors` | 8 | highest-reach middlegame nodes to tunnel from |
| `--tunnel-beam` | 2 | tunnel beam width (paths kept per ply) |
| `--tunnel-min-depth` | 0 | records shallower than this become re-evaluation tasks (0 = off) |
| `--tunnel-max-steps` | 128 | tunnel step cap from one anchor |
| `--tunnel-max-tasks` | 0 | tunnel task cap over all anchors (0 = no cap) |
| `--max-tasks` | 500 | most tasks kept in each lane list |

### Reach in log space

`R(s)` is the book reach probability: the sum over every book path from the
start position of the product of the kept-move probabilities `q(m|p) =
weight / quant_sum` (the WDL softmax of `weighting.rs`). `plan-lanes` merges
paths with `log_sum_exp` while walking the DAG in `(ply, key)` order, so
`log_r(s) = ln R(s)` stays finite for a deep node whose linear product
underflows to 0 (`log_reach` in `src/reach.rs`).

### Gap, sharpness and the reach x sharpness score

`gap(s)` is `u(top1) - u(top2)` of the position's stored eval record in WDL
expected-score points (`u = 100 * (W + D/2)`, SF19 model); `None` for a
single-candidate (forced) move. A small gap is a sharp contest:

```text
sharp(s) = 1 / (1 + gap(s) / gap_scale)      # 0 for a forced move
score(s) = ln R(s) + ln sharp(s)             # -inf when sharp is 0
```

For a pending (unevaluated) task the gap of its **parent** — the evaluated
position whose kept move created it — is used: the decision that produced the
child was sharp or forced.

### Phases

`Phase::classify(ply, pieces, endgame_pieces)` checks material first, then ply:

| Phase | Rule |
|---|---|
| `endgame` | `pieces <= endgame_pieces` (default 12) |
| `opening` | otherwise, `ply <= 24` |
| `middlegame` | otherwise |

The summary counts every unique DAG node by phase (`phase_counts`), and
reports `min_pieces` and `max_ply_seen`.

### Endgame tunnel

The tunnel is a beam descent from a high-reach **anchor** — an evaluated
middlegame node (`ply > 24`, `pieces > endgame_pieces`), highest `log_r`
first:

1. Children of a node are the kept weighted moves, ordered **capture first**
   (the move lowers the piece count), then higher weight (the top PV), then
   lower move code.
2. The beam keeps the `--tunnel-beam` lowest-material paths of each ply.
3. A path reaching `pieces <= endgame_pieces` wins: `reached: true`, and
   `path` is that FEN chain.
4. A position **not in the master** stops its path. A position whose record is
   shallower than `--tunnel-min-depth` also stops (reason `shallow`: a
   re-evaluation candidate). The deepest blocked positions, at most `beam`,
   become the tunnel `tasks`.
5. Positions already in the master are walked through (`in_master`), never
   re-tasked unless shallow.

### Output

`--out PLAN.json` (`polywdl.lanes.v1`):

```json
{"schema":"polywdl.lanes.v1","tool":"polywdl","version":"...",
 "summary":{...},
 "lanes":{"opening":[...],"middlegame":[...],"endgame":[...]},
 "tunnels":[{"anchor_key":"...","anchor_ply":25,"anchor_pieces":19,
             "anchor_log_r":-8.5,"reached":true,
             "path":[{"key":"...","fen":"...","ply":25,"pieces":19,
                      "mv":null,"capture":false,"log_r":-8.5}],
             "tasks":[{"key":"...","fen":"...","ply":36,"pieces":13,
                       "reason":"missing","log_r":-12.8}]}]}
```

One lane task: `key` (16 hex, same as `plan-doe --tasks`), `fen`, `ply`,
`pieces`, `phase`, `lane`, `source` (`frontier` | `tunnel` | `shallow`),
`log_r`, `r`, `gap_u`, `sharpness`, `score`, `priority` (the `plan-doe`
score), `anchor_key`.

Lane order:

- **opening** — frontier tasks with `ply <= 24`, by `plan-doe` priority
  (frequency/novelty weighted when `--mode freq-novelty`).
- **middlegame** — frontier tasks `ply > 24` and `pieces > endgame_pieces`,
  by `score` (reach x sharpness).
- **endgame** — tunnel tasks first (anchor reach order), then endgame
  frontier tasks by priority.

`--summary SUMMARY.json` is the same `summary` object with `params`:

```json
{"phase_counts":{"opening":48,"middlegame":25,"endgame":21},
 "min_pieces":11,"max_ply_seen":47,"nodes":94,"evaluated":47,
 "pending_tasks":47,"lane_counts":{"opening":23,"middlegame":13,"endgame":11},
 "tunnels":{"anchors":3,"reached":3,"tasks":0},
 "max_ply":50,"endgame_pieces":12,"gap_scale":1.0,
 "tunnel_anchors":3,"tunnel_beam":2,"tunnel_min_depth":0}
```

## `auto_frontier.py --policy reach-phase`

`--policy legacy` (the default) is the v0.9.8 loop: `plan-doe --mode
freq-novelty`, one depth, rebuild every cycle. `--policy reach-phase` runs
one `plan-lanes` per cycle and then:

### 3-lane budget

| Lane | Share | MultiPV | Depth |
|---|---:|---:|---|
| `opening` | 60 % | 5 | `--deep-depth` |
| `middlegame` | 25 % | 3 | `--screen-depth`, then promote |
| `endgame` (tunnel tasks first) | 15 % | 2 | `--deep-depth` |

`allocate_budget` splits the cycle `limit` (the same adaptive limit as the
legacy loop) by share, never gives a lane more than its task count, and hands
every unused part to the lanes that still have tasks (largest remainder
first, lane order on ties) — no budget is wasted while any task remains.

### 2-stage depth (successive halving)

A middlegame task is first evaluated at `--screen-depth` (default 10). The
top `--promote-ratio` share of the screened tasks by plan `score` (ceiling,
at least one) is evaluated again at `--deep-depth` (default 16). `merge-evals`
keeps the deepest record per key, so the promotion replaces the screen record.
Opening and tunnel tasks are few and high value, so they go straight to the
deep depth. `--screen-depth 0` is the single depth mode: every lane at
`--deep-depth`, no promotion.

### Safety and cost

- **`master.bak`** — before `master` is replaced, the current master is
  copied to `master.bak` (one rolling backup). A staged merge shorter than the
  master is refused (a merge only adds or replaces records), and the backup
  is restored if the replace fails.
- **Build policy** — `--build-every-new` (default 200 new positions) and
  `--build-every-cycles` (default 5) avoid a full `build-book` every cycle.
  When the loop stops (stop file, cycle cap, evaluation budget, empty
  frontier) a dirty master is always built: the final `.bin` is never stale.
- **Quiet console** — plan/build stdout is captured per cycle
  (`cycleNNNN/plan.stdout`, `build.log`); only the last line is printed.

### `state.json`

Alongside `cycles`, `total_evals` and `limit`:

| Key | Meaning |
|---|---|
| `phase_counts` | DAG nodes by phase of the last plan |
| `min_pieces`, `max_ply_seen` | material / depth bounds seen by the last plan |
| `lane_allocs`, `lane_counts` | tasks granted per lane / available per lane |
| `tunnels` | anchors, reached, tasks of the last plan |
| `promoted`, `promoted_last` | cumulative / last-cycle promoted middlegame tasks |
| `last_build_evals` | master positions at the last `build-book` |
| `evals_since_build`, `cycles_since_build` | build counters |
| `cycle_history` | last 20 cycle summaries (alloc, evaluated, new, promoted, built, phases) |

