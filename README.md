# PolyWDL

**Stockfish-WDL-weighted Polyglot (`.bin`) opening books** — a dependency-free
Rust core, a Python audit and verification harness, and a rolling,
laptop-built book you can drop straight into any Polyglot-aware chess GUI.

## Download the book

| File | Positions | Entries | Size | Depth | SHA-256 | Updated (KST) |
|---|---:|---:|---:|---:|---|---|
| [`laptop_deep50.bin`](https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_deep50.bin) | 14,689 | 23,757 | 380,112 B | 50 plies | `81552c5e74e0d9e771c34bd48e9446ef9faeb2e8e558a0398a3b5efdb8e71541` | 2027-01-01 21:42 |

**One-click download:**
<https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_deep50.bin>
(release page: <https://github.com/WhoSia/PolyWDL/releases/tag/laptop-deep50-latest>)

```sh
curl -L -o laptop_deep50.bin https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_deep50.bin
sha256sum laptop_deep50.bin        # 81552c5e…8e71541
```

```powershell
Invoke-WebRequest -Uri https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_deep50.bin -OutFile laptop_deep50.bin
(Get-FileHash laptop_deep50.bin -Algorithm SHA256).Hash.ToLower()
```

- **Rolling release.** `laptop-deep50-latest` is replaced as deeper Stockfish
  19 waves finish, so the SHA-256 and counts change over time; the row above is
  the asset audited on 2027-01-01 (which matches the WAVE 70 numbers in the
  repo history). The committed
  [`data/laptop_frontier_status.json`](data/laptop_frontier_status.json)
  records the last wave pushed to `main` (WAVE 75: 15,889 positions, 25,704
  entries, 411,264 B, SHA-256 `70ec01a3…b5732`) and can be ahead of the asset.
- **Audited** (`python3 scripts/audit_book.py laptop_deep50.bin --strict`):
  structure PASS, 1,549 castling entries, 0 unreachable keys (100 %
  reachability), 0 illegal moves, every position's weight sum 65,000 (max
  65,000 ≤ 65,535), no zero weights, `learn = 0`. Branching mean 1.617 (38.27 %
  single-move, max 2), mean move entropy 0.5773 bits. Starting position:
  `e2e4 54.84 %`, `d2d4 45.16 %`.
- The book follows the `tier-s` rule (SF19 WDL, Δu ≤ 1.5, Δcp ≤ 150, top 2
  moves) with `max_ply = 50`: opening theory plus the transition into the
  middle game. Weights are move probabilities, not game counts.

## 60-second setup

The file is standard, spec-pure Polyglot `.bin` — any Polyglot reader accepts
it unchanged. The weights are a probability distribution, so pick a consumer
that samples by weight (or choose the top move knowingly).

**python-chess** (tested against the release asset):

```python
import chess, chess.polyglot

with chess.polyglot.open_reader("laptop_deep50.bin") as reader:
    board = chess.Board()
    entry = reader.choice(board)          # weighted random by PolyWDL weight
    print(entry.move, entry.weight)       # e2e4 35645  (54.84 %)
    reader.get(board)                     # or simply the highest-weight move
```

**Lucas Chess R6.** Set the engine's book to the `.bin`, and set the book reply
to **"Proportional random"** (`BOOK_RANDOM_PROPORTIONAL`) in the engine
settings. The default *"Always the highest percentage"* (`BOOK_BEST_MOVE`)
ignores the distribution and always plays the top-weighted move.

**CuteChess.** GUI: *Engines → Edit engine → Book*, choose the `.bin` and the
book depth. CLI: pass `book=` and `bookdepth=` per engine (or in `-each`);
`bookdepth` is in full moves (30 = 60 plies), default 1000:

```sh
cutechess-cli -engine cmd=stockfish proto=uci name=SF -engine cmd=stockfish proto=uci name=SF2 \
  -each tc=10+0.1 book=laptop_deep50.bin bookdepth=30 -rounds 10
```

**Arena.** Arena's own books are `.abk`; to use a Polyglot `.bin`, run the
engine through the PolyGlot adapter — `polyglot.ini` with
`[PolyGlot] EngineCommand=<engine.exe>`, `Book=true`,
`BookFile=laptop_deep50.bin` — and install `polyglot.exe` as the engine.
Other standard Polyglot consumers (Cute Chess, python-chess, BanksiaGUI, the
PolyGlot adapter) read the same file without changes.

