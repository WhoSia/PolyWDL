# Changelog

## [0.11.0] - 2027-01-02

Adaptive width/depth from real-game statistics, an append-only evaluation
ledger, and the classical opening coverage gate. Source and tooling milestone:
no `.bin` asset is attached; the existing books above stay as they are.

- **Adaptive plan** — `polywdl plan-adaptive TASKS.jsonl --stats STATS.jsonl -o TODO.jsonl`
  reads an offline Lichess Opening Explorer cache (`scripts/lichess_fetch.py`,
  `polywdl.lichess_stats.v1`) and plans every task: `P_reach = total/root_total`,
  `Ambiguity = 1 - max_share`, `VOI = P_reach * Ambiguity`; MultiPV by width
  class (core 4..8, main 2..5, rare 2, exact 1; early `ply <= 16` never below
  4), depth 10..20 from the VOI ladder; todo rows carry `multipv` and `min_depth`
  for `run_stockfish_todo.py` (which now honours a row's own `depth` too).
  Profile `profiles/adaptive_profiles.json` (`adaptive-v1`), embedded in the
  binary. See `docs/ADAPTIVE_LICHESS_STAT_V1.md`.
- **No fixed top-k cap** — new build profile `--profile adaptive` (full
  sigmoid): `top_k` none, `cutoff_delta_u 100`, `cutoff_delta_cp 10000`,
  `multipv 0` = **every PV line of a record kept** (the old code silently cut
  records to `--multipv`, default 5), `max_ply 50`. `tier-s`/`tier-m`/`tier-l`
  stay for reproduction only. Phase rules: opening/middlegame keeps the whole
  sigmoid distribution (u16 ratio compression), `pieces <= 7` is an `exact`
  single move (tablebase), `pieces == 8` is the bridge band.
- **Eval history ledger** — `polywdl history-append -o LEDGER IN...` appends
  every evaluation pass (`schema polywdl.history.v1`: key, fen, depth, knodes,
  sf_ver, source, ts, multipv, pvs) without overwriting; identical passes
  (fingerprint) collapse, anything else is kept, server and laptop ledgers
  merge losslessly. `polywdl history-materialize LEDGER -o OUT.jsonl --report R.json`
  selects the strongest pass per key and reports multi-pass agreement and cp
  spread; `--consensus` averages passes per move weighted by `depth^2 * knodes`.
- **Classical opening coverage gate** — `scripts/check_classical_coverage.py`
  walks `fixtures/classical_lines.tsv` (30 lines: Najdorf 6. Bg5/Be3/Be2/f3/h3,
  Dragon, Ruy Lopez, Italian, Scotch, Four Knights, Vienna, Caro-Kann, French,
  Scandinavian, Pirc, Modern, Alekhine, QGD/QGA/Slav, Dutch, Queen's Indian,
  King's Indian, Nimzo-Indian, English, Reti, King's Fianchetto, Nimzo-Larsen,
  Bird, London) through a book; `--evals` classifies each miss as
  `rebuild_recoverable` or `needs_eval`. Measured on the 2027-01-02 assets:
  WAVE 66 `tier-s` 0/30 lines covered, laptop rolling 5/30.
- **auto_frontier lock** — `--work/.auto_frontier.lock` (PID, live check on
  POSIX and Windows) makes a second loop on the same work directory exit 2;
  a stale lock of a dead process is replaced.
- Tests: `tests/adaptive_plan.rs`, `tests/eval_history.rs`,
  `scripts/test_check_classical_coverage.py` (incl. a tier-s vs adaptive build
  gate on `fixtures/najdorf_eval.jsonl`), lock tests in
  `scripts/test_auto_frontier.py`, row-depth test in
  `scripts/test_run_stockfish_todo.py`; the legacy summary hash guard now masks
  the crate version.

## [0.10.0] - 2027-01-02

Source and tooling milestone. No `.bin` asset is attached to this release:
the rolling laptop book stays on the `laptop-deep50-latest` release and the
server snapshot on the `server-deep50-w66-20270102` release.

- Reach-phase three-lane planning: `polywdl plan-lanes` splits the frontier
  into opening / middlegame / endgame-tunnel lanes (log reach, WDL gap
  sharpness, phase statistics), and `scripts/auto_frontier.py --policy
  reach-phase` runs the loop at a 60 / 25 / 15 budget with automatic
  redistribution of unused budget, 2-stage middlegame screening
  (`--screen-depth 10`, `--deep-depth 16`, `--promote-ratio 0.2`) and a
  build policy. See `docs/REACH_PHASE_V1_0.md`.
- Runner restart and retry: `scripts/run_stockfish_todo.py --max-retries N`
  (default 3, 0 = off) closes the engine after `TimeoutError`,
  `EngineTerminatedError` or `EngineError`, backs off 1/2/4 s, starts a fresh
  Stockfish 19 with the same Threads/Hash and retries the row; exhausted
  rows are logged and skipped, flushed records stay written.
- Windows lock retry: `auto_frontier.py` retries a locked master swap
  (`WinError` 5/32/33, `EACCES`/`EBUSY`/`EPERM`) up to 8 attempts with
  0.25-4 s backoff (`replace_retry`), so the original master and
  `master.bak` survive a failed replace.
- Tunnel task dedupe: reach-phase tunnel tasks are distinct across anchors
  (the endgame lane and `tunnels.tasks` no longer repeat a blocked position
  per anchor), and `min_pieces` follows the tunnel past the DAG `max_ply`
  cap (15 -> 14 -> ... -> 12). Tests: `tests/reach_phase.rs`,
  `scripts/test_auto_frontier.py`, `scripts/test_run_stockfish_todo.py`.
- Roadmap: ~WAVE 100 keeps the 60 % opening / 25 % middlegame / 15 %
  endgame-tunnel split (the current `reach-phase` default). WAVE 150+ moves
  to 40 % opening / 35 % core middlegame / 25 % endgame, with a deeper
  endgame tunnel.

## 1.0.0 (unreleased)

- `scripts/auto_frontier.py`: `replace_with_backup` retries a locked master
  swap (`PermissionError`, `WinError` 5/32/33, `EACCES`/`EBUSY`/`EPERM`) up to
  8 attempts with 0.25–4 s backoff (`replace_retry`), and `rotate_backup` goes
  through the same retry. The `.bak` is written first, so a replace that still
  fails leaves the original master intact. Without this a Windows lock killed
  the cycle after the merge: the state stayed on the same cycle number, the
  rerun found every wave row `already_done`, and the loop never advanced.
- Reach-phase tunnel tasks are deduplicated across anchors: the endgame lane
  and `tunnels.tasks` carry distinct blocked positions (eight anchors × beam 2
  used to be 16 duplicate rows for two positions). `min_pieces` also takes the
  tunnel tasks, so it follows the tunnel past the DAG `max_ply` cap
  (15 → 14 → … → 12) instead of freezing at the DAG minimum. Tests:
  `tests/reach_phase.rs`, `scripts/test_auto_frontier.py`.
- `scripts/run_stockfish_todo.py --max-retries N` (default 3, 0 = off): a row
  whose evaluation raises `TimeoutError`, `EngineTerminatedError` or
  `EngineError` (e.g. right after a laptop sleep) closes the engine, backs off
  1s/2s/4s, starts a fresh engine with the same Threads/Hash and retries; once
  N retries are used up the row is logged (`failed <key> after N retries: ...`)
  and skipped, flushed records stay written and the loop goes on to the next
  position. `ValueError` still fails the row at once without an engine restart.
  Tests: `scripts/test_run_stockfish_todo.py`.
- Reach-phase planning (v1.0): `polywdl plan-lanes EVAL.jsonl [--out PLAN.json]
  [--summary OUT.json]` splits the frontier into three lanes and reports phase
  statistics. `log_r` is `ln` of the book reach (log-sum-exp over the
  transposition DAG, no underflow); `gap_u` is the WDL expected-score gap of
  the best and second-best move, `sharp = 1/(1+gap/gap_scale)` and the
  middlegame lane is ordered by `ln R + ln sharp`; phases are `endgame`
  (`pieces <= endgame_pieces`, material first), `opening` (`ply <= 24`) and
  `middlegame`; the endgame tunnel is a capture-first, top-PV beam descent
  from the highest-reach middlegame anchors to `<= endgame_pieces` pieces,
  with missing (or too shallow) positions as its tasks. Summary JSON adds
  `phase_counts`, `min_pieces`, `max_ply_seen`, `lane_counts`, `tunnels`.
  `fixtures/capture_line.tsv`, `docs/REACH_PHASE_V1_0.md`.
- `scripts/auto_frontier.py --policy reach-phase`: 60/25/15 opening /
  middlegame / endgame lane budget with automatic redistribution (no wasted
  budget), lane MultiPV 5/3/2, successive halving for the middlegame lane
  (`--screen-depth 10`, `--deep-depth 16`, `--promote-ratio 0.2`; opening and
  tunnel tasks go straight to the deep depth), rolling `master.bak` before
  each replace, build policy (`--build-every-new 200`, `--build-every-cycles
  5`, final build on exit) and phase/build statistics in `state.json`
  (`phase_counts`, `min_pieces`, `lane_allocs`, `promoted`,
  `last_build_evals`, `cycle_history`). `--policy legacy` (default) and the
  `plan-doe`/`build-book` output hashes are unchanged. Child plan/build
  stdout is captured per cycle instead of flooding the console. Tests:
  `scripts/test_reach_phase.py`, `tests/reach_phase.rs`.

- Server deep-50 snapshot WAVE 66 (`server-deep50-w66-20270102`): 20,094
  positions, 31,251 entries, 500,016 B, max_ply 50, built from 32,244 Stockfish 19
  depth-14 evaluations (12,569-position seed + 19,675 new wave evaluations),
  `audit_book.py --strict` PASS. `data/server_deep50_status.json`,
  `docs/SERVER_DEEP50_W66_20270102.md`.
- `scripts/verify_status.py STATUS.json BOOK.bin [--json OUT]`: recomputes bytes,
  SHA-256, positions and entries from a `.bin` and compares them with a frontier
  status JSON; flags non-ascending keys. Tests: `scripts/test_verify_status.py`.
- `plan-doe --mode freq-novelty`: opt-in frontier score `I(v) * F(v) * N(v)` —
  a real-game frequency factor `F = (1-alpha) + alpha*popularity` from an
  optional `--freq` table (`polywdl.freq.v1`) and a novelty bonus
  `N = 1 + lambda*(branch + mismatch + unexplored)/3` (not-single-move branch
  hot spots, book-vs-human share mismatch, unexplored positions). Flags
  `--alpha 0.5`, `--lambda 1.0`. The default `doe` mode and its plan JSONL are
  byte-identical to v0.9; `--tasks` rows keep the same schema.
- `scripts/make_freq_table.py`: build the frequency table from a
  frequency-scale Polyglot book (`--book`) or a Lichess Opening Explorer JSONL
  cache (`--explorer`). Tests: `scripts/test_make_freq_table.py`.
- Summary JSON (`polywdl.doe.v1`) adds `params.mode`, `params.freq_alpha`,
  `params.novelty_lambda` and `summary.freq_records`, `summary.freq_nodes`,
  `summary.branch_nodes`. See `docs/FREQ_NOVELTY_V1_0.md`.

## 0.9.9 (unreleased)

- License: Apache-2.0 (`LICENSE` at the root, `license` in `Cargo.toml`, README).
- `profiles/worker_profiles.json` (`polywdl.workers.v1`): selectable worker routes
  `server`, `laptop`, `both` (`max_threads`, `hash_mb`, `default_limit`, `work_root`
  `Documents/PolyWDL_DATA`, `resume_safe`). `scripts/run_laptop_worker.ps1` runs one
  evaluation lease from a stockfish todo: dry run by default, `-Run` checks the
  Stockfish 19 windows pin first. `scripts/frontier_todo.py` turns `plan-doe --tasks`
  rows into runner todo rows (`multipv`, `min_depth`, priority order, ply boundary).
- `profiles/deep_profiles.json` (`polywdl.deep_profiles.v1`): `deep-40` and `deep-50`
  are the `tier-s` rule with only `max_ply` moved (40 / 50), published with their
  cost envelope (`docs/DEEP_EXPANSION_V0_9_9.md`). Defaults (`max_ply 30`, Tier
  S/M/L presets, Rust core) are unchanged.
- Tests: `scripts/test_worker_profiles.py`, `scripts/test_frontier_todo.py`.

## 0.9.8 (unreleased)

- `polywdl book-inspect BOOK.bin --fen <FEN> [--json <OUT.json>]`: the book
  entries under one position's key, with weight, probability, and whether the
  book move is legal in that position. It reports no WDL, because books do not
  store WDL.
- `polywdl check-evals <EVAL.jsonl> [--min-depth 14] [--json <OUT.json>]`: validates
  an incoming evaluation file (rejected lines, duplicate positions, depth range,
  piece counts and how many positions have 7 pieces or fewer).
- `polywdl merge-evals -o <OUT.jsonl> <IN.jsonl>...`: one record per position
  key, the deepest wins (equal depth keeps the earlier record). `build-book`
  keeps the first record per key, so merge before building.
- `plan-doe --endgame-pieces N --endgame-boost B` (default off): positions with at
  most N pieces get B times the priority. Default output is unchanged.
- `docs/JOIN_THE_WAVE.md`: how a second machine computes a slice and hands it back.
- `Move::to_uci()` writes promotions with their letter (`e7e8q`). The Wave 2
  test now includes promotions, and a new test checks promotion round-trips.

## 0.9.6 (unreleased)

- `polywdl book-diff OLD.bin NEW.bin [--json]`: positions and moves added or
  removed, top moves changed, and the mean and maximum total-variation distance
  over common positions.
- `polywdl book-report BOOK.bin [--eval EVAL.jsonl] [--json]`: book diagnostics,
  depth and MultiPV distribution of the evaluations, and tau sensitivity
  (rebuilt with `--factors`, default 0.5,2.0; 1 to 16 positive finite values).

## 0.9.5

- `polywdl grid-audit --shards <ROOT>... [--book <BOOK.bin>]`: preflight of
  grid roots and post-build check. Per root it reports manifest shards,
  verification receipts, missing and quarantined shards, task count, the `ply`
  range and tasks at `ply >= max_ply`; missing or quarantined shards, duplicate
  task keys across roots, ply-boundary tasks and unverified submissions are
  problems (exit status 2). With `--book` it rebuilds the record set to
  compare the `.bin` SHA-256 (`reproducible`) and reports the per-root yield,
  warning about zero-yield shards. See `docs/GRID_AUDIT_V0_9_5.md`.
- `shard_source::load_audit` (and `ShardArgs::load_audit`) keep an empty
  selection as an empty input instead of an error, for the audit path only.
- Tests: `tests/grid_audit.rs` (5 CLI tests).

Plain JSONL builds, `build-book --shards`, the `.bin` format and its manifest
are unchanged.

## 0.9.4

- `render_progress.py` counts frontier tasks without an ECO code (`eco: ""`)
  in the `-` bucket instead of raising IndexError, so a `--keep-order`
  frontier grid renders `grid/status.json` and `grid/PROGRESS.md`
  (`docs/PROGRESS_SPEC.md`).
- `plan-doe` no longer lists a pending task at `ply == max_ply`: `build-book`
  pass 2 stops at `max_ply`, so evaluating such a task yields no entry. The
  heap frontier now follows the same rule as no-record leaves.
- Tests: frontier progress with an empty ECO (`test_grid_tools.py`), budget
  boundary task exclusion (`tests/doe_diamond.rs`); the 18-shard Wave 2
  measurement is in `docs/WAVE2_18SHARDS_V0_9_4.md`.

Plain JSONL builds, the full (un-budgeted) frontier task list and the `.bin`
format are unchanged.

## 0.9.3

- `plan-doe --tasks <FILE>`: the pending frontier positions as task JSONL
  (`key`, `fen`, `ply`, `r_dag`, `priority`), in priority order; needs
  `--max-tasks N`. Evaluating only this frontier removes the 53.6%
  unreachable evaluations measured on the 5,573-position server set
  (`docs/FRONTIER_TASKS_V0_9_3.md`).
- `plan_shards.py --keep-order` keeps the input order (frontier tasks) and
  accepts queue rows without `eco`.
- A test pins the official Windows sf_19.exe hash in `profiles/engine_pins.json`.

Plain JSONL builds are unchanged.

## 0.9.2

- `build-book --shards --quarantine-contributor`: one spot-check mismatch leaves
  out all shards of that handle; `spot-check verify` records it in `grid/failed/`.
- A record must now name the contributor of its submission file.
- `engine.sha256` may be a `{platform: hash}` map; `profiles/engine_pins.json`
  and `plan_shards.py --engine-pins` for the official sf_19 binaries.

Plain JSONL builds are unchanged.

## 0.9.1

- `polywdl spot-check plan|verify`: commit-reveal, seeded ply-stratified draw
  (1-2%) and re-evaluation of suspicious positions.
- `build-book --shards` quarantines failing shards instead of stopping;
  `--require-spot-check`; `sources.spot_check` and `sources.quarantined`.
- `scripts/commit_submission.py` and `scripts/spot_recheck.py`.

Plain JSONL builds are unchanged.

## 0.9.0

- `polywdl plan-doe`: drop-out expansion priority queue over an eval JSONL
  stream. `I(v) = R_dag(v) * B / C * gamma^ply` with the SF19 bench costs
  (d14/d16/d18), `--b`, `--gamma`, `--c`, `--order doe|bfs`, `--max-evals`,
  `--max-tasks`; plan JSONL (`-o`) and summary JSON (`--summary`, schema
  `polywdl.doe.v1`).
- Transposition DAG reach merge: one node per Polyglot key, `R_dag` is the
  normalized sum over all book paths; an already evaluated key is reused at
  cost 0 (`evaluated_keys`) by propagating the delta through its edges; a
  same-key edge on another ply (repetition) is skipped.
- Tier S / M / L presets (`profiles/tier_profiles.json`, `polywdl tiers`)
  and `--profile tier-s|tier-m|tier-l` for `plan-doe` and `build-book`;
  new `--top-k N` cap (cap counts in `truncation.cap_only`, `params.top_k`).
- `docs/V0_9_DOE_AND_TIERS.md` guide and `docs/DOE_DAG_V09_BENCHMARK.md`
  (DOE vs BFS on the pinned SF19 eval set, Tier vs GMopenings).

Builds without `--top-k` and the default profiles are byte-identical to 0.8.

## 0.8.0

- `polywdl close`: reachability closure and normalization of any book
  (drops unreachable keys and illegal moves, merges duplicate moves,
  rescales sums above 65,535 to 65,000, sorts entries).
- `polywdl book-stats`: branching, Shannon entropy, depth and reachability
  diagnostics, text and JSON. `build-book` prints the same `stats:` line and
  a `truncation:` line (Δu / Δcp cutoff, short MultiPV).
- `--profile balanced|sharp|wide|tournament` for `build-book`; the profile
  name and truncation counts are recorded in the manifest.
- `scripts/bench_vs_gmopenings.py` head-to-head benchmark and
  `docs/BENCH_VS_GMOPENINGS.md`; first pinned Stockfish 19 real build.
- A unit test pins the `sf_19` WDL coefficients against `src/uci.cpp`.

Plain JSONL builds and their `.bin` output are unchanged (balanced is the
default).

## 0.7.0

- `build-book --shards <ROOT>` reads verified grid shards.
- `--source-mode pinned-only` (default) or `pinned-plus-lichess-prior`;
  `--selected-out` writes the chosen records.
- The manifest and sidecar gain a `sources` object for shard input.

Plain JSONL builds and their `.bin` output are unchanged.

## 0.6.0

- Volunteer compute grid, design and tools only: shard planner, record schema,
  verifier, progress report and an opt-in worker stub. No shards are published.
- Design (not implemented) of `build-book` source modes.

`build-book` and the `.bin` output are unchanged.

## 0.5.0

- The Stockfish runner writes `<out>.engine.json` and refuses mixed runs.
  Results made by 0.4.0 have no sidecar and cannot be resumed.
- `coverage` reports the moves removed by the cutoff.
- `scripts/compare_multipv.py` and a MultiPV 5/8/10 measurement.

Defaults and `.bin` output are unchanged.

## 0.4.0

- `scripts/run_stockfish_todo.py`: evaluates the Stockfish queue into
  Lichess-schema JSONL, with resume.
- `coverage`: shows which opening seeds survive into a `.bin` and why not.

Book building and the existing commands behave as before.

## 0.3.0

- `seed-openings` and `plan-stockfish`: opening seeds from
  `lichess-org/chess-openings`, joined with the Lichess eval DB.
- `build-book --sidecar`: optional `<book>.bin.polywdl.json` (schema v1).
- Fix: castling PV moves in UCI_Chess960 form (`e1h1`) were dropped as
  illegal. Books built from real Lichess data can differ from 0.2.0.
- Tests pinning the SF19 `Δu` and Lichess win-percent centipawn equivalences.

The `.bin` format and the existing commands are unchanged.

## 0.2.0

- Streaming `build-book` with BFS pruning and a SHA-256 manifest.
