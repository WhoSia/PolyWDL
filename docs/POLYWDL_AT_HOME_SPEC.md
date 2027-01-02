# PolyWDL@home — zero-server contributor compute

Status: **design specification (v1, for implementation)**. No @home code exists yet.
Readers: the implementer (Claude) of the MVP (§9) and the maintainer who runs it.
Related: `docs/CONTRIBUTING_COMPUTE.md` (grid invariants a–e), `docs/SHARD_SCHEMA.md`,
`docs/SPOT_CHECK.md`, `docs/PROGRESS_SPEC.md`, `docs/WORKER_PROFILES_V0_9_9.md`, `AGENTS.md`.

**One line.** Anyone with the official Stockfish 19 binary runs one command, leases one
deterministic 201–400 position shard, evaluates it single-threaded, submits the runner
output as a commit-reveal bundle, the maintainer re-evaluates a deterministic 2 % draw,
and verified shards flow into `history-append → history-materialize → build-book`.
Server cost: **$0**. Transport: GitHub Issues, pull requests and Releases only.

## 1. Principles (hard)

| # | Rule |
|---|---|
| P1 | **$0, no server.** No paid host, database, bot or scheduler daemon. State is files in git; Issues carry talk, PRs carry small metadata and per-shard submissions, Releases carry books and merged ledgers. Everything must work from a laptop and the repository alone. |
| P2 | **Single `main`.** Every state change is an additive commit or PR on `main`; no long-lived branches, no force-push. A shard manifest is never regenerated in place (`plan_shards.py` refuses when one exists). |
| P3 | **Pure engine canon.** Weights come from pinned Stockfish evaluations only: `beta = 0.0`, adaptive `tau = 5.0`, `--profile adaptive --max-ply 50`. Lichess Masters / persaperturas are an exploration map only; a `lichess_cloud` record is a prior and never replaces a `pinned_sf` record. |
| P4 | **Stockfish 19 only.** `profiles/engine_pins.json`: `Stockfish 19`, version `19`, windows `45bc8e4969147db9c2eb533810637994619bff0eacc81ccfd9854394901bcbd0`, linux `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`. The manifest pins both builds with `--engine-pins profiles/engine_pins.json`. Any other binary (`20 dev`, another hash) is refused; versions are never mixed. |
| P5 | **License boundary.** Code, schemas and docs are `Apache-2.0`. Stockfish is `GPL-3.0`: the repo never holds its source or a binary; the worker executes a binary the contributor already has and records its SHA-256. Per-shard submissions (≤ 400 positions, ≤ 2 MiB) are append-only PR payloads like the existing grid (invariant e). Merged ledgers (`eval_history.jsonl`, `master.jsonl`) and `.bin` books never enter git — Releases only (`*.bin` is already gitignored). |
| P6 | **Opt-in only** (invariant d). Dry run by default; `--run` starts the engine. No download, install, telemetry, background service or automatic upload. `--threads 1` is mandatory so every value can be reproduced. |

## 2. Reused building blocks (do not rewrite)

