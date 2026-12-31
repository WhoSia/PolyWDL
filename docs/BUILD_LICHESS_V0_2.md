# Building a Polyglot book from the Lichess eval database (v0.2)

`polywdl build-book` is the v0.2 production builder: it streams the CC0
Lichess open-database eval JSONL, weights every position with the Stockfish
19 WDL model, and emits a standard Polyglot `.bin` that is **100% reachable**
from the starting position (no orphan keys), with transpositions merged on
the Polyglot Zobrist key and a deterministic SHA-256 manifest.

## Streaming recipe (one line)

Linux / macOS (and any POSIX shell with `zstd`):

```sh
zstd -dc lichess_db_eval.jsonl.zst | polywdl build-book -o lichess_wdl.bin
```

Windows PowerShell:

```powershell
zstd -dc lichess_db_eval.jsonl.zst | .\target\release\polywdl.exe build-book -o lichess_wdl.bin
```

PowerShell pipes native-command output through its text pipeline; for a
22.55 GB stream the raw byte pipe through `cmd` is faster and equivalent:

```powershell
cmd /c "zstd -dc lichess_db_eval.jsonl.zst | target\release\polywdl.exe build-book -o lichess_wdl.bin"
```

`zstd -dc` is the only external tool needed: the builder reads plain JSONL
from `stdin` (or from a file path / `-`), so there is no `libzstd` or C
dependency in `polywdl` and the same command works on Linux, macOS and
Windows. `zstd` also offers the equivalent `zstdcat`.

The book is written to `lichess_wdl.bin` and the manifest to
`lichess_wdl.manifest.json` (default: `<book without .bin>.manifest.json`;
override with `--manifest <path>`).

## Options

| Option | Default | Meaning |
|---|---:|---|
| `-o`, `--out <BOOK.bin>` | required | output Polyglot book |
| `--manifest <JSON>` | `<book>.manifest.json` | manifest output path |
| `--tau <f64>` | `1.0` | softmax temperature in WDL expected-score points (`u`) |
| `--cutoff-u <f64>` | `5.0` | drop moves more than Δu below the best |
| `--cutoff-cp <i32>` | `150` | drop moves more than Δcp below the best |
| `--beta <f64>` | `0.0` | popularity-prior exponent (0 = pure WDL) |
| `--quant-sum <u32>` | `65000` | per-position weight sum (≤ 65,535) |
| `--multipv <n>` | `5` | PV lines used per position |
| `--max-ply <n>` | `30` | BFS expansion depth limit in plies |
| `--model sf19\|sf171` | `sf19` | Stockfish WDL fit |
| `--min-depth <n>` | `0` | reject records whose selected block is shallower |
| `--min-knodes <n>` | `0` | reject records whose selected block used fewer knodes |
| `--min-material <n>` | `0` | reject positions with less `P+3N+3B+5R+9Q` |
| `--min-pieces <n>` | `0` | reject positions with fewer pieces on the board |

The defaults are the confirmed v0.2 production values: `tau = 1.0`
(`u = 100·(W + D/2)`), hard blunder cutoff `Δu ≤ 5.0` **AND** `Δcp ≤ 150`,
`beta = 0.0`, `max_ply = 30`, `MultiPV = 5`, weight sum `65,000`, every
weight `≥ 1`. The best move is never dropped.

## How the two passes work

### Pass 1 — stream, filter, weight

Each JSONL line is read whole and hashed into the input SHA-256. A record
contributes when the highest-`depth` block of `evals[]` passes
`--min-depth` / `--min-knodes`, its FEN parses, and it passes
`--min-material` / `--min-pieces`.

* `cp` / `mate` are White-POV in the Lichess schema and are negated for
  Black to move; `mate` maps to ±10,000 cp.
* The first `multipv` PV moves are checked for **legality** in the record's
  own FEN (illegal PV moves are counted and skipped) and converted to
  Polyglot move codes; duplicate first moves are ignored.
