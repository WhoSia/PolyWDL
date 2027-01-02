# Italian Giuoco

출처: `fixtures/classical_lines.tsv` (Italian Giuoco) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... e5</b><br/>PGN 1. e4 e5<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6<br/>Polyglot 0844931a6ef4b9a0<br/>W/D/L 6/93/1% · d14"]
  n3["<b>2. Nf3</b><br/>PGN 1. e4 e5 2. Nf3<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -<br/>Polyglot d3207fec0612d89d<br/>W/D/L 6/93/1% · d14"]
  n4["<b>2... Nc6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -<br/>Polyglot 78cda70e17837d9e<br/>W/D/L 6/93/1% · d14"]
  n5["<b>3. Bc4</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq -<br/>Polyglot 1b7e13263fc0ab38<br/>미탐색 (unexplored)"]
  n6["<b>3... Bc5</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5<br/>FEN r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq -<br/>Polyglot b663577df5f241bb<br/>미탐색 (unexplored)"]
  n7["<b>4. c3</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3<br/>FEN r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/2P2N2/PP1P1PPP/RNBQK2R b KQkq -<br/>Polyglot c0b9afe525824e3d<br/>미탐색 (unexplored)"]
  n8["<b>4... Nf6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6<br/>FEN r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/2P2N2/PP1P1PPP/RNBQK2R w KQkq -<br/>Polyglot 9b579b1088780fab<br/>미탐색 (unexplored)"]
  n9["<b>5. d3</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3<br/>FEN r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQK2R b KQkq -<br/>Polyglot 35f358c5cce8b47f<br/>미탐색 (unexplored)"]
  n10["<b>5... d6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3 d6<br/>FEN r1bqk2r/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQK2R w KQkq -<br/>Polyglot 0c49cea41e90fd12<br/>미탐색 (unexplored)"]
  n11["<b>6. O-O</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3 d6 6. O-O<br/>FEN r1bqk2r/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQ1RK1 b kq -<br/>Polyglot 723cb59062632602<br/>미탐색 (unexplored)"]
  n12["<b>6... O-O</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3 d6 6. O-O O-O<br/>FEN r1bq1rk1/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQ1RK1 w - -<br/>Polyglot 78945827b73acfe9<br/>미탐색 (unexplored)"]
  n13["<b>7. Re1</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3 d6 6. O-O O-O 7. Re1<br/>FEN r1bq1rk1/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQR1K1 b - -<br/>Polyglot fc2056ac309264fd<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -->|e5| n2
  n2 -->|Nf3| n3
  n3 -->|Nc6| n4
  n4 -.->|Bc4| n5
  n5 -.->|Bc5| n6
  n6 -.->|c3| n7
  n7 -.->|Nf6| n8
  n8 -.->|d3| n9
  n9 -.->|d6| n10
  n10 -.->|O-O| n11
  n11 -.->|O-O| n12
  n12 -.->|Re1| n13
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... e5 | `1. e4 e5` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6` | `0844931a6ef4b9a0` | 6/93/1 | 14 | 탐색됨 |
| 3 | 2. Nf3 | `1. e4 e5 2. Nf3` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -` | `d3207fec0612d89d` | 6/93/1 | 14 | 탐색됨 |
| 4 | 2... Nc6 | `1. e4 e5 2. Nf3 Nc6` | `r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -` | `78cda70e17837d9e` | 6/93/1 | 14 | 탐색됨 |
| 5 | 3. Bc4 | `1. e4 e5 2. Nf3 Nc6 3. Bc4` | `r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq -` | `1b7e13263fc0ab38` | -/-/- | - | 미탐색 |
| 6 | 3... Bc5 | `1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5` | `r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq -` | `b663577df5f241bb` | -/-/- | - | 미탐색 |
| 7 | 4. c3 | `1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3` | `r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/2P2N2/PP1P1PPP/RNBQK2R b KQkq -` | `c0b9afe525824e3d` | -/-/- | - | 미탐색 |
| 8 | 4... Nf6 | `1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6` | `r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/2P2N2/PP1P1PPP/RNBQK2R w KQkq -` | `9b579b1088780fab` | -/-/- | - | 미탐색 |
| 9 | 5. d3 | `1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3` | `r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQK2R b KQkq -` | `35f358c5cce8b47f` | -/-/- | - | 미탐색 |
| 10 | 5... d6 | `1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3 d6` | `r1bqk2r/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQK2R w KQkq -` | `0c49cea41e90fd12` | -/-/- | - | 미탐색 |
| 11 | 6. O-O | `1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3 d6 6. O-O` | `r1bqk2r/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQ1RK1 b kq -` | `723cb59062632602` | -/-/- | - | 미탐색 |
| 12 | 6... O-O | `1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3 d6 6. O-O O-O` | `r1bq1rk1/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQ1RK1 w - -` | `78945827b73acfe9` | -/-/- | - | 미탐색 |
| 13 | 7. Re1 | `1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. c3 Nf6 5. d3 d6 6. O-O O-O 7. Re1` | `r1bq1rk1/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQR1K1 b - -` | `fc2056ac309264fd` | -/-/- | - | 미탐색 |
