# Nimzo-Larsen

출처: `fixtures/classical_lines.tsv` (Nimzo-Larsen) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. b3</b><br/>PGN 1. b3<br/>FEN rnbqkbnr/pppppppp/8/8/8/1P6/P1PPPPPP/RNBQKBNR b KQkq -<br/>Polyglot ca9df64ccc1c97f1<br/>미탐색 (unexplored)"]
  n2["<b>1... e5</b><br/>PGN 1. b3 e5<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/8/1P6/P1PPPPPP/RNBQKBNR w KQkq e6<br/>Polyglot 40e5fe065ff96fc7<br/>미탐색 (unexplored)"]
  n3["<b>2. Bb2</b><br/>PGN 1. b3 e5 2. Bb2<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/8/1P6/PBPPPPPP/RN1QKBNR b KQkq -<br/>Polyglot 809914039265f328<br/>미탐색 (unexplored)"]
  n4["<b>2... Nc6</b><br/>PGN 1. b3 e5 2. Bb2 Nc6<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/8/1P6/PBPPPPPP/RN1QKBNR w KQkq -<br/>Polyglot 2b74cce183f4562b<br/>미탐색 (unexplored)"]
  n5["<b>3. e3</b><br/>PGN 1. b3 e5 2. Bb2 Nc6 3. e3<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/8/1P2P3/PBPP1PPP/RN1QKBNR b KQkq -<br/>Polyglot 86598e53a7abde8f<br/>미탐색 (unexplored)"]
  n6["<b>3... Nf6</b><br/>PGN 1. b3 e5 2. Bb2 Nc6 3. e3 Nf6<br/>FEN r1bqkb1r/pppp1ppp/2n2n2/4p3/8/1P2P3/PBPP1PPP/RN1QKBNR w KQkq -<br/>Polyglot ddb7baa60a519f19<br/>미탐색 (unexplored)"]
  n7["<b>4. Bb5</b><br/>PGN 1. b3 e5 2. Bb2 Nc6 3. e3 Nf6 4. Bb5<br/>FEN r1bqkb1r/pppp1ppp/2n2n2/1B2p3/8/1P2P3/PBPP1PPP/RN1QK1NR b KQkq -<br/>Polyglot ee696b096fc50c9a<br/>미탐색 (unexplored)"]
  n8["<b>4... Bd6</b><br/>PGN 1. b3 e5 2. Bb2 Nc6 3. e3 Nf6 4. Bb5 Bd6<br/>FEN r1bqk2r/pppp1ppp/2nb1n2/1B2p3/8/1P2P3/PBPP1PPP/RN1QK1NR w KQkq -<br/>Polyglot 4a31068bb0dfddbe<br/>미탐색 (unexplored)"]
  n9["<b>5. Ne2</b><br/>PGN 1. b3 e5 2. Bb2 Nc6 3. e3 Nf6 4. Bb5 Bd6 5. Ne2<br/>FEN r1bqk2r/pppp1ppp/2nb1n2/1B2p3/8/1P2P3/PBPPNPPP/RN1QK2R b KQkq -<br/>Polyglot 5e95ed4498f4d040<br/>미탐색 (unexplored)"]
  n10["<b>5... O-O</b><br/>PGN 1. b3 e5 2. Bb2 Nc6 3. e3 Nf6 4. Bb5 Bd6 5. Ne2 O-O<br/>FEN r1bq1rk1/pppp1ppp/2nb1n2/1B2p3/8/1P2P3/PBPPNPPP/RN1QK2R w KQ -<br/>Polyglot 543d00f34dad39ab<br/>미탐색 (unexplored)"]
  n0 -.->|b3| n1
  n1 -.->|e5| n2
  n2 -.->|Bb2| n3
  n3 -.->|Nc6| n4
  n4 -.->|e3| n5
  n5 -.->|Nf6| n6
  n6 -.->|Bb5| n7
  n7 -.->|Bd6| n8
  n8 -.->|Ne2| n9
  n9 -.->|O-O| n10
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. b3 | `1. b3` | `rnbqkbnr/pppppppp/8/8/8/1P6/P1PPPPPP/RNBQKBNR b KQkq -` | `ca9df64ccc1c97f1` | -/-/- | - | 미탐색 |
| 2 | 1... e5 | `1. b3 e5` | `rnbqkbnr/pppp1ppp/8/4p3/8/1P6/P1PPPPPP/RNBQKBNR w KQkq e6` | `40e5fe065ff96fc7` | -/-/- | - | 미탐색 |
| 3 | 2. Bb2 | `1. b3 e5 2. Bb2` | `rnbqkbnr/pppp1ppp/8/4p3/8/1P6/PBPPPPPP/RN1QKBNR b KQkq -` | `809914039265f328` | -/-/- | - | 미탐색 |
| 4 | 2... Nc6 | `1. b3 e5 2. Bb2 Nc6` | `r1bqkbnr/pppp1ppp/2n5/4p3/8/1P6/PBPPPPPP/RN1QKBNR w KQkq -` | `2b74cce183f4562b` | -/-/- | - | 미탐색 |
| 5 | 3. e3 | `1. b3 e5 2. Bb2 Nc6 3. e3` | `r1bqkbnr/pppp1ppp/2n5/4p3/8/1P2P3/PBPP1PPP/RN1QKBNR b KQkq -` | `86598e53a7abde8f` | -/-/- | - | 미탐색 |
| 6 | 3... Nf6 | `1. b3 e5 2. Bb2 Nc6 3. e3 Nf6` | `r1bqkb1r/pppp1ppp/2n2n2/4p3/8/1P2P3/PBPP1PPP/RN1QKBNR w KQkq -` | `ddb7baa60a519f19` | -/-/- | - | 미탐색 |
| 7 | 4. Bb5 | `1. b3 e5 2. Bb2 Nc6 3. e3 Nf6 4. Bb5` | `r1bqkb1r/pppp1ppp/2n2n2/1B2p3/8/1P2P3/PBPP1PPP/RN1QK1NR b KQkq -` | `ee696b096fc50c9a` | -/-/- | - | 미탐색 |
| 8 | 4... Bd6 | `1. b3 e5 2. Bb2 Nc6 3. e3 Nf6 4. Bb5 Bd6` | `r1bqk2r/pppp1ppp/2nb1n2/1B2p3/8/1P2P3/PBPP1PPP/RN1QK1NR w KQkq -` | `4a31068bb0dfddbe` | -/-/- | - | 미탐색 |
| 9 | 5. Ne2 | `1. b3 e5 2. Bb2 Nc6 3. e3 Nf6 4. Bb5 Bd6 5. Ne2` | `r1bqk2r/pppp1ppp/2nb1n2/1B2p3/8/1P2P3/PBPPNPPP/RN1QK2R b KQkq -` | `5e95ed4498f4d040` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. b3 e5 2. Bb2 Nc6 3. e3 Nf6 4. Bb5 Bd6 5. Ne2 O-O` | `r1bq1rk1/pppp1ppp/2nb1n2/1B2p3/8/1P2P3/PBPPNPPP/RN1QK2R w KQ -` | `543d00f34dad39ab` | -/-/- | - | 미탐색 |
