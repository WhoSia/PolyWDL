# ECO A

출처: `fixtures/openings_sample.tsv` (ECO A, 7줄) · 평가: `laptop_deep40_master.jsonl` (깊이 최대 블록). 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. Nh3</b><br/>PGN 1. Nh3<br/>FEN rnbqkbnr/pppppppp/8/8/8/7N/PPPPPPPP/RNBQKB1R b KQkq -<br/>Polyglot 2df54c975eb48346<br/>미탐색 (unexplored)"]
  n2["<b>1... d5</b><br/>PGN 1. Nh3 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/8/7N/PPPPPPPP/RNBQKB1R w KQkq d6<br/>Polyglot a89f6e83c260cd60<br/>미탐색 (unexplored)"]
  n3["<b>2. g3</b><br/>PGN 1. Nh3 d5 2. g3<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/8/6PN/PPPPPP1P/RNBQKB1R b KQkq -<br/>Polyglot 8479d5c222b71558<br/>미탐색 (unexplored)"]
  n4["<b>2... e5</b><br/>PGN 1. Nh3 d5 2. g3 e5<br/>FEN rnbqkbnr/ppp2ppp/8/3pp3/8/6PN/PPPPPP1P/RNBQKB1R w KQkq e6<br/>Polyglot 0e01dd88b152ed6e<br/>미탐색 (unexplored)"]
  n5["<b>3. f4</b><br/>PGN 1. Nh3 d5 2. g3 e5 3. f4<br/>FEN rnbqkbnr/ppp2ppp/8/3pp3/5P2/6PN/PPPPP2P/RNBQKB1R b KQkq f3<br/>Polyglot f317a085a8c3d0e7<br/>미탐색 (unexplored)"]
  n6["<b>3... Bxh3</b><br/>PGN 1. Nh3 d5 2. g3 e5 3. f4 Bxh3<br/>FEN rn1qkbnr/ppp2ppp/8/3pp3/5P2/6Pb/PPPPP2P/RNBQKB1R w KQkq -<br/>Polyglot 573cb5faab86d4b4<br/>미탐색 (unexplored)"]
  n7["<b>4. Bxh3</b><br/>PGN 1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3<br/>FEN rn1qkbnr/ppp2ppp/8/3pp3/5P2/6PB/PPPPP2P/RNBQK2R b KQkq -<br/>Polyglot 409f401d2956c257<br/>미탐색 (unexplored)"]
  n8["<b>4... exf4</b><br/>PGN 1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3 exf4<br/>FEN rn1qkbnr/ppp2ppp/8/3p4/5p2/6PB/PPPPP2P/RNBQK2R w KQkq -<br/>Polyglot a9157a831899c583<br/>미탐색 (unexplored)"]
  n9["<b>5. O-O</b><br/>PGN 1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3 exf4 5. O-O<br/>FEN rn1qkbnr/ppp2ppp/8/3p4/5p2/6PB/PPPPP2P/RNBQ1RK1 b kq -<br/>Polyglot d76001b7646a1e93<br/>미탐색 (unexplored)"]
  n10["<b>5... fxg3</b><br/>PGN 1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3 exf4 5. O-O fxg3<br/>FEN rn1qkbnr/ppp2ppp/8/3p4/8/6pB/PPPPP2P/RNBQ1RK1 w kq -<br/>Polyglot 170b139bd6577b4d<br/>미탐색 (unexplored)"]
  n11["<b>6. hxg3</b><br/>PGN 1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3 exf4 5. O-O fxg3 6. hxg3<br/>FEN rn1qkbnr/ppp2ppp/8/3p4/8/6PB/PPPPP3/RNBQ1RK1 b kq -<br/>Polyglot 45f86731d24a5d6e<br/>미탐색 (unexplored)"]
  n12["<b>1. a3</b><br/>PGN 1. a3<br/>FEN rnbqkbnr/pppppppp/8/8/8/P7/1PPPPPPP/RNBQKBNR b KQkq -<br/>Polyglot 8da7a73e5fdd72dc<br/>미탐색 (unexplored)"]
  n13["<b>1... e5</b><br/>PGN 1. a3 e5<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/8/P7/1PPPPPPP/RNBQKBNR w KQkq e6<br/>Polyglot 07dfaf74cc388aea<br/>미탐색 (unexplored)"]
  n14["<b>2. b3</b><br/>PGN 1. a3 e5 2. b3<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/8/PP6/2PPPPPP/RNBQKBNR b KQkq -<br/>Polyglot 8b79cf2016b5e187<br/>미탐색 (unexplored)"]
  n15["<b>2... d5</b><br/>PGN 1. a3 e5 2. b3 d5<br/>FEN rnbqkbnr/ppp2ppp/8/3pp3/8/PP6/2PPPPPP/RNBQKBNR w KQkq d6<br/>Polyglot 0e13ed348a61afa1<br/>미탐색 (unexplored)"]
  n16["<b>3. c3</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3<br/>FEN rnbqkbnr/ppp2ppp/8/3pp3/8/PPP5/3PPPPP/RNBQKBNR b KQkq -<br/>Polyglot 78c915ac5a11a027<br/>미탐색 (unexplored)"]
  n17["<b>3... Nf6</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3 Nf6<br/>FEN rnbqkb1r/ppp2ppp/5n2/3pp3/8/PPP5/3PPPPP/RNBQKBNR w KQkq -<br/>Polyglot 23272159f7ebe1b1<br/>미탐색 (unexplored)"]
  n18["<b>4. d3</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3<br/>FEN rnbqkb1r/ppp2ppp/5n2/3pp3/8/PPPP4/4PPPP/RNBQKBNR b KQkq -<br/>Polyglot 8d83e28cb37b5a65<br/>미탐색 (unexplored)"]
  n19["<b>4... Nc6</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6<br/>FEN r1bqkb1r/ppp2ppp/2n2n2/3pp3/8/PPPP4/4PPPP/RNBQKBNR w KQkq -<br/>Polyglot 266e3a6ea2eaff66<br/>미탐색 (unexplored)"]
  n20["<b>5. e3</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3<br/>FEN r1bqkb1r/ppp2ppp/2n2n2/3pp3/8/PPPPP3/5PPP/RNBQKBNR b KQkq -<br/>Polyglot 8b4378dc86b577c2<br/>미탐색 (unexplored)"]
  n21["<b>5... Bd6</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3 Bd6<br/>FEN r1bqk2r/ppp2ppp/2nb1n2/3pp3/8/PPPPP3/5PPP/RNBQKBNR w KQkq -<br/>Polyglot 2f1b155e59afa6e6<br/>미탐색 (unexplored)"]
  n22["<b>6. f3</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3 Bd6 6. f3<br/>FEN r1bqk2r/ppp2ppp/2nb1n2/3pp3/8/PPPPPP2/6PP/RNBQKBNR b KQkq -<br/>Polyglot 41aaf36ff9654997<br/>미탐색 (unexplored)"]
  n23["<b>6... O-O</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3 Bd6 6. f3 O-O<br/>FEN r1bq1rk1/ppp2ppp/2nb1n2/3pp3/8/PPPPPP2/6PP/RNBQKBNR w KQ -<br/>Polyglot 4b021ed82c3ca07c<br/>미탐색 (unexplored)"]
  n24["<b>7. g3</b><br/>PGN 1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3 Bd6 6. f3 O-O 7. g3<br/>FEN r1bq1rk1/ppp2ppp/2nb1n2/3pp3/8/PPPPPPP1/7P/RNBQKBNR b KQ -<br/>Polyglot 67e4a599cceb7844<br/>미탐색 (unexplored)"]
  n25["<b>1. f4</b><br/>PGN 1. f4<br/>FEN rnbqkbnr/pppppppp/8/8/5P2/8/PPPPP1PP/RNBQKBNR b KQkq f3<br/>Polyglot bb2deb150f00c115<br/>미탐색 (unexplored)"]
  n26["<b>1... d5</b><br/>PGN 1. f4 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/5P2/8/PPPPP1PP/RNBQKBNR w KQkq d6<br/>Polyglot 3e47c90193d48f33<br/>미탐색 (unexplored)"]
  n27["<b>2. e4</b><br/>PGN 1. f4 d5 2. e4<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/4PP2/8/PPPP2PP/RNBQKBNR b KQkq e3<br/>Polyglot fa40c44978543239<br/>미탐색 (unexplored)"]
  n28["<b>2... dxe4</b><br/>PGN 1. f4 d5 2. e4 dxe4<br/>FEN rnbqkbnr/ppp1pppp/8/8/4pP2/8/PPPP2PP/RNBQKBNR w KQkq -<br/>Polyglot 32ca5b40b1ad8269<br/>미탐색 (unexplored)"]
  n29["<b>3. Nc3</b><br/>PGN 1. f4 d5 2. e4 dxe4 3. Nc3<br/>FEN rnbqkbnr/ppp1pppp/8/8/4pP2/2N5/PPPP2PP/R1BQKBNR b KQkq -<br/>Polyglot c95d43e2734f00b0<br/>미탐색 (unexplored)"]
  n30["<b>3... Nf6</b><br/>PGN 1. f4 d5 2. e4 dxe4 3. Nc3 Nf6<br/>FEN rnbqkb1r/ppp1pppp/5n2/8/4pP2/2N5/PPPP2PP/R1BQKBNR w KQkq -<br/>Polyglot 92b37717deb54126<br/>미탐색 (unexplored)"]
  n31["<b>4. Nge2</b><br/>PGN 1. f4 d5 2. e4 dxe4 3. Nc3 Nf6 4. Nge2<br/>FEN rnbqkb1r/ppp1pppp/5n2/8/4pP2/2N5/PPPPN1PP/R1BQKB1R b KQkq -<br/>Polyglot 86179cd8f69e4cd8<br/>미탐색 (unexplored)"]
  n32["<b>1. Nf3</b><br/>PGN 1. Nf3<br/>FEN rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq -<br/>Polyglot 9d5f7aee7e779da1<br/>미탐색 (unexplored)"]
  n33["<b>1... Nf6</b><br/>PGN 1. Nf3 Nf6<br/>FEN rnbqkb1r/pppppppp/5n2/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq -<br/>Polyglot c6b14e1bd38ddc37<br/>미탐색 (unexplored)"]
  n34["<b>2. g3</b><br/>PGN 1. Nf3 Nf6 2. g3<br/>FEN rnbqkb1r/pppppppp/5n2/8/8/5NP1/PPPPPP1P/RNBQKB1R b KQkq -<br/>Polyglot ea57f55a335a040f<br/>미탐색 (unexplored)"]
  n35["<b>2... d5</b><br/>PGN 1. Nf3 Nf6 2. g3 d5<br/>FEN rnbqkb1r/ppp1pppp/5n2/3p4/8/5NP1/PPPPPP1P/RNBQKB1R w KQkq d6<br/>Polyglot 6f3dd74eaf8e4a29<br/>미탐색 (unexplored)"]
  n36["<b>3. Bg2</b><br/>PGN 1. Nf3 Nf6 2. g3 d5 3. Bg2<br/>FEN rnbqkb1r/ppp1pppp/5n2/3p4/8/5NP1/PPPPPPBP/RNBQK2R b KQkq -<br/>Polyglot dacdf433e2639250<br/>미탐색 (unexplored)"]
  n37["<b>3... c6</b><br/>PGN 1. Nf3 Nf6 2. g3 d5 3. Bg2 c6<br/>FEN rnbqkb1r/pp2pppp/2p2n2/3p4/8/5NP1/PPPPPPBP/RNBQK2R w KQkq -<br/>Polyglot 48b719dc95a341eb<br/>미탐색 (unexplored)"]
  n38["<b>4. O-O</b><br/>PGN 1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O<br/>FEN rnbqkb1r/pp2pppp/2p2n2/3p4/8/5NP1/PPPPPPBP/RNBQ1RK1 b kq -<br/>Polyglot 36c262e8e9509afb<br/>미탐색 (unexplored)"]
  n39["<b>4... Bf5</b><br/>PGN 1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O Bf5<br/>FEN rn1qkb1r/pp2pppp/2p2n2/3p1b2/8/5NP1/PPPPPPBP/RNBQ1RK1 w kq -<br/>Polyglot b5db0b665eb59376<br/>미탐색 (unexplored)"]
  n40["<b>5. d3</b><br/>PGN 1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O Bf5 5. d3<br/>FEN rn1qkb1r/pp2pppp/2p2n2/3p1b2/8/3P1NP1/PPP1PPBP/RNBQ1RK1 b kq -<br/>Polyglot 1b7fc8b31a2528a2<br/>미탐색 (unexplored)"]
  n41["<b>5... e6</b><br/>PGN 1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O Bf5 5. d3 e6<br/>FEN rn1qkb1r/pp3ppp/2p1pn2/3p1b2/8/3P1NP1/PPP1PPBP/RNBQ1RK1 w kq -<br/>Polyglot 6d083a820207b8f0<br/>미탐색 (unexplored)"]
  n42["<b>6. Nbd2</b><br/>PGN 1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O Bf5 5. d3 e6 6. Nbd2<br/>FEN rn1qkb1r/pp3ppp/2p1pn2/3p1b2/8/3P1NP1/PPPNPPBP/R1BQ1RK1 b kq -<br/>Polyglot 346682e098fa10c0<br/>미탐색 (unexplored)"]
  n43["<b>1. g3</b><br/>PGN 1. g3<br/>FEN rnbqkbnr/pppppppp/8/8/8/6P1/PPPPPP1P/RNBQKBNR b KQkq -<br/>Polyglot 6add2d59f64624a4<br/>미탐색 (unexplored)"]
  n44["<b>1... f5</b><br/>PGN 1. g3 f5<br/>FEN rnbqkbnr/ppppp1pp/8/5p2/8/6P1/PPPPPP1P/RNBQKBNR w KQkq f6<br/>Polyglot feb24bc048ce097a<br/>미탐색 (unexplored)"]
  n45["<b>2. e4</b><br/>PGN 1. g3 f5 2. e4<br/>FEN rnbqkbnr/ppppp1pp/8/5p2/4P3/6P1/PPPP1P1P/RNBQKBNR b KQkq e3<br/>Polyglot 3ab54688a34eb470<br/>미탐색 (unexplored)"]
  n46["<b>2... fxe4</b><br/>PGN 1. g3 f5 2. e4 fxe4<br/>FEN rnbqkbnr/ppppp1pp/8/8/4p3/6P1/PPPP1P1P/RNBQKBNR w KQkq -<br/>Polyglot f8a6ee8ee79f8bbb<br/>미탐색 (unexplored)"]
  n47["<b>3. Qh5+</b><br/>PGN 1. g3 f5 2. e4 fxe4 3. Qh5+<br/>FEN rnbqkbnr/ppppp1pp/8/7Q/4p3/6P1/PPPP1P1P/RNB1KBNR b KQkq -<br/>Polyglot 58ab0da8cbf2ad27<br/>미탐색 (unexplored)"]
  n48["<b>3... g6</b><br/>PGN 1. g3 f5 2. e4 fxe4 3. Qh5+ g6<br/>FEN rnbqkbnr/ppppp2p/6p1/7Q/4p3/6P1/PPPP1P1P/RNB1KBNR w KQkq -<br/>Polyglot b11f5ef3b07d3f6c<br/>미탐색 (unexplored)"]
  n0 -.->|Nh3| n1
  n0 -.->|a3| n12
  n0 -.->|f4| n25
  n0 -.->|Nf3| n32
  n0 -.->|g3| n43
  n1 -.->|d5| n2
  n2 -.->|g3| n3
  n3 -.->|e5| n4
  n4 -.->|f4| n5
  n5 -.->|Bxh3| n6
  n6 -.->|Bxh3| n7
  n7 -.->|exf4| n8
  n8 -.->|O-O| n9
  n9 -.->|fxg3| n10
  n10 -.->|hxg3| n11
  n12 -.->|e5| n13
  n13 -.->|b3| n14
  n14 -.->|d5| n15
  n15 -.->|c3| n16
  n16 -.->|Nf6| n17
  n17 -.->|d3| n18
  n18 -.->|Nc6| n19
  n19 -.->|e3| n20
  n20 -.->|Bd6| n21
  n21 -.->|f3| n22
  n22 -.->|O-O| n23
  n23 -.->|g3| n24
  n25 -.->|d5| n26
  n26 -.->|e4| n27
  n27 -.->|dxe4| n28
  n28 -.->|Nc3| n29
  n29 -.->|Nf6| n30
  n30 -.->|Nge2| n31
  n32 -.->|Nf6| n33
  n33 -.->|g3| n34
  n34 -.->|d5| n35
  n35 -.->|Bg2| n36
  n36 -.->|c6| n37
  n37 -.->|O-O| n38
  n38 -.->|Bf5| n39
  n39 -.->|d3| n40
  n40 -.->|e6| n41
  n41 -.->|Nbd2| n42
  n43 -.->|f5| n44
  n44 -.->|e4| n45
  n45 -.->|fxe4| n46
  n46 -.->|Qh5+| n47
  n47 -.->|g6| n48
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. Nh3 | `1. Nh3` | `rnbqkbnr/pppppppp/8/8/8/7N/PPPPPPPP/RNBQKB1R b KQkq -` | `2df54c975eb48346` | -/-/- | - | 미탐색 |
| 2 | 1... d5 | `1. Nh3 d5` | `rnbqkbnr/ppp1pppp/8/3p4/8/7N/PPPPPPPP/RNBQKB1R w KQkq d6` | `a89f6e83c260cd60` | -/-/- | - | 미탐색 |
| 3 | 2. g3 | `1. Nh3 d5 2. g3` | `rnbqkbnr/ppp1pppp/8/3p4/8/6PN/PPPPPP1P/RNBQKB1R b KQkq -` | `8479d5c222b71558` | -/-/- | - | 미탐색 |
| 4 | 2... e5 | `1. Nh3 d5 2. g3 e5` | `rnbqkbnr/ppp2ppp/8/3pp3/8/6PN/PPPPPP1P/RNBQKB1R w KQkq e6` | `0e01dd88b152ed6e` | -/-/- | - | 미탐색 |
| 5 | 3. f4 | `1. Nh3 d5 2. g3 e5 3. f4` | `rnbqkbnr/ppp2ppp/8/3pp3/5P2/6PN/PPPPP2P/RNBQKB1R b KQkq f3` | `f317a085a8c3d0e7` | -/-/- | - | 미탐색 |
| 6 | 3... Bxh3 | `1. Nh3 d5 2. g3 e5 3. f4 Bxh3` | `rn1qkbnr/ppp2ppp/8/3pp3/5P2/6Pb/PPPPP2P/RNBQKB1R w KQkq -` | `573cb5faab86d4b4` | -/-/- | - | 미탐색 |
| 7 | 4. Bxh3 | `1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3` | `rn1qkbnr/ppp2ppp/8/3pp3/5P2/6PB/PPPPP2P/RNBQK2R b KQkq -` | `409f401d2956c257` | -/-/- | - | 미탐색 |
| 8 | 4... exf4 | `1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3 exf4` | `rn1qkbnr/ppp2ppp/8/3p4/5p2/6PB/PPPPP2P/RNBQK2R w KQkq -` | `a9157a831899c583` | -/-/- | - | 미탐색 |
| 9 | 5. O-O | `1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3 exf4 5. O-O` | `rn1qkbnr/ppp2ppp/8/3p4/5p2/6PB/PPPPP2P/RNBQ1RK1 b kq -` | `d76001b7646a1e93` | -/-/- | - | 미탐색 |
| 10 | 5... fxg3 | `1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3 exf4 5. O-O fxg3` | `rn1qkbnr/ppp2ppp/8/3p4/8/6pB/PPPPP2P/RNBQ1RK1 w kq -` | `170b139bd6577b4d` | -/-/- | - | 미탐색 |
| 11 | 6. hxg3 | `1. Nh3 d5 2. g3 e5 3. f4 Bxh3 4. Bxh3 exf4 5. O-O fxg3 6. hxg3` | `rn1qkbnr/ppp2ppp/8/3p4/8/6PB/PPPPP3/RNBQ1RK1 b kq -` | `45f86731d24a5d6e` | -/-/- | - | 미탐색 |
| 1 | 1. a3 | `1. a3` | `rnbqkbnr/pppppppp/8/8/8/P7/1PPPPPPP/RNBQKBNR b KQkq -` | `8da7a73e5fdd72dc` | -/-/- | - | 미탐색 |
| 2 | 1... e5 | `1. a3 e5` | `rnbqkbnr/pppp1ppp/8/4p3/8/P7/1PPPPPPP/RNBQKBNR w KQkq e6` | `07dfaf74cc388aea` | -/-/- | - | 미탐색 |
| 3 | 2. b3 | `1. a3 e5 2. b3` | `rnbqkbnr/pppp1ppp/8/4p3/8/PP6/2PPPPPP/RNBQKBNR b KQkq -` | `8b79cf2016b5e187` | -/-/- | - | 미탐색 |
| 4 | 2... d5 | `1. a3 e5 2. b3 d5` | `rnbqkbnr/ppp2ppp/8/3pp3/8/PP6/2PPPPPP/RNBQKBNR w KQkq d6` | `0e13ed348a61afa1` | -/-/- | - | 미탐색 |
| 5 | 3. c3 | `1. a3 e5 2. b3 d5 3. c3` | `rnbqkbnr/ppp2ppp/8/3pp3/8/PPP5/3PPPPP/RNBQKBNR b KQkq -` | `78c915ac5a11a027` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. a3 e5 2. b3 d5 3. c3 Nf6` | `rnbqkb1r/ppp2ppp/5n2/3pp3/8/PPP5/3PPPPP/RNBQKBNR w KQkq -` | `23272159f7ebe1b1` | -/-/- | - | 미탐색 |
| 7 | 4. d3 | `1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3` | `rnbqkb1r/ppp2ppp/5n2/3pp3/8/PPPP4/4PPPP/RNBQKBNR b KQkq -` | `8d83e28cb37b5a65` | -/-/- | - | 미탐색 |
| 8 | 4... Nc6 | `1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6` | `r1bqkb1r/ppp2ppp/2n2n2/3pp3/8/PPPP4/4PPPP/RNBQKBNR w KQkq -` | `266e3a6ea2eaff66` | -/-/- | - | 미탐색 |
| 9 | 5. e3 | `1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3` | `r1bqkb1r/ppp2ppp/2n2n2/3pp3/8/PPPPP3/5PPP/RNBQKBNR b KQkq -` | `8b4378dc86b577c2` | -/-/- | - | 미탐색 |
| 10 | 5... Bd6 | `1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3 Bd6` | `r1bqk2r/ppp2ppp/2nb1n2/3pp3/8/PPPPP3/5PPP/RNBQKBNR w KQkq -` | `2f1b155e59afa6e6` | -/-/- | - | 미탐색 |
| 11 | 6. f3 | `1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3 Bd6 6. f3` | `r1bqk2r/ppp2ppp/2nb1n2/3pp3/8/PPPPPP2/6PP/RNBQKBNR b KQkq -` | `41aaf36ff9654997` | -/-/- | - | 미탐색 |
| 12 | 6... O-O | `1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3 Bd6 6. f3 O-O` | `r1bq1rk1/ppp2ppp/2nb1n2/3pp3/8/PPPPPP2/6PP/RNBQKBNR w KQ -` | `4b021ed82c3ca07c` | -/-/- | - | 미탐색 |
| 13 | 7. g3 | `1. a3 e5 2. b3 d5 3. c3 Nf6 4. d3 Nc6 5. e3 Bd6 6. f3 O-O 7. g3` | `r1bq1rk1/ppp2ppp/2nb1n2/3pp3/8/PPPPPPP1/7P/RNBQKBNR b KQ -` | `67e4a599cceb7844` | -/-/- | - | 미탐색 |
| 1 | 1. f4 | `1. f4` | `rnbqkbnr/pppppppp/8/8/5P2/8/PPPPP1PP/RNBQKBNR b KQkq f3` | `bb2deb150f00c115` | -/-/- | - | 미탐색 |
| 2 | 1... d5 | `1. f4 d5` | `rnbqkbnr/ppp1pppp/8/3p4/5P2/8/PPPPP1PP/RNBQKBNR w KQkq d6` | `3e47c90193d48f33` | -/-/- | - | 미탐색 |
| 3 | 2. e4 | `1. f4 d5 2. e4` | `rnbqkbnr/ppp1pppp/8/3p4/4PP2/8/PPPP2PP/RNBQKBNR b KQkq e3` | `fa40c44978543239` | -/-/- | - | 미탐색 |
| 4 | 2... dxe4 | `1. f4 d5 2. e4 dxe4` | `rnbqkbnr/ppp1pppp/8/8/4pP2/8/PPPP2PP/RNBQKBNR w KQkq -` | `32ca5b40b1ad8269` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. f4 d5 2. e4 dxe4 3. Nc3` | `rnbqkbnr/ppp1pppp/8/8/4pP2/2N5/PPPP2PP/R1BQKBNR b KQkq -` | `c95d43e2734f00b0` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. f4 d5 2. e4 dxe4 3. Nc3 Nf6` | `rnbqkb1r/ppp1pppp/5n2/8/4pP2/2N5/PPPP2PP/R1BQKBNR w KQkq -` | `92b37717deb54126` | -/-/- | - | 미탐색 |
| 7 | 4. Nge2 | `1. f4 d5 2. e4 dxe4 3. Nc3 Nf6 4. Nge2` | `rnbqkb1r/ppp1pppp/5n2/8/4pP2/2N5/PPPPN1PP/R1BQKB1R b KQkq -` | `86179cd8f69e4cd8` | -/-/- | - | 미탐색 |
| 1 | 1. Nf3 | `1. Nf3` | `rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq -` | `9d5f7aee7e779da1` | -/-/- | - | 미탐색 |
| 2 | 1... Nf6 | `1. Nf3 Nf6` | `rnbqkb1r/pppppppp/5n2/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq -` | `c6b14e1bd38ddc37` | -/-/- | - | 미탐색 |
| 3 | 2. g3 | `1. Nf3 Nf6 2. g3` | `rnbqkb1r/pppppppp/5n2/8/8/5NP1/PPPPPP1P/RNBQKB1R b KQkq -` | `ea57f55a335a040f` | -/-/- | - | 미탐색 |
| 4 | 2... d5 | `1. Nf3 Nf6 2. g3 d5` | `rnbqkb1r/ppp1pppp/5n2/3p4/8/5NP1/PPPPPP1P/RNBQKB1R w KQkq d6` | `6f3dd74eaf8e4a29` | -/-/- | - | 미탐색 |
| 5 | 3. Bg2 | `1. Nf3 Nf6 2. g3 d5 3. Bg2` | `rnbqkb1r/ppp1pppp/5n2/3p4/8/5NP1/PPPPPPBP/RNBQK2R b KQkq -` | `dacdf433e2639250` | -/-/- | - | 미탐색 |
| 6 | 3... c6 | `1. Nf3 Nf6 2. g3 d5 3. Bg2 c6` | `rnbqkb1r/pp2pppp/2p2n2/3p4/8/5NP1/PPPPPPBP/RNBQK2R w KQkq -` | `48b719dc95a341eb` | -/-/- | - | 미탐색 |
| 7 | 4. O-O | `1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O` | `rnbqkb1r/pp2pppp/2p2n2/3p4/8/5NP1/PPPPPPBP/RNBQ1RK1 b kq -` | `36c262e8e9509afb` | -/-/- | - | 미탐색 |
| 8 | 4... Bf5 | `1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O Bf5` | `rn1qkb1r/pp2pppp/2p2n2/3p1b2/8/5NP1/PPPPPPBP/RNBQ1RK1 w kq -` | `b5db0b665eb59376` | -/-/- | - | 미탐색 |
| 9 | 5. d3 | `1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O Bf5 5. d3` | `rn1qkb1r/pp2pppp/2p2n2/3p1b2/8/3P1NP1/PPP1PPBP/RNBQ1RK1 b kq -` | `1b7fc8b31a2528a2` | -/-/- | - | 미탐색 |
| 10 | 5... e6 | `1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O Bf5 5. d3 e6` | `rn1qkb1r/pp3ppp/2p1pn2/3p1b2/8/3P1NP1/PPP1PPBP/RNBQ1RK1 w kq -` | `6d083a820207b8f0` | -/-/- | - | 미탐색 |
| 11 | 6. Nbd2 | `1. Nf3 Nf6 2. g3 d5 3. Bg2 c6 4. O-O Bf5 5. d3 e6 6. Nbd2` | `rn1qkb1r/pp3ppp/2p1pn2/3p1b2/8/3P1NP1/PPPNPPBP/R1BQ1RK1 b kq -` | `346682e098fa10c0` | -/-/- | - | 미탐색 |
| 1 | 1. g3 | `1. g3` | `rnbqkbnr/pppppppp/8/8/8/6P1/PPPPPP1P/RNBQKBNR b KQkq -` | `6add2d59f64624a4` | -/-/- | - | 미탐색 |
| 2 | 1... f5 | `1. g3 f5` | `rnbqkbnr/ppppp1pp/8/5p2/8/6P1/PPPPPP1P/RNBQKBNR w KQkq f6` | `feb24bc048ce097a` | -/-/- | - | 미탐색 |
| 3 | 2. e4 | `1. g3 f5 2. e4` | `rnbqkbnr/ppppp1pp/8/5p2/4P3/6P1/PPPP1P1P/RNBQKBNR b KQkq e3` | `3ab54688a34eb470` | -/-/- | - | 미탐색 |
| 4 | 2... fxe4 | `1. g3 f5 2. e4 fxe4` | `rnbqkbnr/ppppp1pp/8/8/4p3/6P1/PPPP1P1P/RNBQKBNR w KQkq -` | `f8a6ee8ee79f8bbb` | -/-/- | - | 미탐색 |
| 5 | 3. Qh5+ | `1. g3 f5 2. e4 fxe4 3. Qh5+` | `rnbqkbnr/ppppp1pp/8/7Q/4p3/6P1/PPPP1P1P/RNB1KBNR b KQkq -` | `58ab0da8cbf2ad27` | -/-/- | - | 미탐색 |
| 6 | 3... g6 | `1. g3 f5 2. e4 fxe4 3. Qh5+ g6` | `rnbqkbnr/ppppp2p/6p1/7Q/4p3/6P1/PPPP1P1P/RNB1KBNR w KQkq -` | `b11f5ef3b07d3f6c` | -/-/- | - | 미탐색 |
