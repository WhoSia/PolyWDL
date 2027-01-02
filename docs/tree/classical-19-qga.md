# QGA

출처: `fixtures/classical_lines.tsv` (QGA) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. d4</b><br/>PGN 1. d4<br/>FEN rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3<br/>Polyglot 830eb9b20758d1de<br/>W/D/L 4/95/1% · d14"]
  n2["<b>1... d5</b><br/>PGN 1. d4 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w KQkq d6<br/>Polyglot 06649ba69b8c9ff8<br/>W/D/L 5/94/1% · d14"]
  n3["<b>2. c4</b><br/>PGN 1. d4 d5 2. c4<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3<br/>Polyglot 8a470482d88334ff<br/>W/D/L 5/94/1% · d14"]
  n4["<b>2... dxc4</b><br/>PGN 1. d4 d5 2. c4 dxc4<br/>FEN rnbqkbnr/ppp1pppp/8/8/2pP4/8/PP2PPPP/RNBQKBNR w KQkq -<br/>Polyglot 58413db08abdda1c<br/>미탐색 (unexplored)"]
  n5["<b>3. Nf3</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3<br/>FEN rnbqkbnr/ppp1pppp/8/8/2pP4/5N2/PP2PPPP/RNBQKB1R b KQkq -<br/>Polyglot 8325d146e25bbb21<br/>미탐색 (unexplored)"]
  n6["<b>3... Nf6</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3 Nf6<br/>FEN rnbqkb1r/ppp1pppp/5n2/8/2pP4/5N2/PP2PPPP/RNBQKB1R w KQkq -<br/>Polyglot d8cbe5b34fa1fab7<br/>W/D/L 5/94/1% · d14"]
  n7["<b>4. e3</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3<br/>FEN rnbqkb1r/ppp1pppp/5n2/8/2pP4/4PN2/PP3PPP/RNBQKB1R b KQkq -<br/>Polyglot 75e6a7016bfe7213<br/>W/D/L 5/94/1% · d14"]
  n8["<b>4... e6</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6<br/>FEN rnbqkb1r/ppp2ppp/4pn2/8/2pP4/4PN2/PP3PPP/RNBQKB1R w KQkq -<br/>Polyglot 0391553073dce241<br/>미탐색 (unexplored)"]
  n9["<b>5. Bxc4</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4<br/>FEN rnbqkb1r/ppp2ppp/4pn2/8/2BP4/4PN2/PP3PPP/RNBQK2R b KQkq -<br/>Polyglot e7f0e653da48a6f0<br/>미탐색 (unexplored)"]
  n10["<b>5... c5</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4 c5<br/>FEN rnbqkb1r/pp3ppp/4pn2/2p5/2BP4/4PN2/PP3PPP/RNBQK2R w KQkq c6<br/>Polyglot 018137fd250fad8d<br/>미탐색 (unexplored)"]
  n11["<b>6. O-O</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4 c5 6. O-O<br/>FEN rnbqkb1r/pp3ppp/4pn2/2p5/2BP4/4PN2/PP3PPP/RNBQ1RK1 b kq -<br/>Polyglot 7ff44cc959fc769d<br/>W/D/L 5/94/1% · d14"]
  n12["<b>6... a6</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4 c5 6. O-O a6<br/>FEN rnbqkb1r/1p3ppp/p3pn2/2p5/2BP4/4PN2/PP3PPP/RNBQ1RK1 w kq -<br/>Polyglot ad03bd3abedc8e41<br/>W/D/L 5/95/0% · d14"]
  n13["<b>7. dxc5</b><br/>PGN 1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4 c5 6. O-O a6 7. dxc5<br/>FEN rnbqkb1r/1p3ppp/p3pn2/2P5/2B5/4PN2/PP3PPP/RNBQ1RK1 b kq -<br/>Polyglot d2e09fea5dc0d92d<br/>미탐색 (unexplored)"]
  n0 -->|d4| n1
  n1 -->|d5| n2
  n2 -->|c4| n3
  n3 -.->|dxc4| n4
  n4 -.->|Nf3| n5
  n5 -->|Nf6| n6
  n6 -->|e3| n7
  n7 -.->|e6| n8
  n8 -.->|Bxc4| n9
  n9 -.->|c5| n10
  n10 -->|O-O| n11
  n11 -->|a6| n12
  n12 -.->|dxc5| n13
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. d4 | `1. d4` | `rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3` | `830eb9b20758d1de` | 4/95/1 | 14 | 탐색됨 |
| 2 | 1... d5 | `1. d4 d5` | `rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w KQkq d6` | `06649ba69b8c9ff8` | 5/94/1 | 14 | 탐색됨 |
| 3 | 2. c4 | `1. d4 d5 2. c4` | `rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR b KQkq c3` | `8a470482d88334ff` | 5/94/1 | 14 | 탐색됨 |
| 4 | 2... dxc4 | `1. d4 d5 2. c4 dxc4` | `rnbqkbnr/ppp1pppp/8/8/2pP4/8/PP2PPPP/RNBQKBNR w KQkq -` | `58413db08abdda1c` | -/-/- | - | 미탐색 |
| 5 | 3. Nf3 | `1. d4 d5 2. c4 dxc4 3. Nf3` | `rnbqkbnr/ppp1pppp/8/8/2pP4/5N2/PP2PPPP/RNBQKB1R b KQkq -` | `8325d146e25bbb21` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. d4 d5 2. c4 dxc4 3. Nf3 Nf6` | `rnbqkb1r/ppp1pppp/5n2/8/2pP4/5N2/PP2PPPP/RNBQKB1R w KQkq -` | `d8cbe5b34fa1fab7` | 5/94/1 | 14 | 탐색됨 |
| 7 | 4. e3 | `1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3` | `rnbqkb1r/ppp1pppp/5n2/8/2pP4/4PN2/PP3PPP/RNBQKB1R b KQkq -` | `75e6a7016bfe7213` | 5/94/1 | 14 | 탐색됨 |
| 8 | 4... e6 | `1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6` | `rnbqkb1r/ppp2ppp/4pn2/8/2pP4/4PN2/PP3PPP/RNBQKB1R w KQkq -` | `0391553073dce241` | -/-/- | - | 미탐색 |
| 9 | 5. Bxc4 | `1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4` | `rnbqkb1r/ppp2ppp/4pn2/8/2BP4/4PN2/PP3PPP/RNBQK2R b KQkq -` | `e7f0e653da48a6f0` | -/-/- | - | 미탐색 |
| 10 | 5... c5 | `1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4 c5` | `rnbqkb1r/pp3ppp/4pn2/2p5/2BP4/4PN2/PP3PPP/RNBQK2R w KQkq c6` | `018137fd250fad8d` | -/-/- | - | 미탐색 |
| 11 | 6. O-O | `1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4 c5 6. O-O` | `rnbqkb1r/pp3ppp/4pn2/2p5/2BP4/4PN2/PP3PPP/RNBQ1RK1 b kq -` | `7ff44cc959fc769d` | 5/94/1 | 14 | 탐색됨 |
| 12 | 6... a6 | `1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4 c5 6. O-O a6` | `rnbqkb1r/1p3ppp/p3pn2/2p5/2BP4/4PN2/PP3PPP/RNBQ1RK1 w kq -` | `ad03bd3abedc8e41` | 5/95/0 | 14 | 탐색됨 |
| 13 | 7. dxc5 | `1. d4 d5 2. c4 dxc4 3. Nf3 Nf6 4. e3 e6 5. Bxc4 c5 6. O-O a6 7. dxc5` | `rnbqkb1r/1p3ppp/p3pn2/2P5/2B5/4PN2/PP3PPP/RNBQ1RK1 b kq -` | `d2e09fea5dc0d92d` | -/-/- | - | 미탐색 |
