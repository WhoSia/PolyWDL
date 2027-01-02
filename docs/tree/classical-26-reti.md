# Reti

출처: `fixtures/classical_lines.tsv` (Reti) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. Nf3</b><br/>PGN 1. Nf3<br/>FEN rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq -<br/>Polyglot 9d5f7aee7e779da1<br/>미탐색 (unexplored)"]
  n2["<b>1... d5</b><br/>PGN 1. Nf3 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/8/5N2/PPPPPPPP/RNBQKB1R w KQkq d6<br/>Polyglot 183558fae2a3d387<br/>미탐색 (unexplored)"]
  n3["<b>2. c4</b><br/>PGN 1. Nf3 d5 2. c4<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/2P5/5N2/PP1PPPPP/RNBQKB1R b KQkq c3<br/>Polyglot 9416c7dea1ac7880<br/>미탐색 (unexplored)"]
  n4["<b>2... e6</b><br/>PGN 1. Nf3 d5 2. c4 e6<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/2P5/5N2/PP1PPPPP/RNBQKB1R w KQkq -<br/>Polyglot e26135efb98ee8d2<br/>미탐색 (unexplored)"]
  n5["<b>3. g3</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/2P5/5NP1/PP1PPP1P/RNBQKB1R b KQkq -<br/>Polyglot ce878eae595930ea<br/>미탐색 (unexplored)"]
  n6["<b>3... Nf6</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3 Nf6<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/2P5/5NP1/PP1PPP1P/RNBQKB1R w KQkq -<br/>Polyglot 9569ba5bf4a3717c<br/>미탐색 (unexplored)"]
  n7["<b>4. Bg2</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQK2R b KQkq -<br/>Polyglot 20999926b94ea905<br/>미탐색 (unexplored)"]
  n8["<b>4... Be7</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7<br/>FEN rnbqk2r/ppp1bppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQK2R w KQkq -<br/>Polyglot 3455eac973e50594<br/>미탐색 (unexplored)"]
  n9["<b>5. O-O</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O<br/>FEN rnbqk2r/ppp1bppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQ1RK1 b kq -<br/>Polyglot 4a2091fd0f16de84<br/>미탐색 (unexplored)"]
  n10["<b>5... O-O</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O O-O<br/>FEN rnbq1rk1/ppp1bppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQ1RK1 w - -<br/>Polyglot 40887c4ada4f376f<br/>미탐색 (unexplored)"]
  n11["<b>6. b3</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O O-O 6. b3<br/>FEN rnbq1rk1/ppp1bppp/4pn2/3p4/2P5/1P3NP1/P2PPPBP/RNBQ1RK1 b - -<br/>Polyglot cc2e1c1e00c25c02<br/>미탐색 (unexplored)"]
  n12["<b>6... c5</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O O-O 6. b3 c5<br/>FEN rnbq1rk1/pp2bppp/4pn2/2pp4/2P5/1P3NP1/P2PPPBP/RNBQ1RK1 w - c6<br/>Polyglot 2a5fcdb0ff85577f<br/>미탐색 (unexplored)"]
  n13["<b>7. Bb2</b><br/>PGN 1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O O-O 6. b3 c5 7. Bb2<br/>FEN rnbq1rk1/pp2bppp/4pn2/2pp4/2P5/1P3NP1/PB1PPPBP/RN1Q1RK1 b - -<br/>Polyglot ea2327b53219cb90<br/>미탐색 (unexplored)"]
  n0 -.->|Nf3| n1
  n1 -.->|d5| n2
  n2 -.->|c4| n3
  n3 -.->|e6| n4
  n4 -.->|g3| n5
  n5 -.->|Nf6| n6
  n6 -.->|Bg2| n7
  n7 -.->|Be7| n8
  n8 -.->|O-O| n9
  n9 -.->|O-O| n10
  n10 -.->|b3| n11
  n11 -.->|c5| n12
  n12 -.->|Bb2| n13
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. Nf3 | `1. Nf3` | `rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq -` | `9d5f7aee7e779da1` | -/-/- | - | 미탐색 |
| 2 | 1... d5 | `1. Nf3 d5` | `rnbqkbnr/ppp1pppp/8/3p4/8/5N2/PPPPPPPP/RNBQKB1R w KQkq d6` | `183558fae2a3d387` | -/-/- | - | 미탐색 |
| 3 | 2. c4 | `1. Nf3 d5 2. c4` | `rnbqkbnr/ppp1pppp/8/3p4/2P5/5N2/PP1PPPPP/RNBQKB1R b KQkq c3` | `9416c7dea1ac7880` | -/-/- | - | 미탐색 |
| 4 | 2... e6 | `1. Nf3 d5 2. c4 e6` | `rnbqkbnr/ppp2ppp/4p3/3p4/2P5/5N2/PP1PPPPP/RNBQKB1R w KQkq -` | `e26135efb98ee8d2` | -/-/- | - | 미탐색 |
| 5 | 3. g3 | `1. Nf3 d5 2. c4 e6 3. g3` | `rnbqkbnr/ppp2ppp/4p3/3p4/2P5/5NP1/PP1PPP1P/RNBQKB1R b KQkq -` | `ce878eae595930ea` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. Nf3 d5 2. c4 e6 3. g3 Nf6` | `rnbqkb1r/ppp2ppp/4pn2/3p4/2P5/5NP1/PP1PPP1P/RNBQKB1R w KQkq -` | `9569ba5bf4a3717c` | -/-/- | - | 미탐색 |
| 7 | 4. Bg2 | `1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2` | `rnbqkb1r/ppp2ppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQK2R b KQkq -` | `20999926b94ea905` | -/-/- | - | 미탐색 |
| 8 | 4... Be7 | `1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7` | `rnbqk2r/ppp1bppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQK2R w KQkq -` | `3455eac973e50594` | -/-/- | - | 미탐색 |
| 9 | 5. O-O | `1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O` | `rnbqk2r/ppp1bppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQ1RK1 b kq -` | `4a2091fd0f16de84` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O O-O` | `rnbq1rk1/ppp1bppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQ1RK1 w - -` | `40887c4ada4f376f` | -/-/- | - | 미탐색 |
| 11 | 6. b3 | `1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O O-O 6. b3` | `rnbq1rk1/ppp1bppp/4pn2/3p4/2P5/1P3NP1/P2PPPBP/RNBQ1RK1 b - -` | `cc2e1c1e00c25c02` | -/-/- | - | 미탐색 |
| 12 | 6... c5 | `1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O O-O 6. b3 c5` | `rnbq1rk1/pp2bppp/4pn2/2pp4/2P5/1P3NP1/P2PPPBP/RNBQ1RK1 w - c6` | `2a5fcdb0ff85577f` | -/-/- | - | 미탐색 |
| 13 | 7. Bb2 | `1. Nf3 d5 2. c4 e6 3. g3 Nf6 4. Bg2 Be7 5. O-O O-O 6. b3 c5 7. Bb2` | `rnbq1rk1/pp2bppp/4pn2/2pp4/2P5/1P3NP1/PB1PPPBP/RN1Q1RK1 b - -` | `ea2327b53219cb90` | -/-/- | - | 미탐색 |
