# PolyWDL

Stockfish-WDL-weighted Polyglot (`.bin`) opening books: a dependency-free Rust
core plus a Python audit and verification harness.

**Status: v0.1 scaffold.** The WDL model, weighting math, Polyglot codec,
ordered book writer/reader, CLI and auditor are complete and tested. The
large-scale builder — Lichess eval database streaming, BFS tree expansion —
lands in v0.2.

## What it does

- **WDL model** — the exact Stockfish 19 (and 17.1) material-based
  win/draw/loss fit from `src/uci.cpp`.
- **Weights** — expected-score softmax over multi-PV evaluations with a hard
  blunder cutoff, quantized to 16-bit Polyglot weights that sum to 65,000 per
  position and never contain `w = 0`.
- **Format** — standard, spec-pure Polyglot `.bin`: 16-byte big-endian
  `>QHHI` entries, keys ascending, weights descending within a key,
  `learn = 0`, standard castling encoding, per-position weight sum ≤ 65,535.
- **Tooling** — the `polywdl` CLI (`wdl`, `hash`, `stats`, `build-sample`)
  and `scripts/audit_book.py` (structure, reachability, branching, root
  move table).

## Defaults (v0.2 production build)

| Parameter | Value | Meaning |
|---|---:|---|
| WDL model | `sf19` | Stockfish 19 material-based fit |
| `tau` | **1.0** | softmax temperature in WDL expected-score points (`u`) |
| `cutoff_delta_u` | **5.0** | drop moves more than 5.0 `u` points below the best |
| `cutoff_delta_cp` | **150** | drop moves more than 150 cp below the best |
| `beta` | **0.0** | popularity-prior exponent (0 = pure WDL) |
| `multipv` | **5** | PV lines used per position |
| `max_ply` | **30** | tree depth limit for the BFS build (v0.2) |
| weight sum | **65,000** | per position, headroom under 65,535 |
| min weight | **1** | no zero-weight (dead) entries |

The best move is never dropped. The rounding remainder always goes to the
best move; ties break on the lower move code.

## Quick start

```sh
cargo test
cargo run --release -- wdl --cp 19 --material 78
cargo run --release -- stats book.bin
python3 scripts/audit_book.py book.bin
python3 scripts/test_audit_book.py
python3 scripts/verify_with_python_chess.py --book book.bin   # needs: pip install chess
```

Build a small book from Lichess-schema JSONL (v0.1 contract; `.zst` is
decompressed upstream):

```sh
cargo run --release -- build-sample fixtures/sample_eval.jsonl -o sample.bin
zstd -dc lichess_db_eval.jsonl.zst | cargo run --release -- build-sample -o book.bin
```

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

See [`docs/DESIGN_V0_1.md`](docs/DESIGN_V0_1.md) for the maths, format
details, verification and the v0.2 Lichess streaming plan.

## Consumer note (reading the book)

The weights are plain Polyglot weights: a standard reader samples moves
proportionally to `w_i / Σw`. One example consumer is **Lucas Chess R6**,
whose default book reply is *"Always the highest percentage"*
(`BOOK_BEST_MOVE`) — that ignores the distribution and always plays the
top-weighted move. To use the weighted probabilities, set the engine's book
reply to **"Proportional random"** (`BOOK_RANDOM_PROPORTIONAL`) in the engine
settings. Other standard consumers such as `python-chess`, Cute Chess, Arena
and BanksiaGUI read the same file without changes.

## Baseline audit (sanity check)

`scripts/audit_book.py` on the widely distributed Lucas Chess `GMopenings.bin`
(12,830,384 bytes):

- 801,899 entries, 754,337 positions; structure valid, but **2 positions sum
  above 65,535** (root 71,431; after 1.e4 70,438)
- 95.72% of positions have a single move; weight median 2 (frequency-scale
  counts, not evaluations)
- starting-position moves reach 307,002 positions (277,015 book keys +
  29,987 leaves); **477,322 book keys (63.28%) are unreachable** from the
  start position

## Roadmap (v0.2 and Phase 2)

- Stream the Lichess CC0 `lichess_db_eval.jsonl.zst` (22.55 GB, 418,731,891
  positions): optional direct zstd decoding, BFS expansion from the start
  position up to `max_ply = 30`, 100% reachability (no orphan keys),
  transpositions merged, per-build manifest.
- Phase 2 (optional): refine the key early nodes with Stockfish 19 multi-PV
  on a dedicated server-class CPU machine.

## Repository layout

```text
src/wdl.rs            Stockfish 19 / 17.1 WDL model
src/weighting.rs      softmax + blunder cutoff + u16 quantization (production defaults)
src/fen.rs            minimal FEN reader
src/zobrist.rs        Polyglot Zobrist hash (781-entry table in zobrist_table.rs)
src/polyglot.rs       16-byte entry and move codec
src/book.rs           strict writer, reader, binary-search lookup
src/eval.rs           Lichess eval JSONL parser and build-sample pipeline
src/main.rs           polywdl CLI
scripts/audit_book.py        book auditor (stdlib + optional python-chess BFS)
scripts/test_audit_book.py   auditor unit tests
scripts/verify_with_python_chess.py  Zobrist vector + reader cross-check
fixtures/zobrist_vectors.tsv  28 python-chess hash vectors (EP, castling, ...)
fixtures/sample_eval.jsonl    tiny Lichess-schema eval fixture
tests/roundtrip.rs    integration tests (vectors, CLI, book round-trip)
docs/DESIGN_V0_1.md   design notes and v0.2 plan
AGENTS.md             short router for coding agents
```

## License

**Not chosen yet.** No `LICENSE` file is included until the author picks
MIT or Apache-2.0; until then, all rights are reserved. The Lichess open
database used for v0.2 builds is CC0.
