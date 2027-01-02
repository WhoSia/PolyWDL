# ECO D

출처: `fixtures/openings_sample.tsv` (ECO D, 7줄) · 평가: `laptop_deep40_master.jsonl` (깊이 최대 블록). 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. d4</b><br/>PGN 1. d4<br/>FEN rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3<br/>Polyglot 830eb9b20758d1de<br/>W/D/L 4/95/1% · d14"]
  n2["<b>1... d5</b><br/>PGN 1. d4 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w KQkq d6<br/>Polyglot 06649ba69b8c9ff8<br/>W/D/L 5/94/1% · d14"]
  n3["<b>2. c4</b><br/>PGN 1. d4 d5 2. c4<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3<br/>Polyglot 8a470482d88334ff<br/>W/D/L 5/94/1% · d14"]
  n4["<b>2... c6</b><br/>PGN 1. d4 d5 2. c4 c6<br/>FEN rnbqkbnr/pp2pppp/2p5/3p4/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -<br/>Polyglot 183de96daf43e744<br/>W/D/L 6/93/1% · d14"]
  n5["<b>3. Nf3</b><br/>PGN 1. d4 d5 2. c4 c6 3. Nf3<br/>FEN rnbqkbnr/pp2pppp/2p5/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R b KQkq -<br/>Polyglot c359059bc7a58679<br/>W/D/L 5/94/1% · d14"]
  n6["<b>3... Nf6</b><br/>PGN 1. d4 d5 2. c4 c6 3. Nf3 Nf6<br/>FEN rnbqkb1r/pp2pppp/2p2n2/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R w KQkq -<br/>Polyglot 98b7316e6a5fc7ef<br/>W/D/L 5/94/1% · d14"]
  n7["<b>4. g3</b><br/>PGN 1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3<br/>FEN rnbqkb1r/pp2pppp/2p2n2/3p4/2PP4/5NP1/PP2PP1P/RNBQKB1R b KQkq -<br/>Polyglot b4518a2f8a881fd7<br/>미탐색 (unexplored)"]
  n8["<b>4... Bg4</b><br/>PGN 1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3 Bg4<br/>FEN rn1qkb1r/pp2pppp/2p2n2/3p4/2PP2b1/5NP1/PP2PP1P/RNBQKB1R w KQkq -<br/>Polyglot b682401dcd0d113d<br/>미탐색 (unexplored)"]
  n9["<b>5. Bg2</b><br/>PGN 1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3 Bg4 5. Bg2<br/>FEN rn1qkb1r/pp2pppp/2p2n2/3p4/2PP2b1/5NP1/PP2PPBP/RNBQK2R b KQkq -<br/>Polyglot 0372636080e0c944<br/>미탐색 (unexplored)"]
  n10["<b>5... e6</b><br/>PGN 1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3 Bg4 5. Bg2 e6<br/>FEN rn1qkb1r/pp3ppp/2p1pn2/3p4/2PP2b1/5NP1/PP2PPBP/RNBQK2R w KQkq -<br/>Polyglot 7505915198c25916<br/>미탐색 (unexplored)"]
  n11["<b>6. O-O</b><br/>PGN 1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3 Bg4 5. Bg2 e6 6. O-O<br/>FEN rn1qkb1r/pp3ppp/2p1pn2/3p4/2PP2b1/5NP1/PP2PPBP/RNBQ1RK1 b kq -<br/>Polyglot 0b70ea65e4318206<br/>미탐색 (unexplored)"]
  n12["<b>2. Nf3</b><br/>PGN 1. d4 d5 2. Nf3<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/3P4/5N2/PPP1PPPP/RNBQKB1R b KQkq -<br/>Polyglot dd007750f36afec5<br/>W/D/L 4/95/1% · d14"]
  n13["<b>2... Nf6</b><br/>PGN 1. d4 d5 2. Nf3 Nf6<br/>FEN rnbqkb1r/ppp1pppp/5n2/3p4/3P4/5N2/PPP1PPPP/RNBQKB1R w KQkq -<br/>Polyglot 86ee43a55e90bf53<br/>미탐색 (unexplored)"]
  n14["<b>3. g3</b><br/>PGN 1. d4 d5 2. Nf3 Nf6 3. g3<br/>FEN rnbqkb1r/ppp1pppp/5n2/3p4/3P4/5NP1/PPP1PP1P/RNBQKB1R b KQkq -<br/>Polyglot aa08f8e4be47676b<br/>미탐색 (unexplored)"]
  n15["<b>3... c6</b><br/>PGN 1. d4 d5 2. Nf3 Nf6 3. g3 c6<br/>FEN rnbqkb1r/pp2pppp/2p2n2/3p4/3P4/5NP1/PPP1PP1P/RNBQKB1R w KQkq -<br/>Polyglot 3872150bc987b4d0<br/>미탐색 (unexplored)"]
  n16["<b>4. Bg2</b><br/>PGN 1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2<br/>FEN rnbqkb1r/pp2pppp/2p2n2/3p4/3P4/5NP1/PPP1PPBP/RNBQK2R b KQkq -<br/>Polyglot 8d823676846a6ca9<br/>미탐색 (unexplored)"]
  n17["<b>4... Bg4</b><br/>PGN 1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2 Bg4<br/>FEN rn1qkb1r/pp2pppp/2p2n2/3p4/3P2b1/5NP1/PPP1PPBP/RNBQK2R w KQkq -<br/>Polyglot 8f51fc44c3ef6243<br/>미탐색 (unexplored)"]
  n18["<b>5. O-O</b><br/>PGN 1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2 Bg4 5. O-O<br/>FEN rn1qkb1r/pp2pppp/2p2n2/3p4/3P2b1/5NP1/PPP1PPBP/RNBQ1RK1 b kq -<br/>Polyglot f1248770bf1cb953<br/>미탐색 (unexplored)"]
  n19["<b>5... Nbd7</b><br/>PGN 1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2 Bg4 5. O-O Nbd7<br/>FEN r2qkb1r/pp1npppp/2p2n2/3p4/3P2b1/5NP1/PPP1PPBP/RNBQ1RK1 w kq -<br/>Polyglot c2c7fc2d5fb4549f<br/>미탐색 (unexplored)"]
  n20["<b>6. c4</b><br/>PGN 1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2 Bg4 5. O-O Nbd7 6. c4<br/>FEN r2qkb1r/pp1npppp/2p2n2/3p4/2PP2b1/5NP1/PP2PPBP/RNBQ1RK1 b kq c3<br/>Polyglot 4ee463091cbbff98<br/>미탐색 (unexplored)"]
  n21["<b>2. e4</b><br/>PGN 1. d4 d5 2. e4<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/3PP3/8/PPP2PPP/RNBQKBNR b KQkq e3<br/>Polyglot c26396ee700c22f2<br/>미탐색 (unexplored)"]
  n22["<b>2... dxe4</b><br/>PGN 1. d4 d5 2. e4 dxe4<br/>FEN rnbqkbnr/ppp1pppp/8/8/3Pp3/8/PPP2PPP/RNBQKBNR w KQkq -<br/>Polyglot 0ae909e7b9f592a2<br/>미탐색 (unexplored)"]
  n23["<b>3. Nc3</b><br/>PGN 1. d4 d5 2. e4 dxe4 3. Nc3<br/>FEN rnbqkbnr/ppp1pppp/8/8/3Pp3/2N5/PPP2PPP/R1BQKBNR b KQkq -<br/>Polyglot f17e11457b17107b<br/>미탐색 (unexplored)"]
  n24["<b>3... Nf6</b><br/>PGN 1. d4 d5 2. e4 dxe4 3. Nc3 Nf6<br/>FEN rnbqkb1r/ppp1pppp/5n2/8/3Pp3/2N5/PPP2PPP/R1BQKBNR w KQkq -<br/>Polyglot aa9025b0d6ed51ed<br/>미탐색 (unexplored)"]
  n25["<b>4. f3</b><br/>PGN 1. d4 d5 2. e4 dxe4 3. Nc3 Nf6 4. f3<br/>FEN rnbqkb1r/ppp1pppp/5n2/8/3Pp3/2N2P2/PPP3PP/R1BQKBNR b KQkq -<br/>Polyglot c421c3817627be9c<br/>미탐색 (unexplored)"]
  n26["<b>4... exf3</b><br/>PGN 1. d4 d5 2. e4 dxe4 3. Nc3 Nf6 4. f3 exf3<br/>FEN rnbqkb1r/ppp1pppp/5n2/8/3P4/2N2p2/PPP3PP/R1BQKBNR w KQkq -<br/>Polyglot e1f8f657b48533e7<br/>미탐색 (unexplored)"]
  n27["<b>5. Nxf3</b><br/>PGN 1. d4 d5 2. e4 dxe4 3. Nc3 Nf6 4. f3 exf3 5. Nxf3<br/>FEN rnbqkb1r/ppp1pppp/5n2/8/3P4/2N2N2/PPP3PP/R1BQKB1R b KQkq -<br/>Polyglot c9bd95bd49732ab6<br/>미탐색 (unexplored)"]
  n28["<b>5... Nbd7</b><br/>PGN 1. d4 d5 2. e4 dxe4 3. Nc3 Nf6 4. f3 exf3 5. Nxf3 Nbd7<br/>FEN r1bqkb1r/pppnpppp/5n2/8/3P4/2N2N2/PPP3PP/R1BQKB1R w KQkq -<br/>Polyglot fa5eeee0a9dbc77a<br/>미탐색 (unexplored)"]
  n29["<b>3... e5</b><br/>PGN 1. d4 d5 2. e4 dxe4 3. Nc3 e5<br/>FEN rnbqkbnr/ppp2ppp/8/4p3/3Pp3/2N5/PPP2PPP/R1BQKBNR w KQkq e6<br/>Polyglot 7b06190fe8f2e84d<br/>미탐색 (unexplored)"]
  n30["<b>4. Nge2</b><br/>PGN 1. d4 d5 2. e4 dxe4 3. Nc3 e5 4. Nge2<br/>FEN rnbqkbnr/ppp2ppp/8/4p3/3Pp3/2N5/PPP1NPPP/R1BQKB1R b KQkq -<br/>Polyglot 6fa2f2c0c0d9e5b3<br/>미탐색 (unexplored)"]
  n31["<b>2. Qd3</b><br/>PGN 1. d4 d5 2. Qd3<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/3P4/3Q4/PPP1PPPP/RNB1KBNR b KQkq -<br/>Polyglot a603376a34ce0e8f<br/>미탐색 (unexplored)"]
  n32["<b>1... g6</b><br/>PGN 1. d4 g6<br/>FEN rnbqkbnr/pppppp1p/6p1/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -<br/>Polyglot 6abaeae97cd74395<br/>미탐색 (unexplored)"]
  n33["<b>2. Nf3</b><br/>PGN 1. d4 g6 2. Nf3<br/>FEN rnbqkbnr/pppppp1p/6p1/8/3P4/5N2/PPP1PPPP/RNBQKB1R b KQkq -<br/>Polyglot b1de061f143122a8<br/>미탐색 (unexplored)"]
  n34["<b>2... Bg7</b><br/>PGN 1. d4 g6 2. Nf3 Bg7<br/>FEN rnbqk1nr/ppppppbp/6p1/8/3P4/5N2/PPP1PPPP/RNBQKB1R w KQkq -<br/>Polyglot 01623ba9ef76e902<br/>미탐색 (unexplored)"]
  n35["<b>3. Bf4</b><br/>PGN 1. d4 g6 2. Nf3 Bg7 3. Bf4<br/>FEN rnbqk1nr/ppppppbp/6p1/8/3P1B2/5N2/PPP1PPPP/RN1QKB1R b KQkq -<br/>Polyglot da36dd2876160361<br/>미탐색 (unexplored)"]
  n36["<b>3... c5</b><br/>PGN 1. d4 g6 2. Nf3 Bg7 3. Bf4 c5<br/>FEN rnbqk1nr/pp1pppbp/6p1/2p5/3P1B2/5N2/PPP1PPPP/RN1QKB1R w KQkq c6<br/>Polyglot 3c470c868951081c<br/>미탐색 (unexplored)"]
  n37["<b>4. c3</b><br/>PGN 1. d4 g6 2. Nf3 Bg7 3. Bf4 c5 4. c3<br/>FEN rnbqk1nr/pp1pppbp/6p1/2p5/3P1B2/2P2N2/PP2PPPP/RN1QKB1R b KQkq -<br/>Polyglot 4a9df41e5921079a<br/>미탐색 (unexplored)"]
  n38["<b>4... cxd4</b><br/>PGN 1. d4 g6 2. Nf3 Bg7 3. Bf4 c5 4. c3 cxd4<br/>FEN rnbqk1nr/pp1pppbp/6p1/8/3p1B2/2P2N2/PP2PPPP/RN1QKB1R w KQkq -<br/>Polyglot 15834e2b24d56e5c<br/>미탐색 (unexplored)"]
  n39["<b>5. cxd4</b><br/>PGN 1. d4 g6 2. Nf3 Bg7 3. Bf4 c5 4. c3 cxd4 5. cxd4<br/>FEN rnbqk1nr/pp1pppbp/6p1/8/3P1B2/5N2/PP2PPPP/RN1QKB1R b KQkq -<br/>Polyglot b9359b67407d627a<br/>미탐색 (unexplored)"]
  n40["<b>5... Qa5+</b><br/>PGN 1. d4 g6 2. Nf3 Bg7 3. Bf4 c5 4. c3 cxd4 5. cxd4 Qa5+<br/>FEN rnb1k1nr/pp1pppbp/6p1/q7/3P1B2/5N2/PP2PPPP/RN1QKB1R w KQkq -<br/>Polyglot 60460e3ce90f43f5<br/>미탐색 (unexplored)"]
  n0 -->|d4| n1
  n1 -->|d5| n2
  n1 -.->|g6| n32
  n2 -->|c4| n3
  n2 -->|Nf3| n12
  n2 -.->|e4| n21
  n2 -.->|Qd3| n31
  n3 -->|c6| n4
  n4 -->|Nf3| n5
  n5 -->|Nf6| n6
  n6 -.->|g3| n7
  n7 -.->|Bg4| n8
  n8 -.->|Bg2| n9
  n9 -.->|e6| n10
  n10 -.->|O-O| n11
  n12 -.->|Nf6| n13
  n13 -.->|g3| n14
  n14 -.->|c6| n15
  n15 -.->|Bg2| n16
  n16 -.->|Bg4| n17
  n17 -.->|O-O| n18
  n18 -.->|Nbd7| n19
  n19 -.->|c4| n20
  n21 -.->|dxe4| n22
  n22 -.->|Nc3| n23
  n23 -.->|Nf6| n24
  n23 -.->|e5| n29
  n24 -.->|f3| n25
  n25 -.->|exf3| n26
  n26 -.->|Nxf3| n27
  n27 -.->|Nbd7| n28
  n29 -.->|Nge2| n30
  n32 -.->|Nf3| n33
  n33 -.->|Bg7| n34
  n34 -.->|Bf4| n35
  n35 -.->|c5| n36
  n36 -.->|c3| n37
  n37 -.->|cxd4| n38
  n38 -.->|cxd4| n39
  n39 -.->|Qa5+| n40
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. d4 | `1. d4` | `rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3` | `830eb9b20758d1de` | 4/95/1 | 14 | 탐색됨 |
| 2 | 1... d5 | `1. d4 d5` | `rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w KQkq d6` | `06649ba69b8c9ff8` | 5/94/1 | 14 | 탐색됨 |
| 3 | 2. c4 | `1. d4 d5 2. c4` | `rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3` | `8a470482d88334ff` | 5/94/1 | 14 | 탐색됨 |
| 4 | 2... c6 | `1. d4 d5 2. c4 c6` | `rnbqkbnr/pp2pppp/2p5/3p4/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -` | `183de96daf43e744` | 6/93/1 | 14 | 탐색됨 |
| 5 | 3. Nf3 | `1. d4 d5 2. c4 c6 3. Nf3` | `rnbqkbnr/pp2pppp/2p5/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R b KQkq -` | `c359059bc7a58679` | 5/94/1 | 14 | 탐색됨 |
| 6 | 3... Nf6 | `1. d4 d5 2. c4 c6 3. Nf3 Nf6` | `rnbqkb1r/pp2pppp/2p2n2/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R w KQkq -` | `98b7316e6a5fc7ef` | 5/94/1 | 14 | 탐색됨 |
| 7 | 4. g3 | `1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3` | `rnbqkb1r/pp2pppp/2p2n2/3p4/2PP4/5NP1/PP2PP1P/RNBQKB1R b KQkq -` | `b4518a2f8a881fd7` | -/-/- | - | 미탐색 |
| 8 | 4... Bg4 | `1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3 Bg4` | `rn1qkb1r/pp2pppp/2p2n2/3p4/2PP2b1/5NP1/PP2PP1P/RNBQKB1R w KQkq -` | `b682401dcd0d113d` | -/-/- | - | 미탐색 |
| 9 | 5. Bg2 | `1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3 Bg4 5. Bg2` | `rn1qkb1r/pp2pppp/2p2n2/3p4/2PP2b1/5NP1/PP2PPBP/RNBQK2R b KQkq -` | `0372636080e0c944` | -/-/- | - | 미탐색 |
| 10 | 5... e6 | `1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3 Bg4 5. Bg2 e6` | `rn1qkb1r/pp3ppp/2p1pn2/3p4/2PP2b1/5NP1/PP2PPBP/RNBQK2R w KQkq -` | `7505915198c25916` | -/-/- | - | 미탐색 |
| 11 | 6. O-O | `1. d4 d5 2. c4 c6 3. Nf3 Nf6 4. g3 Bg4 5. Bg2 e6 6. O-O` | `rn1qkb1r/pp3ppp/2p1pn2/3p4/2PP2b1/5NP1/PP2PPBP/RNBQ1RK1 b kq -` | `0b70ea65e4318206` | -/-/- | - | 미탐색 |
| 3 | 2. Nf3 | `1. d4 d5 2. Nf3` | `rnbqkbnr/ppp1pppp/8/3p4/3P4/5N2/PPP1PPPP/RNBQKB1R b KQkq -` | `dd007750f36afec5` | 4/95/1 | 14 | 탐색됨 |
| 4 | 2... Nf6 | `1. d4 d5 2. Nf3 Nf6` | `rnbqkb1r/ppp1pppp/5n2/3p4/3P4/5N2/PPP1PPPP/RNBQKB1R w KQkq -` | `86ee43a55e90bf53` | -/-/- | - | 미탐색 |
| 5 | 3. g3 | `1. d4 d5 2. Nf3 Nf6 3. g3` | `rnbqkb1r/ppp1pppp/5n2/3p4/3P4/5NP1/PPP1PP1P/RNBQKB1R b KQkq -` | `aa08f8e4be47676b` | -/-/- | - | 미탐색 |
| 6 | 3... c6 | `1. d4 d5 2. Nf3 Nf6 3. g3 c6` | `rnbqkb1r/pp2pppp/2p2n2/3p4/3P4/5NP1/PPP1PP1P/RNBQKB1R w KQkq -` | `3872150bc987b4d0` | -/-/- | - | 미탐색 |
| 7 | 4. Bg2 | `1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2` | `rnbqkb1r/pp2pppp/2p2n2/3p4/3P4/5NP1/PPP1PPBP/RNBQK2R b KQkq -` | `8d823676846a6ca9` | -/-/- | - | 미탐색 |
| 8 | 4... Bg4 | `1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2 Bg4` | `rn1qkb1r/pp2pppp/2p2n2/3p4/3P2b1/5NP1/PPP1PPBP/RNBQK2R w KQkq -` | `8f51fc44c3ef6243` | -/-/- | - | 미탐색 |
| 9 | 5. O-O | `1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2 Bg4 5. O-O` | `rn1qkb1r/pp2pppp/2p2n2/3p4/3P2b1/5NP1/PPP1PPBP/RNBQ1RK1 b kq -` | `f1248770bf1cb953` | -/-/- | - | 미탐색 |
| 10 | 5... Nbd7 | `1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2 Bg4 5. O-O Nbd7` | `r2qkb1r/pp1npppp/2p2n2/3p4/3P2b1/5NP1/PPP1PPBP/RNBQ1RK1 w kq -` | `c2c7fc2d5fb4549f` | -/-/- | - | 미탐색 |
| 11 | 6. c4 | `1. d4 d5 2. Nf3 Nf6 3. g3 c6 4. Bg2 Bg4 5. O-O Nbd7 6. c4` | `r2qkb1r/pp1npppp/2p2n2/3p4/2PP2b1/5NP1/PP2PPBP/RNBQ1RK1 b kq c3` | `4ee463091cbbff98` | -/-/- | - | 미탐색 |
| 3 | 2. e4 | `1. d4 d5 2. e4` | `rnbqkbnr/ppp1pppp/8/3p4/3PP3/8/PPP2PPP/RNBQKBNR b KQkq e3` | `c26396ee700c22f2` | -/-/- | - | 미탐색 |
| 4 | 2... dxe4 | `1. d4 d5 2. e4 dxe4` | `rnbqkbnr/ppp1pppp/8/8/3Pp3/8/PPP2PPP/RNBQKBNR w KQkq -` | `0ae909e7b9f592a2` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. d4 d5 2. e4 dxe4 3. Nc3` | `rnbqkbnr/ppp1pppp/8/8/3Pp3/2N5/PPP2PPP/R1BQKBNR b KQkq -` | `f17e11457b17107b` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. d4 d5 2. e4 dxe4 3. Nc3 Nf6` | `rnbqkb1r/ppp1pppp/5n2/8/3Pp3/2N5/PPP2PPP/R1BQKBNR w KQkq -` | `aa9025b0d6ed51ed` | -/-/- | - | 미탐색 |
| 7 | 4. f3 | `1. d4 d5 2. e4 dxe4 3. Nc3 Nf6 4. f3` | `rnbqkb1r/ppp1pppp/5n2/8/3Pp3/2N2P2/PPP3PP/R1BQKBNR b KQkq -` | `c421c3817627be9c` | -/-/- | - | 미탐색 |
| 8 | 4... exf3 | `1. d4 d5 2. e4 dxe4 3. Nc3 Nf6 4. f3 exf3` | `rnbqkb1r/ppp1pppp/5n2/8/3P4/2N2p2/PPP3PP/R1BQKBNR w KQkq -` | `e1f8f657b48533e7` | -/-/- | - | 미탐색 |
| 9 | 5. Nxf3 | `1. d4 d5 2. e4 dxe4 3. Nc3 Nf6 4. f3 exf3 5. Nxf3` | `rnbqkb1r/ppp1pppp/5n2/8/3P4/2N2N2/PPP3PP/R1BQKB1R b KQkq -` | `c9bd95bd49732ab6` | -/-/- | - | 미탐색 |
| 10 | 5... Nbd7 | `1. d4 d5 2. e4 dxe4 3. Nc3 Nf6 4. f3 exf3 5. Nxf3 Nbd7` | `r1bqkb1r/pppnpppp/5n2/8/3P4/2N2N2/PPP3PP/R1BQKB1R w KQkq -` | `fa5eeee0a9dbc77a` | -/-/- | - | 미탐색 |
| 6 | 3... e5 | `1. d4 d5 2. e4 dxe4 3. Nc3 e5` | `rnbqkbnr/ppp2ppp/8/4p3/3Pp3/2N5/PPP2PPP/R1BQKBNR w KQkq e6` | `7b06190fe8f2e84d` | -/-/- | - | 미탐색 |
| 7 | 4. Nge2 | `1. d4 d5 2. e4 dxe4 3. Nc3 e5 4. Nge2` | `rnbqkbnr/ppp2ppp/8/4p3/3Pp3/2N5/PPP1NPPP/R1BQKB1R b KQkq -` | `6fa2f2c0c0d9e5b3` | -/-/- | - | 미탐색 |
| 3 | 2. Qd3 | `1. d4 d5 2. Qd3` | `rnbqkbnr/ppp1pppp/8/3p4/3P4/3Q4/PPP1PPPP/RNB1KBNR b KQkq -` | `a603376a34ce0e8f` | -/-/- | - | 미탐색 |
| 2 | 1... g6 | `1. d4 g6` | `rnbqkbnr/pppppp1p/6p1/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -` | `6abaeae97cd74395` | -/-/- | - | 미탐색 |
| 3 | 2. Nf3 | `1. d4 g6 2. Nf3` | `rnbqkbnr/pppppp1p/6p1/8/3P4/5N2/PPP1PPPP/RNBQKB1R b KQkq -` | `b1de061f143122a8` | -/-/- | - | 미탐색 |
| 4 | 2... Bg7 | `1. d4 g6 2. Nf3 Bg7` | `rnbqk1nr/ppppppbp/6p1/8/3P4/5N2/PPP1PPPP/RNBQKB1R w KQkq -` | `01623ba9ef76e902` | -/-/- | - | 미탐색 |
| 5 | 3. Bf4 | `1. d4 g6 2. Nf3 Bg7 3. Bf4` | `rnbqk1nr/ppppppbp/6p1/8/3P1B2/5N2/PPP1PPPP/RN1QKB1R b KQkq -` | `da36dd2876160361` | -/-/- | - | 미탐색 |
| 6 | 3... c5 | `1. d4 g6 2. Nf3 Bg7 3. Bf4 c5` | `rnbqk1nr/pp1pppbp/6p1/2p5/3P1B2/5N2/PPP1PPPP/RN1QKB1R w KQkq c6` | `3c470c868951081c` | -/-/- | - | 미탐색 |
| 7 | 4. c3 | `1. d4 g6 2. Nf3 Bg7 3. Bf4 c5 4. c3` | `rnbqk1nr/pp1pppbp/6p1/2p5/3P1B2/2P2N2/PP2PPPP/RN1QKB1R b KQkq -` | `4a9df41e5921079a` | -/-/- | - | 미탐색 |
| 8 | 4... cxd4 | `1. d4 g6 2. Nf3 Bg7 3. Bf4 c5 4. c3 cxd4` | `rnbqk1nr/pp1pppbp/6p1/8/3p1B2/2P2N2/PP2PPPP/RN1QKB1R w KQkq -` | `15834e2b24d56e5c` | -/-/- | - | 미탐색 |
| 9 | 5. cxd4 | `1. d4 g6 2. Nf3 Bg7 3. Bf4 c5 4. c3 cxd4 5. cxd4` | `rnbqk1nr/pp1pppbp/6p1/8/3P1B2/5N2/PP2PPPP/RN1QKB1R b KQkq -` | `b9359b67407d627a` | -/-/- | - | 미탐색 |
| 10 | 5... Qa5+ | `1. d4 g6 2. Nf3 Bg7 3. Bf4 c5 4. c3 cxd4 5. cxd4 Qa5+` | `rnb1k1nr/pp1pppbp/6p1/q7/3P1B2/5N2/PP2PPPP/RN1QKB1R w KQkq -` | `60460e3ce90f43f5` | -/-/- | - | 미탐색 |
