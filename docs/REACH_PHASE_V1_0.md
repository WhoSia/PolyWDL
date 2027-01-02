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

