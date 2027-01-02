# ECO C

출처: `fixtures/openings_sample.tsv` (ECO C, 7줄) · 평가: `laptop_deep40_master.jsonl` (깊이 최대 블록). 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... e5</b><br/>PGN 1. e4 e5<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6<br/>Polyglot 0844931a6ef4b9a0<br/>W/D/L 6/93/1% · d14"]
  n3["<b>2. Bc4</b><br/>PGN 1. e4 e5 2. Bc4<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR b KQkq -<br/>Polyglot 6bf7273246b76f06<br/>미탐색 (unexplored)"]
  n4["<b>2... Nf6</b><br/>PGN 1. e4 e5 2. Bc4 Nf6<br/>FEN rnbqkb1r/pppp1ppp/5n2/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq -<br/>Polyglot 301913c7eb4d2e90<br/>미탐색 (unexplored)"]
  n5["<b>3. d3</b><br/>PGN 1. e4 e5 2. Bc4 Nf6 3. d3<br/>FEN rnbqkb1r/pppp1ppp/5n2/4p3/2B1P3/3P4/PPP2PPP/RNBQK1NR b KQkq -<br/>Polyglot 9ebdd012afdd9544<br/>미탐색 (unexplored)"]
  n6["<b>3... Be7</b><br/>PGN 1. e4 e5 2. Bc4 Nf6 3. d3 Be7<br/>FEN rnbqk2r/ppppbppp/5n2/4p3/2B1P3/3P4/PPP2PPP/RNBQK1NR w KQkq -<br/>Polyglot 8a71a3fd657639d5<br/>미탐색 (unexplored)"]
  n7["<b>4. Nf3</b><br/>PGN 1. e4 e5 2. Bc4 Nf6 3. d3 Be7 4. Nf3<br/>FEN rnbqk2r/ppppbppp/5n2/4p3/2B1P3/3P1N2/PPP2PPP/RNBQK2R b KQkq -<br/>Polyglot 51154f0b0d9058e8<br/>미탐색 (unexplored)"]
  n8["<b>4... O-O</b><br/>PGN 1. e4 e5 2. Bc4 Nf6 3. d3 Be7 4. Nf3 O-O<br/>FEN rnbq1rk1/ppppbppp/5n2/4p3/2B1P3/3P1N2/PPP2PPP/RNBQK2R w KQ -<br/>Polyglot 5bbda2bcd8c9b103<br/>미탐색 (unexplored)"]
  n9["<b>2. Nc3</b><br/>PGN 1. e4 e5 2. Nc3<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR b KQkq -<br/>Polyglot f3d38bb8ac163b79<br/>미탐색 (unexplored)"]
  n10["<b>2... Nc6</b><br/>PGN 1. e4 e5 2. Nc3 Nc6<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR w KQkq -<br/>Polyglot 583e535abd879e7a<br/>미탐색 (unexplored)"]
  n11["<b>3. f4</b><br/>PGN 1. e4 e5 2. Nc3 Nc6 3. f4<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/4PP2/2N5/PPPP2PP/R1BQKBNR b KQkq f3<br/>Polyglot a5282e57a416a3f3<br/>미탐색 (unexplored)"]
  n12["<b>3... exf4</b><br/>PGN 1. e4 e5 2. Nc3 Nc6 3. f4 exf4<br/>FEN r1bqkbnr/pppp1ppp/2n5/8/4Pp2/2N5/PPPP2PP/R1BQKBNR w KQkq -<br/>Polyglot 4ca214c995d9a427<br/>미탐색 (unexplored)"]
  n13["<b>4. Nf3</b><br/>PGN 1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3<br/>FEN r1bqkbnr/pppp1ppp/2n5/8/4Pp2/2N2N2/PPPP2PP/R1BQKB1R b KQkq -<br/>Polyglot 97c6f83ffd3fc51a<br/>미탐색 (unexplored)"]
  n14["<b>4... g5</b><br/>PGN 1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3 g5<br/>FEN r1bqkbnr/pppp1p1p/2n5/6p1/4Pp2/2N2N2/PPPP2PP/R1BQKB1R w KQkq g6<br/>Polyglot 178508e2698b3a90<br/>미탐색 (unexplored)"]
  n15["<b>5. Bc4</b><br/>PGN 1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3 g5 5. Bc4<br/>FEN r1bqkbnr/pppp1p1p/2n5/6p1/2B1Pp2/2N2N2/PPPP2PP/R1BQK2R b KQkq -<br/>Polyglot 7436bcca41c8ec36<br/>미탐색 (unexplored)"]
  n16["<b>5... g4</b><br/>PGN 1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3 g5 5. Bc4 g4<br/>FEN r1bqkbnr/pppp1p1p/2n5/8/2B1Ppp1/2N2N2/PPPP2PP/R1BQK2R w KQkq -<br/>Polyglot 70d0d04bc0476c59<br/>미탐색 (unexplored)"]
  n17["<b>6. O-O</b><br/>PGN 1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3 g5 5. Bc4 g4 6. O-O<br/>FEN r1bqkbnr/pppp1p1p/2n5/8/2B1Ppp1/2N2N2/PPPP2PP/R1BQ1RK1 b kq -<br/>Polyglot 0ea5ab7fbcb4b749<br/>미탐색 (unexplored)"]
  n18["<b>1... e6</b><br/>PGN 1. e4 e6<br/>FEN rnbqkbnr/pppp1ppp/4p3/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot f44b6961e533d1c4<br/>미탐색 (unexplored)"]
  n19["<b>2. d3</b><br/>PGN 1. e4 e6 2. d3<br/>FEN rnbqkbnr/pppp1ppp/4p3/8/4P3/3P4/PPP2PPP/RNBQKBNR b KQkq -<br/>Polyglot 5aefaab4a1a36a10<br/>미탐색 (unexplored)"]
  n20["<b>2... d5</b><br/>PGN 1. e4 e6 2. d3 d5<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/4P3/3P4/PPP2PPP/RNBQKBNR w KQkq d6<br/>Polyglot df8588a03d772436<br/>미탐색 (unexplored)"]
  n21["<b>3. Nd2</b><br/>PGN 1. e4 e6 2. d3 d5 3. Nd2<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/4P3/3P4/PPPN1PPP/R1BQKBNR b KQkq -<br/>Polyglot 86eb30c2a78a8c06<br/>미탐색 (unexplored)"]
  n22["<b>3... Nf6</b><br/>PGN 1. e4 e6 2. d3 d5 3. Nd2 Nf6<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/4P3/3P4/PPPN1PPP/R1BQKBNR w KQkq -<br/>Polyglot dd0504370a70cd90<br/>미탐색 (unexplored)"]
  n23["<b>4. Ngf3</b><br/>PGN 1. e4 e6 2. d3 d5 3. Nd2 Nf6 4. Ngf3<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/4P3/3P1N2/PPPN1PPP/R1BQKB1R b KQkq -<br/>Polyglot 0661e8c16296acad<br/>미탐색 (unexplored)"]
  n24["<b>4... Nc6</b><br/>PGN 1. e4 e6 2. d3 d5 3. Nd2 Nf6 4. Ngf3 Nc6<br/>FEN r1bqkb1r/ppp2ppp/2n1pn2/3p4/4P3/3P1N2/PPPN1PPP/R1BQKB1R w KQkq -<br/>Polyglot ad8c3023730709ae<br/>미탐색 (unexplored)"]
  n25["<b>5. Be2</b><br/>PGN 1. e4 e6 2. d3 d5 3. Nd2 Nf6 4. Ngf3 Nc6 5. Be2<br/>FEN r1bqkb1r/ppp2ppp/2n1pn2/3p4/4P3/3P1N2/PPPNBPPP/R1BQK2R b KQkq -<br/>Polyglot de0cb3da7222430d<br/>미탐색 (unexplored)"]
  n26["<b>2. d4</b><br/>PGN 1. e4 e6 2. d4<br/>FEN rnbqkbnr/pppp1ppp/4p3/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3<br/>Polyglot 317e46cbf4fafc86<br/>미탐색 (unexplored)"]
  n27["<b>2... d5</b><br/>PGN 1. e4 e6 2. d4 d5<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/8/PPP2PPP/RNBQKBNR w KQkq d6<br/>Polyglot b41464df682eb2a0<br/>미탐색 (unexplored)"]
  n28["<b>3. Nd2</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nd2<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/8/PPPN1PPP/R1BQKBNR b KQkq -<br/>Polyglot ed7adcbdf2d31a90<br/>미탐색 (unexplored)"]
  n29["<b>3... Nc6</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nd2 Nc6<br/>FEN r1bqkbnr/ppp2ppp/2n1p3/3p4/3PP3/8/PPPN1PPP/R1BQKBNR w KQkq -<br/>Polyglot 4697045fe342bf93<br/>미탐색 (unexplored)"]
  n30["<b>4. Ngf3</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nd2 Nc6 4. Ngf3<br/>FEN r1bqkbnr/ppp2ppp/2n1p3/3p4/3PP3/5N2/PPPN1PPP/R1BQKB1R b KQkq -<br/>Polyglot 9df3e8a98ba4deae<br/>미탐색 (unexplored)"]
  n31["<b>4... Nf6</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nd2 Nc6 4. Ngf3 Nf6<br/>FEN r1bqkb1r/ppp2ppp/2n1pn2/3p4/3PP3/5N2/PPPN1PPP/R1BQKB1R w KQkq -<br/>Polyglot c61ddc5c265e9f38<br/>미탐색 (unexplored)"]
  n32["<b>3. Nc3</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nc3<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -<br/>Polyglot 4f837c7daacc3079<br/>미탐색 (unexplored)"]
  n33["<b>3... Bb4</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nc3 Bb4<br/>FEN rnbqk1nr/ppp2ppp/4p3/3p4/1b1PP3/2N5/PPP2PPP/R1BQKBNR w KQkq -<br/>Polyglot 86c2157be13bf85b<br/>미탐색 (unexplored)"]
  n34["<b>4. Ne2</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nc3 Bb4 4. Ne2<br/>FEN rnbqk1nr/ppp2ppp/4p3/3p4/1b1PP3/2N5/PPP1NPPP/R1BQKB1R b KQkq -<br/>Polyglot 9266feb4c910f5a5<br/>미탐색 (unexplored)"]
  n35["<b>4... dxe4</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nc3 Bb4 4. Ne2 dxe4<br/>FEN rnbqk1nr/ppp2ppp/4p3/8/1b1Pp3/2N5/PPP1NPPP/R1BQKB1R w KQkq -<br/>Polyglot 5aec61bd00e945f5<br/>미탐색 (unexplored)"]
  n36["<b>5. a3</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nc3 Bb4 4. Ne2 dxe4 5. a3<br/>FEN rnbqk1nr/ppp2ppp/4p3/8/1b1Pp3/P1N5/1PP1NPPP/R1BQKB1R b KQkq -<br/>Polyglot 9170509b49a5cbb5<br/>미탐색 (unexplored)"]
  n37["<b>5... Bxc3+</b><br/>PGN 1. e4 e6 2. d4 d5 3. Nc3 Bb4 4. Ne2 dxe4 5. a3 Bxc3+<br/>FEN rnbqk1nr/ppp2ppp/4p3/8/3Pp3/P1b5/1PP1NPPP/R1BQKB1R w KQkq -<br/>Polyglot b0492b9d541d99bf<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -->|e5| n2
  n1 -.->|e6| n18
  n2 -.->|Bc4| n3
  n2 -.->|Nc3| n9
  n3 -.->|Nf6| n4
  n4 -.->|d3| n5
  n5 -.->|Be7| n6
  n6 -.->|Nf3| n7
  n7 -.->|O-O| n8
  n9 -.->|Nc6| n10
  n10 -.->|f4| n11
  n11 -.->|exf4| n12
  n12 -.->|Nf3| n13
  n13 -.->|g5| n14
  n14 -.->|Bc4| n15
  n15 -.->|g4| n16
  n16 -.->|O-O| n17
  n18 -.->|d3| n19
  n18 -.->|d4| n26
  n19 -.->|d5| n20
  n20 -.->|Nd2| n21
  n21 -.->|Nf6| n22
  n22 -.->|Ngf3| n23
  n23 -.->|Nc6| n24
  n24 -.->|Be2| n25
  n26 -.->|d5| n27
  n27 -.->|Nd2| n28
  n27 -.->|Nc3| n32
  n28 -.->|Nc6| n29
  n29 -.->|Ngf3| n30
  n30 -.->|Nf6| n31
  n32 -.->|Bb4| n33
  n33 -.->|Ne2| n34
  n34 -.->|dxe4| n35
  n35 -.->|a3| n36
  n36 -.->|Bxc3+| n37
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... e5 | `1. e4 e5` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6` | `0844931a6ef4b9a0` | 6/93/1 | 14 | 탐색됨 |
| 3 | 2. Bc4 | `1. e4 e5 2. Bc4` | `rnbqkbnr/pppp1ppp/8/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR b KQkq -` | `6bf7273246b76f06` | -/-/- | - | 미탐색 |
| 4 | 2... Nf6 | `1. e4 e5 2. Bc4 Nf6` | `rnbqkb1r/pppp1ppp/5n2/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq -` | `301913c7eb4d2e90` | -/-/- | - | 미탐색 |
| 5 | 3. d3 | `1. e4 e5 2. Bc4 Nf6 3. d3` | `rnbqkb1r/pppp1ppp/5n2/4p3/2B1P3/3P4/PPP2PPP/RNBQK1NR b KQkq -` | `9ebdd012afdd9544` | -/-/- | - | 미탐색 |
| 6 | 3... Be7 | `1. e4 e5 2. Bc4 Nf6 3. d3 Be7` | `rnbqk2r/ppppbppp/5n2/4p3/2B1P3/3P4/PPP2PPP/RNBQK1NR w KQkq -` | `8a71a3fd657639d5` | -/-/- | - | 미탐색 |
| 7 | 4. Nf3 | `1. e4 e5 2. Bc4 Nf6 3. d3 Be7 4. Nf3` | `rnbqk2r/ppppbppp/5n2/4p3/2B1P3/3P1N2/PPP2PPP/RNBQK2R b KQkq -` | `51154f0b0d9058e8` | -/-/- | - | 미탐색 |
| 8 | 4... O-O | `1. e4 e5 2. Bc4 Nf6 3. d3 Be7 4. Nf3 O-O` | `rnbq1rk1/ppppbppp/5n2/4p3/2B1P3/3P1N2/PPP2PPP/RNBQK2R w KQ -` | `5bbda2bcd8c9b103` | -/-/- | - | 미탐색 |
| 3 | 2. Nc3 | `1. e4 e5 2. Nc3` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR b KQkq -` | `f3d38bb8ac163b79` | -/-/- | - | 미탐색 |
| 4 | 2... Nc6 | `1. e4 e5 2. Nc3 Nc6` | `r1bqkbnr/pppp1ppp/2n5/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR w KQkq -` | `583e535abd879e7a` | -/-/- | - | 미탐색 |
| 5 | 3. f4 | `1. e4 e5 2. Nc3 Nc6 3. f4` | `r1bqkbnr/pppp1ppp/2n5/4p3/4PP2/2N5/PPPP2PP/R1BQKBNR b KQkq f3` | `a5282e57a416a3f3` | -/-/- | - | 미탐색 |
| 6 | 3... exf4 | `1. e4 e5 2. Nc3 Nc6 3. f4 exf4` | `r1bqkbnr/pppp1ppp/2n5/8/4Pp2/2N5/PPPP2PP/R1BQKBNR w KQkq -` | `4ca214c995d9a427` | -/-/- | - | 미탐색 |
| 7 | 4. Nf3 | `1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3` | `r1bqkbnr/pppp1ppp/2n5/8/4Pp2/2N2N2/PPPP2PP/R1BQKB1R b KQkq -` | `97c6f83ffd3fc51a` | -/-/- | - | 미탐색 |
| 8 | 4... g5 | `1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3 g5` | `r1bqkbnr/pppp1p1p/2n5/6p1/4Pp2/2N2N2/PPPP2PP/R1BQKB1R w KQkq g6` | `178508e2698b3a90` | -/-/- | - | 미탐색 |
| 9 | 5. Bc4 | `1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3 g5 5. Bc4` | `r1bqkbnr/pppp1p1p/2n5/6p1/2B1Pp2/2N2N2/PPPP2PP/R1BQK2R b KQkq -` | `7436bcca41c8ec36` | -/-/- | - | 미탐색 |
| 10 | 5... g4 | `1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3 g5 5. Bc4 g4` | `r1bqkbnr/pppp1p1p/2n5/8/2B1Ppp1/2N2N2/PPPP2PP/R1BQK2R w KQkq -` | `70d0d04bc0476c59` | -/-/- | - | 미탐색 |
| 11 | 6. O-O | `1. e4 e5 2. Nc3 Nc6 3. f4 exf4 4. Nf3 g5 5. Bc4 g4 6. O-O` | `r1bqkbnr/pppp1p1p/2n5/8/2B1Ppp1/2N2N2/PPPP2PP/R1BQ1RK1 b kq -` | `0ea5ab7fbcb4b749` | -/-/- | - | 미탐색 |
| 2 | 1... e6 | `1. e4 e6` | `rnbqkbnr/pppp1ppp/4p3/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -` | `f44b6961e533d1c4` | -/-/- | - | 미탐색 |
| 3 | 2. d3 | `1. e4 e6 2. d3` | `rnbqkbnr/pppp1ppp/4p3/8/4P3/3P4/PPP2PPP/RNBQKBNR b KQkq -` | `5aefaab4a1a36a10` | -/-/- | - | 미탐색 |
| 4 | 2... d5 | `1. e4 e6 2. d3 d5` | `rnbqkbnr/ppp2ppp/4p3/3p4/4P3/3P4/PPP2PPP/RNBQKBNR w KQkq d6` | `df8588a03d772436` | -/-/- | - | 미탐색 |
| 5 | 3. Nd2 | `1. e4 e6 2. d3 d5 3. Nd2` | `rnbqkbnr/ppp2ppp/4p3/3p4/4P3/3P4/PPPN1PPP/R1BQKBNR b KQkq -` | `86eb30c2a78a8c06` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. e4 e6 2. d3 d5 3. Nd2 Nf6` | `rnbqkb1r/ppp2ppp/4pn2/3p4/4P3/3P4/PPPN1PPP/R1BQKBNR w KQkq -` | `dd0504370a70cd90` | -/-/- | - | 미탐색 |
| 7 | 4. Ngf3 | `1. e4 e6 2. d3 d5 3. Nd2 Nf6 4. Ngf3` | `rnbqkb1r/ppp2ppp/4pn2/3p4/4P3/3P1N2/PPPN1PPP/R1BQKB1R b KQkq -` | `0661e8c16296acad` | -/-/- | - | 미탐색 |
| 8 | 4... Nc6 | `1. e4 e6 2. d3 d5 3. Nd2 Nf6 4. Ngf3 Nc6` | `r1bqkb1r/ppp2ppp/2n1pn2/3p4/4P3/3P1N2/PPPN1PPP/R1BQKB1R w KQkq -` | `ad8c3023730709ae` | -/-/- | - | 미탐색 |
| 9 | 5. Be2 | `1. e4 e6 2. d3 d5 3. Nd2 Nf6 4. Ngf3 Nc6 5. Be2` | `r1bqkb1r/ppp2ppp/2n1pn2/3p4/4P3/3P1N2/PPPNBPPP/R1BQK2R b KQkq -` | `de0cb3da7222430d` | -/-/- | - | 미탐색 |
| 3 | 2. d4 | `1. e4 e6 2. d4` | `rnbqkbnr/pppp1ppp/4p3/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3` | `317e46cbf4fafc86` | -/-/- | - | 미탐색 |
| 4 | 2... d5 | `1. e4 e6 2. d4 d5` | `rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/8/PPP2PPP/RNBQKBNR w KQkq d6` | `b41464df682eb2a0` | -/-/- | - | 미탐색 |
| 5 | 3. Nd2 | `1. e4 e6 2. d4 d5 3. Nd2` | `rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/8/PPPN1PPP/R1BQKBNR b KQkq -` | `ed7adcbdf2d31a90` | -/-/- | - | 미탐색 |
| 6 | 3... Nc6 | `1. e4 e6 2. d4 d5 3. Nd2 Nc6` | `r1bqkbnr/ppp2ppp/2n1p3/3p4/3PP3/8/PPPN1PPP/R1BQKBNR w KQkq -` | `4697045fe342bf93` | -/-/- | - | 미탐색 |
| 7 | 4. Ngf3 | `1. e4 e6 2. d4 d5 3. Nd2 Nc6 4. Ngf3` | `r1bqkbnr/ppp2ppp/2n1p3/3p4/3PP3/5N2/PPPN1PPP/R1BQKB1R b KQkq -` | `9df3e8a98ba4deae` | -/-/- | - | 미탐색 |
| 8 | 4... Nf6 | `1. e4 e6 2. d4 d5 3. Nd2 Nc6 4. Ngf3 Nf6` | `r1bqkb1r/ppp2ppp/2n1pn2/3p4/3PP3/5N2/PPPN1PPP/R1BQKB1R w KQkq -` | `c61ddc5c265e9f38` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. e4 e6 2. d4 d5 3. Nc3` | `rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -` | `4f837c7daacc3079` | -/-/- | - | 미탐색 |
| 6 | 3... Bb4 | `1. e4 e6 2. d4 d5 3. Nc3 Bb4` | `rnbqk1nr/ppp2ppp/4p3/3p4/1b1PP3/2N5/PPP2PPP/R1BQKBNR w KQkq -` | `86c2157be13bf85b` | -/-/- | - | 미탐색 |
| 7 | 4. Ne2 | `1. e4 e6 2. d4 d5 3. Nc3 Bb4 4. Ne2` | `rnbqk1nr/ppp2ppp/4p3/3p4/1b1PP3/2N5/PPP1NPPP/R1BQKB1R b KQkq -` | `9266feb4c910f5a5` | -/-/- | - | 미탐색 |
| 8 | 4... dxe4 | `1. e4 e6 2. d4 d5 3. Nc3 Bb4 4. Ne2 dxe4` | `rnbqk1nr/ppp2ppp/4p3/8/1b1Pp3/2N5/PPP1NPPP/R1BQKB1R w KQkq -` | `5aec61bd00e945f5` | -/-/- | - | 미탐색 |
| 9 | 5. a3 | `1. e4 e6 2. d4 d5 3. Nc3 Bb4 4. Ne2 dxe4 5. a3` | `rnbqk1nr/ppp2ppp/4p3/8/1b1Pp3/P1N5/1PP1NPPP/R1BQKB1R b KQkq -` | `9170509b49a5cbb5` | -/-/- | - | 미탐색 |
| 10 | 5... Bxc3+ | `1. e4 e6 2. d4 d5 3. Nc3 Bb4 4. Ne2 dxe4 5. a3 Bxc3+` | `rnbqk1nr/ppp2ppp/4p3/8/3Pp3/P1b5/1PP1NPPP/R1BQKB1R w KQkq -` | `b0492b9d541d99bf` | -/-/- | - | 미탐색 |
