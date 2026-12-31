# PolyWDL design notes — v0.1

This document records the design of the v0.1 scaffold: the Polyglot format
contract, the Stockfish WDL math, the weighting model and its confirmed v0.2
production defaults, the JSONL build contract, the verification evidence, and
the v0.2 plan.

## 1. Scope

**v0.1 (this tree)**

- Rust library (`polywdl`) with zero external dependencies: WDL model,
  weighting and quantization, FEN reader, Polyglot Zobrist hash, entry/move
  codec, strict book writer, in-memory and binary-search readers, Lichess
  eval JSONL parser, `build-sample` pipeline.
- `polywdl` CLI: `wdl`, `hash`, `stats`, `build-sample`.
- Python tools: `scripts/audit_book.py` (structural audit + optional
  python-chess reachability walk), `scripts/test_audit_book.py`,
  `scripts/verify_with_python_chess.py`.
- Test fixtures: 28 Zobrist hash vectors generated with python-chess 1.11.2,
  a two-line Lichess-schema eval fixture.

**Not in v0.1** (v0.2/Phase 2, §8)

- Direct `.zst` streaming (decompress upstream with `zstd -dc` for now).
- BFS tree expansion from the starting position, `max_ply` enforcement and
  transposition merging inside the Rust builder.
- A Rust implementation of full move legality (the v0.1 Rust core hashes FEN
  positions; legality/reachability is checked by `python-chess` in the
  Python auditor).
- Popularity priors (`beta > 0` is implemented and tested, but no prior
  source is wired in; default `beta = 0.0`).
- Phase 2 Stockfish 19 multi-PV refinement.

## 2. Architecture

| Module | Responsibility |
|---|---|
| `src/wdl.rs` | Stockfish 19 / 17.1 material-based WDL fit: `a(m)`, `b(m)`, `W`, `D`, `L`, `u` |
| `src/weighting.rs` | cutoff, expected-score softmax, popularity prior, `u16` quantization, production defaults |
| `src/fen.rs` | minimal FEN parser (placement, turn, castling, en passant) and material count |
| `src/zobrist.rs` | Polyglot Zobrist hash; `src/zobrist_table.rs` holds the fixed 781 `u64` table |
| `src/polyglot.rs` | 16-byte entry codec (`>QHHI`) and Polyglot move codec (castling, promotion) |
| `src/book.rs` | strict writer (`validate_entries` + `write_book`), `read_book_bytes`, `BinaryBook` lookup |
| `src/eval.rs` | minimal JSON parser for the Lichess eval schema, block selection, `build-sample` |
| `src/movegen.rs` | v0.2: legal move generation, position transitions, Polyglot move legality |
| `src/build.rs` | v0.2: `build-book` pass 1 (accumulate), pass 2 (BFS prune), manifest |
| `src/sha256.rs` | v0.2: minimal SHA-256 for the manifest |
| `src/main.rs` | CLI arg parsing and reporting |

Data flow of the v0.2 production build (target shape):

```text
lichess_db_eval.jsonl.zst (CC0, 22.55 GB)
        │  zstd -dc  (v0.2: built-in decoder)
        ▼
JSONL records ──► select best evals[] block ──► top-5 PVs (uci, cp/mate) ──► side-to-move cp
        │                                                                         │
        │ FEN ──► Polyglot Zobrist key + material                                │
        ▼                                                                         ▼
   BFS tree from start position (v0.2, max_ply = 30)  ──►  WDL u_i ──► cutoff ──► softmax
        │                                                                         │
        ▼                                                                         ▼
  entries (key asc, weight desc)  ◄────────────────────────────  u16 quantization (Σ = 65,000)
        │
        ▼
    book.bin  ──► audit_book.py / python-chess / any standard Polyglot reader
```

## 3. Polyglot format contract

Every entry is 16 bytes, big-endian:

| offset | size | field | notes |
|---:|---:|---|---|
| 0 | 8 | `key` | 64-bit Polyglot Zobrist hash |
| 8 | 2 | `move` | bits 0-2 to-file, 3-5 to-rank, 6-8 from-file, 9-11 from-rank, 12-14 promotion (0 none, 1 N, 2 B, 3 R, 4 Q) |
| 10 | 2 | `weight` | 1..65,535; 0 conventionally means "deleted" and is never written |
| 12 | 4 | `learn` | always 0 in generated books |

