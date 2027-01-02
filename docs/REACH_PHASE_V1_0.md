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

