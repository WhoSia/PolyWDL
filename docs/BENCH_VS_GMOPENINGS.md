# Head-to-head benchmark: PolyWDL vs GMopenings.bin

`scripts/bench_vs_gmopenings.py` measures a Polyglot `.bin` book against the
widely distributed Lucas Chess `GMopenings.bin` on structure, weights,
branching, entropy, reachability, transpositions, ply depth, density and a
fixed list of 44 opening probes. Structure, weights, branching and entropy
need only the standard library; reachability, transposition convergence,
depth and probes need `python-chess`.

```sh
python3 scripts/bench_vs_gmopenings.py BOOK.bin --baseline GMopenings.bin \
    --json bench.json --md bench.md
python3 scripts/test_bench_vs_gmopenings.py   # 7 unit tests
```

## Baseline: GMopenings.bin (measured)

12,830,384 bytes (12.83 MB), 801,899 entries, 754,337 unique keys,
SHA-256 `379606402f8bfab1bbdf0c424d1989a058777aaca65a6a4aca993fa5350467d0`.

| Metric | GMopenings.bin |
|---|---:|
| Structural strict check | **FAIL** (2 positions sum > 65,535: max 71,431) |
| Single-move positions | 95.72% (722,070 of 754,337) |
| Branching mean (all / branching only / max) | 1.063 / 2.474 / 15 |
| Weight median / p99 / max | 2 / 38 / 32,767 |
| Weight 1 entries | 278,352 |
| Entropy mean, all positions | 0.0435 bits |
| Entropy mean, branching positions | 1.0179 bits |
| Entropy max | 3.3909 bits |
| Reachable keys with entries | 277,015 |
| Unreachable keys | **477,322 (63.28%)** |
| Unreachable entries / bytes | 485,344 (60.52%) / 7,765,504 B (7.77 MB) |
| Reachable positions incl. leaves | 307,002 (29,987 leaves) |
| Transposition edges / multi-parent keys | 9,554 / 8,497 (2.77%) |
| Max depth (ply) | 64 |
| Reachable entries / MB | 24,672.3 |
| Reachable keys / MB | 21,590.5 |
| Probe positions in book | 44 / 44 (100.0%) |

The weights are GM game-frequency counts: 95.7% of positions have a single
move, the median weight is 2 (so deep splits collapse to 1:1 at weight 1),
2 positions overflow the 16-bit weight-sum convention, and 63.28% of keys
cannot be reached from the starting position at all.

## Win conditions (KPI)

| # | KPI | Target | GMopenings | v0.8 real (balanced) |
|---|---|---|---|---|
| K1 | strict structure (`audit_book.py --strict`) | PASS | FAIL | **PASS** |
| K2 | unreachable keys | 0.00% | 63.28% | **0.00%** |
| K3 | single-move share | ≤ 20% | 95.72% | **12.91%** |
| K4 | entropy mean, branching positions | ≥ 1.4 bits | 1.018 | **1.527** |
| K5 | reachable entries per MB | ≥ 40,000 | 24,672 | **62,500** |
| K6 | volume (entries, reachable keys) | > GM | 801,899 / 277,015 | 12,734 / 3,260 (loss) |
| K7 | probe coverage (44 probes) | ≥ 44/44 | 44/44 | 34/44 (loss) |

Directional score from the script: **11 win / 5 loss / 1 tie** (non-directional
size and depth rows are `n/a`). K6 and K7 are the open gaps for v0.9.

## v0.8 real build: `polywdl_v08_real.bin` (pinned Stockfish 19)

Provenance (all measured):

- Opening positions: `lichess-org/chess-openings` (`a.tsv`–`e.tsv`, CC0-1.0,
  3,865 lines) replayed by `polywdl seed-openings --max-ply 30` → 7,974
  unique positions (ply 0–29).
- Engine: official **Stockfish 19** (`official-stockfish/Stockfish` tag
  `sf_19`, `stockfish-linux-x86-64-universal`), pinned binary SHA-256
  `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`,
  archive SHA-256 `9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f`.
  Track: `pinned_sf` (engine sidecar: Stockfish 19, Threads 1, Hash 128 MB,
  depth 14, MultiPV 5; WDL model `sf19` from `uci.cpp` lines 546–547).
- Eval stream: 7,974 records × depth 14 × MultiPV 5 (7,894 with 5 lines, 80 with
  fewer legal moves), SHA-256
  `2083ce58974ff774d0723cf00f9be1160e587e4e9366555485fe26b8bc21ea7e`.
- Build: `polywdl build-book --profile balanced --sidecar`, manifest
  `"profile": "balanced"`, `"version": "0.8.0"`, wall time 197 ms.
  Output `polywdl_v08_real.bin`: 203,744 bytes, SHA-256
  `d6a91ff20058e9337d71d88ce8c1057dfe78a7ddfdd6da33d5111693c1999175`.
- Truncation: 1,318 book positions had moves cut by the blunder cutoff
  (Δu only 2,569; both Δu and Δcp 954; Δcp only 0), short MultiPV 0.

