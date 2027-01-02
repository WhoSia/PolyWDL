# ChessBase-style child evaluation (design)

Status: merged into `main` (v0.11.0). Nothing here changes the production
defaults (`tau 1.0`, cutoff `Δu <= 5.0 AND Δcp <= 150`, MultiPV 5, Σw 65,000).
The scripts only produce records that `build-book` already reads; the adaptive
build profile (`--profile adaptive`, `multipv: 0`) keeps every PV line.

See `docs/OPENING_CANDIDATE_CONTRACTS.md` for the tablebase, masters cache and
fetch contracts.

## 1. Problem

A node's candidate moves come from its own MultiPV lines. Moves outside the
top N are never seen, so they never become children. The 207-position fixture
shows this: at MultiPV 5, `not_in_pv` removes 119 seed lines; MultiPV 10 only
reduces that to 66 (`docs/MULTIPV_COMPARISON.md`). Raising N costs search on
every node and still leaves a gap.

## 2. Idea

Separate the two jobs that MultiPV mixes together:

1. **Candidates** come from a source, not from the engine. Early plies use a
   curated theory seed table; later plies use a Lichess Masters/Human frequency
   cache (explorer format: `{fen|key, moves: [{uci, white, draws, black}]}`).
   `expand_all_legal_under_ply` can add every legal move under a ply cap.
2. **Values** come from single-PV evaluations of each child position
   (`MultiPV=1`). The child's score is the score of the move that leads to it,
   so each parent move gets a value without asking the engine for N lines.

Steps per position:

```
candidates(parent) -> children (FEN, Polyglot key)
value(child)       -> one single-PV eval, cached by key
parent record      -> pvs = [{cp|mate (white POV), line = move + child PV}]
build-book         -> unchanged; it reads parent records as before
```

## 3. Transposition

Positions are keyed by the Polyglot Zobrist hash (`chess.polyglot.zobrist_hash`,
the same function `uci_records.board_for` checks). Two move orders that reach
the same board have the same key, so the child is evaluated once and the cache
returns the value for every later parent. Example (Two Knights):
`1.e4 e5 2.Nf3 Nc6 3.Bc4 Nf6` and `1.e4 e5 2.Nf3 Nf6 3.Bc4 Nc6` share one key.

The value cache is keyed by key and keeps the deepest record (the same rule as
`merge-evals`). A parent record's `depth` is the minimum depth of its children.

## 4. Colour and mate conventions

Records store cp and mate as White POV, as the Lichess schema does. A child's
White-POV score is therefore already the value of the parent move in White POV:
no sign flip is needed when joining. The builder negates candidates when Black
is to move, as it does today. Mate scores follow `uci_records.to_record`. A
terminal child (checkmate or stalemate) is valued directly: mate 0 or cp 0, with
no engine call.

## 5. Why no top_k

The builder's weights are a softmax over expected score `u` in points (0..100):
`p_i ∝ exp((u_i - u_max)/tau)`. A move with `Δu` gets relative mass `exp(-Δu)`
at `tau = 1`.

- Production cutoff `Δu <= 5`: a cut move has at most `exp(-5) ≈ 0.67 %` of the
  best move's mass. The cut only removes blunders.
- `tier-s` cutoff `Δu <= 1.5`: a cut move can still have `exp(-1.5) ≈ 22 %` of
  the best move's mass. That is a real loss, not a blunder filter.
- `top_k` truncates after the cutoff and before the softmax. A third move with
  30 % of the mass is removed entirely, and the rest are renormalised to
  65,000. The ratios among the kept moves do not change, but the removed move's
  probability is redistributed. The worked example in `DESIGN_V0_1.md`
  (start position `[19, 15, 14]`) gives weights 42.4 / 30.0 / 27.6 %; with
  top_k 2 the third move's 27.6 % disappears.

