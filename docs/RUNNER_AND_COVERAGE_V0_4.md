# v0.4: Stockfish runner and seed coverage

## Runner

```sh
pip install chess
polywdl plan-stockfish a.tsv b.tsv c.tsv d.tsv e.tsv --db eval.jsonl \
    -o stockfish_todo.jsonl --reuse reuse.jsonl
python3 scripts/run_stockfish_todo.py stockfish_todo.jsonl -o sf.jsonl --limit 20
cat reuse.jsonl sf.jsonl | polywdl build-book -o book.bin
```

- `--limit` defaults to 20 positions so a long run is an explicit choice
  (`--limit 0` runs everything).
- Search depth is each row's `min_depth` (or a larger `--depth`).
- `cp` and `mate` are White's point of view, as in the Lichess eval DB.
- A record is written only if the Polyglot key matches the FEN, every PV first
  move is legal and distinct, and one depth has exact scores for all required
  lines. Failures are listed on stderr and the exit status is 1.
- Resume: keys already in `--out` are skipped and a torn last line is removed.
  An older result weaker than the todo row is refused, because `build-book`
  keeps the first record of a key.
- `<out>.engine.json` records the UCI engine name and version, SHA-256 of the
  command's files, Threads, Hash, MultiPV, depth, script version and the time
  of each run. A resume where any of these differ exits non-zero, and so does
  a result file without the sidecar.
- `--threads 1` (default) with `ucinewgame` per position keeps runs repeatable
  on the same engine binary.

## Coverage

```sh
polywdl coverage a.tsv ... --db eval.jsonl --book book.bin -o coverage.jsonl
```

The command rebuilds the book from `--db` in memory and refuses a `.bin` that
differs. Pass the same tuning flags that built the book. The stream is read
twice and the accepted nodes are held in memory, as in `build-book`.

| fate | meaning |
|---|---|
| `in_book` | the book has moves for the seed |
| `max_ply` | reached at the book's `max_ply`, so not expanded |
| `missing_eval` | no record where the line stops |
| `rejected_eval` | record filtered (`--min-depth`, ...) or without a usable move |
| `cutoff` | the line's move is a PV move dropped by the Δu / Δcp cutoff |
| `not_in_pv` | the line's move is not among the record's `MultiPV` first moves |

`reachable=false` marks an orphan: no book path from the start position. Its
fate is taken where an opening line leaves the book, using the break deepest in
the book when several lines lead there. `stop_ply` is the book ply of that
point. A shallow search is a drop cause only when `--min-depth` filters it.