| Metric | PolyWDL v0.8 real (balanced) | GMopenings.bin | Outcome |
|---|---:|---:|---|
| File size (bytes) | 203,744 | 12,830,384 | n/a |
| Entries | 12,734 | 801,899 | n/a |
| Unique keys (positions) | 3,260 | 754,337 | n/a |
| Structural strict PASS | yes | no | win |
| Positions with sum > 65,535 | 0 | 2 | win |
| Single-move positions (%) | 12.91 | 95.72 | win |
| Branching mean (all) | 3.9061 | 1.0631 | win |
| Branching mean (k>=2) | 4.3371 | 2.474 | win |
| Branching max | 5 | 15 | n/a |
| Weight median | 11,114 | 2 | n/a |
| Weight p99 | 65,000 | 38 | n/a |
| Weight max | 65,000 | 32,767 | n/a |
| Entropy mean, all positions (bits) | 1.3297 | 0.0435 | win |
| Entropy mean, branching (bits) | 1.5269 | 1.0179 | win |
| Entropy max (bits) | 2.321 | 3.3909 | loss |
| Reachable keys with entries | 3,260 | 277,015 | loss |
| Unreachable keys (%) | 0 | 63.28 | win |
| Unreachable entries | 0 | 485,344 | win |
| Unreachable bytes | 0 | 7,765,504 | win |
| Illegal moves on reachable | 0 | 0 | tie |
| Multi-parent (transposed) keys | 492 | 8,497 | loss |
| Transposition edges | 530 | 9,554 | n/a |
| Max depth (ply) | 30 | 64 | n/a |
| Reachable entries / MB | 62500 | 24672.3 | win |
| Reachable keys / MB | 16000.5 | 21590.5 | loss |
| Probe positions in book | 34 | 44 | loss |

Directional score: **11 win / 5 loss / 1 tie** (non-directional rows are `n/a`).

### What the comparison says, and what it does not

Measured, verified: every number in the table above was produced by
`scripts/bench_vs_gmopenings.py` on the two files (JSON reports saved with
the artifact). Also measured: `polywdl close GMopenings.bin` drops the
477,322 unreachable keys (801,899 → 316,555 entries, 12.83 MB → 5.06 MB,
2 overflow positions rescaled, 0 unreachable) and closing the v0.8 book is
byte-identical to the book itself (closure is idempotent).

Not measured here: playing strength / Elo of sampling from the book (needs
engine matches), how often humans enter each line (needs frequency data),
and the consumer's own loading path (the `.bin` is plain Polyglot and was
read by `python-chess` and `polywdl` only).

Honest gaps (losses): volume and probe coverage. GMopenings has 63× more
entries because it covers a whole human game tree; the v0.8 real build only
covers the 7,974 positions that were evaluated. Ten probes are missing from
the balanced book — `1.b3`, `1.g3`, `1.f4`, `1...d5`, `1...g6`, King's Gambit,
King's Indian, Dutch, Benoni, Réti — because the root and early nodes only
carry the top-5 MultiPV lines (after 1.e4 the cut left c5, e5, e6, c6, d6).

## Profile variants on the same Stockfish 19 evals

| Profile | Positions | Entries | Bytes | Single-move | Entropy (branching) | Max ply |
|---|---:|---:|---:|---:|---:|---:|
| balanced | 3,260 | 12,734 | 203,744 | 12.91% | 1.5269 bits | 30 |
| sharp | 748 | 2,093 | 33,488 | 27.81% | 0.9455 bits | 24 |
| wide | 3,738 | 15,380 | 246,080 | 10.09% | 1.6555 bits | 30 |
| tournament | 2,452 | 8,280 | 132,480 | 18.92% | 1.2291 bits | 24 |

All four pass the strict audit (0 unreachable keys). `wide` asks for MultiPV 8
but the eval stream has 5 lines, so it reports `short_multipv_positions=3696`
and gains only from the wider Δu/Δcp cutoffs; `tournament`'s `max_ply 24` is
the reason its max ply is 24.

## Bottleneck for v0.9 (how to beat 13 MB outright)

1. **Evaluation volume.** 7,974 Stockfish 19 depth-14 MultiPV-5 positions
   took 15 min on 4 cores and gave 203 KB of book. 13 MB is ~800k entries,
   i.e. roughly 200k evaluated positions with this branching: about 5 hours
   on 4 cores, or minutes from the CC0 Lichess eval DB (22.55 GB) streamed
   through `zstd -dc | polywdl build-book`, or the v0.6/v0.7 compute grid.
2. **Early-node width.** MultiPV 5 + Δu ≤ 5 at depth 14 dropped 10 of 44
   probes and 4,714 of 7,974 seeds as unreachable. MultiPV 8–10 (or deeper
   search) at the first 4–6 plies is cheaper than evaluating everywhere.
3. **Root balance.** SF19 depth 14 gives `1.e4` 72.0% at the root (GM weights
   give 43.8%); a frequency prior (β > 0) from a public CC0 source is the
   natural lever, and it stays a separate tracked input.
