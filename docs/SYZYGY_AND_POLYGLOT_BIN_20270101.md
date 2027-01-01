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

