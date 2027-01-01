# v0.9.9: deep expansion past the opening boundary — `deep-40`, `deep-50`

The opening building default stays `max_ply = 30`: all published Tier presets
and the Rust default (`DEFAULT_MAX_PLY`) are untouched. `profiles/deep_profiles.json`
(schema `polywdl.deep_profiles.v1`) publishes two recipes that move **only**
`max_ply`, so the existing CLI already runs them:
`--profile tier-s --max-ply 40` (or `50`).

| profile | base rule | tau | Δu | Δcp | top-k | MultiPV | eval depth | max_ply | extra plies |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `deep-40` | `tier-s` | 1.0 | 1.5 | 150 | 2 | 5 | 14 | **40** | 10 |
| `deep-50` | `tier-s` | 1.0 | 1.5 | 150 | 2 | 5 | 14 | **50** | 20 |

`build-book` and `plan-doe` take both flags; an explicit `--max-ply`
overrides the profile's 30. The rule stays `tier-s` because depth grows
exponentially: the default balanced rule keeps 3.88 moves per position on the
Q300 set (10,036 entries / 2,585 positions), `tier-s` keeps 1.602.

## Cost envelope (planning estimate, not a measured deep build)

Growth for `k` extra plies is `(mean_kept x (1 - dedup))^k`: `mean_kept` 1.602
measured for `tier-s` on the Q300 5,573-eval set (preset expectation 1.692),
transposition dedup assumed 0% (high end) to 30% (low end) — dedup past ply
30 is not measured. Time uses the Q300 wall rate 0.7398 s per SF19 depth-14
evaluation (0.683 s engine).

| profile | extra plies | multiplier | from the Q300 2,585-position book | wall hours | from the Tier S 295k target |
|---|---:|---:|---:|---:|---:|
| `deep-40` | 10 | 3.1x – 111x | 8.1k – 288k positions | 1.7 – 59 h | 0.93M – 32.8M positions |
| `deep-50` | 20 | 9.9x – 12,395x | 25.6k – 32.0M positions | 5.3 – 6,584 h | 2.9M – 3.66B positions |

So `deep-40` is a feasible full extension of the current book, while
`deep-50` is only sensible as budgeted waves: `plan-doe` emits frontier tasks
in priority order, and `--max-evals` / `--max-tasks` cap each wave. Midgame
positions can cost more nodes than opening positions, so treat the hours as a
lower bound.

## The wave loop (laptop as the worker)

Run from the repo root; data lives under `%USERPROFILE%\Documents\PolyWDL_DATA`.

```powershell
$D = "$env:USERPROFILE\Documents\PolyWDL_DATA"
$P = ".\target\release\polywdl.exe"

# 1) plan the next wave at the deeper boundary and export its frontier tasks
& $P plan-doe "$D\evals.jsonl" --profile tier-s --max-ply 40 --max-evals 500 `
    --max-tasks 400 --tasks "$D\tasks40.jsonl" --summary "$D\plan40.json"
# 2) tasks -> runner-shaped todo (priority order, drops ply >= 40)
python .\scripts\frontier_todo.py "$D\tasks40.jsonl" -o "$D\frontier40.todo.jsonl" --max-ply 40
# 3) laptop lease: dry run first, then -Run (see docs/WORKER_PROFILES_V0_9_9.md)
.\scripts\run_laptop_worker.ps1 -Profile laptop -Todo "$D\frontier40.todo.jsonl" -Run
# 4) fold the new evals back and build the deeper book
Get-Content "$D\evals.jsonl", "$D\evals\frontier40.todo-evals.jsonl" |
    & $P build-book -o "$D\book_deep40.bin" --profile tier-s --max-ply 40
```

One-line build guide (same book, file input):

```powershell
.\target\release\polywdl.exe build-book "$env:USERPROFILE\Documents\PolyWDL_DATA\evals.jsonl" -o "$env:USERPROFILE\Documents\PolyWDL_DATA\book_deep40.bin" --profile tier-s --max-ply 40
```

## Compatibility check (Q300 5,573-eval set, `--profile tier-s`)

| build | positions | entries | max ply reached | sha256 |
|---|---:|---:|---:|---|
| `--max-ply 30` | 181 | 290 | 22 | `f3ededb1…79b5` (4,640 B) |
| `--max-ply 40` | 181 | 290 | 22 | `f3ededb1…79b5` (4,640 B) |

An eval set with no records past ply 29 gives a byte-identical book at
`--max-ply 40`; `plan-doe --profile tier-s --max-ply 40` reports `max_ply 40`
in its summary and exports tasks normally. `tier_profiles.json`,
`src/weighting.rs` and every existing test are unchanged.
