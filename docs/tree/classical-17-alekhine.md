# Alekhine

출처: `fixtures/classical_lines.tsv` (Alekhine) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... Nf6</b><br/>PGN 1. e4 Nf6<br/>FEN rnbqkb1r/pppppppp/5n2/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot d9d2afa550eb0000<br/>미탐색 (unexplored)"]
  n3["<b>2. e5</b><br/>PGN 1. e4 Nf6 2. e5<br/>FEN rnbqkb1r/pppppppp/5n2/4P3/8/8/PPPP1PPP/RNBQKBNR b KQkq -<br/>Polyglot b8abb95854f52664<br/>미탐색 (unexplored)"]
  n4["<b>2... Nd5</b><br/>PGN 1. e4 Nf6 2. e5 Nd5<br/>FEN rnbqkb1r/pppppppp/8/3nP3/8/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot 7cbb66a19a3753d1<br/>미탐색 (unexplored)"]
  n5["<b>3. d4</b><br/>PGN 1. e4 Nf6 2. e5 Nd5 3. d4<br/>FEN rnbqkb1r/pppppppp/8/3nP3/3P4/8/PPP2PPP/RNBQKBNR b KQkq d3<br/>Polyglot b98e490b8bfe7e93<br/>미탐색 (unexplored)"]
  n6["<b>3... d6</b><br/>PGN 1. e4 Nf6 2. e5 Nd5 3. d4 d6<br/>FEN rnbqkb1r/ppp1pppp/3p4/3nP3/3P4/8/PPP2PPP/RNBQKBNR w KQkq -<br/>Polyglot 8034df6a598637fe<br/>미탐색 (unexplored)"]
  n7["<b>4. Nf3</b><br/>PGN 1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3<br/>FEN rnbqkb1r/ppp1pppp/3p4/3nP3/3P4/5N2/PPP2PPP/RNBQKB1R b KQkq -<br/>Polyglot 5b50339c316056c3<br/>미탐색 (unexplored)"]
  n8["<b>4... dxe5</b><br/>PGN 1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3 dxe5<br/>FEN rnbqkb1r/ppp1pppp/8/3np3/3P4/5N2/PPP2PPP/RNBQKB1R w KQkq -<br/>Polyglot 61753373802e184a<br/>미탐색 (unexplored)"]
  n9["<b>5. Nxe5</b><br/>PGN 1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3 dxe5 5. Nxe5<br/>FEN rnbqkb1r/ppp1pppp/8/3nN3/3P4/8/PPP2PPP/RNBQKB1R b KQkq -<br/>Polyglot df36c7882430bd7c<br/>미탐색 (unexplored)"]
  n10["<b>5... c6</b><br/>PGN 1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3 dxe5 5. Nxe5 c6<br/>FEN rnbqkb1r/pp2pppp/2p5/3nN3/3P4/8/PPP2PPP/RNBQKB1R w KQkq -<br/>Polyglot 4d4c2a6753f06ec7<br/>미탐색 (unexplored)"]
  n11["<b>6. Be2</b><br/>PGN 1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3 dxe5 5. Nxe5 c6 6. Be2<br/>FEN rnbqkb1r/pp2pppp/2p5/3nN3/3P4/8/PPP1BPPP/RNBQK2R b KQkq -<br/>Polyglot 3ecca99e52d52464<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -.->|Nf6| n2
  n2 -.->|e5| n3
  n3 -.->|Nd5| n4
  n4 -.->|d4| n5
  n5 -.->|d6| n6
  n6 -.->|Nf3| n7
  n7 -.->|dxe5| n8
  n8 -.->|Nxe5| n9
  n9 -.->|c6| n10
  n10 -.->|Be2| n11
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... Nf6 | `1. e4 Nf6` | `rnbqkb1r/pppppppp/5n2/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -` | `d9d2afa550eb0000` | -/-/- | - | 미탐색 |
| 3 | 2. e5 | `1. e4 Nf6 2. e5` | `rnbqkb1r/pppppppp/5n2/4P3/8/8/PPPP1PPP/RNBQKBNR b KQkq -` | `b8abb95854f52664` | -/-/- | - | 미탐색 |
| 4 | 2... Nd5 | `1. e4 Nf6 2. e5 Nd5` | `rnbqkb1r/pppppppp/8/3nP3/8/8/PPPP1PPP/RNBQKBNR w KQkq -` | `7cbb66a19a3753d1` | -/-/- | - | 미탐색 |
| 5 | 3. d4 | `1. e4 Nf6 2. e5 Nd5 3. d4` | `rnbqkb1r/pppppppp/8/3nP3/3P4/8/PPP2PPP/RNBQKBNR b KQkq d3` | `b98e490b8bfe7e93` | -/-/- | - | 미탐색 |
| 6 | 3... d6 | `1. e4 Nf6 2. e5 Nd5 3. d4 d6` | `rnbqkb1r/ppp1pppp/3p4/3nP3/3P4/8/PPP2PPP/RNBQKBNR w KQkq -` | `8034df6a598637fe` | -/-/- | - | 미탐색 |
| 7 | 4. Nf3 | `1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3` | `rnbqkb1r/ppp1pppp/3p4/3nP3/3P4/5N2/PPP2PPP/RNBQKB1R b KQkq -` | `5b50339c316056c3` | -/-/- | - | 미탐색 |
| 8 | 4... dxe5 | `1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3 dxe5` | `rnbqkb1r/ppp1pppp/8/3np3/3P4/5N2/PPP2PPP/RNBQKB1R w KQkq -` | `61753373802e184a` | -/-/- | - | 미탐색 |
| 9 | 5. Nxe5 | `1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3 dxe5 5. Nxe5` | `rnbqkb1r/ppp1pppp/8/3nN3/3P4/8/PPP2PPP/RNBQKB1R b KQkq -` | `df36c7882430bd7c` | -/-/- | - | 미탐색 |
| 10 | 5... c6 | `1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3 dxe5 5. Nxe5 c6` | `rnbqkb1r/pp2pppp/2p5/3nN3/3P4/8/PPP2PPP/RNBQKB1R w KQkq -` | `4d4c2a6753f06ec7` | -/-/- | - | 미탐색 |
| 11 | 6. Be2 | `1. e4 Nf6 2. e5 Nd5 3. d4 d6 4. Nf3 dxe5 5. Nxe5 c6 6. Be2` | `rnbqkb1r/pp2pppp/2p5/3nN3/3P4/8/PPP1BPPP/RNBQK2R b KQkq -` | `3ecca99e52d52464` | -/-/- | - | 미탐색 |