* Weights use the same model as `build-sample`: SF19 material WDL
  `u = 100·(W + D/2)`, softmax `p ∝ exp((u − u_max)/tau)`, hard cutoff
  `Δu > 5.0` or `Δcp > 150` (except the best move), quantized so the
  position sums to 65,000 with `w ≥ 1`.
* Nodes are keyed by the Polyglot Zobrist hash of the FEN, so positions
  that differ only in move counters merge immediately. **The first accepted
  record for a key wins**; later duplicates are counted and skipped.
* Malformed lines are counted (`lines_skipped`) and never abort the run.

### Pass 2 — BFS from the starting position (`max_ply = 30`)

The node map is walked breadth-first from the starting position:

* Every kept Polyglot move is applied to a real chess position (castling,
  en passant, promotion, pins and checks are validated by `src/movegen.rs`)
  and the child's Polyglot Zobrist hash is recomputed from the resulting
  board.
* A key is expanded **once** (its minimum depth): transpositions merge on the
  same Zobrist key and cycles terminate on the visited set.
* Entries are emitted only for keys reached at depth `< max_ply`; every
  move points to a position at depth `≤ max_ply`. A position first reached
  at depth `max_ply` is a leaf: its eval record (if any) is not expanded.
  A position reachable earlier through a transposition is still expanded at
  its minimum depth.
* A branch ends when a child has no eval record (or was filtered out in
  pass 1).
* **Every key that is not expanded is dropped**: never-reached keys
  (`unreachable_dropped_positions`) and depth-boundary keys
  (`beyond_max_ply_dropped_positions`). The emitted keys are exactly the
  expanded ones, so following book moves from the start position reaches
  every key in the book (0 orphan keys).

Entries are sorted (key ascending, weight descending within a key, move
ascending) and validated against the strict Polyglot invariants (16-byte
big-endian `>QHHI`, `learn = 0`, `w ≥ 1`, per-position sum ≤ 65,535, no
duplicate `(key, move)`) before a single byte is written.

## Memory and filters

Pass 1 holds one node per accepted position in memory (a 64-bit key plus up
to `multipv` `(move, weight)` pairs — on the order of 100 bytes per node
including hash-table overhead). With no filters, every usable record of the
full 22.55 GB database (418,731,891 positions) is kept, which needs far
more RAM than a typical machine has.

The four pass-1 filters are independent memory/quality controls:

* `--min-depth 24 --min-knodes 200` keeps only well-searched evals;
* `--min-material 50` / `--min-pieces 20` skip endgame-like records that
  cannot be part of an opening tree;
* choose thresholds from your RAM budget (`accepted nodes × ~100 bytes`).

Filters only reduce which records pass pass 1; pass 2 always guarantees that
no unreachable key can reach the book, so a stricter filter can never leave
orphans behind. A position removed by a filter simply ends its branch.

## Manifest (`polywdl.manifest.v1`)

Deterministic JSON written next to the book (identical across runs except
`wall_time_ms`):

```json
{
  "schema": "polywdl.manifest.v1",
  "tool": "polywdl",
  "version": "0.2.0",
  "params": {
    "wdl_model": "sf19",
    "tau": 1.0,
    "cutoff_delta_u": 5.0,
    "cutoff_delta_cp": 150,
    "beta": 0.0,
    "multipv": 5,
    "max_ply": 30,
    "quant_sum": 65000,
    "min_depth": 0,
    "min_knodes": 0,
    "min_material": 0,
    "min_pieces": 0
  },
  "input": {
    "lines_read": 49,
    "blank_lines": 0,
    "lines_skipped": 0,
    "records_filtered_out": 0,
    "sha256": "60269c54a966a1574579cb805899c8fdeef58958eec280c1fd8c133751cbc853"
  },
  "pass1": {
    "positions_accepted": 48,
    "duplicate_positions_skipped": 1,
    "illegal_pv_moves": 0,
    "positions_without_candidates": 0
  },
  "pass2": {
    "visited_positions": 129,
    "book_positions": 44,
    "entries": 130,
    "illegal_moves_dropped": 0,
    "unreachable_dropped_positions": 4,
    "beyond_max_ply_dropped_positions": 0,
    "dropped_entries": 9,
    "max_ply_reached": 17,
    "depth_histogram": {"0":1,"1":5,"2":14,"3":18,"4":16,"5":17,"6":17,"7":8,"8":5,"9":7,"10":6,"11":2,"12":2,"13":2,"14":2,"15":3,"16":2,"17":2}
  },
  "output": {
    "bytes": 2080,
    "sha256": "d9630c0feac063b2cdc864b42f9c9a55bf9e4c9e7ad5a5814f03610ae053c809"
  },
  "wall_time_ms": 2
}
```

