# Syzygy tablebases and the Polyglot `.bin` endgame question

*Research note, 2027-01-01. Scope: Syzygy endgame tablebases (≤ 7 pieces, WDL50 and
DTZ50'') and the standard Polyglot `.bin` format that PolyWDL writes. No code change is
proposed here; this note fixes the facts, the size envelope and a design recommendation.*

## TL;DR

- A Polyglot entry is only a 64-bit position key, a move and a 16-bit weight. Nothing in
  the format or in its readers restricts it to the opening: endgame positions are legal
  entries and book readers (cutechess, the PolyGlot adapter) look them up exactly like
  opening entries. Stockfish itself has not read `.bin` since 2014.
- A complete endgame `.bin` is impossible. One entry per 7-piece position is already
  ~31.8 PiB (≈ 1,950× the 16.7 TiB Syzygy 7-piece set); every legal move is ~565 PiB.
  All 3-4-5 piece positions are ~2.0 TiB (one move each) or ~29 TiB (all moves) against
  939 MiB for the whole 3-5 Syzygy download.
- The format cannot say what an endgame needs: no half-move clock (rule50), no
  repetition history, no DTZ, no evaluation; `weight` is only a relative probability
  inside one position.
- WDL-only weights are unsafe near the 50-move boundary, and no `.bin` trick repairs it:
  the key ignores the half-move clock (halfmove 0 and 60 give the same key while the
  Syzygy verdict flips from loss to blessed loss).
- Recommendation: two layers at run time — PolyWDL `.bin` for the opening, Syzygy
  (Stockfish `SyzygyPath`, or the Lichess tablebase API for analysis) for the endgame.
  The only complete `.bin` endgame layer that fits on disk is the 3-piece set: 306 MB
  with every legal move, 31 MB with one move per position.

## 1. Syzygy in one page

### 1.1 What is stored: WDL50 and DTZ50''

- **WDL50** is 5-valued, in the context of the FIDE 50-move rule: `+2` win, `+1` win
  prevented by the 50-move rule ("cursed win"), `0` draw, `-1` loss saved by the
  50-move rule ("blessed loss"), `-2` loss (syzygy-tables.info/metrics). Stockfish's
  `WDLScore` enum is the same scale (`WDLLoss = -2 … WDLWin = 2`, `src/syzygy/tbprobe.h`).
- **DTZ50** is the distance to zeroing under the 50-move rule: the number of half-moves
  until the next capture, pawn move or checkmate that keeps the optimal outcome.
  **DTZ50''** adds an offset of 100 when a later endgame phase is the one drawn, so that
  `1 <= DTZ50'' <= 100` if and only if the position is unconditionally winning.
- DTZ50'' is stored **with rounding**: a value `n` may mean `n` or `n+1` (for `n <= 100`)
  or `n-100` / `n+1-100` above 100. Rounding never changes WDL50, but a line may waste
  one ply — enough to change the result when the counter is nearly at 100
  (syzygy-tables.info/metrics).
- The Lichess HTTP API reports the same verdict as `category`
  (`win` / `cursed-win` / `draw` / `blessed-loss` / `loss`, plus `syzygy-win` etc. when
  DTZ rounding leaves the 50-move result unknown) together with `dtz`, `precise_dtz`,
  `dtm` and per-move values.

### 1.2 Files and sizes

Two files per material configuration (e.g. `KRPvKR.rtbw` + `KRPvKR.rtbz`):

- `.rtbw` — WDL, **two-sided** (both sides to move), used during search.
- `.rtbz` — DTZ, **single-sided** (one side omitted to save space), needed only at the
  root, where the position has ≤ 6 (or 7) pieces.

| Pieces | Endgames | WDL (.rtbw) | DTZ (.rtbz) | Total |
|---|---:|---:|---:|---:|
| 3-5 | 145 | 378.1 MiB | 560.9 MiB | 939.0 MiB |
| 6 | 365 | 67.8 GiB | 81.4 GiB | 149.2 GiB |
| 7 | 1001 | 8.5 TiB | 8.3 TiB | 16.7 TiB |

(Mirror total ≈ 17.3 TB; 6-man 68.2 GB WDL + 81.9 GB DTZ and 3-5 378 MB + 561 MB per the
generator README.) The 7-piece set was completed in August 2018 and holds
423,836,835,667,331 unique legal positions in 18.4 TB — about 0.35 bits per position
(Lichess blog). With 6 pieces an 8-bit DTZ map entry sufficed; the longest 7-piece lines
needed wider DTZ values (1,034 half-moves to a winning capture, 656 to a winning pawn
advance). Positions with castling rights are not covered (python-chess docs).

### 1.3 Retrograde analysis, briefly

- Endgame tables are solved by **retrograde analysis**: backward induction over the
  whole state space from known outcomes (terminal positions). In the classic loop one
  enumerates mates first, "un-moves" them to predecessor positions, marks every parent
  of a lost position as won, and marks a position lost only when all of its children are
  won; iterate until no new positions appear (Chess Programming Wiki, *Retrograde
  Analysis*; after K. Thompson 1986).
