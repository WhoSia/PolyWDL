# v0.3: opening seeds, Stockfish plan, sidecar

## Flow

```sh
# Opening tables: https://github.com/lichess-org/chess-openings (CC0-1.0)
polywdl seed-openings a.tsv b.tsv c.tsv d.tsv e.tsv -o queue.jsonl
zstd -dc lichess_db_eval.jsonl.zst \
  | polywdl plan-stockfish a.tsv b.tsv c.tsv d.tsv e.tsv --db - \
      -o stockfish_todo.jsonl --reuse reuse.jsonl
# run Stockfish on the todo list (not part of PolyWDL), then:
cat reuse.jsonl stockfish_results.jsonl | polywdl build-book -o book.bin --sidecar
```

## Seeds and priority

Every line is replayed with the Rust move generator. Positions at ply
`< max_ply` (30) that have a legal move are merged on the Polyglot Zobrist key.
Queue order: more opening lines through the position, then shallower ply, then
key. The line count measures the opening table, **not** how often games reach
the position.

## Reuse rule

A DB block is reused when it has `depth >= 14` and at least
`min(5, legal moves)` distinct legal first moves with a score. The best such
block (depth, then lines, then knodes) is written to `reuse.jsonl` alone.

That matters: `build-book` picks the deepest block of a record even if it has a
single PV. Feeding it `reuse.jsonl` keeps the multi-PV block; feeding it the
raw DB keeps the v0.2 behaviour.

## `stockfish_todo.jsonl`

One row per position, in priority order: `fen` (four fields), `key`, `ply`,
`lines`, `eco`, `name`, the requested `multipv` and `min_depth`, a `reason`
(`missing` or `insufficient`) and `have.deepest` / `have.widest`
(`depth`, `knodes`, `pv_lines`; `null` when missing).

Results fed to `build-book` use the Lichess schema, where `cp` and `mate` are
from **White's** point of view. UCI engines report them for the side to move,
so negate them when Black is to move.

## Sidecar (`--sidecar`)

Writes `<book>.bin.polywdl.json`; the `.bin` is byte-identical with or without
it. Fields: `schema` (`polywdl.sidecar.v1`), `book_sha256`, `params`
(`tau`, `cutoff_delta_u`, `cutoff_delta_cp`, `cutoff_rule`, `beta`, `max_ply`,
`multipv`) and `search_honesty` over the positions that have entries:
`min_pv_lines`, `shallow_pv_count` (fewer lines than
`min(multipv, legal moves)`), and `depth` (`min`, lower `median`, `max`,
`below_14`). `search_honesty` is `null` for an empty book.

## Δu and centipawns

Measured from `cp = 0`, recomputed in `tests/wdl_equivalence.rs`:

| Threshold | Δcp |
|---|---:|
| SF19 `Δu = 5`, material 78 | 45.6 |
| SF19 `Δu = 5`, material 17 | 60.3 |
| Lichess `ΔW = 5 %` | 54.5 |
| Lichess `ΔW = 10 %` | 110.1 |
| Lichess `ΔW = 20 %` | 230.1 |

These are not constant offsets. Near equality `Δu <= 5` binds long before
`Δcp <= 150`; in clearly decided positions the curve flattens and the
centipawn cutoff is the one that binds.

## Limits

- Seeding does not force a position into the book. `build-book` still keeps
  only what is reachable from the start position through weighted moves.
- PolyWDL does not run Stockfish or convert its output.
- Castling in PV lines may be `e1g1` or the UCI_Chess960 form `e1h1` used by
  the Lichess DB. v0.2 dropped the latter as illegal, so books built from the
  same real input can differ from v0.2 wherever a PV starts with castling.
