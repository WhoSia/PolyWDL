# Vienna

출처: `fixtures/classical_lines.tsv` (Vienna) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... e5</b><br/>PGN 1. e4 e5<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6<br/>Polyglot 0844931a6ef4b9a0<br/>W/D/L 6/93/1% · d14"]
  n3["<b>2. Nc3</b><br/>PGN 1. e4 e5 2. Nc3<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR b KQkq -<br/>Polyglot f3d38bb8ac163b79<br/>미탐색 (unexplored)"]
  n4["<b>2... Nf6</b><br/>PGN 1. e4 e5 2. Nc3 Nf6<br/>FEN rnbqkb1r/pppp1ppp/5n2/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR w KQkq -<br/>Polyglot a83dbf4d01ec7aef<br/>미탐색 (unexplored)"]
  n5["<b>3. f4</b><br/>PGN 1. e4 e5 2. Nc3 Nf6 3. f4<br/>FEN rnbqkb1r/pppp1ppp/5n2/4p3/4PP2/2N5/PPPP2PP/R1BQKBNR b KQkq f3<br/>Polyglot 552bc240187d4766<br/>미탐색 (unexplored)"]
  n6["<b>3... d5</b><br/>PGN 1. e4 e5 2. Nc3 Nf6 3. f4 d5<br/>FEN rnbqkb1r/ppp2ppp/5n2/3pp3/4PP2/2N5/PPPP2PP/R1BQKBNR w KQkq d6<br/>Polyglot d041e05484a90940<br/>미탐색 (unexplored)"]
  n7["<b>4. fxe5</b><br/>PGN 1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5<br/>FEN rnbqkb1r/ppp2ppp/5n2/3pP3/4P3/2N5/PPPP2PP/R1BQKBNR b KQkq -<br/>Polyglot 5cdee8f7e8c5fdd4<br/>미탐색 (unexplored)"]
  n8["<b>4... Nxe4</b><br/>PGN 1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4<br/>FEN rnbqkb1r/ppp2ppp/8/3pP3/4n3/2N5/PPPP2PP/R1BQKBNR w KQkq -<br/>Polyglot e169a6aeee125ac7<br/>미탐색 (unexplored)"]
  n9["<b>5. Nf3</b><br/>PGN 1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4 5. Nf3<br/>FEN rnbqkb1r/ppp2ppp/8/3pP3/4n3/2N2N2/PPPP2PP/R1BQKB1R b KQkq -<br/>Polyglot 3a0d4a5886f43bfa<br/>미탐색 (unexplored)"]
  n10["<b>5... Be7</b><br/>PGN 1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4 5. Nf3 Be7<br/>FEN rnbqk2r/ppp1bppp/8/3pP3/4n3/2N2N2/PPPP2PP/R1BQKB1R w KQkq -<br/>Polyglot 2ec139b74c5f976b<br/>미탐색 (unexplored)"]
  n11["<b>6. d4</b><br/>PGN 1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4 5. Nf3 Be7 6. d4<br/>FEN rnbqk2r/ppp1bppp/8/3pP3/3Pn3/2N2N2/PPP3PP/R1BQKB1R b KQkq d3<br/>Polyglot ebf4161d5d96ba29<br/>미탐색 (unexplored)"]
  n12["<b>6... O-O</b><br/>PGN 1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4 5. Nf3 Be7 6. d4 O-O<br/>FEN rnbq1rk1/ppp1bppp/8/3pP3/3Pn3/2N2N2/PPP3PP/R1BQKB1R w KQ -<br/>Polyglot e15cfbaa88cf53c2<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -->|e5| n2
  n2 -.->|Nc3| n3
  n3 -.->|Nf6| n4
  n4 -.->|f4| n5
  n5 -.->|d5| n6
  n6 -.->|fxe5| n7
  n7 -.->|Nxe4| n8
  n8 -.->|Nf3| n9
  n9 -.->|Be7| n10
  n10 -.->|d4| n11
  n11 -.->|O-O| n12
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... e5 | `1. e4 e5` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6` | `0844931a6ef4b9a0` | 6/93/1 | 14 | 탐색됨 |
| 3 | 2. Nc3 | `1. e4 e5 2. Nc3` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR b KQkq -` | `f3d38bb8ac163b79` | -/-/- | - | 미탐색 |
| 4 | 2... Nf6 | `1. e4 e5 2. Nc3 Nf6` | `rnbqkb1r/pppp1ppp/5n2/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR w KQkq -` | `a83dbf4d01ec7aef` | -/-/- | - | 미탐색 |
| 5 | 3. f4 | `1. e4 e5 2. Nc3 Nf6 3. f4` | `rnbqkb1r/pppp1ppp/5n2/4p3/4PP2/2N5/PPPP2PP/R1BQKBNR b KQkq f3` | `552bc240187d4766` | -/-/- | - | 미탐색 |
| 6 | 3... d5 | `1. e4 e5 2. Nc3 Nf6 3. f4 d5` | `rnbqkb1r/ppp2ppp/5n2/3pp3/4PP2/2N5/PPPP2PP/R1BQKBNR w KQkq d6` | `d041e05484a90940` | -/-/- | - | 미탐색 |
| 7 | 4. fxe5 | `1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5` | `rnbqkb1r/ppp2ppp/5n2/3pP3/4P3/2N5/PPPP2PP/R1BQKBNR b KQkq -` | `5cdee8f7e8c5fdd4` | -/-/- | - | 미탐색 |
| 8 | 4... Nxe4 | `1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4` | `rnbqkb1r/ppp2ppp/8/3pP3/4n3/2N5/PPPP2PP/R1BQKBNR w KQkq -` | `e169a6aeee125ac7` | -/-/- | - | 미탐색 |
| 9 | 5. Nf3 | `1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4 5. Nf3` | `rnbqkb1r/ppp2ppp/8/3pP3/4n3/2N2N2/PPPP2PP/R1BQKB1R b KQkq -` | `3a0d4a5886f43bfa` | -/-/- | - | 미탐색 |
| 10 | 5... Be7 | `1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4 5. Nf3 Be7` | `rnbqk2r/ppp1bppp/8/3pP3/4n3/2N2N2/PPPP2PP/R1BQKB1R w KQkq -` | `2ec139b74c5f976b` | -/-/- | - | 미탐색 |
| 11 | 6. d4 | `1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4 5. Nf3 Be7 6. d4` | `rnbqk2r/ppp1bppp/8/3pP3/3Pn3/2N2N2/PPP3PP/R1BQKB1R b KQkq d3` | `ebf4161d5d96ba29` | -/-/- | - | 미탐색 |
| 12 | 6... O-O | `1. e4 e5 2. Nc3 Nf6 3. f4 d5 4. fxe5 Nxe4 5. Nf3 Be7 6. d4 O-O` | `rnbq1rk1/ppp1bppp/8/3pP3/3Pn3/2N2N2/PPP3PP/R1BQKB1R w KQ -` | `e15cfbaa88cf53c2` | -/-/- | - | 미탐색 |
