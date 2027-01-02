# PolyWDL

**Stockfish-WDL-weighted Polyglot (`.bin`) opening books** — a dependency-free
Rust core, a Python audit and verification harness, and a rolling,
laptop-built book you can drop straight into any Polyglot-aware chess GUI.

## Download the books

| File | Positions | Entries | Size | Depth | SHA-256 | Updated (KST) |
|---|---:|---:|---:|---:|---|---|
| [`laptop_adaptive_v011.bin`](https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_adaptive_v011.bin) | 29,910 | 147,840 | 2,365,440 B (2.26 MiB) | 50 plies | `19f2dbe87d3b5b788ab0bc56121c6906cbe9aa08d2624a46956963aacc50fb72` | 2027-01-02 20:49 |
| [`laptop_deep50.bin`](https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_deep50.bin) | 26,705 | 94,976 | 1,519,616 B (1.45 MiB) | 50 plies | `5fc83c17ca48028432918c209b1a9d3a143c2e947ea5ba0059ecf188fce73ca8` | 2027-01-02 18:56 |
| [`polywdl_sf19_deep50_w66_20270102.bin`](https://github.com/WhoSia/PolyWDL/releases/download/server-deep50-w66-20270102/polywdl_sf19_deep50_w66_20270102.bin) | 20,094 | 31,251 | 500,016 B | 50 plies | `03c0cc666225771d597cc3148a9be7e323b27e167d6e41a21eb5fb892519355e` | 2027-01-02 03:14 |

**One-click download (recommended book):**
<https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_adaptive_v011.bin>
(release page: <https://github.com/WhoSia/PolyWDL/releases/tag/laptop-deep50-latest>)

```sh
curl -L -o laptop_adaptive_v011.bin https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_adaptive_v011.bin
sha256sum laptop_adaptive_v011.bin   # 19f2dbe8…c50fb72
```

```powershell
Invoke-WebRequest -Uri https://github.com/WhoSia/PolyWDL/releases/download/laptop-deep50-latest/laptop_adaptive_v011.bin -OutFile laptop_adaptive_v011.bin
(Get-FileHash laptop_adaptive_v011.bin -Algorithm SHA256).Hash.ToLower()
```

- **Recommended: `laptop_adaptive_v011.bin`.** Built with Stockfish 19 WDL,
  `--profile adaptive --max-ply 50` (no top-k cap, every PV line kept) from an
  append-only evaluation ledger of 32,739 pass records, materialized with
  `history-materialize --consensus --depth-window 8 --max-lines 20` so the
  build view keeps the per-move union of passes. 29,910 positions, 147,840
  entries, 2,365,440 B (2.37 MB / 2.26 MiB). Manifest asset
  `laptop_adaptive_v011.manifest.json` (`polywdl.manifest.v1`, version
  `0.11.0`).
- **Classical opening coverage — 30/30 FULL.**
  `python3 scripts/check_classical_coverage.py laptop_adaptive_v011.bin`
  walks all 30 lines of `fixtures/classical_lines.tsv`: `full 30 · partial 0 ·
  empty 0 · focus_ok 30/30 · missing 0` (`position_absent 0`,
  `move_missing 0`). Rebuilds of the laptop ledger moved the gate 0/30 → 6/30
  → 22/30 → 29/30 → 30/30.
- **Audited** (`python3 scripts/audit_book.py laptop_adaptive_v011.bin
  --strict`): structure PASS, 4,801 castling entries, 0 unreachable keys
  (100 % reachability), 0 illegal moves, every position's weight sum 65,000
  (max 65,000 ≤ 65,535), no zero weights, `learn = 0`. Branching mean 4.943
  (max 10, 0.12 % single-move), mean move entropy 1.2355 bits, max depth 50
  plies. Starting position: `g1f3 31.53 %`, `d2d4 20.50 %`, `c2c4 13.90 %`,
  `g2g3 13.90 %`, `e2e4 11.60 %`, `e2e3 7.62 %`, `b2b3 0.55 %`, `f2f4 0.41 %`.
  Weights are move probabilities, not game counts.
- **`laptop_deep50.bin` (same release, earlier laptop line).** 26,705
  positions, 94,976 entries, 1,519,616 B, SHA-256 `5fc83c17…ce73ca8`; built
  with `max_ply 50`, MultiPV 5, Δu ≤ 5.0, Δcp ≤ 150 and no top-k cap
  (`polywdl.manifest.v1`, tool version `0.9.5`). `audit_book.py --strict`
  PASS (branching mean 3.556, 19.38 % single-move, entropy 1.2202 bits);
  classical gate 5/30 full (13/30 focus moves) — kept for reproducing earlier
  behavior.
- **Rolling release.** `laptop-deep50-latest` is replaced as deeper Stockfish
  19 waves finish, so the SHA-256 and counts change over time. The committed
  [`data/laptop_frontier_status.json`](data/laptop_frontier_status.json)
  records the last frontier wave pushed to `main` (WAVE 105: 24,889 positions,
  40,133 entries, 642,128 B, SHA-256 `37461e70…c516d`, 2027-01-02 16:00 KST)
  and can differ from the release assets.
- **Server deep-50 snapshot (WAVE 66, non-rolling).** A second line built with the
  same `tier-s` rule from the server eval set: the 12,569-position SF19 depth-14
  grid set plus 19,675 new Stockfish 19 depth-14 wave evaluations (threads 1,
  hash 128 MB) → 20,094 positions, 31,251 entries, 500,016 B, SHA-256
  `03c0cc66…9355e`; `audit_book.py --strict` PASS. Release
  [`server-deep50-w66-20270102`](https://github.com/WhoSia/PolyWDL/releases/tag/server-deep50-w66-20270102),
  status [`data/server_deep50_status.json`](data/server_deep50_status.json), notes
  [`docs/SERVER_DEEP50_W66_20270102.md`](docs/SERVER_DEEP50_W66_20270102.md);
  `python3 scripts/verify_status.py <status.json> <book.bin>` checks it.

## 60-second setup

The file is standard, spec-pure Polyglot `.bin` — any Polyglot reader accepts
it unchanged. The weights are a probability distribution, so pick a consumer
that samples by weight (or choose the top move knowingly).

**python-chess** (tested against the release asset):

```python
import chess, chess.polyglot

with chess.polyglot.open_reader("laptop_adaptive_v011.bin") as reader:
    board = chess.Board()
    entry = reader.get(board)             # highest-weight move
    print(entry.move, entry.weight)       # g1f3 20496  (31.53 %)
    pick = reader.choice(board)           # or weighted random by PolyWDL weight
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
  -each tc=10+0.1 book=laptop_adaptive_v011.bin bookdepth=30 -rounds 10
```

**Arena.** Arena's own books are `.abk`; to use a Polyglot `.bin`, run the
engine through the PolyGlot adapter — `polyglot.ini` with
`[PolyGlot] EngineCommand=<engine.exe>`, `Book=true`,
`BookFile=laptop_adaptive_v011.bin` — and install `polyglot.exe` as the engine.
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
  `plan-doe`, `plan-lanes`, `plan-adaptive`, `history-append`,
  `history-materialize`, `tiers`, `book-diff`, `book-inspect`, `book-report`,
  `close`, `book-stats`, `spot-check`, `grid-audit`, …) and the Python harness
  under `scripts/` (audit, benchmark, shard verification, worker helpers).
- **Frequency + novelty planning** — `plan-doe --mode freq-novelty` ranks
  frontier positions by book reach times a real-game frequency factor and a
  novelty bonus (branch hot spots, book-vs-human disagreement, unexplored
  positions). See [`docs/FREQ_NOVELTY_V1_0.md`](docs/FREQ_NOVELTY_V1_0.md).
- **Adaptive plan and evaluation ledger** — `plan-adaptive` turns Lichess
  statistics into per-position width/depth (`profiles/adaptive_profiles.json`);
  `history-append`/`history-materialize` keep every evaluation pass in one
  append-only ledger and select or consensus-average the build view. Phase
  rules in the profile: opening/middlegame keeps the full sigmoid,
  `pieces <= 7` is a single exact move (tablebase), `pieces == 8` is the bridge
  band. See [`docs/ADAPTIVE_LICHESS_STAT_V1.md`](docs/ADAPTIVE_LICHESS_STAT_V1.md).
- **ChessBase-style child evaluation (scripts)** — `seed_opening_candidates.py`
  builds the candidate tree (theory seeds in `profiles/theory_seeds.json`,
  Lichess Masters cache, or every legal move under a ply cap; tablebase single
  move at ≤7 pieces), `eval_children_single_pv.py` values each child position
  with one single-PV search (cached by Polyglot key, so transpositions are
  searched once) and joins the parent records that `build-book --profile
  adaptive` reads, and `fetch_lichess_masters_cache.py` fills the resumable
  Masters cache. The CLI does not call these yet. See
  [`docs/CHESSBASE_CHILD_EVAL_DESIGN.md`](docs/CHESSBASE_CHILD_EVAL_DESIGN.md)
  and [`docs/OPENING_CANDIDATE_CONTRACTS.md`](docs/OPENING_CANDIDATE_CONTRACTS.md).
- **Lichess cloud eval, dump filter, depth policy** —
  `fetch_lichess_cloud_eval.py` (small cloud-eval lookups, cached, labelled
  `lichess_cloud_mixed`), `filter_lichess_eval_dump.py` (streams
  `lichess_db_eval.jsonl(.zst)`, keeps only target positions, deepest eval
  wins), and `adaptive_depth.py` (adaptive-v2 policy: depth 18/22 on contested
  positions, the base depth — or base − 4 with `--lower-forced` — on forced
  ones; standalone until wired into `plan-adaptive`). See
  [`docs/LICHESS_CLOUD_EVAL.md`](docs/LICHESS_CLOUD_EVAL.md).
- **FEN normalization** — `uci_records.board_from_fen` and
  `run_stockfish_todo.py` accept 4-field and 6-field FEN rows and cut a
  duplicated `0 1` pair (the malformed 8-field shape), so a position hashes to
  the same Polyglot key across steps.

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
details, [`docs/WDL_TEMPERATURE_DERIVATION.md`](docs/WDL_TEMPERATURE_DERIVATION.md)
for why the adaptive profile uses tau 5.0 (the Elo reading and the
per-engine scale), and [`docs/BUILD_LICHESS_V0_2.md`](docs/BUILD_LICHESS_V0_2.md)
for the v0.2 two-pass streaming builder, its manifest and verification
results.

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
| v1.0 | `plan-lanes`: reach-phase lanes (log reach, sharpness, phases, endgame tunnel) and `auto_frontier.py --policy reach-phase` | [REACH_PHASE_V1_0.md](docs/REACH_PHASE_V1_0.md) |
| v0.10.0 | release milestone (version `0.10.0`, source/tooling only — no `.bin` asset change): reach-phase lanes, runner retry, tunnel dedupe, WAVE 100 / 150+ roadmap | [CHANGELOG.md](CHANGELOG.md) |
| v0.11 | adaptive width/depth from Lichess statistics (`plan-adaptive`, `--profile adaptive`), append-only `eval_history.jsonl` (`history-append`, `history-materialize`), classical opening coverage gate | [ADAPTIVE_LICHESS_STAT_V1.md](docs/ADAPTIVE_LICHESS_STAT_V1.md) |
| v0.11 | ChessBase-style child evaluation scripts: candidate tree, single-PV child values, masters cache, per-move checklist | [CHESSBASE_CHILD_EVAL_DESIGN.md](docs/CHESSBASE_CHILD_EVAL_DESIGN.md), [OPENING_CANDIDATE_CONTRACTS.md](docs/OPENING_CANDIDATE_CONTRACTS.md) |
| v0.11 | Lichess cloud-eval lookups, eval dump stream filter, adaptive-v2 depth policy | [LICHESS_CLOUD_EVAL.md](docs/LICHESS_CLOUD_EVAL.md) |
| v0.11 | PolyWDL@home: $0 contributor shards (24 h lease), commit-reveal bundle, deterministic 2 % spot-check, opt-in leaderboard — specification only | [POLYWDL_AT_HOME_SPEC.md](docs/POLYWDL_AT_HOME_SPEC.md) |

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

```sh
# reach-phase lanes (opening / middlegame / endgame tunnel) + phase statistics
polywdl plan-lanes evals.jsonl --mode freq-novelty --freq gm.freq.jsonl \
    --max-ply 50 --endgame-pieces 12 --endgame-max-ply 120 --endgame-boost 2.0 \
    --out lanes.json --summary lanes.summary.json
# self-driving loop over the three lanes (successive halving, master.bak, build policy)
python3 scripts/auto_frontier.py --policy reach-phase --master master.jsonl \
    --freq gm.freq.jsonl --work work_reach --book book.bin --stockfish stockfish \
    --limit 40 --screen-depth 10 --deep-depth 16 --promote-ratio 0.2
```

### Adaptive width and depth, and the coverage gate (recommended)

A fixed top-k cap cuts main lines: `tier-s` (`top_k: 2`) holds only `c5`/`e5`
after `1. e4` and drops the Najdorf `6. Bg5` (0 of 30 classical lines covered
in the WAVE 66 book). The adaptive path replaces the cap with Lichess
statistics and a value-of-information plan, and gates every build on a
classical opening suite:

```sh
# Lichess statistics cache (public explorer, 1 request per 1.1 s)
python3 scripts/lichess_fetch.py tasks.jsonl -o lichess_stats.jsonl --endpoint masters
# per-position evaluation width (MultiPV 2..8) and depth (10..20)
polywdl plan-adaptive tasks.jsonl --stats lichess_stats.jsonl -o todo.jsonl --max-ply 50
# the todo row carries its own multipv / min_depth (run_stockfish_todo follows them)
python3 scripts/run_stockfish_todo.py todo.jsonl -o wave.jsonl --engine stockfish
# append-only ledger: never overwrite a pass; materialize the build view + report
polywdl history-append -o eval_history.jsonl wave.jsonl --source server --sf-ver sf_19
# consensus view: average passes per move (depth^2*knodes within the depth window)
# and keep the per-move union of passes (up to 20 lines per position)
polywdl history-materialize eval_history.jsonl -o master.jsonl --report history_report.json \
    --consensus --depth-window 8 --max-lines 20
# adaptive profile: no top-k cap, no blunder cut, every PV line kept (multipv 0 = all)
polywdl build-book master.jsonl -o book.bin --profile adaptive --max-ply 50
# hard gates: structure + reachability, then the classical opening coverage
python3 scripts/audit_book.py book.bin --strict
python3 scripts/check_classical_coverage.py book.bin --evals master.jsonl
```

- `--profile adaptive` is the recommended build profile. `tier-s`/`tier-m`/
  `tier-l` (top-k 2/3/3) remain for reproducing earlier assets only.
- `build-book` keeps at most `--multipv` PV lines of a record (default 5);
  `multipv: 0` in the adaptive profile keeps every one.
- `check_classical_coverage.py --evals master.jsonl` classifies each missing
  move as `rebuild_recoverable` (the eval already holds it: rebuild with
  `--profile adaptive`) or `needs_eval` (the engine never returned it: evaluate
  that position again with `plan-adaptive`). Full guide:
  [ADAPTIVE_LICHESS_STAT_V1.md](docs/ADAPTIVE_LICHESS_STAT_V1.md).
- The shipped `laptop_adaptive_v011.bin` was built this way from an
  `eval_history.jsonl` ledger of 32,739 pass records (`multi_pass` 2,154 ·
  `unanimous` 1,416 · `split` 738 · `agreement_mean` 0.833). The consensus
  materialization above keeps the union of moves across passes; the classical
  gate then reaches 30/30 FULL (`focus_ok` 30/30, `missing` 0,
  `position_absent` 0, `move_missing` 0).
- Phase rules in `plan-adaptive`: opening/middlegame keeps the whole sigmoid;
  `pieces <= 7` is planned as one exact move (tablebase answer) and
  `pieces == 8` is the bridge band. The tablebase fetch and the 8-piece bridge
  solver are designed in
  [ADAPTIVE_LICHESS_STAT_V1.md](docs/ADAPTIVE_LICHESS_STAT_V1.md) (§5, §9) and
  not wired into the CLI yet.

## Honest limits

- **The `.bin` stores relative move weights only** — no absolute WDL, no DTZ,
  no 50-move clock and no repetition history. A position's key is the same
  with or without a high halfmove clock, so endgame verdicts that depend on
  the 50-move rule cannot be encoded faithfully.
- **Endgames need Syzygy, not a `.bin`.** 7-piece Syzygy is 16.7 TiB; a
  Polyglot endgame layer would be ~31.8 PiB at one move per position (565 PiB
  with all legal moves). Use Syzygy `.rtbw/.rtbz` (3–5 pieces fit in 939 MiB,
  6–7 via a probe/API) for endings and the `.bin` for openings and the
  transition. Size math, collisions and format limits:
  [`docs/SYZYGY_AND_POLYGLOT_BIN_20270101.md`](docs/SYZYGY_AND_POLYGLOT_BIN_20270101.md).
- **The old `tier-s`/`tier-m`/`tier-l` presets are narrow** (fixed top-k
  2/3/3): they cut main lines (the WAVE 66 `tier-s` book misses `6. Bg5`, the
  `1. e4` French/Caro-Kann/Scandinavian/Pirc/Modern replies and every `1. d4`
  line). Use `--profile adaptive` and the coverage gate above.
- **The rolling laptop book is still small.** `laptop_adaptive_v011.bin` is
  2.37 MB (29,910 positions, 147,840 entries); `GMopenings.bin` is 12.83 MB
  (801,899 entries, 754,337 keys). The next scale target is ~10 MB (~650k
  entries, GMopenings-class). The Tier S/M/L targets (295k / 500k / 1.5M
  positions) and the deep-40/deep-50 cost envelopes assume server-class
  compute; see [`docs/DEEP_EXPANSION_V0_9_9.md`](docs/DEEP_EXPANSION_V0_9_9.md).
- **Some tools are standalone.** `adaptive_depth.py` (adaptive-v2 depth
  policy), the child-evaluation scripts (`seed_opening_candidates.py`,
  `eval_children_single_pv.py`, `fetch_lichess_masters_cache.py`) and the
  tablebase single-move fetch are not yet called by the `polywdl` CLI;
  `plan-adaptive` implements adaptive-v1 width/depth. FEN 4/6-field
  normalization is in `uci_records.py` and `run_stockfish_todo.py`; three older
  scripts (`shard_checks.py`, `seed_opening_candidates.py`,
  `eval_children_single_pv.py`) still append ` 0 1` themselves.
- **Weights are model probabilities** under the SF19 WDL fit at the stored
  evaluation — not measured game results, and not a win/draw/loss verdict.
- **No shards or contributors are published yet**; the compute grid is
  opt-in tooling only (`docs/CONTRIBUTING_COMPUTE.md`).

## Roadmap: ~10 MB expansion, WAVE 100 / 150+

`v0.11.0` is the current source and tooling baseline (Cargo version `0.11.0`):
adaptive width/depth from Lichess statistics, the append-only evaluation
ledger, the classical opening coverage gate, the ChessBase-style
child-evaluation scripts, Lichess cloud-eval lookups and the dump stream
filter, and FEN 4/6-field normalization. The rolling laptop book stays on
[`laptop-deep50-latest`](https://github.com/WhoSia/PolyWDL/releases/tag/laptop-deep50-latest)
(`laptop_adaptive_v011.bin`, 30/30 classical lines) and the server snapshot on
[`server-deep50-w66-20270102`](https://github.com/WhoSia/PolyWDL/releases/tag/server-deep50-w66-20270102).

### Next milestone — ~10 MB (~650k entries, GMopenings-class)

- **Full opening expansion.** Grow the adaptive book from 2.37 MB to ~10 MB
  (~650k entries) across every opening: Lichess Masters breadth-first
  candidates → single-PV child evaluation → ledger → `--profile adaptive`
  build, with `check_classical_coverage.py` as the gate.
- **Wire the adaptive-v2 depth policy.** `scripts/adaptive_depth.py` (deeper
  on contested positions, cheaper on forced ones) becomes part of the Rust
  `plan-adaptive` planner.
- **Tablebase exact rows and the 8-piece bridge.** Single-move fetches for
  `pieces <= 7` and the bridge solver for `pieces == 8`
  (`docs/ADAPTIVE_LICHESS_STAT_V1.md` §5, §9).
- **Finish FEN normalization.** Use the 4/6-field normalizer in the three
  remaining scripts that still append ` 0 1` (`shard_checks.py`,
  `seed_opening_candidates.py`, `eval_children_single_pv.py`).

### WAVE 100 / 150+ reach-phase lane budget

The `reach-phase` lane budget moves in two stages:

| Stage | Opening | Middlegame | Endgame tunnel | Tunnel depth |
|---|---:|---:|---:|---|
| ~WAVE 100 (current default) | 60 % | 25 % | 15 % | `endgame_pieces 12`, `endgame_max_ply 120` |
| WAVE 150+ | 40 % | 35 % | 25 % | deeper tunnel past the current limits |

At WAVE 150+ the opening share drops to 40 % and the budget moves to the core
middlegame (35 %) and the endgame tunnel (25 %), with the tunnel descending
deeper than the current `endgame_pieces` / `endgame_max_ply` limits so blocked
positions past the DAG `max_ply` cap keep getting evaluated.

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
src/doe/              v0.9 DOE planner: config, heap, dag, evalmap, expand, report, tier
src/doe/freq.rs       v1.0 real-game frequency table for --mode freq-novelty
src/cli_doe.rs        polywdl plan-doe / tiers CLI
src/reach.rs          v1.0 reach-phase: log reach, sharpness, phases, endgame tunnel
src/reach_json.rs     plan-lanes plan/summary JSON (polywdl.lanes.v1)
src/cli_lanes.rs      polywdl plan-lanes CLI
src/adaptive.rs       Lichess statistics cache, adaptive-v1 profile, VOI width/depth plan
src/cli_adaptive.rs   polywdl plan-adaptive CLI (polywdl.adaptive_todo.v1 / summary)
src/history.rs        append-only eval ledger: pass record, select, consensus, report
src/cli_history.rs    polywdl history-append / history-materialize CLI
profiles/tier_profiles.json      Tier S/M/L presets (polywdl.tiers.v1)
profiles/worker_profiles.json    worker routes server/laptop/both (polywdl.workers.v1)
profiles/deep_profiles.json      deep-40/deep-50 recipes (polywdl.deep_profiles.v1)
profiles/engine_pins.json        Stockfish 19 SHA-256 pins
profiles/adaptive_profiles.json  adaptive-v1 planner profile (polywdl.adaptive.v1)
profiles/theory_seeds.json       curated opening theory seeds (polywdl.theory_seeds.v1)
scripts/audit_book.py            book auditor (stdlib + optional python-chess BFS)
scripts/bench_vs_gmopenings.py   head-to-head benchmark against GMopenings.bin
scripts/make_freq_table.py       Polyglot book / Lichess explorer cache -> freq JSONL
scripts/run_laptop_worker.ps1    dry-run-first laptop lease helper
scripts/frontier_todo.py         plan-doe --tasks rows -> stockfish todo rows
scripts/auto_frontier.py         self-driving plan-evaluate-merge-build loop (legacy / reach-phase), lock per --work
scripts/lichess_fetch.py         Lichess opening explorer -> offline statistics cache (stdlib)
scripts/check_classical_coverage.py  classical opening coverage gate (suite: fixtures/classical_lines.tsv)
scripts/check_opening_coverage.py    per-move classic openings checklist (34 moves + transpositions)
scripts/seed_opening_candidates.py   candidate tree: theory seeds, masters cache, tablebase at <=7 pieces
scripts/eval_children_single_pv.py   single-PV child values (key-cached) joined to parent records
scripts/fetch_lichess_masters_cache.py  resumable Lichess Masters cache (data/masters_cache.jsonl)
scripts/fetch_lichess_cloud_eval.py  Lichess cloud-eval lookups with a JSONL cache
scripts/filter_lichess_eval_dump.py  stream-filter lichess_db_eval.jsonl(.zst) to target positions
scripts/adaptive_depth.py        adaptive-v2 depth policy (contested / forced), standalone
scripts/uci_records.py           UCI analysis -> Lichess-schema record, 4/6-field FEN normalization
scripts/verify_shard.py          shard verifier (grid contributors)
scripts/verify_status.py         status JSON vs .bin (bytes, sha256, positions, entries)
data/server_deep50_status.json   server deep-50 WAVE 66 status
data/laptop_frontier_status.json last uploaded laptop wave status
fixtures/                        tiny eval, move, Zobrist and opening samples
tests/                           Rust integration tests (DOE diamond, CLI, round-trip, ...)
docs/                            design notes, per-version guides and benchmarks
```

## Verify

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
python3 scripts/test_audit_book.py
python3 scripts/test_bench_vs_gmopenings.py
python3 scripts/test_make_freq_table.py
python3 scripts/test_verify_status.py
python3 scripts/test_reach_phase.py
python3 scripts/test_check_classical_coverage.py
python3 scripts/test_adaptive_depth.py
python3 scripts/test_fen_normalize.py
python3 scripts/test_fetch_lichess_cloud_eval.py
python3 scripts/test_filter_lichess_eval_dump.py
python3 -m pytest -q scripts
```

## v0.9.8: check, merge, and join

```sh
polywdl check-evals incoming.jsonl --min-depth 14
polywdl merge-evals -o master.jsonl master.jsonl incoming.jsonl
```

`merge-evals` keeps the deepest record per position; `build-book` keeps the first
record per key, so merge first. Contributors: see `docs/JOIN_THE_WAVE.md`.

## Upstream audit: Lucas Chess R6 `GMopenings.bin`

An audit of the book shipped with [Lucas Chess R6](https://github.com/lukasmonk/lucaschessR6)
(`Resources/Openings/GMopenings.bin`: 12,830,384 B, 801,899 entries, 754,337
Zobrist keys) found 477,322 unreachable keys (63.28 %) and per-position weight
sums above the `uint16` maximum (`71,431` at the starting position, `70,438`
after `1. e4`). Reported in
[lukasmonk/lucaschessR6#111](https://github.com/lukasmonk/lucaschessR6/issues/111);
the maintainer replied "Thanks for the idea. I have remake the file."
(2027-01-02) and the issue stays open until the remade file lands on `main`.
PolyWDL books hold the invariants that audit checks: 0 unreachable keys and a
weight sum of 65,000 (≤ 65,535) at every position.

## License and data

Licensed under the Apache License, Version 2.0 (see [LICENSE](LICENSE)).
The Lichess open databases used for builds are CC0; the Polyglot book format
is the public `hgm.nubati.net/book_format.html` specification.
