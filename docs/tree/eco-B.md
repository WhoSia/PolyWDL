# ECO B

출처: `fixtures/openings_sample.tsv` (ECO B, 7줄) · 평가: `laptop_deep40_master.jsonl` (깊이 최대 블록). 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... a6</b><br/>PGN 1. e4 a6<br/>FEN rnbqkbnr/1ppppppp/p7/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot 50cb6aa31a31b94a<br/>미탐색 (unexplored)"]
  n3["<b>2. d4</b><br/>PGN 1. e4 a6 2. d4<br/>FEN rnbqkbnr/1ppppppp/p7/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3<br/>Polyglot 95fe45090bf89408<br/>미탐색 (unexplored)"]
  n4["<b>2... b5</b><br/>PGN 1. e4 a6 2. d4 b5<br/>FEN rnbqkbnr/2pppppp/p7/1p6/3PP3/8/PPP2PPP/RNBQKBNR w KQkq b6<br/>Polyglot f5fa2f1c90552935<br/>미탐색 (unexplored)"]
  n5["<b>3. Nf3</b><br/>PGN 1. e4 a6 2. d4 b5 3. Nf3<br/>FEN rnbqkbnr/2pppppp/p7/1p6/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq -<br/>Polyglot 2e9ec3eaf8b34808<br/>미탐색 (unexplored)"]
  n6["<b>3... Bb7</b><br/>PGN 1. e4 a6 2. d4 b5 3. Nf3 Bb7<br/>FEN rn1qkbnr/1bpppppp/p7/1p6/3PP3/5N2/PPP2PPP/RNBQKB1R w KQkq -<br/>Polyglot 9e0e8b6e8ae1e793<br/>미탐색 (unexplored)"]
  n7["<b>4. Bd3</b><br/>PGN 1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3<br/>FEN rn1qkbnr/1bpppppp/p7/1p6/3PP3/3B1N2/PPP2PPP/RNBQK2R b KQkq -<br/>Polyglot cb032accb36125e0<br/>미탐색 (unexplored)"]
  n8["<b>4... d6</b><br/>PGN 1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6<br/>FEN rn1qkbnr/1bp1pppp/p2p4/1p6/3PP3/3B1N2/PPP2PPP/RNBQK2R w KQkq -<br/>Polyglot f2b9bcad61196c8d<br/>미탐색 (unexplored)"]
  n9["<b>5. O-O</b><br/>PGN 1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6 5. O-O<br/>FEN rn1qkbnr/1bp1pppp/p2p4/1p6/3PP3/3B1N2/PPP2PPP/RNBQ1RK1 b kq -<br/>Polyglot 8cccc7991deab79d<br/>미탐색 (unexplored)"]
  n10["<b>5... g6</b><br/>PGN 1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6 5. O-O g6<br/>FEN rn1qkbnr/1bp1pp1p/p2p2p1/1p6/3PP3/3B1N2/PPP2PPP/RNBQ1RK1 w kq -<br/>Polyglot 657894c2666525d6<br/>미탐색 (unexplored)"]
  n11["<b>6. c3</b><br/>PGN 1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6 5. O-O g6 6. c3<br/>FEN rn1qkbnr/1bp1pp1p/p2p2p1/1p6/3PP3/2PB1N2/PP3PPP/RNBQ1RK1 b kq -<br/>Polyglot 13a26c5ab6152a50<br/>미탐색 (unexplored)"]
  n12["<b>6... Bg7</b><br/>PGN 1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6 5. O-O g6 6. c3 Bg7<br/>FEN rn1qk1nr/1bp1ppbp/p2p2p1/1p6/3PP3/2PB1N2/PP3PPP/RNBQ1RK1 w kq -<br/>Polyglot a31e51ec4d52e1fa<br/>미탐색 (unexplored)"]
  n13["<b>1... g6</b><br/>PGN 1. e4 g6<br/>FEN rnbqkbnr/pppppp1p/6p1/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot 6b88c80b869ed3dd<br/>미탐색 (unexplored)"]
  n14["<b>2. d4</b><br/>PGN 1. e4 g6 2. d4<br/>FEN rnbqkbnr/pppppp1p/6p1/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3<br/>Polyglot aebde7a19757fe9f<br/>미탐색 (unexplored)"]
  n15["<b>2... Nh6</b><br/>PGN 1. e4 g6 2. d4 Nh6<br/>FEN rnbqkb1r/pppppp1p/6pn/8/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -<br/>Polyglot 2f3178452dd593e6<br/>미탐색 (unexplored)"]
  n16["<b>3. Nc3</b><br/>PGN 1. e4 g6 2. d4 Nh6 3. Nc3<br/>FEN rnbqkb1r/pppppp1p/6pn/8/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -<br/>Polyglot d4a660e7ef37113f<br/>미탐색 (unexplored)"]
  n17["<b>3... f5</b><br/>PGN 1. e4 g6 2. d4 Nh6 3. Nc3 f5<br/>FEN rnbqkb1r/ppppp2p/6pn/5p2/3PP3/2N5/PPP2PPP/R1BQKBNR w KQkq f6<br/>Polyglot 40c9067e51bf3ce1<br/>미탐색 (unexplored)"]
  n18["<b>4. Bxh6</b><br/>PGN 1. e4 g6 2. d4 Nh6 3. Nc3 f5 4. Bxh6<br/>FEN rnbqkb1r/ppppp2p/6pB/5p2/3PP3/2N5/PPP2PPP/R2QKBNR b KQkq -<br/>Polyglot 976a861d6635666d<br/>미탐색 (unexplored)"]
  n19["<b>4... Bxh6</b><br/>PGN 1. e4 g6 2. d4 Nh6 3. Nc3 f5 4. Bxh6 Bxh6<br/>FEN rnbqk2r/ppppp2p/6pb/5p2/3PP3/2N5/PPP2PPP/R2QKBNR w KQkq -<br/>Polyglot 40bd4c1c714af22d<br/>미탐색 (unexplored)"]
  n20["<b>5. exf5</b><br/>PGN 1. e4 g6 2. d4 Nh6 3. Nc3 f5 4. Bxh6 Bxh6 5. exf5<br/>FEN rnbqk2r/ppppp2p/6pb/5P2/3P4/2N5/PPP2PPP/R2QKBNR b KQkq -<br/>Polyglot ac71785333cddbea<br/>미탐색 (unexplored)"]
  n21["<b>5... O-O</b><br/>PGN 1. e4 g6 2. d4 Nh6 3. Nc3 f5 4. Bxh6 Bxh6 5. exf5 O-O<br/>FEN rnbq1rk1/ppppp2p/6pb/5P2/3P4/2N5/PPP2PPP/R2QKBNR w KQ -<br/>Polyglot a6d995e4e6943201<br/>미탐색 (unexplored)"]
  n22["<b>1... d5</b><br/>PGN 1. e4 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6<br/>Polyglot 0756b94461c50fb0<br/>미탐색 (unexplored)"]
  n23["<b>2. exd5</b><br/>PGN 1. e4 d5 2. exd5<br/>FEN rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq -<br/>Polyglot 2089b309bbaa4db6<br/>미탐색 (unexplored)"]
  n24["<b>2... Nf6</b><br/>PGN 1. e4 d5 2. exd5 Nf6<br/>FEN rnbqkb1r/ppp1pppp/5n2/3P4/8/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot 7b6787fc16500c20<br/>미탐색 (unexplored)"]
  n25["<b>3. d4</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4<br/>FEN rnbqkb1r/ppp1pppp/5n2/3P4/3P4/8/PPP2PPP/RNBQKBNR b KQkq d3<br/>Polyglot be52a85607992162<br/>미탐색 (unexplored)"]
  n26["<b>3... Bg4</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4<br/>FEN rn1qkb1r/ppp1pppp/5n2/3P4/3P2b1/8/PPP2PPP/RNBQKBNR w KQkq -<br/>Polyglot bc816264401c2f88<br/>미탐색 (unexplored)"]
  n27["<b>4. f3</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3<br/>FEN rn1qkb1r/ppp1pppp/5n2/3P4/3P2b1/5P2/PPP3PP/RNBQKBNR b KQkq -<br/>Polyglot d2308455e0d6c0f9<br/>미탐색 (unexplored)"]
  n28["<b>4... Bf5</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3 Bf5<br/>FEN rn1qkb1r/ppp1pppp/5n2/3P1b2/3P4/5P2/PPP3PP/RNBQKBNR w KQkq -<br/>Polyglot ab2c0143bf914297<br/>미탐색 (unexplored)"]
  n29["<b>5. Bb5+</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3 Bf5 5. Bb5+<br/>FEN rn1qkb1r/ppp1pppp/5n2/1B1P1b2/3P4/5P2/PPP3PP/RNBQK1NR b KQkq -<br/>Polyglot 98f2d0ecda05d114<br/>미탐색 (unexplored)"]
  n30["<b>5... Nbd7</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3 Bf5 5. Bb5+ Nbd7<br/>FEN r2qkb1r/pppnpppp/5n2/1B1P1b2/3P4/5P2/PPP3PP/RNBQK1NR w KQkq -<br/>Polyglot ab11abb13aad3cd8<br/>미탐색 (unexplored)"]
  n31["<b>6. c4</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3 Bf5 5. Bb5+ Nbd7 6. c4<br/>FEN r2qkb1r/pppnpppp/5n2/1B1P1b2/2PP4/5P2/PP4PP/RNBQK1NR b KQkq c3<br/>Polyglot 2732349579a297df<br/>미탐색 (unexplored)"]
  n32["<b>4. Bb5+</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. Bb5+<br/>FEN rn1qkb1r/ppp1pppp/5n2/1B1P4/3P2b1/8/PPP2PPP/RNBQK1NR b KQkq -<br/>Polyglot 8f5fb3cb2588bc0b<br/>미탐색 (unexplored)"]
  n33["<b>4... Nbd7</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. Bb5+ Nbd7<br/>FEN r2qkb1r/pppnpppp/5n2/1B1P4/3P2b1/8/PPP2PPP/RNBQK1NR w KQkq -<br/>Polyglot bcbcc896c52051c7<br/>미탐색 (unexplored)"]
  n34["<b>5. Be2</b><br/>PGN 1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. Bb5+ Nbd7 5. Be2<br/>FEN r2qkb1r/pppnpppp/5n2/3P4/3P2b1/8/PPP1BPPP/RNBQK1NR b KQkq -<br/>Polyglot 0434bc6a0eb60dee<br/>미탐색 (unexplored)"]
  n35["<b>1... b6</b><br/>PGN 1. e4 b6<br/>FEN rnbqkbnr/p1pppppp/1p6/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot e955d2400392f60d<br/>미탐색 (unexplored)"]
  n36["<b>2. d4</b><br/>PGN 1. e4 b6 2. d4<br/>FEN rnbqkbnr/p1pppppp/1p6/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3<br/>Polyglot 2c60fdea125bdb4f<br/>미탐색 (unexplored)"]
  n37["<b>2... Bb7</b><br/>PGN 1. e4 b6 2. d4 Bb7<br/>FEN rn1qkbnr/pbpppppp/1p6/8/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -<br/>Polyglot 9cf0b56e600974d4<br/>미탐색 (unexplored)"]
  n38["<b>3. Bd3</b><br/>PGN 1. e4 b6 2. d4 Bb7 3. Bd3<br/>FEN rn1qkbnr/pbpppppp/1p6/8/3PP3/3B4/PPP2PPP/RNBQK1NR b KQkq -<br/>Polyglot c9fd14cc5989b6a7<br/>미탐색 (unexplored)"]
  n39["<b>3... f5</b><br/>PGN 1. e4 b6 2. d4 Bb7 3. Bd3 f5<br/>FEN rn1qkbnr/pbppp1pp/1p6/5p2/3PP3/3B4/PPP2PPP/RNBQK1NR w KQkq f6<br/>Polyglot 5d927255e7019b79<br/>미탐색 (unexplored)"]
  n40["<b>4. exf5</b><br/>PGN 1. e4 b6 2. d4 Bb7 3. Bd3 f5 4. exf5<br/>FEN rn1qkbnr/pbppp1pp/1p6/5P2/3P4/3B4/PPP2PPP/RNBQK1NR b KQkq -<br/>Polyglot b15e461aa586b2be<br/>미탐색 (unexplored)"]
  n41["<b>4... Bxg2</b><br/>PGN 1. e4 b6 2. d4 Bb7 3. Bd3 f5 4. exf5 Bxg2<br/>FEN rn1qkbnr/p1ppp1pp/1p6/5P2/3P4/3B4/PPP2PbP/RNBQK1NR w KQkq -<br/>Polyglot 6ad5c58f515a39f9<br/>미탐색 (unexplored)"]
  n42["<b>5. Qh5+</b><br/>PGN 1. e4 b6 2. d4 Bb7 3. Bd3 f5 4. exf5 Bxg2 5. Qh5+<br/>FEN rn1qkbnr/p1ppp1pp/1p6/5P1Q/3P4/3B4/PPP2PbP/RNB1K1NR b KQkq -<br/>Polyglot cad826a97d371f65<br/>미탐색 (unexplored)"]
  n43["<b>5... g6</b><br/>PGN 1. e4 b6 2. d4 Bb7 3. Bd3 f5 4. exf5 Bxg2 5. Qh5+ g6<br/>FEN rn1qkbnr/p1ppp2p/1p4p1/5P1Q/3P4/3B4/PPP2PbP/RNB1K1NR w KQkq -<br/>Polyglot 236c75f206b88d2e<br/>미탐색 (unexplored)"]
  n44["<b>1... f6</b><br/>PGN 1. e4 f6<br/>FEN rnbqkbnr/ppppp1pp/5p2/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot 4e699d19c7fa56e9<br/>미탐색 (unexplored)"]
  n45["<b>1... g5</b><br/>PGN 1. e4 g5<br/>FEN rnbqkbnr/pppppp1p/8/6p1/4P3/8/PPPP1PPP/RNBQKBNR w KQkq g6<br/>Polyglot 027f6b8d69a5be1c<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -.->|a6| n2
  n1 -.->|g6| n13
  n1 -.->|d5| n22
  n1 -.->|b6| n35
  n1 -.->|f6| n44
  n1 -.->|g5| n45
  n2 -.->|d4| n3
  n3 -.->|b5| n4
  n4 -.->|Nf3| n5
  n5 -.->|Bb7| n6
  n6 -.->|Bd3| n7
  n7 -.->|d6| n8
  n8 -.->|O-O| n9
  n9 -.->|g6| n10
  n10 -.->|c3| n11
  n11 -.->|Bg7| n12
  n13 -.->|d4| n14
  n14 -.->|Nh6| n15
  n15 -.->|Nc3| n16
  n16 -.->|f5| n17
  n17 -.->|Bxh6| n18
  n18 -.->|Bxh6| n19
  n19 -.->|exf5| n20
  n20 -.->|O-O| n21
  n22 -.->|exd5| n23
  n23 -.->|Nf6| n24
  n24 -.->|d4| n25
  n25 -.->|Bg4| n26
  n26 -.->|f3| n27
  n26 -.->|Bb5+| n32
  n27 -.->|Bf5| n28
  n28 -.->|Bb5+| n29
  n29 -.->|Nbd7| n30
  n30 -.->|c4| n31
  n32 -.->|Nbd7| n33
  n33 -.->|Be2| n34
  n35 -.->|d4| n36
  n36 -.->|Bb7| n37
  n37 -.->|Bd3| n38
  n38 -.->|f5| n39
  n39 -.->|exf5| n40
  n40 -.->|Bxg2| n41
  n41 -.->|Qh5+| n42
  n42 -.->|g6| n43
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... a6 | `1. e4 a6` | `rnbqkbnr/1ppppppp/p7/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -` | `50cb6aa31a31b94a` | -/-/- | - | 미탐색 |
| 3 | 2. d4 | `1. e4 a6 2. d4` | `rnbqkbnr/1ppppppp/p7/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3` | `95fe45090bf89408` | -/-/- | - | 미탐색 |
| 4 | 2... b5 | `1. e4 a6 2. d4 b5` | `rnbqkbnr/2pppppp/p7/1p6/3PP3/8/PPP2PPP/RNBQKBNR w KQkq b6` | `f5fa2f1c90552935` | -/-/- | - | 미탐색 |
| 5 | 3. Nf3 | `1. e4 a6 2. d4 b5 3. Nf3` | `rnbqkbnr/2pppppp/p7/1p6/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq -` | `2e9ec3eaf8b34808` | -/-/- | - | 미탐색 |
| 6 | 3... Bb7 | `1. e4 a6 2. d4 b5 3. Nf3 Bb7` | `rn1qkbnr/1bpppppp/p7/1p6/3PP3/5N2/PPP2PPP/RNBQKB1R w KQkq -` | `9e0e8b6e8ae1e793` | -/-/- | - | 미탐색 |
| 7 | 4. Bd3 | `1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3` | `rn1qkbnr/1bpppppp/p7/1p6/3PP3/3B1N2/PPP2PPP/RNBQK2R b KQkq -` | `cb032accb36125e0` | -/-/- | - | 미탐색 |
| 8 | 4... d6 | `1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6` | `rn1qkbnr/1bp1pppp/p2p4/1p6/3PP3/3B1N2/PPP2PPP/RNBQK2R w KQkq -` | `f2b9bcad61196c8d` | -/-/- | - | 미탐색 |
| 9 | 5. O-O | `1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6 5. O-O` | `rn1qkbnr/1bp1pppp/p2p4/1p6/3PP3/3B1N2/PPP2PPP/RNBQ1RK1 b kq -` | `8cccc7991deab79d` | -/-/- | - | 미탐색 |
| 10 | 5... g6 | `1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6 5. O-O g6` | `rn1qkbnr/1bp1pp1p/p2p2p1/1p6/3PP3/3B1N2/PPP2PPP/RNBQ1RK1 w kq -` | `657894c2666525d6` | -/-/- | - | 미탐색 |
| 11 | 6. c3 | `1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6 5. O-O g6 6. c3` | `rn1qkbnr/1bp1pp1p/p2p2p1/1p6/3PP3/2PB1N2/PP3PPP/RNBQ1RK1 b kq -` | `13a26c5ab6152a50` | -/-/- | - | 미탐색 |
| 12 | 6... Bg7 | `1. e4 a6 2. d4 b5 3. Nf3 Bb7 4. Bd3 d6 5. O-O g6 6. c3 Bg7` | `rn1qk1nr/1bp1ppbp/p2p2p1/1p6/3PP3/2PB1N2/PP3PPP/RNBQ1RK1 w kq -` | `a31e51ec4d52e1fa` | -/-/- | - | 미탐색 |
| 2 | 1... g6 | `1. e4 g6` | `rnbqkbnr/pppppp1p/6p1/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -` | `6b88c80b869ed3dd` | -/-/- | - | 미탐색 |
| 3 | 2. d4 | `1. e4 g6 2. d4` | `rnbqkbnr/pppppp1p/6p1/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3` | `aebde7a19757fe9f` | -/-/- | - | 미탐색 |
| 4 | 2... Nh6 | `1. e4 g6 2. d4 Nh6` | `rnbqkb1r/pppppp1p/6pn/8/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -` | `2f3178452dd593e6` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. e4 g6 2. d4 Nh6 3. Nc3` | `rnbqkb1r/pppppp1p/6pn/8/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -` | `d4a660e7ef37113f` | -/-/- | - | 미탐색 |
| 6 | 3... f5 | `1. e4 g6 2. d4 Nh6 3. Nc3 f5` | `rnbqkb1r/ppppp2p/6pn/5p2/3PP3/2N5/PPP2PPP/R1BQKBNR w KQkq f6` | `40c9067e51bf3ce1` | -/-/- | - | 미탐색 |
| 7 | 4. Bxh6 | `1. e4 g6 2. d4 Nh6 3. Nc3 f5 4. Bxh6` | `rnbqkb1r/ppppp2p/6pB/5p2/3PP3/2N5/PPP2PPP/R2QKBNR b KQkq -` | `976a861d6635666d` | -/-/- | - | 미탐색 |
| 8 | 4... Bxh6 | `1. e4 g6 2. d4 Nh6 3. Nc3 f5 4. Bxh6 Bxh6` | `rnbqk2r/ppppp2p/6pb/5p2/3PP3/2N5/PPP2PPP/R2QKBNR w KQkq -` | `40bd4c1c714af22d` | -/-/- | - | 미탐색 |
| 9 | 5. exf5 | `1. e4 g6 2. d4 Nh6 3. Nc3 f5 4. Bxh6 Bxh6 5. exf5` | `rnbqk2r/ppppp2p/6pb/5P2/3P4/2N5/PPP2PPP/R2QKBNR b KQkq -` | `ac71785333cddbea` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. e4 g6 2. d4 Nh6 3. Nc3 f5 4. Bxh6 Bxh6 5. exf5 O-O` | `rnbq1rk1/ppppp2p/6pb/5P2/3P4/2N5/PPP2PPP/R2QKBNR w KQ -` | `a6d995e4e6943201` | -/-/- | - | 미탐색 |
| 2 | 1... d5 | `1. e4 d5` | `rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6` | `0756b94461c50fb0` | -/-/- | - | 미탐색 |
| 3 | 2. exd5 | `1. e4 d5 2. exd5` | `rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq -` | `2089b309bbaa4db6` | -/-/- | - | 미탐색 |
| 4 | 2... Nf6 | `1. e4 d5 2. exd5 Nf6` | `rnbqkb1r/ppp1pppp/5n2/3P4/8/8/PPPP1PPP/RNBQKBNR w KQkq -` | `7b6787fc16500c20` | -/-/- | - | 미탐색 |
| 5 | 3. d4 | `1. e4 d5 2. exd5 Nf6 3. d4` | `rnbqkb1r/ppp1pppp/5n2/3P4/3P4/8/PPP2PPP/RNBQKBNR b KQkq d3` | `be52a85607992162` | -/-/- | - | 미탐색 |
| 6 | 3... Bg4 | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4` | `rn1qkb1r/ppp1pppp/5n2/3P4/3P2b1/8/PPP2PPP/RNBQKBNR w KQkq -` | `bc816264401c2f88` | -/-/- | - | 미탐색 |
| 7 | 4. f3 | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3` | `rn1qkb1r/ppp1pppp/5n2/3P4/3P2b1/5P2/PPP3PP/RNBQKBNR b KQkq -` | `d2308455e0d6c0f9` | -/-/- | - | 미탐색 |
| 8 | 4... Bf5 | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3 Bf5` | `rn1qkb1r/ppp1pppp/5n2/3P1b2/3P4/5P2/PPP3PP/RNBQKBNR w KQkq -` | `ab2c0143bf914297` | -/-/- | - | 미탐색 |
| 9 | 5. Bb5+ | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3 Bf5 5. Bb5+` | `rn1qkb1r/ppp1pppp/5n2/1B1P1b2/3P4/5P2/PPP3PP/RNBQK1NR b KQkq -` | `98f2d0ecda05d114` | -/-/- | - | 미탐색 |
| 10 | 5... Nbd7 | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3 Bf5 5. Bb5+ Nbd7` | `r2qkb1r/pppnpppp/5n2/1B1P1b2/3P4/5P2/PPP3PP/RNBQK1NR w KQkq -` | `ab11abb13aad3cd8` | -/-/- | - | 미탐색 |
| 11 | 6. c4 | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. f3 Bf5 5. Bb5+ Nbd7 6. c4` | `r2qkb1r/pppnpppp/5n2/1B1P1b2/2PP4/5P2/PP4PP/RNBQK1NR b KQkq c3` | `2732349579a297df` | -/-/- | - | 미탐색 |
| 7 | 4. Bb5+ | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. Bb5+` | `rn1qkb1r/ppp1pppp/5n2/1B1P4/3P2b1/8/PPP2PPP/RNBQK1NR b KQkq -` | `8f5fb3cb2588bc0b` | -/-/- | - | 미탐색 |
| 8 | 4... Nbd7 | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. Bb5+ Nbd7` | `r2qkb1r/pppnpppp/5n2/1B1P4/3P2b1/8/PPP2PPP/RNBQK1NR w KQkq -` | `bcbcc896c52051c7` | -/-/- | - | 미탐색 |
| 9 | 5. Be2 | `1. e4 d5 2. exd5 Nf6 3. d4 Bg4 4. Bb5+ Nbd7 5. Be2` | `r2qkb1r/pppnpppp/5n2/3P4/3P2b1/8/PPP1BPPP/RNBQK1NR b KQkq -` | `0434bc6a0eb60dee` | -/-/- | - | 미탐색 |
| 2 | 1... b6 | `1. e4 b6` | `rnbqkbnr/p1pppppp/1p6/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -` | `e955d2400392f60d` | -/-/- | - | 미탐색 |
| 3 | 2. d4 | `1. e4 b6 2. d4` | `rnbqkbnr/p1pppppp/1p6/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3` | `2c60fdea125bdb4f` | -/-/- | - | 미탐색 |
| 4 | 2... Bb7 | `1. e4 b6 2. d4 Bb7` | `rn1qkbnr/pbpppppp/1p6/8/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -` | `9cf0b56e600974d4` | -/-/- | - | 미탐색 |
| 5 | 3. Bd3 | `1. e4 b6 2. d4 Bb7 3. Bd3` | `rn1qkbnr/pbpppppp/1p6/8/3PP3/3B4/PPP2PPP/RNBQK1NR b KQkq -` | `c9fd14cc5989b6a7` | -/-/- | - | 미탐색 |
| 6 | 3... f5 | `1. e4 b6 2. d4 Bb7 3. Bd3 f5` | `rn1qkbnr/pbppp1pp/1p6/5p2/3PP3/3B4/PPP2PPP/RNBQK1NR w KQkq f6` | `5d927255e7019b79` | -/-/- | - | 미탐색 |
| 7 | 4. exf5 | `1. e4 b6 2. d4 Bb7 3. Bd3 f5 4. exf5` | `rn1qkbnr/pbppp1pp/1p6/5P2/3P4/3B4/PPP2PPP/RNBQK1NR b KQkq -` | `b15e461aa586b2be` | -/-/- | - | 미탐색 |
| 8 | 4... Bxg2 | `1. e4 b6 2. d4 Bb7 3. Bd3 f5 4. exf5 Bxg2` | `rn1qkbnr/p1ppp1pp/1p6/5P2/3P4/3B4/PPP2PbP/RNBQK1NR w KQkq -` | `6ad5c58f515a39f9` | -/-/- | - | 미탐색 |
| 9 | 5. Qh5+ | `1. e4 b6 2. d4 Bb7 3. Bd3 f5 4. exf5 Bxg2 5. Qh5+` | `rn1qkbnr/p1ppp1pp/1p6/5P1Q/3P4/3B4/PPP2PbP/RNB1K1NR b KQkq -` | `cad826a97d371f65` | -/-/- | - | 미탐색 |
| 10 | 5... g6 | `1. e4 b6 2. d4 Bb7 3. Bd3 f5 4. exf5 Bxg2 5. Qh5+ g6` | `rn1qkbnr/p1ppp2p/1p4p1/5P1Q/3P4/3B4/PPP2PbP/RNB1K1NR w KQkq -` | `236c75f206b88d2e` | -/-/- | - | 미탐색 |
| 2 | 1... f6 | `1. e4 f6` | `rnbqkbnr/ppppp1pp/5p2/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -` | `4e699d19c7fa56e9` | -/-/- | - | 미탐색 |
| 2 | 1... g5 | `1. e4 g5` | `rnbqkbnr/pppppp1p/8/6p1/4P3/8/PPPP1PPP/RNBQKBNR w KQkq g6` | `027f6b8d69a5be1c` | -/-/- | - | 미탐색 |