* `input.sha256` — SHA-256 of the raw JSONL stream (uncompressed bytes).
* `input.lines_read` — non-blank lines; `blank_lines` and `lines_skipped`
  (malformed / unusable) are counted separately.
* `pass1.positions_accepted` — records that produced a weighted node.
* `pass2.book_positions` / `pass2.entries` — positions and 16-byte entries
  in the emitted book; `book_positions + unreachable_dropped_positions +
  beyond_max_ply_dropped_positions = positions_accepted`.
* `pass2.unreachable_dropped_positions` — orphans never reached from the
  start position (must be 0 keys left in the book).
* `pass2.max_ply_reached` — deepest BFS ply visited (`≤ max_ply`).
* `pass2.depth_histogram` — visited positions per ply.
* `output.bytes` / `output.sha256` — size and SHA-256 of the `.bin`.
* `wall_time_ms` — the only non-deterministic field.

## Verification on the synthetic fixture

`fixtures/lichess_v02_sample.jsonl` (49 synthetic Lichess-schema records
generated by `scripts/make_build_fixture.py`) exercises an opening tree,
the transposition `1.d4 Nf6 2.c4` = `1.c4 Nf6 2.d4`, castling both sides,
en passant, queen and underpromotions, a 250 cp blunder, a mate PV
(`1.f3 e5 2.g4` → `Qh4#`), a move that walks into mate, orphan deep lines
and a duplicate start record.

```sh
cargo run --release -- build-book fixtures/lichess_v02_sample.jsonl -o sample.bin
python3 scripts/audit_book.py sample.bin --strict
python3 scripts/verify_with_python_chess.py --book sample.bin
```

Measured on the fixture (release build):

| Check | Result |
|---|---|
| input | 49 lines, 48 accepted, 1 duplicate skipped, 0 illegal PV moves |
| book | 44 positions, 130 entries, 2,080 bytes |
| orphans dropped | 4 positions (9 entries): 3 disconnected lines + the mate position behind the dropped `2.g4` |
| reachability (`audit_book.py --strict`) | **129 reachable positions, 44/44 keys reachable, 0 unreachable (0.0%), 0 illegal moves** |
| transpositions | 2 transposition edges, one merged key with 4 moves |
| weight sums | max 65,000, 0 positions over 65,535, `w ≥ 1` everywhere |
| castling / promotion entries | 3 / 4 (queen, rook, bishop, knight) |
| deterministic rerun | identical `.bin` bytes and identical `output.sha256` (`d9630c0f…`) |
| `verify_with_python_chess.py` | 130/130 entries match `chess.polyglot.open_reader`, root sum 65,000 |

Starting-position distribution on the fixture (cp 19 / 15 / 14 / 12 / −28):

| move | weight | share |
|---|---:|---:|
| e2e4 | 22,162 | 34.10% |
| d2d4 | 15,666 | 24.10% |
| g1f3 | 14,426 | 22.19% |
| c2c4 | 12,284 | 18.90% |
| f2f3 | 462 | 0.71% |

Note that the mate PV (`d8h4`) is weighted as +10,000 cp in pass 1, but the
position before it is only reachable through `2.g4`, which the 150 cp
cutoff drops as a blunder — so the mate position ends up as an unreachable
orphan and is pruned. The move-into-mate blunder never enters the book.

## Determinism

The builder is single-threaded and iterates only in deterministic orders
(BFS queue order by weight-desc then move-asc; final entry sort by key asc,
weight desc, move asc). Running the same input twice produces byte-identical
`.bin` files and identical manifest fields except `wall_time_ms`.
