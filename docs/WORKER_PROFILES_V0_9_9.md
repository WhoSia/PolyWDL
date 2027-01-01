# v0.9.9: worker profiles — the laptop as a routable evaluation worker

The server factory keeps its own limits; the laptop can now take small
evaluation leases beside it. Nothing in the core changed: the routing table is
`profiles/worker_profiles.json` (schema `polywdl.workers.v1`) and
`scripts/run_laptop_worker.ps1` reads it.

## Profiles (`profiles/worker_profiles.json`)

| profile | `max_threads` | `hash_mb` | `default_limit` | `work_root` | `resume_safe` |
|---|---:|---:|---:|---|---|
| `server` | 8 | 512 | 200 | `Documents/PolyWDL_DATA` | true |
| `laptop` | 2 | 64 | 40 | `Documents/PolyWDL_DATA` | true |
| `both` | 2 | 64 | 40 | `Documents/PolyWDL_DATA` | true |

- A profile is a **ceiling**: `-Threads` and `-Hash` may only lower
  `max_threads` and `hash_mb`; `default_limit` is the lease size used when
  `-Limit` is not given. Pass `-Threads 1` when a single-thread record is
  wanted (reproducible values).
- `laptop` is the 1-2 thread route: 40 positions per lease, 64 MB hash — a
  short batch with thermal and battery headroom. Leases are resumable: the
  runner appends every record and skips finished keys, so the same command
  continues where the last lease paused.
- `both` means both machines work one queue: on this machine it uses the
  laptop caps and prints the server route (`routes.server`: 8 threads,
  512 MB, 200 positions) for the server's own command. Give each machine its
  own `-Name` (or its own todo file) so the result files stay one engine
  configuration each.
- `work_root` is relative to the user's home: the helper resolves
  `Documents/PolyWDL_DATA` to `%USERPROFILE%\Documents\PolyWDL_DATA` and keeps
  results in `evals\` below it.

## Helper (`scripts/run_laptop_worker.ps1`)

Dry run by default (an explicit `-DryRun` is accepted too): it prints the
resolved profile, limits, paths, the engine pin verdict and the exact
command, and starts or writes nothing. Only `-Run` hashes the engine and
compares it with `profiles/engine_pins.json` `sha256.windows` (official
Stockfish 19), then calls `scripts/run_stockfish_todo.py`.

```powershell
# dry run
.\scripts\run_laptop_worker.ps1 -Profile laptop -Todo frontier40.todo.jsonl

# a lease: engine from STOCKFISH_PATH, or pass -Engine <path>
$env:STOCKFISH_PATH = 'C:\path\to\sf19\stockfish-windows-x86-64-avx2.exe'
.\scripts\run_laptop_worker.ps1 -Profile laptop -Todo frontier40.todo.jsonl -Run
```

| option | default | meaning |
|---|---|---|
| `-Profile laptop\|server\|both` | `laptop` | route from `profiles/worker_profiles.json` |
| `-Todo FILE` | required | `stockfish_todo` JSONL (`key`, `fen`, `ply`, `multipv`, `min_depth`) |
| `-Run` / `-DryRun` | dry run | `-Run` checks the pin and starts the runner |
| `-Limit N` | profile `default_limit` | positions in this lease (`--limit`) |
| `-Threads N`, `-Hash MB` | profile caps | lowered, never raised above the profile |
| `-Name STEM` | todo stem + `-evals` | result file `evals\<STEM>.jsonl` |
| `-Engine PATH` | `$env:STOCKFISH_PATH` | must hash to the windows SF19 pin with `-Run` |
| `-WorkRoot DIR` | `%USERPROFILE%\Documents\PolyWDL_DATA` | override the profile's `work_root` |
| `-Python CMD` | `python` | interpreter with `chess` installed |

Output: `<work_root>\evals\<STEM>.jsonl` plus the runner's sidecar
`<STEM>.jsonl.engine.json`. The script never downloads or installs an engine;
it only runs the file it is given.

## From frontier tasks to a todo

`plan-doe --tasks` rows carry `key`, `fen`, `ply`, `r_dag`, `priority`; the
runner also needs `multipv` and `min_depth`. `scripts/frontier_todo.py` fills
them, keeps the plan priority order and drops tasks at `ply >= max_ply`.

```powershell
# 1) deep wave tasks at the deeper boundary (see docs/DEEP_EXPANSION_V0_9_9.md)
.\target\release\polywdl.exe plan-doe evals.jsonl --profile tier-s --max-ply 40 `
    --max-evals 500 --max-tasks 400 --tasks tasks40.jsonl --summary plan40.json
# 2) runner-shaped todo
python .\scripts\frontier_todo.py tasks40.jsonl -o frontier40.todo.jsonl --max-ply 40
# 3) laptop lease (dry run first, then -Run)
.\scripts\run_laptop_worker.ps1 -Profile laptop -Todo frontier40.todo.jsonl
```

## Grid shards

The same caps map to the v0.6 grid worker when a shard grid root is used
instead of a todo (`docs/CONTRIBUTING_COMPUTE.md`): `--threads 1..2 --hash 64
--max-shards 1 --max-minutes 30 --root $env:USERPROFILE\Documents\PolyWDL_DATA\grid`
— dry run without `--run`, submitted files under `grid\submissions\`.

## Tests

`scripts/test_worker_profiles.py` checks the three profiles and their fields,
the laptop ceiling beside the server, the `both` routes, the deep-profile
recipes, the untouched `DEFAULT_MAX_PLY = 30` in `src/weighting.rs`, and the
helper text (dry-run gate before any write, pin check before the run).