## What it does

- **WDL model** — the exact Stockfish 19 (and 17.1) material-based
  win/draw/loss fit from `src/uci.cpp`.
- **Weights** — expected-score softmax over Multi-PV evaluations with a hard
  blunder cutoff, quantized to 16-bit Polyglot weights that sum to 65,000 per
  position and never contain `w = 0`.
- **Format** — standard Polyglot `.bin`: 16-byte big-endian `>QHHI` entries,
  keys ascending, weights descending within a key, `learn = 0`, standard
  castling encoding, per-position weight sum ≤ 65,535.
- **Tooling** — the `polywdl` Rust CLI (`wdl`, `hash`, `stats`, `build-book`,
  `plan-doe`, `tiers`, `book-diff`, `book-inspect`, `book-report`, `close`,
  `book-stats`, `spot-check`, `grid-audit`, …) and the Python harness under
  `scripts/` (audit, benchmark, shard verification, worker helpers).
- **Frequency + novelty planning** — `plan-doe --mode freq-novelty` ranks
  frontier positions by book reach times a real-game frequency factor and a
  novelty bonus (branch hot spots, book-vs-human disagreement, unexplored
  positions). See [`docs/FREQ_NOVELTY_V1_0.md`](docs/FREQ_NOVELTY_V1_0.md).

### Defaults (v0.2 production build)

| Parameter | Value | Meaning |
|---|---:|---|
| WDL model | `sf19` | Stockfish 19 material-based fit |
| `tau` | **1.0** | softmax temperature in WDL expected-score points (`u`) |
| `cutoff_delta_u` | **5.0** | drop moves more than 5.0 `u` points below the best |
| `cutoff_delta_cp` | **150** | drop moves more than 150 cp below the best |
| `beta` | **0.0** | popularity-prior exponent (0 = pure WDL) |
| `multipv` | **5** | PV lines used per position |
| `max_ply` | **30** | BFS depth limit for `build-book` (the deep-50 profile uses 50) |
| weight sum | **65,000** | per position, headroom under 65,535 |
| min weight | **1** | no zero-weight (dead) entries |

The best move is never dropped. The rounding remainder always goes to the
best move; ties break on the lower move code.

## Build your own book

```sh
cargo test
cargo run --release -- wdl --cp 19 --material 78
cargo run --release -- stats book.bin
python3 scripts/audit_book.py book.bin
cargo run --release -- build-book fixtures/lichess_v02_sample.jsonl -o sample.bin
polywdl close GMopenings.bin -o closed.bin --max-ply 30
polywdl book-stats book.bin --json stats.json
polywdl book-inspect book.bin --fen 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1'
```