- Syzygy generates WDL and DTZ in one pass (R. de Man: a "grandfather algorithm with
  2 plies per iteration", 2013), then permutes and compresses the table.
- The cost is memory, not disk: ≥ 16 GB RAM for 6-piece tables and ≥ 1 TB RAM for
  7-piece tables; the 2018 7-piece generation ran five months on a 384-thread,
  > 1 TB RAM machine (Lichess blog). An 8-piece set was estimated at 64 TB RAM and
  2 PB disk. Compression is block-wise: symbol/pair substitution followed by Huffman
  coding (`src/compress.c`, `src/huffman.c`), decompressed on the fly in small blocks.

### 1.4 Probing

- Stockfish exposes `SyzygyPath`, `SyzygyProbeDepth`, `Syzygy50MoveRule` (default true)
  and `SyzygyProbeLimit` (default 7) (`src/engine.cpp`). WDL tables are probed during
  search; DTZ is probed at the root, where `root_probe` takes `pos.rule50_count()` and
  repetition into account (`src/syzygy/tbprobe.cpp`).
- python-chess: `probe_wdl` returns `2/1/0/-1/-2`; `probe_dtz` returns signed
  plies-to-zeroing with the same five cases (Syzygy documentation).
- Lichess: `GET https://tablebase.lichess.ovh/standard?fen=...` (no key, one request at
  a time), covers ≤ 7 pieces.

## 2. The Polyglot `.bin` format, and what it cannot say

A Polyglot book is a flat file of 16-byte big-endian records `>QHHI`, sorted by key
ascending (hgm.nubati.net/book_format.html):

| Bytes | Field | Meaning |
|---:|---|---|
| 8 | `key` | 64-bit Zobrist hash of the position |
| 2 | `move` | to-file 0-2, to-rank 3-5, from-file 6-8, from-rank 9-11, promotion 12-14 |
| 2 | `weight` | relative quality of the move; `0` conventionally deletes the entry |
| 4 | `learn` | learning counters (`learnCount`, `learnPoints`); generated books write 0 |

- The key is `piece ^ castle ^ en-passant ^ turn` over a fixed 781-entry `Random64`
  table; the en-passant file is hashed only when a pawn of the side to move can really
  capture, and the turn slot only for White to move. It contains nothing else.
- Moves: promotion 1-4 = N, B, R, Q; castling is the king moving onto its own rook's
  square (`e1h1`, `e1a1`, `e8h8`, `e8a8`); the zero move `a1a1` is ignored.
- `weight`: Polyglot's own generator stores `2*wins + draws` scaled into 16 bits; readers
  pick a move with probability `weight / sum(weights)` in the position (or the single
  highest weight when random play is off, as in the PolyGlot `BookRandom=false` option).
  The weight means nothing outside its own key group.
- `learn` is written as 0 by generators; enabling book learning lets the adapter rewrite
  it, so it is not a free data channel.
- PolyWDL's weights are not game counts: for each candidate move PolyWDL computes the
  Stockfish 19 WDL expected score `u = 100*(W + D/2)`, drops moves with `Δu > 5` or
  `Δcp > 150`, applies a softmax with `tau = 1.0` and quantises the probabilities to a
  per-position sum of 65,000 with every kept move ≥ 1 (`src/weighting.rs`). It is a move
  preference computed from an evaluation, not an endgame verdict.

So a `.bin` record can hold *which move* and *how much this position prefers it*. It has
no field for:

| Endgame need | In `.bin`? |
|---|---|
| absolute WDL verdict (win/draw/loss) | no — `weight` is relative to siblings |
| DTZ / distance to zeroing | no |
| half-move clock (rule50) | no — not part of the key |
| repetition history | no |
| evaluation | no |
| spare payload | only `learn`, reserved for learning counters |

The half-move clock point is easy to see: `8/2K5/4B3/3N4/8/8/4k3/8 b - - 0 1` and the
same position at halfmove 60 have the same Polyglot key `0x71becd0552e63893`; the
tablebase calls the first a loss for Black (dtz −54) and the second a blessed loss,
because 60 plies of the 100 are already gone.

## 3. Who reads a `.bin`, and how an endgame entry is treated

- **Stockfish does not read books.** "Retire Polyglot Book management" (commit `f4dcec0`,
  2014-06-01) removed `src/book.cpp` and the `Book File`, `Best Book Move` and `OwnBook`
  options: "Book handling belongs to GUI". Today's source tree has no book code, so any
  engine-plus-`.bin` pairing goes through a GUI or an adapter.
- **cutechess** (`--book file.bin`, `--bookdepth N`, default 1000 full moves): on every
  turn `ChessGame::bookMove` returns a move whenever `m_moves.size() < bookDepth*2` and
  the book has entries for `board->key()`. Selection is weighted random over the entries
  (`OpeningBook::move`: `pick = random() % totalWeight`). The move is rejected if it is
  illegal (with a warning) or if it repeats a position. There is no rule50 check and no
  "endgame" test.
- **PolyGlot adapter** (`Book=true`, `BookFile`, `BookRandom` default true, `BookDepth`
  default 256 moves): `book_move()` picks among the legal moves by weight while the full
  move number is below `BookDepth`. No repetition or rule50 check.
- **Conclusion:** an endgame entry is read exactly like an opening entry. The only gates
  are the consumer's move-number cap, move legality, repetition (cutechess only) and a
  positive weight sum. Both readers probe again on every turn (they do not latch "out of
  book"), so a sparse endgame layer works even when the intervening moves are not in the
  book. With one entry per key (weight 65,000) the choice is deterministic; with several
  equal weights the move is random.

