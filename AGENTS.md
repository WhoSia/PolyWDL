# AGENTS.md — PolyWDL thin router

Read this first, then only the file your task needs. This is a **public**
repository: never add personal paths, hostnames, account names, internal IDs,
or secrets.

## Where things are

- Design, math, format contract, v0.1: `docs/DESIGN_V0_1.md`
- v0.2 `build-book` guide, manifest schema, verification: `docs/BUILD_LICHESS_V0_2.md`
- Overview and confirmed build defaults: `README.md`
- v0.3 seeds, Stockfish plan, sidecar: `docs/SEED_AND_PLAN_V0_3.md`
  (`src/san.rs`, `openings.rs`, `plan.rs`, `plan_json.rs`, `sidecar.rs`,
  `cli_openings.rs`; history in `CHANGELOG.md`)
- v0.4 Stockfish runner and coverage: `docs/RUNNER_AND_COVERAGE_V0_4.md`
  (`scripts/run_stockfish_todo.py`, `uci_records.py`, `src/coverage.rs`,
  `cli_coverage.rs`)
- v0.5 engine sidecar (`scripts/engine_meta.py`), MultiPV data:
  `docs/MULTIPV_COMPARISON.md`
- v0.6 compute grid: `docs/CONTRIBUTING_COMPUTE.md`, `SHARD_SCHEMA.md`,
  `PROGRESS_SPEC.md`, `BUILD_SOURCE_MODES.md`,
  `scripts/plan_shards.py`, `verify_shard.py`, `worker_stub.py`
- v0.7 shard input: `src/shard_*.rs`, `json*.rs`, `cli_shards.rs`,
  `tests/shard_*.rs`, `scripts/test_shard_build.py`
- v0.8 closure, diagnostics, profiles and benchmark:
  `docs/V0_8_CLOSURE_AND_PROFILES.md`, `docs/BENCH_VS_GMOPENINGS.md`,
  `src/closure.rs`, `book_stats.rs`, `profile.rs`, `cli_v08.rs`,
  `scripts/bench_vs_gmopenings.py`, `scripts/test_bench_vs_gmopenings.py`
- v0.9 drop-out expansion, DAG reach merge, Tier presets:
  `docs/V0_9_DOE_AND_TIERS.md`, `docs/DOE_DAG_V09_BENCHMARK.md`,
  `src/doe/` (`config`, `heap`, `dag`, `evalmap`, `expand`, `report`, `tier`),
  `src/cli_doe.rs`, `profiles/tier_profiles.json`, `tests/doe_diamond.rs`,
  `tests/cli_plan_doe.rs`
- v0.9.1 spot-check and quarantine: `docs/SPOT_CHECK.md`, `src/audit_*.rs`,
  `shard_{collect,quarantine,report,tasks}.rs`, `cli_audit*.rs`,
  `scripts/commit_submission.py`, `spot_recheck.py`, `test_spot_check.py`
- v0.9.2 contributor ban and engine pins: `src/shard_ban.rs`,
  `profiles/engine_pins.json`, `tests/shard_ban.rs`, `tests/engine_pins.rs`
- v0.9.3 frontier tasks: `docs/FRONTIER_TASKS_V0_9_3.md`, `plan-doe --tasks`,
  `scripts/plan_shards.py --keep-order`, `scripts/test_plan_shards.py`
- v0.9.4 frontier boundary and ECO-less progress: `docs/WAVE2_18SHARDS_V0_9_4.md`,
  `scripts/render_progress.py`, `src/doe/expand.rs`
- Rust core: `src/` — `wdl.rs`, `weighting.rs`, `fen.rs`, `zobrist.rs`,
  `zobrist_table.rs` (generated), `polyglot.rs`, `book.rs`, `eval.rs`,
  `movegen.rs`, `build.rs`, `sha256.rs`, `main.rs`
- Python tools: `scripts/audit_book.py`, `scripts/test_audit_book.py`,
  `scripts/verify_with_python_chess.py`, `scripts/make_move_vectors.py`,
  `scripts/make_build_fixture.py`