Rules enforced by `book::validate_entries` before anything is written:

1. keys strictly non-decreasing (ascending); same-key rows contiguous;
2. within a key, weights non-increasing (descending), ties allowed;
3. no duplicate `(key, move)`;
4. `weight >= 1` (no dead entries), `learn == 0`;
5. per-position weight sum ≤ 65,535 (PolyWDL emits exactly 65,000).

Castling is encoded as the king's move onto the rook square — `e1h1`,
`e1a1`, `e8h8`, `e8a8` — exactly as the Polyglot book format specifies.
`parse_uci` normalizes standard UCI castling (`e1g1` → `e1h1`), and
`move_to_uci` renders it back. Promotion codes 1-4 map to knight, bishop,
rook, queen.

**Zobrist hash** (fixed 781-entry Random64 table):

- 768 piece slots: `64 * piece_index + square`, where
  `piece_index = 2 * (kind - 1) + color_bit` (kind: pawn 1 .. king 6;
  black = 0, white = 1), square `a1 = 0 .. h8 = 63`;
- 768-771 castling rights: white O-O, white O-O-O, black O-O, black O-O-O;
- 772-779 en passant **file** — hashed only when a pawn of the side to move
  actually attacks the en passant square (a double push alone does not
  count; legality of the reception is irrelevant);
- 780 side to move, hashed only when White is to move.

The starting position key is `0x463b96181691fc9c`.

## 4. Stockfish WDL model

Stockfish 17.1 and later (including 19 / current master) use a material-based
fit in `src/uci.cpp` (`win_rate_params` / `win_rate_model`):

```text
material = P + 3N + 3B + 5R + 9Q              (both sides combined)
m        = clamp(material, 17, 78) / 58
a(m)     = ((as0*m + as1)*m + as2)*m + as3
b(m)     = ((bs0*m + bs1)*m + bs2)*m + bs3
v        = cp * a / 100                        (cp -> internal Value)
W(v)     = 1 / (1 + exp((a - v) / b))
L(v)     = W(-v),   D(v) = 1 - W(v) - L(v)
u        = 100 * (W + D/2)                     WDL expected-score points, 0..100
```

`cp = +100` is exactly `W = 0.50` under this normalization (the fit anchor);
`cp = 0` is exactly `u = 50`. Material is clamped to 17..78 (the fitted
range); a full starting position is material 78.

| Model | `as[0..3]` | `bs[0..3]` |
|---|---|---|
| **SF19** (master, `sf_19`) | -142.72052667, 372.35176398, -340.71073572, 415.23490212 | 5.93832785, 15.61267078, -30.57816876, 69.63866711 |
| SF17.1 | -13.50030198, 40.92780883, -36.82753545, 386.83004070 | 96.53354896, -165.79058388, 90.89679019, 49.29561889 |

SF19 at starting material (78): `a = 283.3334`, `b = 71.1960`.

| cp | W | D | L | u |
|---:|---:|---:|---:|---:|
| -300 | 0.00% | 0.03% | 99.97% | 0.02 |
| -100 | 0.03% | 49.97% | 50.00% | 25.02 |
| -50 | 0.25% | 87.72% | 12.03% | 44.11 |
| 0 | 1.83% | 96.33% | 1.83% | 50.00 |
| 19 | 3.83% | 95.30% | 0.87% | 51.48 |
| 50 | 12.03% | 87.72% | 0.25% | 55.89 |
| 100 | 50.00% | 49.97% | 0.03% | 74.98 |
| 200 | 98.17% | 1.83% | 0.00% | 99.08 |
| 300 | 99.97% | 0.03% | 0.00% | 99.98 |
| 500 | 100.00% | 0.00% | 0.00% | 100.00 |

Notes:

- Stockfish 16.1 and earlier used a ply-based fit — not implemented here;
  opening books should use the material model (SF17.1+).
- The model version used for a build must be recorded in the manifest
  (`wdl_model: sf19`), because the curve width differs between versions.

## 5. Weighting model

For each candidate move `i` (side-to-move centipawns `cp_i`; mate scores map
to ±10,000 cp):

```text
u_i  = 100 * (W(cp_i) + D(cp_i)/2)
keep i  iff  u_max - u_i <= cutoff_delta_u (5.0)  AND  cp_max - cp_i <= cutoff_delta_cp (150)
            (the best move is always kept)
p_i  ∝ exp((u_i - u_max) / tau) * (f_i + 1e-9)^beta
```

