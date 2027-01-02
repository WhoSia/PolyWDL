# King's Indian

출처: `fixtures/classical_lines.tsv` (King's Indian) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. d4</b><br/>PGN 1. d4<br/>FEN rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3<br/>Polyglot 830eb9b20758d1de<br/>W/D/L 4/95/1% · d14"]
  n2["<b>1... Nf6</b><br/>PGN 1. d4 Nf6<br/>FEN rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -<br/>Polyglot d8e08d47aaa29048<br/>W/D/L 5/94/1% · d14"]
  n3["<b>2. c4</b><br/>PGN 1. d4 Nf6 2. c4<br/>FEN rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3<br/>Polyglot 54c31263e9ad3b4f<br/>W/D/L 5/94/1% · d14"]
  n4["<b>2... g6</b><br/>PGN 1. d4 Nf6 2. c4 g6<br/>FEN rnbqkb1r/pppppp1p/5np1/8/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -<br/>Polyglot bd7741389222a904<br/>미탐색 (unexplored)"]
  n5["<b>3. Nc3</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3<br/>FEN rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq -<br/>Polyglot 46e0599a50c02bdd<br/>미탐색 (unexplored)"]
  n6["<b>3... Bg7</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7<br/>FEN rnbqk2r/ppppppbp/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR w KQkq -<br/>Polyglot f65c642cab87e077<br/>미탐색 (unexplored)"]
  n7["<b>4. e4</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4<br/>FEN rnbqk2r/ppppppbp/5np1/8/2PPP3/2N5/PP3PPP/R1BQKBNR b KQkq e3<br/>Polyglot 325b696440075d7d<br/>미탐색 (unexplored)"]
  n8["<b>4... d6</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6<br/>FEN rnbqk2r/ppp1ppbp/3p1np1/8/2PPP3/2N5/PP3PPP/R1BQKBNR w KQkq -<br/>Polyglot 0be1ff05927f1410<br/>미탐색 (unexplored)"]
  n9["<b>5. Nf3</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3<br/>FEN rnbqk2r/ppp1ppbp/3p1np1/8/2PPP3/2N2N2/PP3PPP/R1BQKB1R b KQkq -<br/>Polyglot d08513f3fa99752d<br/>미탐색 (unexplored)"]
  n10["<b>5... O-O</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O<br/>FEN rnbq1rk1/ppp1ppbp/3p1np1/8/2PPP3/2N2N2/PP3PPP/R1BQKB1R w KQ -<br/>Polyglot da2dfe442fc09cc6<br/>미탐색 (unexplored)"]
  n11["<b>6. Be2</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2<br/>FEN rnbq1rk1/ppp1ppbp/3p1np1/8/2PPP3/2N2N2/PP2BPPP/R1BQK2R b KQ -<br/>Polyglot a9ad7dbd2ee5d665<br/>미탐색 (unexplored)"]
  n12["<b>6... e5</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5<br/>FEN rnbq1rk1/ppp2pbp/3p1np1/4p3/2PPP3/2N2N2/PP2BPPP/R1BQK2R w KQ e6<br/>Polyglot 23d575f7bd002e53<br/>미탐색 (unexplored)"]
  n13["<b>7. O-O</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5 7. O-O<br/>FEN rnbq1rk1/ppp2pbp/3p1np1/4p3/2PPP3/2N2N2/PP2BPPP/R1BQ1RK1 b - -<br/>Polyglot 5da00ec3c1f3f543<br/>미탐색 (unexplored)"]
  n14["<b>7... Nc6</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5 7. O-O Nc6<br/>FEN r1bq1rk1/ppp2pbp/2np1np1/4p3/2PPP3/2N2N2/PP2BPPP/R1BQ1RK1 w - -<br/>Polyglot f64dd621d0625040<br/>미탐색 (unexplored)"]
  n15["<b>8. d5</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5 7. O-O Nc6 8. d5<br/>FEN r1bq1rk1/ppp2pbp/2np1np1/3Pp3/2P1P3/2N2N2/PP2BPPP/R1BQ1RK1 b - -<br/>Polyglot 4c4595724944c61d<br/>미탐색 (unexplored)"]
  n16["<b>8... Ne7</b><br/>PGN 1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5 7. O-O Nc6 8. d5 Ne7<br/>FEN r1bq1rk1/ppp1npbp/3p1np1/3Pp3/2P1P3/2N2N2/PP2BPPP/R1BQ1RK1 w - -<br/>Polyglot 48adbd2303c24d0c<br/>미탐색 (unexplored)"]
  n0 -->|d4| n1
  n1 -->|Nf6| n2
  n2 -->|c4| n3
  n3 -.->|g6| n4
  n4 -.->|Nc3| n5
  n5 -.->|Bg7| n6
  n6 -.->|e4| n7
  n7 -.->|d6| n8
  n8 -.->|Nf3| n9
  n9 -.->|O-O| n10
  n10 -.->|Be2| n11
  n11 -.->|e5| n12
  n12 -.->|O-O| n13
  n13 -.->|Nc6| n14
  n14 -.->|d5| n15
  n15 -.->|Ne7| n16
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. d4 | `1. d4` | `rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3` | `830eb9b20758d1de` | 4/95/1 | 14 | 탐색됨 |
| 2 | 1... Nf6 | `1. d4 Nf6` | `rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -` | `d8e08d47aaa29048` | 5/94/1 | 14 | 탐색됨 |
| 3 | 2. c4 | `1. d4 Nf6 2. c4` | `rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3` | `54c31263e9ad3b4f` | 5/94/1 | 14 | 탐색됨 |
| 4 | 2... g6 | `1. d4 Nf6 2. c4 g6` | `rnbqkb1r/pppppp1p/5np1/8/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -` | `bd7741389222a904` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. d4 Nf6 2. c4 g6 3. Nc3` | `rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq -` | `46e0599a50c02bdd` | -/-/- | - | 미탐색 |
| 6 | 3... Bg7 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7` | `rnbqk2r/ppppppbp/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR w KQkq -` | `f65c642cab87e077` | -/-/- | - | 미탐색 |
| 7 | 4. e4 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4` | `rnbqk2r/ppppppbp/5np1/8/2PPP3/2N5/PP3PPP/R1BQKBNR b KQkq e3` | `325b696440075d7d` | -/-/- | - | 미탐색 |
| 8 | 4... d6 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6` | `rnbqk2r/ppp1ppbp/3p1np1/8/2PPP3/2N5/PP3PPP/R1BQKBNR w KQkq -` | `0be1ff05927f1410` | -/-/- | - | 미탐색 |
| 9 | 5. Nf3 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3` | `rnbqk2r/ppp1ppbp/3p1np1/8/2PPP3/2N2N2/PP3PPP/R1BQKB1R b KQkq -` | `d08513f3fa99752d` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O` | `rnbq1rk1/ppp1ppbp/3p1np1/8/2PPP3/2N2N2/PP3PPP/R1BQKB1R w KQ -` | `da2dfe442fc09cc6` | -/-/- | - | 미탐색 |
| 11 | 6. Be2 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2` | `rnbq1rk1/ppp1ppbp/3p1np1/8/2PPP3/2N2N2/PP2BPPP/R1BQK2R b KQ -` | `a9ad7dbd2ee5d665` | -/-/- | - | 미탐색 |
| 12 | 6... e5 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5` | `rnbq1rk1/ppp2pbp/3p1np1/4p3/2PPP3/2N2N2/PP2BPPP/R1BQK2R w KQ e6` | `23d575f7bd002e53` | -/-/- | - | 미탐색 |
| 13 | 7. O-O | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5 7. O-O` | `rnbq1rk1/ppp2pbp/3p1np1/4p3/2PPP3/2N2N2/PP2BPPP/R1BQ1RK1 b - -` | `5da00ec3c1f3f543` | -/-/- | - | 미탐색 |
| 14 | 7... Nc6 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5 7. O-O Nc6` | `r1bq1rk1/ppp2pbp/2np1np1/4p3/2PPP3/2N2N2/PP2BPPP/R1BQ1RK1 w - -` | `f64dd621d0625040` | -/-/- | - | 미탐색 |
| 15 | 8. d5 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5 7. O-O Nc6 8. d5` | `r1bq1rk1/ppp2pbp/2np1np1/3Pp3/2P1P3/2N2N2/PP2BPPP/R1BQ1RK1 b - -` | `4c4595724944c61d` | -/-/- | - | 미탐색 |
| 16 | 8... Ne7 | `1. d4 Nf6 2. c4 g6 3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5 7. O-O Nc6 8. d5 Ne7` | `r1bq1rk1/ppp1npbp/3p1np1/3Pp3/2P1P3/2N2N2/PP2BPPP/R1BQ1RK1 w - -` | `48adbd2303c24d0c` | -/-/- | - | 미탐색 |
