# Dutch

출처: `fixtures/classical_lines.tsv` (Dutch) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. d4</b><br/>PGN 1. d4<br/>FEN rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3<br/>Polyglot 830eb9b20758d1de<br/>W/D/L 4/95/1% · d14"]
  n2["<b>1... f5</b><br/>PGN 1. d4 f5<br/>FEN rnbqkbnr/ppppp1pp/8/5p2/3P4/8/PPP1PPPP/RNBQKBNR w KQkq f6<br/>Polyglot 1761df2bb9d0fc00<br/>미탐색 (unexplored)"]
  n3["<b>2. c4</b><br/>PGN 1. d4 f5 2. c4<br/>FEN rnbqkbnr/ppppp1pp/8/5p2/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3<br/>Polyglot 9b42400ffadf5707<br/>미탐색 (unexplored)"]
  n4["<b>2... Nf6</b><br/>PGN 1. d4 f5 2. c4 Nf6<br/>FEN rnbqkb1r/ppppp1pp/5n2/5p2/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -<br/>Polyglot c0ac74fa57251691<br/>미탐색 (unexplored)"]
  n5["<b>3. Nc3</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3<br/>FEN rnbqkb1r/ppppp1pp/5n2/5p2/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq -<br/>Polyglot 3b3b6c5895c79448<br/>미탐색 (unexplored)"]
  n6["<b>3... g6</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3 g6<br/>FEN rnbqkb1r/ppppp2p/5np1/5p2/2PP4/2N5/PP2PPPP/R1BQKBNR w KQkq -<br/>Polyglot d28f3f03ee480603<br/>미탐색 (unexplored)"]
  n7["<b>4. Nf3</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3<br/>FEN rnbqkb1r/ppppp2p/5np1/5p2/2PP4/2N2N2/PP2PPPP/R1BQKB1R b KQkq -<br/>Polyglot 09ebd3f586ae673e<br/>미탐색 (unexplored)"]
  n8["<b>4... Bg7</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7<br/>FEN rnbqk2r/ppppp1bp/5np1/5p2/2PP4/2N2N2/PP2PPPP/R1BQKB1R w KQkq -<br/>Polyglot b957ee437de9ac94<br/>미탐색 (unexplored)"]
  n9["<b>5. g3</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3<br/>FEN rnbqk2r/ppppp1bp/5np1/5p2/2PP4/2N2NP1/PP2PP1P/R1BQKB1R b KQkq -<br/>Polyglot 95b155029d3e74ac<br/>미탐색 (unexplored)"]
  n10["<b>5... O-O</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3 O-O<br/>FEN rnbq1rk1/ppppp1bp/5np1/5p2/2PP4/2N2NP1/PP2PP1P/R1BQKB1R w KQ -<br/>Polyglot 9f19b8b548679d47<br/>미탐색 (unexplored)"]
  n11["<b>6. Bg2</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3 O-O 6. Bg2<br/>FEN rnbq1rk1/ppppp1bp/5np1/5p2/2PP4/2N2NP1/PP2PPBP/R1BQK2R b KQ -<br/>Polyglot 2ae99bc8058a453e<br/>미탐색 (unexplored)"]
  n12["<b>6... d6</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3 O-O 6. Bg2 d6<br/>FEN rnbq1rk1/ppp1p1bp/3p1np1/5p2/2PP4/2N2NP1/PP2PPBP/R1BQK2R w KQ -<br/>Polyglot 13530da9d7f20c53<br/>미탐색 (unexplored)"]
  n13["<b>7. O-O</b><br/>PGN 1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3 O-O 6. Bg2 d6 7. O-O<br/>FEN rnbq1rk1/ppp1p1bp/3p1np1/5p2/2PP4/2N2NP1/PP2PPBP/R1BQ1RK1 b - -<br/>Polyglot 6d26769dab01d743<br/>미탐색 (unexplored)"]
  n0 -->|d4| n1
  n1 -.->|f5| n2
  n2 -.->|c4| n3
  n3 -.->|Nf6| n4
  n4 -.->|Nc3| n5
  n5 -.->|g6| n6
  n6 -.->|Nf3| n7
  n7 -.->|Bg7| n8
  n8 -.->|g3| n9
  n9 -.->|O-O| n10
  n10 -.->|Bg2| n11
  n11 -.->|d6| n12
  n12 -.->|O-O| n13
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. d4 | `1. d4` | `rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3` | `830eb9b20758d1de` | 4/95/1 | 14 | 탐색됨 |
| 2 | 1... f5 | `1. d4 f5` | `rnbqkbnr/ppppp1pp/8/5p2/3P4/8/PPP1PPPP/RNBQKBNR w KQkq f6` | `1761df2bb9d0fc00` | -/-/- | - | 미탐색 |
| 3 | 2. c4 | `1. d4 f5 2. c4` | `rnbqkbnr/ppppp1pp/8/5p2/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3` | `9b42400ffadf5707` | -/-/- | - | 미탐색 |
| 4 | 2... Nf6 | `1. d4 f5 2. c4 Nf6` | `rnbqkb1r/ppppp1pp/5n2/5p2/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -` | `c0ac74fa57251691` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. d4 f5 2. c4 Nf6 3. Nc3` | `rnbqkb1r/ppppp1pp/5n2/5p2/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq -` | `3b3b6c5895c79448` | -/-/- | - | 미탐색 |
| 6 | 3... g6 | `1. d4 f5 2. c4 Nf6 3. Nc3 g6` | `rnbqkb1r/ppppp2p/5np1/5p2/2PP4/2N5/PP2PPPP/R1BQKBNR w KQkq -` | `d28f3f03ee480603` | -/-/- | - | 미탐색 |
| 7 | 4. Nf3 | `1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3` | `rnbqkb1r/ppppp2p/5np1/5p2/2PP4/2N2N2/PP2PPPP/R1BQKB1R b KQkq -` | `09ebd3f586ae673e` | -/-/- | - | 미탐색 |
| 8 | 4... Bg7 | `1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7` | `rnbqk2r/ppppp1bp/5np1/5p2/2PP4/2N2N2/PP2PPPP/R1BQKB1R w KQkq -` | `b957ee437de9ac94` | -/-/- | - | 미탐색 |
| 9 | 5. g3 | `1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3` | `rnbqk2r/ppppp1bp/5np1/5p2/2PP4/2N2NP1/PP2PP1P/R1BQKB1R b KQkq -` | `95b155029d3e74ac` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3 O-O` | `rnbq1rk1/ppppp1bp/5np1/5p2/2PP4/2N2NP1/PP2PP1P/R1BQKB1R w KQ -` | `9f19b8b548679d47` | -/-/- | - | 미탐색 |
| 11 | 6. Bg2 | `1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3 O-O 6. Bg2` | `rnbq1rk1/ppppp1bp/5np1/5p2/2PP4/2N2NP1/PP2PPBP/R1BQK2R b KQ -` | `2ae99bc8058a453e` | -/-/- | - | 미탐색 |
| 12 | 6... d6 | `1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3 O-O 6. Bg2 d6` | `rnbq1rk1/ppp1p1bp/3p1np1/5p2/2PP4/2N2NP1/PP2PPBP/R1BQK2R w KQ -` | `13530da9d7f20c53` | -/-/- | - | 미탐색 |
| 13 | 7. O-O | `1. d4 f5 2. c4 Nf6 3. Nc3 g6 4. Nf3 Bg7 5. g3 O-O 6. Bg2 d6 7. O-O` | `rnbq1rk1/ppp1p1bp/3p1np1/5p2/2PP4/2N2NP1/PP2PPBP/R1BQ1RK1 b - -` | `6d26769dab01d743` | -/-/- | - | 미탐색 |