### Confirmed v0.2 production defaults

| constant | value | source |
|---|---:|---|
| `DEFAULT_TAU` | **1.0** | expected-score points |
| `DEFAULT_CUTOFF_DELTA_U` | **5.0** | WDL points |
| `DEFAULT_CUTOFF_DELTA_CP` | **150** | centipawns |
| `DEFAULT_BETA` | **0.0** | no popularity prior |
| `DEFAULT_MULTIPV` | **5** | PV lines per position |
| `DEFAULT_MAX_PLY` | **30** | plies, BFS expansion (v0.2) |
| `QUANT_SUM` | **65,000** | per-position weight sum |
| `MAX_POSITION_WEIGHT_SUM` | **65,535** | hard format ceiling |
| `MATE_CP` | **10,000** | mate score mapping |

These live in `src/weighting.rs` (`WeightConfig::default()` /
`WeightConfig::production()`).

### Quantization

1. `w_i = max(1, floor(p_i * 65,000))` — no zero-weight entries.
2. If `Σw < 65,000`, the remainder is added to the best move.
3. A defensive trim loop keeps `Σw == 65,000` for tiny `quant_sum` configs
   (never below 1).
4. Output is sorted by weight descending, then move code ascending. Ties for
   the best move break on the lower move code, so the output is deterministic.

### Why expected-score softmax

- **cp softmax** (`exp(Δcp/T)`) has no stable meaning across game phases: the
  win-probability curve is nonlinear, so the effective temperature drifts.
- **Direct `p ∝ W_i`** saturates in winning positions: +500 vs +100 would
  give 66.7% / 33.3% to a 1-pawn difference.
- **WDL expected-score softmax** scales automatically with win probability:
  blunders (`Δu` tens of points) collapse to ~0 at `tau = 1`, while balanced
  positions keep smooth diversity. The hard cutoff (`Δu ≤ 5`, `Δcp ≤ 150`)
  guarantees no blunder entries regardless of `tau`.

Examples (SF19, defaults):

- start position `[19, 15, 14]` → u `[51.48, 51.13, 51.05]` → weights
  `[27567, 19488, 17945]` = 42.41% / 29.98% / 27.61%
- after 1.e4, black to move `[-22, -27, -32]` → `[33756, 20119, 11125]` =
  51.93% / 30.95% / 17.12%
- `30` vs `-200` cp blunder → the second move is dropped (`Δu` 51.4, `Δcp`
  230); only the best move stays (weight 65,000)

The popularity prior `(f_i + 1e-9)^beta` exists for optional human/GM blend
builds (e.g. `beta = 0.15`); `beta = 0.0` disables it completely.

## 6. `build-sample` JSONL contract (v0.1)

Input is the Lichess open-database eval schema, one position per line:

```json
{"fen":"...","evals":[{"pvs":[{"line":"e2e4 e7e5 g1f3","cp":19}],"knodes":123,"depth":75}]}
```

- `evals[]` may contain several analysis blocks; **the block with the highest
  `depth` wins** (ties: more PVs, then more `knodes`, then earlier block).
- `cp` and `mate` are White-POV in the Lichess schema; candidates are negated
  when Black is to move. `mate` maps to ±10,000 cp.
- The first token of each PV `line` is the candidate move (UCI; standard
  castling is normalized to the Polyglot king-to-rook encoding). Up to
  `multipv` PVs are used.
- `depth` and `knodes` are optional in the parser; unknown JSON fields are
  skipped.
- Malformed lines are counted and skipped. The first occurrence of a position
  key wins; later duplicates are counted and skipped.
- Output entries are sorted (key asc, weight desc, move asc) and validated
  before writing.
- v0.1 does not expand a tree or enforce `max_ply`: the stream must already
  be the connected tree for the book to have 100% reachability. v0.2 adds
  BFS from the starting position with `max_ply = 30` and transposition
  merging.

## 7. Verification evidence

- **Zobrist**: `fixtures/zobrist_vectors.tsv` holds 28 positions generated
  with python-chess 1.11.2 — start position, opening lines, all castling-right
  subsets both sides, en passant squares both with and without a capturing
  pawn (the double-push-only square must not change the hash), promotion.
  `tests/roundtrip.rs` hashes every vector with the Rust implementation;
  `scripts/verify_with_python_chess.py` compares `polywdl hash --fen` output
  with `chess.polyglot.zobrist_hash` — 28/28 match.
