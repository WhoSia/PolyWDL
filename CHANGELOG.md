# Changelog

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
