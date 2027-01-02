# Sicilian Dragon

출처: `fixtures/classical_lines.tsv` (Sicilian Dragon) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... c5</b><br/>PGN 1. e4 c5<br/>FEN rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6<br/>Polyglot 644d4afe02564aeb<br/>W/D/L 5/94/1% · d14"]
  n3["<b>2. Nf3</b><br/>PGN 1. e4 c5 2. Nf3<br/>FEN rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -<br/>Polyglot bf29a6086ab02bd6<br/>W/D/L 8/92/0% · d14"]
  n4["<b>2... d6</b><br/>PGN 1. e4 c5 2. Nf3 d6<br/>FEN rnbqkbnr/pp2pppp/3p4/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -<br/>Polyglot 86933069b8c862bb<br/>W/D/L 8/92/0% · d14"]
  n5["<b>3. d4</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4<br/>FEN rnbqkbnr/pp2pppp/3p4/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq d3<br/>Polyglot 43a61fc3a9014ff9<br/>W/D/L 5/94/1% · d14"]
  n6["<b>3... cxd4</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4<br/>FEN rnbqkbnr/pp2pppp/3p4/8/3pP3/5N2/PPP2PPP/RNBQKB1R w KQkq -<br/>Polyglot 1cb8a5f6d4f5263f<br/>W/D/L 9/91/0% · d14"]
  n7["<b>4. Nxd4</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4<br/>FEN rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R b KQkq -<br/>Polyglot 7b2cf8abc5c4b411<br/>W/D/L 8/92/0% · d14"]
  n8["<b>4... Nf6</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6<br/>FEN rnbqkb1r/pp2pppp/3p1n2/8/3NP3/8/PPP2PPP/RNBQKB1R w KQkq -<br/>Polyglot 20c2cc5e683ef587<br/>W/D/L 6/94/0% · d14"]
  n9["<b>5. Nc3</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3<br/>FEN rnbqkb1r/pp2pppp/3p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R b KQkq -<br/>Polyglot db55d4fcaadc775e<br/>W/D/L 7/93/0% · d14"]
  n10["<b>5... g6</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6<br/>FEN rnbqkb1r/pp2pp1p/3p1np1/8/3NP3/2N5/PPP2PPP/R1BQKB1R w KQkq -<br/>Polyglot 32e187a7d153e515<br/>미탐색 (unexplored)"]
  n11["<b>6. Be3</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3<br/>FEN rnbqkb1r/pp2pp1p/3p1np1/8/3NP3/2N1B3/PPP2PPP/R2QKB1R b KQkq -<br/>Polyglot 41e93c4b5069fe9b<br/>미탐색 (unexplored)"]
  n12["<b>6... Bg7</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7<br/>FEN rnbqk2r/pp2ppbp/3p1np1/8/3NP3/2N1B3/PPP2PPP/R2QKB1R w KQkq -<br/>Polyglot f15501fdab2e3531<br/>미탐색 (unexplored)"]
  n13["<b>7. f3</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3<br/>FEN rnbqk2r/pp2ppbp/3p1np1/8/3NP3/2N1BP2/PPP3PP/R2QKB1R b KQkq -<br/>Polyglot 9fe4e7cc0be4da40<br/>미탐색 (unexplored)"]
  n14["<b>7... O-O</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3 O-O<br/>FEN rnbq1rk1/pp2ppbp/3p1np1/8/3NP3/2N1BP2/PPP3PP/R2QKB1R w KQ -<br/>Polyglot 954c0a7bdebd33ab<br/>미탐색 (unexplored)"]
  n15["<b>8. Qd2</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3 O-O 8. Qd2<br/>FEN rnbq1rk1/pp2ppbp/3p1np1/8/3NP3/2N1BP2/PPPQ2PP/R3KB1R b KQ -<br/>Polyglot bd5445f41f04ec0b<br/>미탐색 (unexplored)"]
  n16["<b>8... Nc6</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3 O-O 8. Qd2 Nc6<br/>FEN r1bq1rk1/pp2ppbp/2np1np1/8/3NP3/2N1BP2/PPPQ2PP/R3KB1R w KQ -<br/>Polyglot 16b99d160e954908<br/>미탐색 (unexplored)"]
  n17["<b>9. Bc4</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3 O-O 8. Qd2 Nc6 9. Bc4<br/>FEN r1bq1rk1/pp2ppbp/2np1np1/8/2BNP3/2N1BP2/PPPQ2PP/R3K2R b KQ -<br/>Polyglot 750a293e26d69fae<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -->|c5| n2
  n2 -->|Nf3| n3
  n3 -->|d6| n4
  n4 -->|d4| n5
  n5 -->|cxd4| n6
  n6 -->|Nxd4| n7
  n7 -->|Nf6| n8
  n8 -->|Nc3| n9
  n9 -.->|g6| n10
  n10 -.->|Be3| n11
  n11 -.->|Bg7| n12
  n12 -.->|f3| n13
  n13 -.->|O-O| n14
  n14 -.->|Qd2| n15
  n15 -.->|Nc6| n16
  n16 -.->|Bc4| n17
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... c5 | `1. e4 c5` | `rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6` | `644d4afe02564aeb` | 5/94/1 | 14 | 탐색됨 |
| 3 | 2. Nf3 | `1. e4 c5 2. Nf3` | `rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -` | `bf29a6086ab02bd6` | 8/92/0 | 14 | 탐색됨 |
| 4 | 2... d6 | `1. e4 c5 2. Nf3 d6` | `rnbqkbnr/pp2pppp/3p4/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -` | `86933069b8c862bb` | 8/92/0 | 14 | 탐색됨 |
| 5 | 3. d4 | `1. e4 c5 2. Nf3 d6 3. d4` | `rnbqkbnr/pp2pppp/3p4/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq d3` | `43a61fc3a9014ff9` | 5/94/1 | 14 | 탐색됨 |
| 6 | 3... cxd4 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4` | `rnbqkbnr/pp2pppp/3p4/8/3pP3/5N2/PPP2PPP/RNBQKB1R w KQkq -` | `1cb8a5f6d4f5263f` | 9/91/0 | 14 | 탐색됨 |
| 7 | 4. Nxd4 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4` | `rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R b KQkq -` | `7b2cf8abc5c4b411` | 8/92/0 | 14 | 탐색됨 |
| 8 | 4... Nf6 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6` | `rnbqkb1r/pp2pppp/3p1n2/8/3NP3/8/PPP2PPP/RNBQKB1R w KQkq -` | `20c2cc5e683ef587` | 6/94/0 | 14 | 탐색됨 |
| 9 | 5. Nc3 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3` | `rnbqkb1r/pp2pppp/3p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R b KQkq -` | `db55d4fcaadc775e` | 7/93/0 | 14 | 탐색됨 |
| 10 | 5... g6 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6` | `rnbqkb1r/pp2pp1p/3p1np1/8/3NP3/2N5/PPP2PPP/R1BQKB1R w KQkq -` | `32e187a7d153e515` | -/-/- | - | 미탐색 |
| 11 | 6. Be3 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3` | `rnbqkb1r/pp2pp1p/3p1np1/8/3NP3/2N1B3/PPP2PPP/R2QKB1R b KQkq -` | `41e93c4b5069fe9b` | -/-/- | - | 미탐색 |
| 12 | 6... Bg7 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7` | `rnbqk2r/pp2ppbp/3p1np1/8/3NP3/2N1B3/PPP2PPP/R2QKB1R w KQkq -` | `f15501fdab2e3531` | -/-/- | - | 미탐색 |
| 13 | 7. f3 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3` | `rnbqk2r/pp2ppbp/3p1np1/8/3NP3/2N1BP2/PPP3PP/R2QKB1R b KQkq -` | `9fe4e7cc0be4da40` | -/-/- | - | 미탐색 |
| 14 | 7... O-O | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3 O-O` | `rnbq1rk1/pp2ppbp/3p1np1/8/3NP3/2N1BP2/PPP3PP/R2QKB1R w KQ -` | `954c0a7bdebd33ab` | -/-/- | - | 미탐색 |
| 15 | 8. Qd2 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3 O-O 8. Qd2` | `rnbq1rk1/pp2ppbp/3p1np1/8/3NP3/2N1BP2/PPPQ2PP/R3KB1R b KQ -` | `bd5445f41f04ec0b` | -/-/- | - | 미탐색 |
| 16 | 8... Nc6 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3 O-O 8. Qd2 Nc6` | `r1bq1rk1/pp2ppbp/2np1np1/8/3NP3/2N1BP2/PPPQ2PP/R3KB1R w KQ -` | `16b99d160e954908` | -/-/- | - | 미탐색 |
| 17 | 9. Bc4 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 g6 6. Be3 Bg7 7. f3 O-O 8. Qd2 Nc6 9. Bc4` | `r1bq1rk1/pp2ppbp/2np1np1/8/2BNP3/2N1BP2/PPPQ2PP/R3K2R b KQ -` | `750a293e26d69fae` | -/-/- | - | 미탐색 |
