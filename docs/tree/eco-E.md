# ECO E

출처: `fixtures/openings_sample.tsv` (ECO E, 7줄) · 평가: `laptop_deep40_master.jsonl` (깊이 최대 블록). 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. c4</b><br/>PGN 1. c4<br/>FEN rnbqkbnr/pppppppp/8/8/2P5/8/PP1PPPPP/RNBQKBNR b KQkq c3<br/>Polyglot ca18093c559e579b<br/>미탐색 (unexplored)"]
  n2["<b>1... e6</b><br/>PGN 1. c4 e6<br/>FEN rnbqkbnr/pppp1ppp/4p3/8/2P5/8/PP1PPPPP/RNBQKBNR w KQkq -<br/>Polyglot bc6ffb0d4dbcc7c9<br/>미탐색 (unexplored)"]
  n3["<b>2. Nf3</b><br/>PGN 1. c4 e6 2. Nf3<br/>FEN rnbqkbnr/pppp1ppp/4p3/8/2P5/5N2/PP1PPPPP/RNBQKB1R b KQkq -<br/>Polyglot 670b17fb255aa6f4<br/>미탐색 (unexplored)"]
  n4["<b>2... d5</b><br/>PGN 1. c4 e6 2. Nf3 d5<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/2P5/5N2/PP1PPPPP/RNBQKB1R w KQkq d6<br/>Polyglot e26135efb98ee8d2<br/>미탐색 (unexplored)"]
  n5["<b>3. g3</b><br/>PGN 1. c4 e6 2. Nf3 d5 3. g3<br/>FEN rnbqkbnr/ppp2ppp/4p3/3p4/2P5/5NP1/PP1PPP1P/RNBQKB1R b KQkq -<br/>Polyglot ce878eae595930ea<br/>미탐색 (unexplored)"]
  n6["<b>3... Nf6</b><br/>PGN 1. c4 e6 2. Nf3 d5 3. g3 Nf6<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/2P5/5NP1/PP1PPP1P/RNBQKB1R w KQkq -<br/>Polyglot 9569ba5bf4a3717c<br/>미탐색 (unexplored)"]
  n7["<b>4. Bg2</b><br/>PGN 1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQK2R b KQkq -<br/>Polyglot 20999926b94ea905<br/>미탐색 (unexplored)"]
  n8["<b>4... Be7</b><br/>PGN 1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7<br/>FEN rnbqk2r/ppp1bppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQK2R w KQkq -<br/>Polyglot 3455eac973e50594<br/>미탐색 (unexplored)"]
  n9["<b>5. d4</b><br/>PGN 1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7 5. d4<br/>FEN rnbqk2r/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP2PPBP/RNBQK2R b KQkq d3<br/>Polyglot f160c563622c28d6<br/>미탐색 (unexplored)"]
  n10["<b>5... O-O</b><br/>PGN 1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7 5. d4 O-O<br/>FEN rnbq1rk1/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP2PPBP/RNBQK2R w KQ -<br/>Polyglot fbc828d4b775c13d<br/>W/D/L 4/95/1% · d14"]
  n11["<b>6. O-O</b><br/>PGN 1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7 5. d4 O-O 6. O-O<br/>FEN rnbq1rk1/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP2PPBP/RNBQ1RK1 b - -<br/>Polyglot 85bd53e0cb861a2d<br/>W/D/L 7/93/0% · d14"]
  n12["<b>6... c6</b><br/>PGN 1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7 5. d4 O-O 6. O-O c6<br/>FEN rnbq1rk1/pp2bppp/2p1pn2/3p4/2PP4/5NP1/PP2PPBP/RNBQ1RK1 w - -<br/>Polyglot 17c7be0fbc46c996<br/>미탐색 (unexplored)"]
  n13["<b>1. d4</b><br/>PGN 1. d4<br/>FEN rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3<br/>Polyglot 830eb9b20758d1de<br/>W/D/L 4/95/1% · d14"]
  n14["<b>1... Nf6</b><br/>PGN 1. d4 Nf6<br/>FEN rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -<br/>Polyglot d8e08d47aaa29048<br/>W/D/L 5/94/1% · d14"]
  n15["<b>2. c4</b><br/>PGN 1. d4 Nf6 2. c4<br/>FEN rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3<br/>Polyglot 54c31263e9ad3b4f<br/>W/D/L 5/94/1% · d14"]
  n16["<b>2... e6</b><br/>PGN 1. d4 Nf6 2. c4 e6<br/>FEN rnbqkb1r/pppp1ppp/4pn2/8/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -<br/>Polyglot 22b4e052f18fab1d<br/>W/D/L 6/93/1% · d14"]
  n17["<b>3. Nf3</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3<br/>FEN rnbqkb1r/pppp1ppp/4pn2/8/2PP4/5N2/PP2PPPP/RNBQKB1R b KQkq -<br/>Polyglot f9d00ca49969ca20<br/>W/D/L 5/94/1% · d14"]
  n18["<b>3... d5</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R w KQkq d6<br/>Polyglot 7cba2eb005bd8406<br/>미탐색 (unexplored)"]
  n19["<b>4. g3</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/5NP1/PP2PP1P/RNBQKB1R b KQkq -<br/>Polyglot 505c95f1e56a5c3e<br/>W/D/L 4/95/1% · d14"]
  n20["<b>4... Bb4+</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+<br/>FEN rnbqk2r/ppp2ppp/4pn2/3p4/1bPP4/5NP1/PP2PP1P/RNBQKB1R w KQkq -<br/>Polyglot 991dfcf7ae9d941c<br/>미탐색 (unexplored)"]
  n21["<b>5. Bd2</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2<br/>FEN rnbqk2r/ppp2ppp/4pn2/3p4/1bPP4/5NP1/PP1BPP1P/RN1QKB1R b KQkq -<br/>Polyglot b090a6423cfcff18<br/>미탐색 (unexplored)"]
  n22["<b>5... Be7</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7<br/>FEN rnbqk2r/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP1BPP1P/RN1QKB1R w KQkq -<br/>Polyglot 95cb9a0112871ea2<br/>미탐색 (unexplored)"]
  n23["<b>6. Bg2</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2<br/>FEN rnbqk2r/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP1BPPBP/RN1QK2R b KQkq -<br/>Polyglot 203bb97c5f6ac6db<br/>W/D/L 4/95/1% · d14"]
  n24["<b>6... O-O</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O<br/>FEN rnbq1rk1/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP1BPPBP/RN1QK2R w KQ -<br/>Polyglot 2a9354cb8a332f30<br/>미탐색 (unexplored)"]
  n25["<b>7. O-O</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O 7. O-O<br/>FEN rnbq1rk1/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP1BPPBP/RN1Q1RK1 b - -<br/>Polyglot 54e62ffff6c0f420<br/>W/D/L 4/95/1% · d14"]
  n26["<b>7... c6</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O 7. O-O c6<br/>FEN rnbq1rk1/pp2bppp/2p1pn2/3p4/2PP4/5NP1/PP1BPPBP/RN1Q1RK1 w - -<br/>Polyglot c69cc2108100279b<br/>W/D/L 3/96/1% · d14"]
  n27["<b>8. Bf4</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O 7. O-O c6 8. Bf4<br/>FEN rnbq1rk1/pp2bppp/2p1pn2/3p4/2PP1B2/5NP1/PP2PPBP/RN1Q1RK1 b - -<br/>Polyglot cc93588e252623f5<br/>미탐색 (unexplored)"]
  n28["<b>8... b6</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O 7. O-O c6 8. Bf4 b6<br/>FEN rnbq1rk1/p3bppp/1pp1pn2/3p4/2PP1B2/5NP1/PP2PPBP/RN1Q1RK1 w - -<br/>Polyglot a7fa119edba5946e<br/>미탐색 (unexplored)"]
  n29["<b>3... Bb4+</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. Nf3 Bb4+<br/>FEN rnbqk2r/pppp1ppp/4pn2/8/1bPP4/5N2/PP2PPPP/RNBQKB1R w KQkq -<br/>Polyglot 309165a2d29e0202<br/>미탐색 (unexplored)"]
  n30["<b>3. g3</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3<br/>FEN rnbqkb1r/pppp1ppp/4pn2/8/2PP4/6P1/PP2PP1P/RNBQKBNR b KQkq -<br/>Polyglot 0e525b1311587325<br/>W/D/L 3/96/1% · d14"]
  n31["<b>3... d5</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3 d5<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/6P1/PP2PP1P/RNBQKBNR w KQkq d6<br/>Polyglot 8b3879078d8c3d03<br/>W/D/L 4/95/1% · d14"]
  n32["<b>4. Bg2</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2<br/>FEN rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/6P1/PP2PPBP/RNBQK1NR b KQkq -<br/>Polyglot 3ec85a7ac061e57a<br/>W/D/L 4/95/1% · d14"]
  n33["<b>4... dxc4</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4<br/>FEN rnbqkb1r/ppp2ppp/4pn2/8/2pP4/6P1/PP2PPBP/RNBQK1NR w KQkq -<br/>Polyglot ecce6348925f0b99<br/>미탐색 (unexplored)"]
  n34["<b>5. Qa4+</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+<br/>FEN rnbqkb1r/ppp2ppp/4pn2/8/Q1pP4/6P1/PP2PPBP/RNB1K1NR b KQkq -<br/>Polyglot 3e6ade075261f9e2<br/>미탐색 (unexplored)"]
  n35["<b>5... Nbd7</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+ Nbd7<br/>FEN r1bqkb1r/pppn1ppp/4pn2/8/Q1pP4/6P1/PP2PPBP/RNB1K1NR w KQkq -<br/>Polyglot 0d89a55ab2c9142e<br/>미탐색 (unexplored)"]
  n36["<b>6. Qxc4</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+ Nbd7 6. Qxc4<br/>FEN r1bqkb1r/pppn1ppp/4pn2/8/2QP4/6P1/PP2PPBP/RNB1K1NR b KQkq -<br/>Polyglot cac927bbeca72d91<br/>미탐색 (unexplored)"]
  n37["<b>6... a6</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+ Nbd7 6. Qxc4 a6<br/>FEN r1bqkb1r/1ppn1ppp/p3pn2/8/2QP4/6P1/PP2PPBP/RNB1K1NR w KQkq -<br/>Polyglot 183ed6480b87d54d<br/>미탐색 (unexplored)"]
  n38["<b>7. Qc2</b><br/>PGN 1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+ Nbd7 6. Qxc4 a6 7. Qc2<br/>FEN r1bqkb1r/1ppn1ppp/p3pn2/8/3P4/6P1/PPQ1PPBP/RNB1K1NR b KQkq -<br/>Polyglot 3b119cb006d6b0fa<br/>미탐색 (unexplored)"]
  n0 -.->|c4| n1
  n0 -->|d4| n13
  n1 -.->|e6| n2
  n2 -.->|Nf3| n3
  n3 -.->|d5| n4
  n4 -.->|g3| n5
  n5 -.->|Nf6| n6
  n6 -.->|Bg2| n7
  n7 -.->|Be7| n8
  n8 -.->|d4| n9
  n9 -->|O-O| n10
  n10 -->|O-O| n11
  n11 -.->|c6| n12
  n13 -->|Nf6| n14
  n14 -->|c4| n15
  n15 -->|e6| n16
  n16 -->|Nf3| n17
  n16 -->|g3| n30
  n17 -.->|d5| n18
  n17 -.->|Bb4+| n29
  n18 -->|g3| n19
  n19 -.->|Bb4+| n20
  n20 -.->|Bd2| n21
  n21 -.->|Be7| n22
  n22 -->|Bg2| n23
  n23 -.->|O-O| n24
  n24 -->|O-O| n25
  n25 -->|c6| n26
  n26 -.->|Bf4| n27
  n27 -.->|b6| n28
  n30 -->|d5| n31
  n31 -->|Bg2| n32
  n32 -.->|dxc4| n33
  n33 -.->|Qa4+| n34
  n34 -.->|Nbd7| n35
  n35 -.->|Qxc4| n36
  n36 -.->|a6| n37
  n37 -.->|Qc2| n38
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. c4 | `1. c4` | `rnbqkbnr/pppppppp/8/8/2P5/8/PP1PPPPP/RNBQKBNR b KQkq c3` | `ca18093c559e579b` | -/-/- | - | 미탐색 |
| 2 | 1... e6 | `1. c4 e6` | `rnbqkbnr/pppp1ppp/4p3/8/2P5/8/PP1PPPPP/RNBQKBNR w KQkq -` | `bc6ffb0d4dbcc7c9` | -/-/- | - | 미탐색 |
| 3 | 2. Nf3 | `1. c4 e6 2. Nf3` | `rnbqkbnr/pppp1ppp/4p3/8/2P5/5N2/PP1PPPPP/RNBQKB1R b KQkq -` | `670b17fb255aa6f4` | -/-/- | - | 미탐색 |
| 4 | 2... d5 | `1. c4 e6 2. Nf3 d5` | `rnbqkbnr/ppp2ppp/4p3/3p4/2P5/5N2/PP1PPPPP/RNBQKB1R w KQkq d6` | `e26135efb98ee8d2` | -/-/- | - | 미탐색 |
| 5 | 3. g3 | `1. c4 e6 2. Nf3 d5 3. g3` | `rnbqkbnr/ppp2ppp/4p3/3p4/2P5/5NP1/PP1PPP1P/RNBQKB1R b KQkq -` | `ce878eae595930ea` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. c4 e6 2. Nf3 d5 3. g3 Nf6` | `rnbqkb1r/ppp2ppp/4pn2/3p4/2P5/5NP1/PP1PPP1P/RNBQKB1R w KQkq -` | `9569ba5bf4a3717c` | -/-/- | - | 미탐색 |
| 7 | 4. Bg2 | `1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2` | `rnbqkb1r/ppp2ppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQK2R b KQkq -` | `20999926b94ea905` | -/-/- | - | 미탐색 |
| 8 | 4... Be7 | `1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7` | `rnbqk2r/ppp1bppp/4pn2/3p4/2P5/5NP1/PP1PPPBP/RNBQK2R w KQkq -` | `3455eac973e50594` | -/-/- | - | 미탐색 |
| 9 | 5. d4 | `1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7 5. d4` | `rnbqk2r/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP2PPBP/RNBQK2R b KQkq d3` | `f160c563622c28d6` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7 5. d4 O-O` | `rnbq1rk1/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP2PPBP/RNBQK2R w KQ -` | `fbc828d4b775c13d` | 4/95/1 | 14 | 탐색됨 |
| 11 | 6. O-O | `1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7 5. d4 O-O 6. O-O` | `rnbq1rk1/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP2PPBP/RNBQ1RK1 b - -` | `85bd53e0cb861a2d` | 7/93/0 | 14 | 탐색됨 |
| 12 | 6... c6 | `1. c4 e6 2. Nf3 d5 3. g3 Nf6 4. Bg2 Be7 5. d4 O-O 6. O-O c6` | `rnbq1rk1/pp2bppp/2p1pn2/3p4/2PP4/5NP1/PP2PPBP/RNBQ1RK1 w - -` | `17c7be0fbc46c996` | -/-/- | - | 미탐색 |
| 1 | 1. d4 | `1. d4` | `rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3` | `830eb9b20758d1de` | 4/95/1 | 14 | 탐색됨 |
| 2 | 1... Nf6 | `1. d4 Nf6` | `rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -` | `d8e08d47aaa29048` | 5/94/1 | 14 | 탐색됨 |
| 3 | 2. c4 | `1. d4 Nf6 2. c4` | `rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3` | `54c31263e9ad3b4f` | 5/94/1 | 14 | 탐색됨 |
| 4 | 2... e6 | `1. d4 Nf6 2. c4 e6` | `rnbqkb1r/pppp1ppp/4pn2/8/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -` | `22b4e052f18fab1d` | 6/93/1 | 14 | 탐색됨 |
| 5 | 3. Nf3 | `1. d4 Nf6 2. c4 e6 3. Nf3` | `rnbqkb1r/pppp1ppp/4pn2/8/2PP4/5N2/PP2PPPP/RNBQKB1R b KQkq -` | `f9d00ca49969ca20` | 5/94/1 | 14 | 탐색됨 |
| 6 | 3... d5 | `1. d4 Nf6 2. c4 e6 3. Nf3 d5` | `rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R w KQkq d6` | `7cba2eb005bd8406` | -/-/- | - | 미탐색 |
| 7 | 4. g3 | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3` | `rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/5NP1/PP2PP1P/RNBQKB1R b KQkq -` | `505c95f1e56a5c3e` | 4/95/1 | 14 | 탐색됨 |
| 8 | 4... Bb4+ | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+` | `rnbqk2r/ppp2ppp/4pn2/3p4/1bPP4/5NP1/PP2PP1P/RNBQKB1R w KQkq -` | `991dfcf7ae9d941c` | -/-/- | - | 미탐색 |
| 9 | 5. Bd2 | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2` | `rnbqk2r/ppp2ppp/4pn2/3p4/1bPP4/5NP1/PP1BPP1P/RN1QKB1R b KQkq -` | `b090a6423cfcff18` | -/-/- | - | 미탐색 |
| 10 | 5... Be7 | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7` | `rnbqk2r/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP1BPP1P/RN1QKB1R w KQkq -` | `95cb9a0112871ea2` | -/-/- | - | 미탐색 |
| 11 | 6. Bg2 | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2` | `rnbqk2r/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP1BPPBP/RN1QK2R b KQkq -` | `203bb97c5f6ac6db` | 4/95/1 | 14 | 탐색됨 |
| 12 | 6... O-O | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O` | `rnbq1rk1/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP1BPPBP/RN1QK2R w KQ -` | `2a9354cb8a332f30` | -/-/- | - | 미탐색 |
| 13 | 7. O-O | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O 7. O-O` | `rnbq1rk1/ppp1bppp/4pn2/3p4/2PP4/5NP1/PP1BPPBP/RN1Q1RK1 b - -` | `54e62ffff6c0f420` | 4/95/1 | 14 | 탐색됨 |
| 14 | 7... c6 | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O 7. O-O c6` | `rnbq1rk1/pp2bppp/2p1pn2/3p4/2PP4/5NP1/PP1BPPBP/RN1Q1RK1 w - -` | `c69cc2108100279b` | 3/96/1 | 14 | 탐색됨 |
| 15 | 8. Bf4 | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O 7. O-O c6 8. Bf4` | `rnbq1rk1/pp2bppp/2p1pn2/3p4/2PP1B2/5NP1/PP2PPBP/RN1Q1RK1 b - -` | `cc93588e252623f5` | -/-/- | - | 미탐색 |
| 16 | 8... b6 | `1. d4 Nf6 2. c4 e6 3. Nf3 d5 4. g3 Bb4+ 5. Bd2 Be7 6. Bg2 O-O 7. O-O c6 8. Bf4 b6` | `rnbq1rk1/p3bppp/1pp1pn2/3p4/2PP1B2/5NP1/PP2PPBP/RN1Q1RK1 w - -` | `a7fa119edba5946e` | -/-/- | - | 미탐색 |
| 6 | 3... Bb4+ | `1. d4 Nf6 2. c4 e6 3. Nf3 Bb4+` | `rnbqk2r/pppp1ppp/4pn2/8/1bPP4/5N2/PP2PPPP/RNBQKB1R w KQkq -` | `309165a2d29e0202` | -/-/- | - | 미탐색 |
| 5 | 3. g3 | `1. d4 Nf6 2. c4 e6 3. g3` | `rnbqkb1r/pppp1ppp/4pn2/8/2PP4/6P1/PP2PP1P/RNBQKBNR b KQkq -` | `0e525b1311587325` | 3/96/1 | 14 | 탐색됨 |
| 6 | 3... d5 | `1. d4 Nf6 2. c4 e6 3. g3 d5` | `rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/6P1/PP2PP1P/RNBQKBNR w KQkq d6` | `8b3879078d8c3d03` | 4/95/1 | 14 | 탐색됨 |
| 7 | 4. Bg2 | `1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2` | `rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/6P1/PP2PPBP/RNBQK1NR b KQkq -` | `3ec85a7ac061e57a` | 4/95/1 | 14 | 탐색됨 |
| 8 | 4... dxc4 | `1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4` | `rnbqkb1r/ppp2ppp/4pn2/8/2pP4/6P1/PP2PPBP/RNBQK1NR w KQkq -` | `ecce6348925f0b99` | -/-/- | - | 미탐색 |
| 9 | 5. Qa4+ | `1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+` | `rnbqkb1r/ppp2ppp/4pn2/8/Q1pP4/6P1/PP2PPBP/RNB1K1NR b KQkq -` | `3e6ade075261f9e2` | -/-/- | - | 미탐색 |
| 10 | 5... Nbd7 | `1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+ Nbd7` | `r1bqkb1r/pppn1ppp/4pn2/8/Q1pP4/6P1/PP2PPBP/RNB1K1NR w KQkq -` | `0d89a55ab2c9142e` | -/-/- | - | 미탐색 |
| 11 | 6. Qxc4 | `1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+ Nbd7 6. Qxc4` | `r1bqkb1r/pppn1ppp/4pn2/8/2QP4/6P1/PP2PPBP/RNB1K1NR b KQkq -` | `cac927bbeca72d91` | -/-/- | - | 미탐색 |
| 12 | 6... a6 | `1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+ Nbd7 6. Qxc4 a6` | `r1bqkb1r/1ppn1ppp/p3pn2/8/2QP4/6P1/PP2PPBP/RNB1K1NR w KQkq -` | `183ed6480b87d54d` | -/-/- | - | 미탐색 |
| 13 | 7. Qc2 | `1. d4 Nf6 2. c4 e6 3. g3 d5 4. Bg2 dxc4 5. Qa4+ Nbd7 6. Qxc4 a6 7. Qc2` | `r1bqkb1r/1ppn1ppp/p3pn2/8/3P4/6P1/PPQ1PPBP/RNB1K1NR b KQkq -` | `3b119cb006d6b0fa` | -/-/- | - | 미탐색 |