| Existing | Reused as |
|---|---|
| `scripts/plan_shards.py` | Splits a queue or `plan-doe --tasks` rows into deterministic shards of 201–400 (`MAX_SHARD 400`, order `(eco, ply, key)` or `--keep-order`); writes `tasks/shards/manifest.json` (`polywdl.shards.v1`: engine pin, params `depth`/`multipv`/`lichess_min_depth`/`lichess_min_mpv`, per-shard `id`, `file`, `count`, `sha256`, `eco`). Called with `--root at_home --engine-pins profiles/engine_pins.json --depth 14`. |
| `scripts/grid_common.py` | Path helpers, `read_json(l)`, `sha256_file`, `pins()`, `parse_time` (zone required), `HANDLE` `[A-Za-z0-9-]{1,39}`. Its `TTL` (48 h) stays for the legacy grid; @home keeps its own 24 h lease. |
| `scripts/commit_submission.py` | `commit` / `reveal --root at_home`: `commitment = SHA-256(nonce "\n" file)`, nonce in `grid/work/<stem>.nonce`, public `grid/commits/<stem>.json`, reveal `grid/reveals/<stem>.nonce`. |
| `scripts/run_stockfish_todo.py`, `uci_records.py`, `engine_meta.py` | The runner: todo row `{key, fen, ply, multipv, min_depth}` → one Lichess-schema record `{"fen", "evals":[{"pvs":[{"cp"\|"mate", "line"}], "knodes", "depth"}]}`, resumed by key, plus sidecar `<out>.engine.json` (`polywdl.engine.v1`: `identity {script_version, command[sha256:…], threads, hash_mb, depth[], multipv[]}`, `engine {name, version}`, `runs[]`). |
| `scripts/worker_stub.py`, `worker_loop.py`, `verify_shard.py`, `spot_recheck.py`, `shard_checks.py`, `schemas/eval_shard_v1.json` | The v0.6 `polywdl.eval_shard.v1` grid for maintainer shards and `build-book --shards`. Unchanged; @home is a thin separate layer because the ledger input is runner output. |
| `scripts/render_progress.py`, `run_laptop_worker.ps1`, `profiles/worker_profiles.json` | Legacy progress (48 h TTL) and the dry-run-first, pin-verdict pattern the new worker copies; profiles stay the maintainer's own machine caps. |
| `polywdl history-append` / `history-materialize`, `build-book`, `audit_book.py`, `check_classical_coverage.py` | Merge path (§9). `history-append` accepts runner lines (`{fen, evals}`) as they are. |

## 3. Layout (root `at_home/`)

```text
at_home/tasks/shards/manifest.json             polywdl.shards.v1                git (maintainer)
at_home/tasks/shards/sNNNN.jsonl               key, fen, ply, eco               git (maintainer)
at_home/grid/claims/sNNNN.<handle>.json        lease, 24 h                      git (PR / maintainer)
at_home/grid/commits/sNNNN.<handle>.json       commitment                       git (PR / maintainer)
at_home/grid/reveals/sNNNN.<handle>.nonce      nonce                            git (PR / maintainer)
at_home/grid/submissions/sNNNN.<handle>.jsonl  runner output, byte-identical    git (PR)
at_home/grid/submissions/sNNNN.<handle>.meta.json   polywdl.at_home_submission.v1  git (PR)
at_home/grid/submissions/sNNNN.<handle>.engine.json runner sidecar, as written  git (PR)
at_home/grid/verified/sNNNN.json               polywdl.at_home_receipt.v1       git (maintainer only)
at_home/grid/failed/sNNNN.<handle>.json        mismatch record                  git (maintainer only)
at_home/grid/spot_checks/sNNNN.json            draw plan + seed (audit trail)   git (maintainer only)
at_home/contributors.json                      opt-in public registry           git (PR / maintainer)
at_home/grid/work/                             local checkpoints                never git
docs/LEADERBOARD.md, docs/leaderboard.json     generated ranking                git (maintainer)
```

- Every `grid_common`-based script runs with `--root at_home`; paths keep the existing
  `grid/<kind>/<shard>.<handle>.<ext>` shape. `.gitignore` gains `at_home/grid/work/`.
- Only the maintainer writes `verified/`, `failed/`, `spot_checks/`. A PR touching those
  or `at_home/tasks/` is rejected unread (the rule `docs/SPOT_CHECK.md` already states).
- Size ceilings, checked **before** parsing: `.jsonl` ≤ 2 MiB and ≤ 400 lines;
  `.meta.json` / `.engine.json` ≤ 16 KiB; no symlinks; regular files only.
- Sizes here stay git-sized: a 400-position shard is a few hundred KiB. When a wave grows
  past ~50 shards, its queue moves to a Release asset (`queue-wNN.zip`) and git keeps only
  the manifest hashes; the layout above does not change.
