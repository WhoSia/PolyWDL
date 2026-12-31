# Changelog

## 0.7.0

- `build-book --shards <ROOT>` reads verified grid shards.
- `--source-mode pinned-only` (default) or `pinned-plus-lichess-prior`;
  `--selected-out` writes the chosen records.
- The manifest and sidecar gain a `sources` object for shard input.

Plain JSONL builds and their `.bin` output are unchanged.

## 0.6.0

- Volunteer compute grid, design and tools only: shard planner, record schema,
  verifier, progress report and an opt-in worker stub. No shards are published.
- Design (not implemented) of `build-book` source modes.

`build-book` and the `.bin` output are unchanged.

## 0.5.0

- The Stockfish runner writes `<out>.engine.json` and refuses mixed runs.
  Results made by 0.4.0 have no sidecar and cannot be resumed.
- `coverage` reports the moves removed by the cutoff.
- `scripts/compare_multipv.py` and a MultiPV 5/8/10 measurement.

Defaults and `.bin` output are unchanged.

## 0.4.0

- `scripts/run_stockfish_todo.py`: evaluates the Stockfish queue into
  Lichess-schema JSONL, with resume.
- `coverage`: shows which opening seeds survive into a `.bin` and why not.

Book building and the existing commands behave as before.

## 0.3.0

- `seed-openings` and `plan-stockfish`: opening seeds from
  `lichess-org/chess-openings`, joined with the Lichess eval DB.
- `build-book --sidecar`: optional `<book>.bin.polywdl.json` (schema v1).
- Fix: castling PV moves in UCI_Chess960 form (`e1h1`) were dropped as
  illegal. Books built from real Lichess data can differ from 0.2.0.
- Tests pinning the SF19 `Δu` and Lichess win-percent centipawn equivalences.

The `.bin` format and the existing commands are unchanged.

## 0.2.0

- Streaming `build-book` with BFS pruning and a SHA-256 manifest.