- **WDL**: unit tests anchor `cp = +100 → W = 0.50` for both models and for
  material 17..99, symmetry `W(cp) = L(-cp)`, `W + D + L = 1`, `u(0) = 50`,
  and the SF19/SF17.1 starting-material table values above.
- **Weighting**: unit tests pin the defaults, the two Lichess cloud-eval
  distributions above, the AND boundary of the cutoff (Δu 5.0 / Δcp 150,
  including the saturated `500 vs 349` case where Δcp alone drops the move),
  the best-move guarantee, sum 65,000, floor 1, tie-breaking, `tau`
  sharpness and `beta` behavior.
- **Book I/O**: round-trip of valid books; each writer violation
  (`WeightZero`, `LearnNonZero`, `KeyOrder`, `WeightOrder`, `DuplicateMove`,
  `PositionSumOverflow`, `BadLength`) is covered by a test; the
  `BinaryBook::lookup` binary search returns the contiguous group.
- **CLI**: integration test builds a sample book from the fixture, checks the
  weights, stats output and root table; `python-chess` `open_reader` reads
  the same book and matches all entries.
- **Auditor baseline** (`scripts/audit_book.py` on Lucas Chess
  `GMopenings.bin`, 12,830,384 bytes, 801,899 entries):
  754,337 positions; 2 positions over the 65,535 sum (root 71,431; after
  1.e4 70,438); 95.72% single-move; 19,326 castling and 73 promotion
  encodings; weight median 2, max 32,767; from the start position 307,002
  positions are reachable (277,015 with entries, 29,987 leaves), 0 illegal
  moves, max depth 64 ply, and **477,322 of 754,337 book keys (63.28%) are
  unreachable**. The auditor exits 1 on this file because of the two
  sum-over-65,535 positions — the failures PolyWDL exists to fix.

## 8. Roadmap

### v0.2 — production build (implemented)

Implemented in `src/build.rs` (`build-book`) and `src/movegen.rs`; see
[`BUILD_LICHESS_V0_2.md`](BUILD_LICHESS_V0_2.md) for the build guide, the
manifest schema and the fixture verification results.

1. **Lichess eval database**: `lichess_db_eval.jsonl.zst` (CC0, 22.55 GB,
   418,731,891 positions, fields `fen`, `evals[].pvs[].line/cp/mate`,
   `depth`, `knodes`). Read via an optional zstd feature or upstream
   `zstd -dc` pipe.
2. **BFS tree from the start position** — only positions reachable from the
   start position through kept moves are written; transpositions merge on
   key; expansion stops at `max_ply = 30`; candidates come from the eval
   records (a record missing for a node ends that branch).
3. **Defaults** — the confirmed constants in §5 (τ 1.0, Δu 5.0, Δcp 150,
   β 0.0, MultiPV 5, max_ply 30, Σw 65,000).
4. **Manifest** — `input_sha256`, `wdl_model`, `tau`, cutoffs, `beta`,
   `multipv`, `max_ply`, entries, positions, book sha256.
5. **Verification** — audit on the built book must show 100% reachability,
   0 illegal moves, all position sums ≤ 65,000, and a `python-chess`
   round-trip.

### Phase 2 — Stockfish 19 refinement (optional)

- Re-evaluate key early nodes (e.g. `depth < 20` or the first 12-16 plies)
  with Stockfish 19 `MultiPV 5` on a dedicated server-class CPU machine
  (e.g. `go nodes` or fixed depth); SF19 evaluations replace Lichess cps for
  those nodes. Pilot timings must be measured before scheduling long runs.

## 9. References

- Polyglot book format: <https://hgm.nubati.net/book_format.html>
- Stockfish WDL model (`src/uci.cpp`, `sf_19`, `sf_17.1`):
  <https://github.com/official-stockfish/Stockfish> and
  <https://github.com/official-stockfish/WDL_model>
- Lichess open database (CC0): <https://database.lichess.org/>
- python-chess `chess.polyglot`: <https://python-chess.readthedocs.io/>
- Lucas Chess R6 (one example consumer): <https://github.com/lukasmonk/lucaschessR6>
