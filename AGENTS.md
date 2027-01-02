# AGENTS.md — PolyWDL thin router

Read this first, then only the file your task needs. This is a **public** repository: never add
personal paths, hostnames, account names, internal IDs, or secrets.

## Where things are
- Overview, build defaults, module map, full command list: `README.md`; history: `CHANGELOG.md`.
- Design, math, format contract: `docs/DESIGN_V0_1.md`; per-version guides/specs v0.2–v0.9.9:
  `docs/*.md` (`BUILD_LICHESS_V0_2.md`, `SEED_AND_PLAN_V0_3.md`, `RUNNER_AND_COVERAGE_V0_4.md`,
  `MULTIPV_COMPARISON.md`, `CONTRIBUTING_COMPUTE.md`, `SHARD_SCHEMA.md`, `V0_8_CLOSURE_AND_PROFILES.md`,
  `V0_9_DOE_AND_TIERS.md`, `SPOT_CHECK.md`, `FRONTIER_TASKS_V0_9_3.md`, `WAVE2_18SHARDS_V0_9_4.md`, `GRID_AUDIT_V0_9_5.md`,
  `WORKER_PROFILES_V0_9_9.md`, `DEEP_EXPANSION_V0_9_9.md`, `FREQ_NOVELTY_V1_0.md`, `SYZYGY_AND_POLYGLOT_BIN_20270101.md`,
  `SERVER_DEEP50_W66_20270102.md`, `REACH_PHASE_V1_0.md`, `ADAPTIVE_LICHESS_STAT_V1.md`).
- Rust core: `src/` (`wdl.rs`, `weighting.rs`, `fen.rs`, `zobrist.rs`, `zobrist_table.rs`, `polyglot.rs`,
  `book.rs`, `eval.rs`, `movegen.rs`, `build.rs`, `sha256.rs`, `main.rs`, `shard_*.rs`, `book_diff.rs`, `cli_book.rs`, `doe/`,
  `reach.rs`, `reach_json.rs`, `cli_lanes.rs`, `adaptive.rs`, `cli_adaptive.rs`, `history.rs`, `cli_history.rs`).
- Python tools: `scripts/` (`audit_book.py`, `verify_with_python_chess.py`, `plan_shards.py`, `verify_shard.py`, `frontier_todo.py`, `run_laptop_worker.ps1`, `make_freq_table.py`, `verify_status.py`, `auto_frontier.py`, `lichess_fetch.py`, `check_classical_coverage.py`, ...).
- Fixtures/tests: `fixtures/`, `tests/`, `profiles/` (`engine_pins.json`, `tier_profiles.json`, `worker_profiles.json`, `deep_profiles.json`, `adaptive_profiles.json`), `schemas/`.

## Verify (local)
```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
python3 scripts/test_audit_book.py
python3 scripts/test_bench_vs_gmopenings.py
python3 -m pytest -q scripts
# every scripts/test_*.py passes; test_shard_build.py, test_spot_check.py and
# the build half of test_check_classical_coverage.py need `cargo build --release` first
```

## Invariants (do not break)
1. `.bin` is standard, spec-pure Polyglot: 16-byte big-endian `>QHHI`, keys ascending, weights descending within a key, `learn = 0`, `weight >= 1`, per-position sum <= 65,535 (PolyWDL emits 65,000), castling `e1h1`/`e1a1`/`e8h8`/`e8a8`. No consumer-specific workarounds.
2. Production defaults in `src/weighting.rs`: tau 1.0, cutoff Δu <= 5.0 AND Δcp <= 150, beta 0.0, MultiPV 5, max_ply 30, quant sum 65,000. The best move is never dropped; ties break on the lower move code.
3. `src/zobrist_table.rs` is generated from python-chess `POLYGLOT_RANDOM_ARRAY` — never hand-edit. The hash must match `fixtures/zobrist_vectors.tsv` (28 vectors, incl. EP and castling) and the replayed games in `fixtures/move_vectors.tsv`.
4. Zero external Rust dependencies (std only, offline `cargo test`). Rust first: new core logic goes in `src/` (std-only), Python 3 stdlib in `scripts/` for tooling; no new runtime dependencies.
5. License: Apache-2.0 (`LICENSE` at the root, Cargo `license = "Apache-2.0"`); keep both.
6. WDL formulas and coefficients follow `docs/DESIGN_V0_1.md` §4.
7. `build-book` guarantees: legal moves only (real movegen incl. castling, en passant, promotions, pins), transpositions merged on the Polyglot Zobrist key, entries emitted only for positions reached at depth `< max_ply`, and every unreachable key dropped (100% reachability). The manifest SHA-256 of the `.bin` is deterministic across runs.
8. Engine pin: official Stockfish 19 (`sf_19`) only — SHA-256 in `profiles/engine_pins.json` (windows `45bc8e49…`, linux `0f83d24c…`); `20 dev` is a moving target and excluded; engine versions are never mixed (`--strict-engine` default).
9. Anti-detection: research only — never implement evasion or detection-dodging features (owner agreement 2026-12-31).

## Compute grid: hard invariants (`docs/CONTRIBUTING_COMPUTE.md`)
- (a) Deterministic shards; claims expire after 48 h.
- (b) `pinned_sf` and `lichess_cloud` stay labelled; a prior never overwrites.
- (c) Full engine metadata; no mixed engine versions.
- (d) Opt-in only: explicit caps and `--run`; no background, download or telemetry.
- (e) Append-only submissions, verifier, random spot-check.

## Conventions
- Small atomic commits (one logical change), author = committer `WhoSia <71053804+WhoSia@users.noreply.github.com>`, no AI trailers, `main` direct, never force-push.
- Every behavior change needs a test; keep `cargo fmt` and clippy clean.
- Do not add `.github/workflows/` unless the token has `workflows` permission.
- `build-book` is the v0.2 production path; `build-sample` stays the simple v0.1 contract (no tree expansion, no pruning).
- Public-repo hygiene: no usernames, hostnames, local paths, tokens, or internal tracker IDs; Lucas Chess appears only as one example consumer; keep fixtures tiny; never commit a large `.bin` (build sample books on the fly).

## Anti-Drift & Lean Context (H33)
- Pin at start (immutable across compactions): write 3–5 lines once — `GOAL` (exact user outcome), `KEEP/BAN` (hard constraints & exact IDs/terms), `VERIFY` (done criteria) — never paraphrase from summary memory; re-read the pinned block after any compaction/long gap.
- Log short, pointer-first: ≤1 line per step (`fact + ID/path/commit/hash + delta`); no prose recaps, pasted outputs, or stacked history (details live in Git/Drive/receipt).
- Read lean, preserve essence: load JSON/TOC/targeted diffs before full files; never trim hard constraints, exact numbers, or user prohibitions to save tokens.
