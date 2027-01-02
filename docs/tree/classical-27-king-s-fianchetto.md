# King's Fianchetto

출처: `fixtures/classical_lines.tsv` (King's Fianchetto) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. g3</b><br/>PGN 1. g3<br/>FEN rnbqkbnr/pppppppp/8/8/8/6P1/PPPPPP1P/RNBQKBNR b KQkq -<br/>Polyglot 6add2d59f64624a4<br/>미탐색 (unexplored)"]
  n2["<b>1... d5</b><br/>PGN 1. g3 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/8/6P1/PPPPPP1P/RNBQKBNR w KQkq d6<br/>Polyglot efb70f4d6a926a82<br/>미탐색 (unexplored)"]
  n3["<b>2. Bg2</b><br/>PGN 1. g3 d5 2. Bg2<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/8/6P1/PPPPPPBP/RNBQK1NR b KQkq -<br/>Polyglot 5a472c30277fb2fb<br/>미탐색 (unexplored)"]
  n4["<b>2... Nf6</b><br/>PGN 1. g3 d5 2. Bg2 Nf6<br/>FEN rnbqkb1r/ppp1pppp/5n2/3p4/8/6P1/PPPPPPBP/RNBQK1NR w KQkq -<br/>Polyglot 01a918c58a85f36d<br/>미탐색 (unexplored)"]
  n5["<b>3. d4</b><br/>PGN 1. g3 d5 2. Bg2 Nf6 3. d4<br/>FEN rnbqkb1r/ppp1pppp/5n2/3p4/3P4/6P1/PPP1PPBP/RNBQK1NR b KQkq d3<br/>Polyglot c49c376f9b4cde2f<br/>미탐색 (unexplored)"]
  n6["<b>3... c6</b><br/>PGN 1. g3 d5 2. Bg2 Nf6 3. d4 c6<br/>FEN rnbqkb1r/pp2pppp/2p2n2/3p4/3P4/6P1/PPP1PPBP/RNBQK1NR w KQkq -<br/>Polyglot 56e6da80ec8c0d94<br/>미탐색 (unexplored)"]
  n7["<b>4. Nf3</b><br/>PGN 1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3<br/>FEN rnbqkb1r/pp2pppp/2p2n2/3p4/3P4/5NP1/PPP1PPBP/RNBQK2R b KQkq -<br/>Polyglot 8d823676846a6ca9<br/>미탐색 (unexplored)"]
  n8["<b>4... Bf5</b><br/>PGN 1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3 Bf5<br/>FEN rn1qkb1r/pp2pppp/2p2n2/3p1b2/3P4/5NP1/PPP1PPBP/RNBQK2R w KQkq -<br/>Polyglot 0e9b5ff8338f6524<br/>미탐색 (unexplored)"]
  n9["<b>5. O-O</b><br/>PGN 1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3 Bf5 5. O-O<br/>FEN rn1qkb1r/pp2pppp/2p2n2/3p1b2/3P4/5NP1/PPP1PPBP/RNBQ1RK1 b kq -<br/>Polyglot 70ee24cc4f7cbe34<br/>미탐색 (unexplored)"]
  n10["<b>5... e6</b><br/>PGN 1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3 Bf5 5. O-O e6<br/>FEN rn1qkb1r/pp3ppp/2p1pn2/3p1b2/3P4/5NP1/PPP1PPBP/RNBQ1RK1 w kq -<br/>Polyglot 0699d6fd575e2e66<br/>미탐색 (unexplored)"]
  n11["<b>6. c4</b><br/>PGN 1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3 Bf5 5. O-O e6 6. c4<br/>FEN rn1qkb1r/pp3ppp/2p1pn2/3p1b2/2PP4/5NP1/PP2PPBP/RNBQ1RK1 b kq c3<br/>Polyglot 8aba49d914518561<br/>미탐색 (unexplored)"]
  n0 -.->|g3| n1
  n1 -.->|d5| n2
  n2 -.->|Bg2| n3
  n3 -.->|Nf6| n4
  n4 -.->|d4| n5
  n5 -.->|c6| n6
  n6 -.->|Nf3| n7
  n7 -.->|Bf5| n8
  n8 -.->|O-O| n9
  n9 -.->|e6| n10
  n10 -.->|c4| n11
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. g3 | `1. g3` | `rnbqkbnr/pppppppp/8/8/8/6P1/PPPPPP1P/RNBQKBNR b KQkq -` | `6add2d59f64624a4` | -/-/- | - | 미탐색 |
| 2 | 1... d5 | `1. g3 d5` | `rnbqkbnr/ppp1pppp/8/3p4/8/6P1/PPPPPP1P/RNBQKBNR w KQkq d6` | `efb70f4d6a926a82` | -/-/- | - | 미탐색 |
| 3 | 2. Bg2 | `1. g3 d5 2. Bg2` | `rnbqkbnr/ppp1pppp/8/3p4/8/6P1/PPPPPPBP/RNBQK1NR b KQkq -` | `5a472c30277fb2fb` | -/-/- | - | 미탐색 |
| 4 | 2... Nf6 | `1. g3 d5 2. Bg2 Nf6` | `rnbqkb1r/ppp1pppp/5n2/3p4/8/6P1/PPPPPPBP/RNBQK1NR w KQkq -` | `01a918c58a85f36d` | -/-/- | - | 미탐색 |
| 5 | 3. d4 | `1. g3 d5 2. Bg2 Nf6 3. d4` | `rnbqkb1r/ppp1pppp/5n2/3p4/3P4/6P1/PPP1PPBP/RNBQK1NR b KQkq d3` | `c49c376f9b4cde2f` | -/-/- | - | 미탐색 |
| 6 | 3... c6 | `1. g3 d5 2. Bg2 Nf6 3. d4 c6` | `rnbqkb1r/pp2pppp/2p2n2/3p4/3P4/6P1/PPP1PPBP/RNBQK1NR w KQkq -` | `56e6da80ec8c0d94` | -/-/- | - | 미탐색 |
| 7 | 4. Nf3 | `1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3` | `rnbqkb1r/pp2pppp/2p2n2/3p4/3P4/5NP1/PPP1PPBP/RNBQK2R b KQkq -` | `8d823676846a6ca9` | -/-/- | - | 미탐색 |
| 8 | 4... Bf5 | `1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3 Bf5` | `rn1qkb1r/pp2pppp/2p2n2/3p1b2/3P4/5NP1/PPP1PPBP/RNBQK2R w KQkq -` | `0e9b5ff8338f6524` | -/-/- | - | 미탐색 |
| 9 | 5. O-O | `1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3 Bf5 5. O-O` | `rn1qkb1r/pp2pppp/2p2n2/3p1b2/3P4/5NP1/PPP1PPBP/RNBQ1RK1 b kq -` | `70ee24cc4f7cbe34` | -/-/- | - | 미탐색 |
| 10 | 5... e6 | `1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3 Bf5 5. O-O e6` | `rn1qkb1r/pp3ppp/2p1pn2/3p1b2/3P4/5NP1/PPP1PPBP/RNBQ1RK1 w kq -` | `0699d6fd575e2e66` | -/-/- | - | 미탐색 |
| 11 | 6. c4 | `1. g3 d5 2. Bg2 Nf6 3. d4 c6 4. Nf3 Bf5 5. O-O e6 6. c4` | `rn1qkb1r/pp3ppp/2p1pn2/3p1b2/2PP4/5NP1/PP2PPBP/RNBQ1RK1 b kq c3` | `8aba49d914518561` | -/-/- | - | 미탐색 |
