# Pirc Austrian

출처: `fixtures/classical_lines.tsv` (Pirc Austrian) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... d6</b><br/>PGN 1. e4 d6<br/>FEN rnbqkbnr/ppp1pppp/3p4/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot bb860d312f6908fb<br/>미탐색 (unexplored)"]
  n3["<b>2. d4</b><br/>PGN 1. e4 d6 2. d4<br/>FEN rnbqkbnr/ppp1pppp/3p4/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3<br/>Polyglot 7eb3229b3ea025b9<br/>미탐색 (unexplored)"]
  n4["<b>2... Nf6</b><br/>PGN 1. e4 d6 2. d4 Nf6<br/>FEN rnbqkb1r/ppp1pppp/3p1n2/8/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -<br/>Polyglot 255d166e935a642f<br/>미탐색 (unexplored)"]
  n5["<b>3. Nc3</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3<br/>FEN rnbqkb1r/ppp1pppp/3p1n2/8/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -<br/>Polyglot deca0ecc51b8e6f6<br/>미탐색 (unexplored)"]
  n6["<b>3... g6</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3 g6<br/>FEN rnbqkb1r/ppp1pp1p/3p1np1/8/3PP3/2N5/PPP2PPP/R1BQKBNR w KQkq -<br/>Polyglot 377e5d972a3774bd<br/>미탐색 (unexplored)"]
  n7["<b>4. Be3</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3<br/>FEN rnbqkb1r/ppp1pp1p/3p1np1/8/3PP3/2N1B3/PPP2PPP/R2QKBNR b KQkq -<br/>Polyglot 4476e67bab0d6f33<br/>미탐색 (unexplored)"]
  n8["<b>4... Bg7</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7<br/>FEN rnbqk2r/ppp1ppbp/3p1np1/8/3PP3/2N1B3/PPP2PPP/R2QKBNR w KQkq -<br/>Polyglot f4cadbcd504aa499<br/>미탐색 (unexplored)"]
  n9["<b>5. Qd2</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2<br/>FEN rnbqk2r/ppp1ppbp/3p1np1/8/3PP3/2N1B3/PPPQ1PPP/R3KBNR b KQkq -<br/>Polyglot dcd2944291f37b39<br/>미탐색 (unexplored)"]
  n10["<b>5... c6</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2 c6<br/>FEN rnbqk2r/pp2ppbp/2pp1np1/8/3PP3/2N1B3/PPPQ1PPP/R3KBNR w KQkq -<br/>Polyglot 4ea879ade633a882<br/>미탐색 (unexplored)"]
  n11["<b>6. f3</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2 c6 6. f3<br/>FEN rnbqk2r/pp2ppbp/2pp1np1/8/3PP3/2N1BP2/PPPQ2PP/R3KBNR b KQkq -<br/>Polyglot 20199f9c46f947f3<br/>미탐색 (unexplored)"]
  n12["<b>6... b5</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2 c6 6. f3 b5<br/>FEN rnbqk2r/p3ppbp/2pp1np1/1p6/3PP3/2N1BP2/PPPQ2PP/R3KBNR w KQkq b6<br/>Polyglot 401df589dd54face<br/>미탐색 (unexplored)"]
  n13["<b>7. Nge2</b><br/>PGN 1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2 c6 6. f3 b5 7. Nge2<br/>FEN rnbqk2r/p3ppbp/2pp1np1/1p6/3PP3/2N1BP2/PPPQN1PP/R3KB1R b KQkq -<br/>Polyglot 54b91e46f57ff730<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -.->|d6| n2
  n2 -.->|d4| n3
  n3 -.->|Nf6| n4
  n4 -.->|Nc3| n5
  n5 -.->|g6| n6
  n6 -.->|Be3| n7
  n7 -.->|Bg7| n8
  n8 -.->|Qd2| n9
  n9 -.->|c6| n10
  n10 -.->|f3| n11
  n11 -.->|b5| n12
  n12 -.->|Nge2| n13
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... d6 | `1. e4 d6` | `rnbqkbnr/ppp1pppp/3p4/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -` | `bb860d312f6908fb` | -/-/- | - | 미탐색 |
| 3 | 2. d4 | `1. e4 d6 2. d4` | `rnbqkbnr/ppp1pppp/3p4/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3` | `7eb3229b3ea025b9` | -/-/- | - | 미탐색 |
| 4 | 2... Nf6 | `1. e4 d6 2. d4 Nf6` | `rnbqkb1r/ppp1pppp/3p1n2/8/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -` | `255d166e935a642f` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. e4 d6 2. d4 Nf6 3. Nc3` | `rnbqkb1r/ppp1pppp/3p1n2/8/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -` | `deca0ecc51b8e6f6` | -/-/- | - | 미탐색 |
| 6 | 3... g6 | `1. e4 d6 2. d4 Nf6 3. Nc3 g6` | `rnbqkb1r/ppp1pp1p/3p1np1/8/3PP3/2N5/PPP2PPP/R1BQKBNR w KQkq -` | `377e5d972a3774bd` | -/-/- | - | 미탐색 |
| 7 | 4. Be3 | `1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3` | `rnbqkb1r/ppp1pp1p/3p1np1/8/3PP3/2N1B3/PPP2PPP/R2QKBNR b KQkq -` | `4476e67bab0d6f33` | -/-/- | - | 미탐색 |
| 8 | 4... Bg7 | `1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7` | `rnbqk2r/ppp1ppbp/3p1np1/8/3PP3/2N1B3/PPP2PPP/R2QKBNR w KQkq -` | `f4cadbcd504aa499` | -/-/- | - | 미탐색 |
| 9 | 5. Qd2 | `1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2` | `rnbqk2r/ppp1ppbp/3p1np1/8/3PP3/2N1B3/PPPQ1PPP/R3KBNR b KQkq -` | `dcd2944291f37b39` | -/-/- | - | 미탐색 |
| 10 | 5... c6 | `1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2 c6` | `rnbqk2r/pp2ppbp/2pp1np1/8/3PP3/2N1B3/PPPQ1PPP/R3KBNR w KQkq -` | `4ea879ade633a882` | -/-/- | - | 미탐색 |
| 11 | 6. f3 | `1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2 c6 6. f3` | `rnbqk2r/pp2ppbp/2pp1np1/8/3PP3/2N1BP2/PPPQ2PP/R3KBNR b KQkq -` | `20199f9c46f947f3` | -/-/- | - | 미탐색 |
| 12 | 6... b5 | `1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2 c6 6. f3 b5` | `rnbqk2r/p3ppbp/2pp1np1/1p6/3PP3/2N1BP2/PPPQ2PP/R3KBNR w KQkq b6` | `401df589dd54face` | -/-/- | - | 미탐색 |
| 13 | 7. Nge2 | `1. e4 d6 2. d4 Nf6 3. Nc3 g6 4. Be3 Bg7 5. Qd2 c6 6. f3 b5 7. Nge2` | `rnbqk2r/p3ppbp/2pp1np1/1p6/3PP3/2N1BP2/PPPQN1PP/R3KB1R b KQkq -` | `54b91e46f57ff730` | -/-/- | - | 미탐색 |
