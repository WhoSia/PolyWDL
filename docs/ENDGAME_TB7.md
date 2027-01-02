# Single-move endgame book (at most 7 pieces)

`scripts/build_endgame_tb7.py` writes one optimal move per position of at most
7 pieces (kings included), at weight 65000 (100 %). The move comes from the
Lichess tablebase through `seed_opening_candidates.tablebase_best`, which keeps
exactly one move (see `docs/OPENING_CANDIDATE_CONTRACTS.md` section 1).

- Output: JSONL (`key`, `fen`, `moves` with one entry) and/or a Polyglot `.bin`
  (16-byte big-endian entries, sorted by key, learn 0).
- Polyglot move codes follow `src/polyglot.rs`. Castling is written as
  king-takes-own-rook (`e1h1`), as the format requires.
- Answers are cached by FEN in `data/tb7_cache.json` (git-ignored). Responses
  429 and 5xx back off, with `Retry-After` honoured.
- A position the tablebase does not know is skipped and counted. An illegal
  move in an answer stops the run.
- Not verified here: the live API. Tests use a local fake tablebase only.
