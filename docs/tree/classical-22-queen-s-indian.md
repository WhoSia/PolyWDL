# Queen's Indian

출처: `fixtures/classical_lines.tsv` (Queen's Indian) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. d4</b><br/>PGN 1. d4<br/>FEN rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3<br/>Polyglot 830eb9b20758d1de<br/>W/D/L 4/95/1% · d14"]
  n2["<b>1... e6</b><br/>PGN 1. d4 e6<br/>FEN rnbqkbnr/pppp1ppp/4p3/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -<br/>Polyglot f5794b831f7a418c<br/>미탐색 (unexplored)"]
  n3["<b>2. c4</b><br/>PGN 1. d4 e6 2. c4<br/>FEN rnbqkbnr/pppp1ppp/4p3/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3<br/>Polyglot 795ad4a75c75ea8b<br/>미탐색 (unexplored)"]
  n4["<b>2... Nf6</b><br/>PGN 1. d4 e6 2. c4 Nf6<br/>FEN rnbqkb1r/pppp1ppp/4pn2/8/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -<br/>Polyglot 22b4e052f18fab1d<br/>W/D/L 6/93/1% · d14"]
  n5["<b>3. Nf3</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3<br/>FEN rnbqkb1r/pppp1ppp/4pn2/8/2PP4/5N2/PP2PPPP/RNBQKB1R b KQkq -<br/>Polyglot f9d00ca49969ca20<br/>W/D/L 5/94/1% · d14"]
  n6["<b>3... b6</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3 b6<br/>FEN rnbqkb1r/p1pp1ppp/1p2pn2/8/2PP4/5N2/PP2PPPP/RNBQKB1R w KQkq -<br/>Polyglot 92b945b467ea7dbb<br/>W/D/L 6/93/1% · d14"]
  n7["<b>4. g3</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3<br/>FEN rnbqkb1r/p1pp1ppp/1p2pn2/8/2PP4/5NP1/PP2PP1P/RNBQKB1R b KQkq -<br/>Polyglot be5ffef5873da583<br/>미탐색 (unexplored)"]
  n8["<b>4... Bb7</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7<br/>FEN rn1qkb1r/pbpp1ppp/1p2pn2/8/2PP4/5NP1/PP2PP1P/RNBQKB1R w KQkq -<br/>Polyglot 0ecfb671f56f0a18<br/>W/D/L 6/93/1% · d14"]
  n9["<b>5. Bg2</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2<br/>FEN rn1qkb1r/pbpp1ppp/1p2pn2/8/2PP4/5NP1/PP2PPBP/RNBQK2R b KQkq -<br/>Polyglot bb3f950cb882d261<br/>W/D/L 6/93/1% · d14"]
  n10["<b>5... Be7</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2 Be7<br/>FEN rn1qk2r/pbppbppp/1p2pn2/8/2PP4/5NP1/PP2PPBP/RNBQK2R w KQkq -<br/>Polyglot aff3e6e372297ef0<br/>W/D/L 11/89/0% · d14"]
  n11["<b>6. O-O</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2 Be7 6. O-O<br/>FEN rn1qk2r/pbppbppp/1p2pn2/8/2PP4/5NP1/PP2PPBP/RNBQ1RK1 b kq -<br/>Polyglot d1869dd70edaa5e0<br/>W/D/L 10/90/0% · d14"]
  n12["<b>6... O-O</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2 Be7 6. O-O O-O<br/>FEN rn1q1rk1/pbppbppp/1p2pn2/8/2PP4/5NP1/PP2PPBP/RNBQ1RK1 w - -<br/>Polyglot db2e7060db834c0b<br/>W/D/L 11/89/0% · d14"]
  n13["<b>7. Nc3</b><br/>PGN 1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2 Be7 6. O-O O-O 7. Nc3<br/>FEN rn1q1rk1/pbppbppp/1p2pn2/8/2PP4/2N2NP1/PP2PPBP/R1BQ1RK1 b - -<br/>Polyglot 20b968c21961ced2<br/>미탐색 (unexplored)"]
  n0 -->|d4| n1
  n1 -.->|e6| n2
  n2 -.->|c4| n3
  n3 -->|Nf6| n4
  n4 -->|Nf3| n5
  n5 -->|b6| n6
  n6 -.->|g3| n7
  n7 -->|Bb7| n8
  n8 -->|Bg2| n9
  n9 -->|Be7| n10
  n10 -->|O-O| n11
  n11 -->|O-O| n12
  n12 -.->|Nc3| n13
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. d4 | `1. d4` | `rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3` | `830eb9b20758d1de` | 4/95/1 | 14 | 탐색됨 |
| 2 | 1... e6 | `1. d4 e6` | `rnbqkbnr/pppp1ppp/4p3/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -` | `f5794b831f7a418c` | -/-/- | - | 미탐색 |
| 3 | 2. c4 | `1. d4 e6 2. c4` | `rnbqkbnr/pppp1ppp/4p3/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3` | `795ad4a75c75ea8b` | -/-/- | - | 미탐색 |
| 4 | 2... Nf6 | `1. d4 e6 2. c4 Nf6` | `rnbqkb1r/pppp1ppp/4pn2/8/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -` | `22b4e052f18fab1d` | 6/93/1 | 14 | 탐색됨 |
| 5 | 3. Nf3 | `1. d4 e6 2. c4 Nf6 3. Nf3` | `rnbqkb1r/pppp1ppp/4pn2/8/2PP4/5N2/PP2PPPP/RNBQKB1R b KQkq -` | `f9d00ca49969ca20` | 5/94/1 | 14 | 탐색됨 |
| 6 | 3... b6 | `1. d4 e6 2. c4 Nf6 3. Nf3 b6` | `rnbqkb1r/p1pp1ppp/1p2pn2/8/2PP4/5N2/PP2PPPP/RNBQKB1R w KQkq -` | `92b945b467ea7dbb` | 6/93/1 | 14 | 탐색됨 |
| 7 | 4. g3 | `1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3` | `rnbqkb1r/p1pp1ppp/1p2pn2/8/2PP4/5NP1/PP2PP1P/RNBQKB1R b KQkq -` | `be5ffef5873da583` | -/-/- | - | 미탐색 |
| 8 | 4... Bb7 | `1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7` | `rn1qkb1r/pbpp1ppp/1p2pn2/8/2PP4/5NP1/PP2PP1P/RNBQKB1R w KQkq -` | `0ecfb671f56f0a18` | 6/93/1 | 14 | 탐색됨 |
| 9 | 5. Bg2 | `1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2` | `rn1qkb1r/pbpp1ppp/1p2pn2/8/2PP4/5NP1/PP2PPBP/RNBQK2R b KQkq -` | `bb3f950cb882d261` | 6/93/1 | 14 | 탐색됨 |
| 10 | 5... Be7 | `1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2 Be7` | `rn1qk2r/pbppbppp/1p2pn2/8/2PP4/5NP1/PP2PPBP/RNBQK2R w KQkq -` | `aff3e6e372297ef0` | 11/89/0 | 14 | 탐색됨 |
| 11 | 6. O-O | `1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2 Be7 6. O-O` | `rn1qk2r/pbppbppp/1p2pn2/8/2PP4/5NP1/PP2PPBP/RNBQ1RK1 b kq -` | `d1869dd70edaa5e0` | 10/90/0 | 14 | 탐색됨 |
| 12 | 6... O-O | `1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2 Be7 6. O-O O-O` | `rn1q1rk1/pbppbppp/1p2pn2/8/2PP4/5NP1/PP2PPBP/RNBQ1RK1 w - -` | `db2e7060db834c0b` | 11/89/0 | 14 | 탐색됨 |
| 13 | 7. Nc3 | `1. d4 e6 2. c4 Nf6 3. Nf3 b6 4. g3 Bb7 5. Bg2 Be7 6. O-O O-O 7. Nc3` | `rn1q1rk1/pbppbppp/1p2pn2/8/2PP4/2N2NP1/PP2PPBP/R1BQ1RK1 b - -` | `20b968c21961ced2` | -/-/- | - | 미탐색 |
