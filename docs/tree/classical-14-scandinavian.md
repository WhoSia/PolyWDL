# Scandinavian

출처: `fixtures/classical_lines.tsv` (Scandinavian) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... d5</b><br/>PGN 1. e4 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6<br/>Polyglot 0756b94461c50fb0<br/>미탐색 (unexplored)"]
  n3["<b>2. exd5</b><br/>PGN 1. e4 d5 2. exd5<br/>FEN rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq -<br/>Polyglot 2089b309bbaa4db6<br/>미탐색 (unexplored)"]
  n4["<b>2... Qxd5</b><br/>PGN 1. e4 d5 2. exd5 Qxd5<br/>FEN rnb1kbnr/ppp1pppp/8/3q4/8/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot a4a562236238307c<br/>미탐색 (unexplored)"]
  n5["<b>3. Nc3</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3<br/>FEN rnb1kbnr/ppp1pppp/8/3q4/8/2N5/PPPP1PPP/R1BQKBNR b KQkq -<br/>Polyglot 5f327a81a0dab2a5<br/>미탐색 (unexplored)"]
  n6["<b>3... Qa5</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5<br/>FEN rnb1kbnr/ppp1pppp/8/q7/8/2N5/PPPP1PPP/R1BQKBNR w KQkq -<br/>Polyglot a145bdee0e3a0300<br/>미탐색 (unexplored)"]
  n7["<b>4. d4</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4<br/>FEN rnb1kbnr/ppp1pppp/8/q7/3P4/2N5/PPP2PPP/R1BQKBNR b KQkq d3<br/>Polyglot 647092441ff32e42<br/>미탐색 (unexplored)"]
  n8["<b>4... Nf6</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6<br/>FEN rnb1kb1r/ppp1pppp/5n2/q7/3P4/2N5/PPP2PPP/R1BQKBNR w KQkq -<br/>Polyglot 3f9ea6b1b2096fd4<br/>미탐색 (unexplored)"]
  n9["<b>5. Nf3</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3<br/>FEN rnb1kb1r/ppp1pppp/5n2/q7/3P4/2N2N2/PPP2PPP/R1BQKB1R b KQkq -<br/>Polyglot e4fa4a47daef0ee9<br/>미탐색 (unexplored)"]
  n10["<b>5... c6</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3 c6<br/>FEN rnb1kb1r/pp2pppp/2p2n2/q7/3P4/2N2N2/PPP2PPP/R1BQKB1R w KQkq -<br/>Polyglot 7680a7a8ad2fdd52<br/>미탐색 (unexplored)"]
  n11["<b>6. Bc4</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3 c6 6. Bc4<br/>FEN rnb1kb1r/pp2pppp/2p2n2/q7/2BP4/2N2N2/PPP2PPP/R1BQK2R b KQkq -<br/>Polyglot 15331380856c0bf4<br/>미탐색 (unexplored)"]
  n12["<b>6... Bf5</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3 c6 6. Bc4 Bf5<br/>FEN rn2kb1r/pp2pppp/2p2n2/q4b2/2BP4/2N2N2/PPP2PPP/R1BQK2R w KQkq -<br/>Polyglot 962a7a0e32890279<br/>미탐색 (unexplored)"]
  n13["<b>7. Bd2</b><br/>PGN 1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3 c6 6. Bc4 Bf5 7. Bd2<br/>FEN rn2kb1r/pp2pppp/2p2n2/q4b2/2BP4/2N2N2/PPPB1PPP/R2QK2R b KQkq -<br/>Polyglot bfa720bba0e8697d<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -.->|d5| n2
  n2 -.->|exd5| n3
  n3 -.->|Qxd5| n4
  n4 -.->|Nc3| n5
  n5 -.->|Qa5| n6
  n6 -.->|d4| n7
  n7 -.->|Nf6| n8
  n8 -.->|Nf3| n9
  n9 -.->|c6| n10
  n10 -.->|Bc4| n11
  n11 -.->|Bf5| n12
  n12 -.->|Bd2| n13
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... d5 | `1. e4 d5` | `rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6` | `0756b94461c50fb0` | -/-/- | - | 미탐색 |
| 3 | 2. exd5 | `1. e4 d5 2. exd5` | `rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq -` | `2089b309bbaa4db6` | -/-/- | - | 미탐색 |
| 4 | 2... Qxd5 | `1. e4 d5 2. exd5 Qxd5` | `rnb1kbnr/ppp1pppp/8/3q4/8/8/PPPP1PPP/RNBQKBNR w KQkq -` | `a4a562236238307c` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. e4 d5 2. exd5 Qxd5 3. Nc3` | `rnb1kbnr/ppp1pppp/8/3q4/8/2N5/PPPP1PPP/R1BQKBNR b KQkq -` | `5f327a81a0dab2a5` | -/-/- | - | 미탐색 |
| 6 | 3... Qa5 | `1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5` | `rnb1kbnr/ppp1pppp/8/q7/8/2N5/PPPP1PPP/R1BQKBNR w KQkq -` | `a145bdee0e3a0300` | -/-/- | - | 미탐색 |
| 7 | 4. d4 | `1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4` | `rnb1kbnr/ppp1pppp/8/q7/3P4/2N5/PPP2PPP/R1BQKBNR b KQkq d3` | `647092441ff32e42` | -/-/- | - | 미탐색 |
| 8 | 4... Nf6 | `1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6` | `rnb1kb1r/ppp1pppp/5n2/q7/3P4/2N5/PPP2PPP/R1BQKBNR w KQkq -` | `3f9ea6b1b2096fd4` | -/-/- | - | 미탐색 |
| 9 | 5. Nf3 | `1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3` | `rnb1kb1r/ppp1pppp/5n2/q7/3P4/2N2N2/PPP2PPP/R1BQKB1R b KQkq -` | `e4fa4a47daef0ee9` | -/-/- | - | 미탐색 |
| 10 | 5... c6 | `1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3 c6` | `rnb1kb1r/pp2pppp/2p2n2/q7/3P4/2N2N2/PPP2PPP/R1BQKB1R w KQkq -` | `7680a7a8ad2fdd52` | -/-/- | - | 미탐색 |
| 11 | 6. Bc4 | `1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3 c6 6. Bc4` | `rnb1kb1r/pp2pppp/2p2n2/q7/2BP4/2N2N2/PPP2PPP/R1BQK2R b KQkq -` | `15331380856c0bf4` | -/-/- | - | 미탐색 |
| 12 | 6... Bf5 | `1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3 c6 6. Bc4 Bf5` | `rn2kb1r/pp2pppp/2p2n2/q4b2/2BP4/2N2N2/PPP2PPP/R1BQK2R w KQkq -` | `962a7a0e32890279` | -/-/- | - | 미탐색 |
| 13 | 7. Bd2 | `1. e4 d5 2. exd5 Qxd5 3. Nc3 Qa5 4. d4 Nf6 5. Nf3 c6 6. Bc4 Bf5 7. Bd2` | `rn2kb1r/pp2pppp/2p2n2/q4b2/2BP4/2N2N2/PPPB1PPP/R2QK2R b KQkq -` | `bfa720bba0e8697d` | -/-/- | - | 미탐색 |