`polywdl build-book` reads plain JSONL from `stdin` (or a file), so `zstd -dc`
pipes the CC0
[`lichess_db_eval.jsonl.zst`](https://database.lichess.org/#evals) (22.55 GB)
into it with no extra dependency:

```sh
zstd -dc lichess_db_eval.jsonl.zst | polywdl build-book -o lichess_wdl.bin
```

Pass 1 keeps one node per accepted position in memory, so for the full
22.55 GB stream add filters for your RAM budget (e.g. `--min-depth 24
--min-knodes 200`); pass 2 always prunes to positions reachable from the
start position, so the emitted book never contains an orphan key.

## How the weights are computed

For every candidate move `i` with side-to-move centipawns `cp_i`:

```text
material = P + 3N + 3B + 5R + 9Q        (both sides)
m        = clamp(material, 17, 78) / 58
a(m), b(m) = cubic fits (Stockfish 19, uci.cpp)
v        = cp * a / 100                 cp = +100 is W = 50 %
W(v)     = 1 / (1 + exp((a - v) / b)),  L(v) = W(-v),  D = 1 - W - L
u_i      = 100 * (W + D / 2)            WDL expected-score points
p_i     ∝ exp((u_i - u_max) / tau)      among moves with Δu ≤ 5.0 and Δcp ≤ 150
w_i      = quantize(p_i; sum = 65,000, floor 1)
```

Example — starting position, Lichess cloud eval (`e4 19, d4 15, Nf3 14` cp):

| move | cp | u | weight | probability |
|---|---:|---:|---:|---:|
| e2e4 | 19 | 51.48 | 27,567 | 42.41% |
| d2d4 | 15 | 51.13 | 19,488 | 29.98% |
| g1f3 | 14 | 51.05 | 17,945 | 27.61% |

See [`docs/DESIGN_V0_1.md`](docs/DESIGN_V0_1.md) for the maths and format
details, and [`docs/BUILD_LICHESS_V0_2.md`](docs/BUILD_LICHESS_V0_2.md) for
the v0.2 two-pass streaming builder, its manifest and verification results.

## Feature guides

| Version | Feature | Guide |
|---|---|---|
| v0.2 | streaming `build-book` from Lichess eval JSONL, BFS by ply, deterministic manifest | [BUILD_LICHESS_V0_2.md](docs/BUILD_LICHESS_V0_2.md) |
| v0.3 | opening seeds, Stockfish plan, sidecar | [SEED_AND_PLAN_V0_3.md](docs/SEED_AND_PLAN_V0_3.md) |
| v0.4 | Stockfish runner and seed coverage | [RUNNER_AND_COVERAGE_V0_4.md](docs/RUNNER_AND_COVERAGE_V0_4.md) |
| v0.6 | compute grid (opt-in worker, shards) | [CONTRIBUTING_COMPUTE.md](docs/CONTRIBUTING_COMPUTE.md) |
| v0.7 | build from verified shards | [BUILD_SOURCE_MODES.md](docs/BUILD_SOURCE_MODES.md) |
| v0.8 | `close`, `book-stats`, `--profile balanced\|sharp\|wide\|tournament`, GMopenings benchmark | [V0_8_CLOSURE_AND_PROFILES.md](docs/V0_8_CLOSURE_AND_PROFILES.md) |
| v0.9 | `plan-doe` drop-out expansion, transposition DAG reach merge, `tiers` (S/M/L) | [V0_9_DOE_AND_TIERS.md](docs/V0_9_DOE_AND_TIERS.md) |
| v0.9.1 | `spot-check` and quarantine | [SPOT_CHECK.md](docs/SPOT_CHECK.md) |
| v0.9.3 | `plan-doe --tasks` frontier tasks | [FRONTIER_TASKS_V0_9_3.md](docs/FRONTIER_TASKS_V0_9_3.md) |
| v0.9.4 | ply-30 boundary, ECO-less progress rendering | [WAVE2_18SHARDS_V0_9_4.md](docs/WAVE2_18SHARDS_V0_9_4.md) |
| v0.9.5 | `grid-audit` of grid roots before/after a merge | [GRID_AUDIT_V0_9_5.md](docs/GRID_AUDIT_V0_9_5.md) |
| v0.9.6 | `book-diff`, `book-report` (tau sensitivity) | [CHANGELOG.md](CHANGELOG.md) |
| v0.9.8 | `book-inspect` | [CHANGELOG.md](CHANGELOG.md) |
| v0.9.9 | worker profiles, laptop helper, deep-40/deep-50 expansion | [WORKER_PROFILES_V0_9_9.md](docs/WORKER_PROFILES_V0_9_9.md), [DEEP_EXPANSION_V0_9_9.md](docs/DEEP_EXPANSION_V0_9_9.md) |
| v1.0 | `plan-doe --mode freq-novelty` (frequency + novelty frontier) | [FREQ_NOVELTY_V1_0.md](docs/FREQ_NOVELTY_V1_0.md) |

Per-version history and measurements are in [CHANGELOG.md](CHANGELOG.md),
[DOE_DAG_V09_BENCHMARK.md](docs/DOE_DAG_V09_BENCHMARK.md),
[BENCH_VS_GMOPENINGS.md](docs/BENCH_VS_GMOPENINGS.md),
[GRID_AUDIT_V0_9_5.md](docs/GRID_AUDIT_V0_9_5.md) and
[MULTIPV_COMPARISON.md](docs/MULTIPV_COMPARISON.md).

### A book in one command (deep expansions, tiers, frequency planning)

```sh
# tier-s rule, deeper boundary (deep-40 / deep-50; see DEEP_EXPANSION_V0_9_9.md)
polywdl build-book evals.jsonl -o book50.bin --profile tier-s --max-ply 50
# order the next evaluation wave, export frontier tasks
polywdl plan-doe evals.jsonl --profile tier-s --max-ply 50 --max-evals 500 \
    --max-tasks 400 --tasks tasks50.jsonl --summary plan50.json
# same, weighted by real-game frequency + novelty
polywdl plan-doe evals.jsonl --profile tier-s --mode freq-novelty --freq gm.freq.jsonl \
    --tasks tasks50.jsonl --summary plan50.json
```

## Repository layout

```text
src/wdl.rs            Stockfish 19 / 17.1 WDL model
src/weighting.rs      softmax + blunder cutoff + u16 quantization (production defaults)
src/fen.rs            minimal FEN reader
src/zobrist.rs        Polyglot Zobrist hash (781-entry table in zobrist_table.rs)
src/polyglot.rs       16-byte entry and move codec
src/book.rs           strict writer, reader, binary-search lookup
src/eval.rs           Lichess eval JSONL parser and build-sample pipeline
src/movegen.rs        legal move generation, position transitions, Polyglot move legality
src/build.rs          build-book: pass 1 accumulate, pass 2 BFS prune, manifest
src/sha256.rs         minimal SHA-256 (std only)
src/main.rs           polywdl CLI
src/doe/              v0.9 DOE planner (config, heap, dag, evalmap, expand, report, tier)
src/cli_doe.rs        polywdl plan-doe / tiers CLI
profiles/tier_profiles.json  published Tier S/M/L presets (polywdl.tiers.v1)
profiles/worker_profiles.json  selectable worker routes server/laptop/both (polywdl.workers.v1)
profiles/deep_profiles.json  deep-40/deep-50 recipes past max_ply 30 (polywdl.deep_profiles.v1)
scripts/run_laptop_worker.ps1  dry-run-first laptop lease helper (profiles/worker_profiles.json)
scripts/frontier_todo.py  plan-doe --tasks rows -> stockfish_todo rows
tests/doe_diamond.rs  DOE diamond transposition integration tests
tests/cli_plan_doe.rs CLI tests for plan-doe and tiers
docs/V0_9_DOE_AND_TIERS.md      v0.9 guide (formula, CLI, presets)
docs/DOE_DAG_V09_BENCHMARK.md   DOE vs BFS sweep, Tier vs GMopenings
scripts/audit_book.py        book auditor (stdlib + optional python-chess BFS)
scripts/test_audit_book.py   auditor unit tests
scripts/verify_with_python_chess.py  Zobrist vector + reader cross-check
scripts/make_move_vectors.py  regenerate fixtures/move_vectors.tsv (python-chess)
scripts/make_build_fixture.py regenerate fixtures/lichess_v02_sample.jsonl
fixtures/zobrist_vectors.tsv  28 python-chess hash vectors (EP, castling, ...)
fixtures/move_vectors.tsv     49 python-chess move replay vectors (castling, EP, promotions, random games)
fixtures/sample_eval.jsonl    tiny Lichess-schema eval fixture (build-sample)
fixtures/lichess_v02_sample.jsonl  synthetic Lichess eval slice for build-book
tests/roundtrip.rs    integration tests (vectors, CLI, book round-trip)
tests/movegen_vectors.rs  move replay vectors through the Rust move generator
tests/build_book.rs   CLI end-to-end tests for build-book
docs/DESIGN_V0_1.md   design notes (math, format contract, v0.1)
docs/BUILD_LICHESS_V0_2.md  v0.2 build guide, manifest schema, verification
AGENTS.md             short router for coding agents
```

## v0.3: opening seeds, Stockfish plan and sidecar

```sh
polywdl seed-openings fixtures/openings_sample.tsv -o queue.jsonl
polywdl plan-stockfish fixtures/openings_sample.tsv --db eval.jsonl \
    -o stockfish_todo.jsonl --reuse reuse.jsonl
polywdl build-book reuse.jsonl -o book.bin --sidecar
```

See [`docs/SEED_AND_PLAN_V0_3.md`](docs/SEED_AND_PLAN_V0_3.md). Opening data:
[`lichess-org/chess-openings`](https://github.com/lichess-org/chess-openings)
(CC0-1.0).

## v0.4: Stockfish runner and seed coverage

```sh
python3 scripts/run_stockfish_todo.py stockfish_todo.jsonl -o sf.jsonl --limit 20
polywdl coverage a.tsv --db eval.jsonl --book book.bin -o coverage.jsonl
```

See [docs/RUNNER_AND_COVERAGE_V0_4.md](docs/RUNNER_AND_COVERAGE_V0_4.md) and
the [MultiPV comparison](docs/MULTIPV_COMPARISON.md).

## v0.6: compute grid (design and tools, not running)

No shards are published and there are no contributors yet. See
[docs/CONTRIBUTING_COMPUTE.md](docs/CONTRIBUTING_COMPUTE.md).

## v0.7: build from verified shards

```bash
cargo build --release
./target/release/polywdl build-book --shards . -o book.bin
```

Pinned Stockfish records only, by default. See `docs/BUILD_SOURCE_MODES.md`.
No shards are published yet.

## v0.8: closure, diagnostics, profiles and the GMopenings benchmark

```sh
polywdl close GMopenings.bin -o closed.bin --max-ply 30 --json closure.json
polywdl book-stats book.bin --json stats.json
polywdl build-book evals.jsonl -o book.bin --profile sharp
python3 scripts/bench_vs_gmopenings.py book.bin --baseline GMopenings.bin
```

`close` drops unreachable keys and illegal moves, merges duplicate moves,
rescales weight sums above 65,535 to 65,000 and is idempotent on a
`build-book` result. `book-stats` reports branching, Shannon entropy and
depth; `build-book` prints the same line plus `truncation:` reasons.
Profiles: `balanced` (default), `sharp`, `wide`, `tournament`.
See [docs/V0_8_CLOSURE_AND_PROFILES.md](docs/V0_8_CLOSURE_AND_PROFILES.md)
and [docs/BENCH_VS_GMOPENINGS.md](docs/BENCH_VS_GMOPENINGS.md).

## v0.9: drop-out expansion, DAG reach merge and the Tier presets

```sh
polywdl plan-doe evals.jsonl --max-evals 500 --max-tasks 20 -o plan.jsonl --summary summary.json
polywdl plan-doe evals.jsonl --order bfs --max-evals 500
polywdl plan-doe evals.jsonl --profile tier-s --max-evals 200
polywdl tiers --json
polywdl build-book evals.jsonl -o book.bin --profile tier-s
```

`plan-doe` orders the evaluation queue by `I(v) = R_dag(v) * B / C * gamma^ply`
(reach in the transposition DAG, expected new entries, SF19 bench cost). A
transposed key is created once and its reach merges from every path; an
already evaluated key is never evaluated again (the delta propagates through
its edges at cost 0). `--order bfs` is the layer baseline. `tier-s`, `tier-m`
and `tier-l` are the Tier S/M/L presets (`profiles/tier_profiles.json`, the
new `--top-k` cap), usable from `plan-doe` and from `build-book --profile`.
See [docs/V0_9_DOE_AND_TIERS.md](docs/V0_9_DOE_AND_TIERS.md) and the measured
benchmark [docs/DOE_DAG_V09_BENCHMARK.md](docs/DOE_DAG_V09_BENCHMARK.md).

## v0.9.1: spot-check and quarantine

`polywdl spot-check` re-evaluates a drawn part of each submitted shard, and
shard builds leave out what fails. It catches bulk fabrication, not a few
targeted changes: see `docs/SPOT_CHECK.md`.

## v0.9.2: merge the server's 15 shards

On the machine that holds the verified grid (PowerShell, needs `git` and
`cargo`; 15 shards, 5,573 positions, computed with the Windows sf_19 build):

```powershell
cd C:\POLYWDL\repo; git pull --ff-only; cargo run --release -- build-book --shards C:\POLYWDL\grid --source-mode pinned-only -o C:\POLYWDL\polywdl_sf19_15shards.bin
```

Do not re-plan that grid: its receipts name the current manifest. Do not add
`--require-spot-check`: these shards have no audit, so all would be left out.
Positions not reachable from the start position are dropped, so the book can
hold fewer than 5,573.

`--quarantine-contributor` and the planned effect of a stricter default are in
`docs/SPOT_CHECK.md`.

## v0.9.3: frontier tasks

```sh
polywdl plan-doe evals.jsonl --max-tasks 1500 --tasks tasks.jsonl --summary sum.json
python3 scripts/plan_shards.py tasks.jsonl --root newgrid --depth 14 \
    --engine-pins profiles/engine_pins.json --keep-order
```

`--tasks` writes the pending frontier of `plan-doe` as evaluation tasks
(`key`, `fen`, `ply`, `r_dag`, `priority`). On the 15 server shards (5,573
evaluations) only 2,585 positions (46.38%) reached the book; the frontier
order reaches the same book from 2,585 evaluations (100.00%). See
[docs/FRONTIER_TASKS_V0_9_3.md](docs/FRONTIER_TASKS_V0_9_3.md).

## v0.9.4: the ply-30 boundary and ECO-less progress

`plan-doe --max-evals` leaves out pending nodes at `ply == max_ply` (`build-book`
never expands them, so their evaluation cannot add an entry), and
`render_progress.py` accepts frontier tasks with an empty ECO code (bucket
`-`) so a `--keep-order` frontier grid renders `grid/status.json` and
`grid/PROGRESS.md`. Measured on the 6,996 frontier tasks (18 shards): every
task entered the book and 110 previously unreachable records became reachable;
see [docs/WAVE2_18SHARDS_V0_9_4.md](docs/WAVE2_18SHARDS_V0_9_4.md).

## v0.9.5: auditing the grid roots before and after the merge

```sh
polywdl grid-audit --shards grid --shards wave2_grid --book book.bin
```

Per grid root it reports manifest shards, verification receipts, missing and
quarantined shards, task count and the `ply` range; a missing or quarantined
shard, duplicate task keys across roots, tasks at `ply >= max_ply` and
unverified submissions are problems (exit status 2). With `--book` it rebuilds
the same records and compares the `.bin` SHA-256 (`reproducible`), and reports
per-root yield with a zero-yield warning per shard. See
[docs/GRID_AUDIT_V0_9_5.md](docs/GRID_AUDIT_V0_9_5.md).

## v0.9.6: book-diff and book-report

```sh
polywdl book-diff old.bin new.bin --json diff.json
polywdl book-report book.bin --eval evals.jsonl --factors 0.5,2.0 --json report.json
```

`book-diff` matches positions by Zobrist key and moves by move code. The
total-variation distance per common position is half the sum of absolute
differences of the normalized move weights. `book-report` rebuilds the
evaluations with each `--factors` value applied to tau (default 0.5 and 2.0);
it does not change the default build. Factors must be 1 to 16 positive finite
numbers, and any other input is refused with a reason.

## v0.9.8: book-inspect

```sh
polywdl book-inspect book.bin --fen 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1' --json entries.json
```

Lists the entries stored under the position's key. Each row gives the weight,
its share of the total weight, and whether the move is legal there. A book
stores no WDL, so none is printed.

## v0.9.9: worker profiles and deep expansion

```powershell
# laptop lease: dry run first, -Run starts (profiles/worker_profiles.json)
.\scripts\run_laptop_worker.ps1 -Profile laptop -Todo frontier40.todo.jsonl
# deeper book past the opening boundary (profiles/deep_profiles.json)
.\target\release\polywdl.exe build-book evals.jsonl -o book40.bin --profile tier-s --max-ply 40
```

`profiles/worker_profiles.json` defines the selectable worker routes `server`,
`laptop` and `both` (thread cap, hash, lease size, `Documents/PolyWDL_DATA`,
resume-safe) read by `scripts/run_laptop_worker.ps1`; see
[docs/WORKER_PROFILES_V0_9_9.md](docs/WORKER_PROFILES_V0_9_9.md).
`profiles/deep_profiles.json` publishes `deep-40` and `deep-50` (the `tier-s`
rule with only `max_ply` moved, plus the cost envelope); see
[docs/DEEP_EXPANSION_V0_9_9.md](docs/DEEP_EXPANSION_V0_9_9.md). The default
`max_ply = 30` and the Tier S/M/L presets are unchanged.

## License

Licensed under the Apache License, Version 2.0 (see LICENSE). The Lichess
open database used for v0.2 builds is CC0.
