# v0.8: closure, book diagnostics and book profiles

v0.8 adds three things without changing the default `build-book` output:
a reachability closure for *any* book, a diagnostics report (branching,
entropy, depth, truncation reasons), and four named `book_profile` presets.
The `.bin` format, the v0.2 defaults and the two-track source contract are
unchanged.

## `polywdl close` — reachability closure and normalization

```sh
polywdl close BOOK.bin -o CLOSED.bin [--max-ply N] [--json STATS.json]
```

- Walks the book's own moves from the starting position (real move generator:
  castling, en passant, promotions, pins) and keeps only the keys a legal
  path reaches.
- Drops illegal moves; merges duplicate `(key, move)` rows by summing their
  weights; rescales a position whose weight sum exceeds 65,535 down to the
  65,000 headroom (remainder on the best move, every weight ≥ 1); writes
  entries sorted key ascending, weight descending, move ascending.
- `--max-ply N` stops expansion at ply `N` and drops the boundary positions.
- Idempotent: closing a book `build-book` produced returns the same bytes.

Measured on Lucas Chess `GMopenings.bin` (12,830,384 bytes):

```text
input  754,337 positions / 801,899 entries
output 277,015 positions / 316,555 entries  (5,064,880 bytes)
dropped unreachable 477,322 positions / 485,344 entries; illegal 0
normalized: merged 0, rescaled 2 positions (the two >65,535 sums)
transposition edges 9,554; max depth 60
```

The closed file passes `audit_book.py --strict` (0 unreachable, 0 overflow).

## `polywdl book-stats` — diagnostics

```sh
polywdl book-stats BOOK.bin [--json OUT.json]
```

Prints the one-line `stats:` summary also shown by `build-book`, then:

- reachability: reachable positions, reachable keys with entries, unreachable
  positions, transposition edges, illegal moves, max depth;
- branching: mean, mean over branching positions (k ≥ 2), max, single-move
  count and share, histogram;
- entropy: Shannon entropy `H = -Σ p_i log2 p_i` bits (mean over all
  positions, mean over branching positions, max);
- depth histogram.

`build-book` now also prints a `truncation:` line over the emitted positions:
`positions_with_cutoff`, the Δu-only / Δcp-only / both removals, and
`short_multipv_positions` (positions with fewer PV lines than
`min(multipv, legal moves)`). The manifest gains `params.profile` and a
`truncation` object.

## `book_profile` presets

```sh
polywdl build-book EVAL.jsonl -o book.bin --profile sharp
```

| Profile | tau | Δu | Δcp | beta | MultiPV | max_ply |
|---|---:|---:|---:|---:|---:|---:|
| `balanced` (default) | 1.0 | 5.0 | 150 | 0.0 | 5 | 30 |
| `sharp` | 0.35 | 2.0 | 60 | 0.0 | 5 | 30 |
| `wide` | 1.5 | 8.0 | 220 | 0.0 | 8 | 36 |
| `tournament` | 0.5 | 2.5 | 80 | 0.0 | 5 | 24 |

`balanced` equals `BuildConfig::default()` exactly. A profile is applied
before the other flags, so an explicit `--tau`/`--cutoff-u`/`--multipv`/...
overrides it; the chosen name is recorded in `params.profile` (and `null`
when no profile was given).

## WDL model pin

`src/wdl.rs` keeps the Stockfish 19 coefficients from
`official-stockfish/Stockfish` tag `sf_19` (`src/uci.cpp` lines 546–547) and
now has a unit test asserting the exact arrays
(`sf19_coefficients_match_official_uci_cpp`). `sf_19` is the pinned engine
version; `20 dev` is not pinned.

## Tests added

- `src/profile.rs`: balanced == default, parse/catalogue, apply/validate,
  ordering of sharp/wide/tournament against balanced.
- `src/closure.rs`: built fixture book closed byte-for-byte unchanged;
  `depth_map` matches the v0.2 BFS (129 visited, max 17, 2 transpositions);
  orphan and illegal drops; duplicate merge + overflow rescale to 65,000;
  `--max-ply` boundary accounting invariant.
- `src/book_stats.rs`: entropy values, fixture diagnostics (44 positions,
  130 entries, entropy 1.3357 bits), single-move book has zero entropy,
  JSON and summary text.
- `src/build.rs`: truncation summary (3 cutoff positions, 42 short MultiPV),
  stats and profile fields in the manifest.
- `tests/build_book.rs`: `--profile sharp --tau 0.8` (flag wins), every
  preset accepted, unknown profile exits 2.
- `scripts/test_bench_vs_gmopenings.py`: 7 tests for entropy, distribution,
  reachability walk, probe legality and comparison verdict.
