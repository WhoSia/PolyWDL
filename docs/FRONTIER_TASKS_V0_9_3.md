# v0.9.3: frontier tasks — evaluate only what the book can reach

The Q300 server merge evaluated 5,573 positions from the Lichess opening lines
(`seed-openings` queue). `build-book` pass 2 then dropped 2,988 of them (53.6%)
as unreachable: the queue held every opening-line position, but the book only
follows the kept moves (Δu ≤ 5, Δcp ≤ 150) from the start position. Measured on
that set: 84 positions sat behind a reachable parent's top-5 PV move that the
cutoff dropped, 316 were not in the parent's top-5 PV at all, and 2,588
descended from those lost branches.

`plan-doe` already expands only the kept-move DAG from the start position and
reports the unevaluated frontier as `pending`. v0.9.3 exports it as tasks:

```sh
polywdl plan-doe evals.jsonl --max-tasks 1500 --tasks tasks.jsonl --summary sum.json
python3 scripts/plan_shards.py tasks.jsonl --root newgrid --depth 14 \
    --engine-pins profiles/engine_pins.json --keep-order
```

`--tasks` writes one JSON line per pending position in plan priority order
(`key`, `fen`, `ply`, `r_dag`, `priority`), e.g.
`{"key":"1ce078d546dfb45e","fen":"rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPPNPPP/RNBQKB1R b KQkq -","ply":3,...}`.

Each row is a child of a reachable book position through a kept move, so a
shard evaluated from these tasks lands in the book (no orphan keys);
`--max-tasks` is required. `plan_shards.py --keep-order` keeps the priority
order instead of sorting by ECO, and fills `eco` with `""` for such rows.

## Measured on the Q300 5,573 set

| evaluation order | evaluated | book positions | yield | entries | engine time |
|---|---:|---:|---:|---:|---:|
| seed-queue shards (Q300) | 5,573 | 2,585 | 46.38% | 10,036 | 3,806.3 s |
| plan-doe frontier order | 2,585 | 2,585 | 100.00% | 10,036 | 1,765.5 s |

The frontier order rebuilds the same `.bin` (SHA-256 `35898a82…b8ea3`) from
2,585 records; the 2,988 unreachable records are never queued (−53.6% engine
time). The 6,996 pending positions after the 15 shards (18 mock shards of
388/389 with `--keep-order`) are all kept-move children of book positions.

## Tier S

At the measured 0.7398 s per evaluation (wall, Q300), a 295,000-position book
from 2,585 needs 292,415 frontier evaluations ≈ 60.1 h (55.5 h engine) instead
of 630,417 seed-queue evaluations ≈ 129.6 h. The 59.5 h of the Q300 report
assumed every evaluation lands in the book; the frontier planner makes that
assumption true. The plan JSONL, the summary JSON, `--order bfs`, the weights,
the `.bin` format and plain `build-book` output are unchanged.

v0.9.4: pending tasks at `ply == max_ply` are not exported (build-book pass 2
never expands them, so they can add no entry); see `docs/WAVE2_18SHARDS_V0_9_4.md`.