- Fixtures / tests: `fixtures/zobrist_vectors.tsv`,
  `fixtures/move_vectors.tsv`, `fixtures/sample_eval.jsonl`,
  `fixtures/lichess_v02_sample.jsonl`, `tests/roundtrip.rs`,
  `tests/movegen_vectors.rs`, `tests/build_book.rs`

## Commands

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
python3 scripts/test_audit_book.py
python3 scripts/test_bench_vs_gmopenings.py
cargo run --release -- build-book fixtures/lichess_v02_sample.jsonl -o /tmp/book.bin --profile sharp
cargo run --release -- plan-doe fixtures/lichess_v02_sample.jsonl --max-evals 5 --max-tasks 2 -o /tmp/plan.jsonl
cargo run --release -- plan-doe fixtures/lichess_v02_sample.jsonl --order bfs --profile tier-s
cargo run --release -- tiers --json
cargo run --release -- build-book fixtures/lichess_v02_sample.jsonl -o /tmp/tier_s.bin --profile tier-s
cargo run --release -- book-stats /tmp/book.bin
cargo run --release -- close /tmp/book.bin -o /tmp/closed.bin
cargo run --release -- build-sample fixtures/sample_eval.jsonl -o /tmp/sample.bin
cargo run --release -- build-book fixtures/lichess_v02_sample.jsonl -o /tmp/book.bin
python3 scripts/audit_book.py /tmp/book.bin --strict
python3 scripts/verify_with_python_chess.py --book /tmp/book.bin  # pip install chess
```

## Invariants (do not break)

1. The `.bin` is standard, spec-pure Polyglot: 16-byte big-endian `>QHHI`,
   keys ascending, weights descending within a key, `learn = 0`,
   `weight >= 1`, per-position sum ≤ 65,535 (PolyWDL emits 65,000), castling
   `e1h1` / `e1a1` / `e8h8` / `e8a8`. No consumer-specific workarounds.
2. Production defaults in `src/weighting.rs`: tau 1.0, cutoff Δu ≤ 5.0 AND
   Δcp ≤ 150, beta 0.0, MultiPV 5, max_ply 30, quant sum 65,000. The best
   move is never dropped; ties break on the lower move code.
3. `src/zobrist_table.rs` is generated from python-chess
   `POLYGLOT_RANDOM_ARRAY` — never hand-edit. The hash must match
   `fixtures/zobrist_vectors.tsv` (28 vectors, incl. EP and castling) and the
   replayed games in `fixtures/move_vectors.tsv`.
4. Zero external Rust dependencies (std only, offline `cargo test`).
5. License is not chosen yet: do not add a `LICENSE` file or Cargo `license`
   field.
6. WDL formulas and coefficients follow `docs/DESIGN_V0_1.md` §4.
7. `build-book` guarantees: legal moves only (real movegen incl. castling,
   en passant, promotions, pins), transpositions merged on the Polyglot
   Zobrist key, entries emitted only for positions reached at depth
   `< max_ply`, and every unreachable key dropped (100% reachability). The
   manifest SHA-256 of the `.bin` is deterministic across runs.

## Compute grid: hard invariants

Details in `docs/CONTRIBUTING_COMPUTE.md`.

- (a) Deterministic shards; claims expire after 48 h.
- (b) `pinned_sf` and `lichess_cloud` stay labelled; a prior never overwrites.
- (c) Full engine metadata; no mixed engine versions.
- (d) Opt-in only: explicit caps and `--run`; no background, download or telemetry.
- (e) Append-only submissions, verifier, random spot-check.

## Conventions

- Commit small and atomic (one logical change), git author and committer
  `WhoSia <71053804+WhoSia@users.noreply.github.com>`, no AI trailers.
- Every behavior change needs a test; keep `cargo fmt` and clippy clean.
- Do not add `.github/workflows/` unless the token has `workflows` permission.
- `build-book` is the v0.2 production path; `build-sample` stays the simple
  v0.1 contract (no tree expansion, no pruning).

## Public-repo hygiene

- No usernames, hostnames, local paths, tokens, or internal tracker IDs.
  Lucas Chess appears only as one example consumer.
- Keep fixtures tiny; never commit a large `.bin` (build sample books on the fly).