Decision: this branch adds no `top_k` and changes no cutoff. The joiner emits
every candidate that the source supplies and has a child value. Truncation,
where the source is too broad, is done by the source (seed table, frequency
floor), and its effect is stated in the coverage report.

## 6. Compression

`w_i = max(1, floor(p_i * 65,000))`, remainder to the best move, Σw = 65,000
(unchanged). The error is at most one unit per move (`1/65,000` of the mass).
A move with `p < 1/65,000` is kept at weight 1, which overstates it slightly.
Ratios between moves above that scale are preserved up to rounding.

## 7. Limits

- Single-PV values are not identical to the top line of a MultiPV 5 search.
  Stockfish changes the root search when MultiPV is on (`MULTIPV_COMPARISON.md`
  notes the score changes). Mixing the two in one book needs a measured check.
- Candidates that the source never lists are never evaluated, so the book is
  only as wide as the seed and frequency sources.
- Each candidate costs one child evaluation. Breadth is bounded by the
  candidate count, not by N.
- The joined records carry every candidate, so a record can hold more PVs
  than the default `--multipv 5`. The builder keeps only the first `multipv`
  PVs of a record (default `--multipv 5`), so build with `--profile adaptive`
  (`multipv: 0`, every PV line kept) or `--multipv 0`; a fixed `--multipv`
  must be at least the largest candidate count (the joiner prints it).
- The scripts are standalone on `main` next to the Q522 adaptive pipeline
  (`adaptive.rs`, `eval_history.jsonl`, `auto_frontier.lock`); the CLI does
  not call them yet.

## 8. Files

- `scripts/seed_opening_candidates.py`: candidate tree from theory seeds
  (`profiles/theory_seeds.json`) and the frequency cache, with `--tablebase`
  at 7 pieces.
- `scripts/fetch_lichess_masters_cache.py`: resumable breadth-first masters
  cache (`data/masters_cache.jsonl`) for the seeder; `lichess_fetch.py` is the
  separate given-FEN statistics cache for `plan-adaptive --stats`.
- `scripts/eval_children_single_pv.py`: child values (cached by key), then the
  parent-record join.
- `scripts/check_opening_coverage.py` with
  `tests/fixtures/classic_openings_checklist.json`: per-move checklist report
  (34 expected moves + transposition pairs); the full-line gate is
  `scripts/check_classical_coverage.py` with `fixtures/classical_lines.tsv`.
- `docs/OPENING_CANDIDATE_CONTRACTS.md`: tablebase, masters cache and fetch
  contracts.

## 9. Measurements (this branch)

- Closed loop on `main`, mock engine (`scripts/mock_uci_engine.py ok`, no
  Stockfish on the build machine): 27 parents, 101 candidate slots, 100 child
  searches, 1 cache hit (the Two Knights transposition), 0 failures, cache 100,
  joined max PVs 9. `build-book --profile adaptive` (`multipv=0`) kept all 101
  entries (27 positions, 0 dropped). `check_opening_coverage.py` on that book:
  34/34 checklist moves present, transposition pair ok.
  `check_classical_coverage.py`: Najdorf 6.Bg5 full 13/13, 12/30 focus moves
  ok, 29 lines partial from the seed table depth (no line empty). This checks
  the pipeline and the seed table, not the engine values.
- `laptop_deep50.bin` (the only real book available here): 7/34 checklist moves
  present, 27 missing, transposition pair not in book. Missing: root `c4`, `Nf3`,
  `g3`; all `e4` replies except `e5`; `Bc4`, `d4`, `Nc3`, `h3` after
  `e4 e5 Nf3 Nc6`; the Italian, Two Knights, Scotch and Four Knights lines; the
  Najdorf 6.Bg5 replies and the English Attack.
- `w66` book: not in this environment, so not measured.
- Real Stockfish values: not measured here. The value source is the cache; the
  rest of this document assumes the single-PV values are close to the MultiPV
  top line, which section 7 says needs a check.

