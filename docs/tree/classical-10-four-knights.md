# Four Knights

출처: `fixtures/classical_lines.tsv` (Four Knights) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... e5</b><br/>PGN 1. e4 e5<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6<br/>Polyglot 0844931a6ef4b9a0<br/>W/D/L 6/93/1% · d14"]
  n3["<b>2. Nf3</b><br/>PGN 1. e4 e5 2. Nf3<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -<br/>Polyglot d3207fec0612d89d<br/>W/D/L 6/93/1% · d14"]
  n4["<b>2... Nc6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -<br/>Polyglot 78cda70e17837d9e<br/>W/D/L 6/93/1% · d14"]
  n5["<b>3. Nc3</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/4P3/2N2N2/PPPP1PPP/R1BQKB1R b KQkq -<br/>Polyglot 835abfacd561ff47<br/>미탐색 (unexplored)"]
  n6["<b>3... Nf6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6<br/>FEN r1bqkb1r/pppp1ppp/2n2n2/4p3/4P3/2N2N2/PPPP1PPP/R1BQKB1R w KQkq -<br/>Polyglot d8b48b59789bbed1<br/>미탐색 (unexplored)"]
  n7["<b>4. Bb5</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5<br/>FEN r1bqkb1r/pppp1ppp/2n2n2/1B2p3/4P3/2N2N2/PPPP1PPP/R1BQK2R b KQkq -<br/>Polyglot eb6a5af61d0f2d52<br/>미탐색 (unexplored)"]
  n8["<b>4... Bb4</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4<br/>FEN r1bqk2r/pppp1ppp/2n2n2/1B2p3/1b2P3/2N2N2/PPPP1PPP/R1BQK2R w KQkq -<br/>Polyglot 222b33f056f8e570<br/>미탐색 (unexplored)"]
  n9["<b>5. O-O</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O<br/>FEN r1bqk2r/pppp1ppp/2n2n2/1B2p3/1b2P3/2N2N2/PPPP1PPP/R1BQ1RK1 b kq -<br/>Polyglot 5c5e48c42a0b3e60<br/>미탐색 (unexplored)"]
  n10["<b>5... O-O</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O O-O<br/>FEN r1bq1rk1/pppp1ppp/2n2n2/1B2p3/1b2P3/2N2N2/PPPP1PPP/R1BQ1RK1 w - -<br/>Polyglot 56f6a573ff52d78b<br/>미탐색 (unexplored)"]
  n11["<b>6. d3</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O O-O 6. d3<br/>FEN r1bq1rk1/pppp1ppp/2n2n2/1B2p3/1b2P3/2NP1N2/PPP2PPP/R1BQ1RK1 b - -<br/>Polyglot f85266a6bbc26c5f<br/>미탐색 (unexplored)"]
  n12["<b>6... d6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O O-O 6. d3 d6<br/>FEN r1bq1rk1/ppp2ppp/2np1n2/1B2p3/1b2P3/2NP1N2/PPP2PPP/R1BQ1RK1 w - -<br/>Polyglot c1e8f0c769ba2532<br/>미탐색 (unexplored)"]
  n13["<b>7. Bg5</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O O-O 6. d3 d6 7. Bg5<br/>FEN r1bq1rk1/ppp2ppp/2np1n2/1B2p1B1/1b2P3/2NP1N2/PPP2PPP/R2Q1RK1 b - -<br/>Polyglot 07b2a7f1d930fefa<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -->|e5| n2
  n2 -->|Nf3| n3
  n3 -->|Nc6| n4
  n4 -.->|Nc3| n5
  n5 -.->|Nf6| n6
  n6 -.->|Bb5| n7
  n7 -.->|Bb4| n8
  n8 -.->|O-O| n9
  n9 -.->|O-O| n10
  n10 -.->|d3| n11
  n11 -.->|d6| n12
  n12 -.->|Bg5| n13
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... e5 | `1. e4 e5` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6` | `0844931a6ef4b9a0` | 6/93/1 | 14 | 탐색됨 |
| 3 | 2. Nf3 | `1. e4 e5 2. Nf3` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -` | `d3207fec0612d89d` | 6/93/1 | 14 | 탐색됨 |
| 4 | 2... Nc6 | `1. e4 e5 2. Nf3 Nc6` | `r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -` | `78cda70e17837d9e` | 6/93/1 | 14 | 탐색됨 |
| 5 | 3. Nc3 | `1. e4 e5 2. Nf3 Nc6 3. Nc3` | `r1bqkbnr/pppp1ppp/2n5/4p3/4P3/2N2N2/PPPP1PPP/R1BQKB1R b KQkq -` | `835abfacd561ff47` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6` | `r1bqkb1r/pppp1ppp/2n2n2/4p3/4P3/2N2N2/PPPP1PPP/R1BQKB1R w KQkq -` | `d8b48b59789bbed1` | -/-/- | - | 미탐색 |
| 7 | 4. Bb5 | `1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5` | `r1bqkb1r/pppp1ppp/2n2n2/1B2p3/4P3/2N2N2/PPPP1PPP/R1BQK2R b KQkq -` | `eb6a5af61d0f2d52` | -/-/- | - | 미탐색 |
| 8 | 4... Bb4 | `1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4` | `r1bqk2r/pppp1ppp/2n2n2/1B2p3/1b2P3/2N2N2/PPPP1PPP/R1BQK2R w KQkq -` | `222b33f056f8e570` | -/-/- | - | 미탐색 |
| 9 | 5. O-O | `1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O` | `r1bqk2r/pppp1ppp/2n2n2/1B2p3/1b2P3/2N2N2/PPPP1PPP/R1BQ1RK1 b kq -` | `5c5e48c42a0b3e60` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O O-O` | `r1bq1rk1/pppp1ppp/2n2n2/1B2p3/1b2P3/2N2N2/PPPP1PPP/R1BQ1RK1 w - -` | `56f6a573ff52d78b` | -/-/- | - | 미탐색 |
| 11 | 6. d3 | `1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O O-O 6. d3` | `r1bq1rk1/pppp1ppp/2n2n2/1B2p3/1b2P3/2NP1N2/PPP2PPP/R1BQ1RK1 b - -` | `f85266a6bbc26c5f` | -/-/- | - | 미탐색 |
| 12 | 6... d6 | `1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O O-O 6. d3 d6` | `r1bq1rk1/ppp2ppp/2np1n2/1B2p3/1b2P3/2NP1N2/PPP2PPP/R1BQ1RK1 w - -` | `c1e8f0c769ba2532` | -/-/- | - | 미탐색 |
| 13 | 7. Bg5 | `1. e4 e5 2. Nf3 Nc6 3. Nc3 Nf6 4. Bb5 Bb4 5. O-O O-O 6. d3 d6 7. Bg5` | `r1bq1rk1/ppp2ppp/2np1n2/1B2p1B1/1b2P3/2NP1N2/PPP2PPP/R2Q1RK1 b - -` | `07b2a7f1d930fefa` | -/-/- | - | 미탐색 |
