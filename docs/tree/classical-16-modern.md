# Modern

출처: `fixtures/classical_lines.tsv` (Modern) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... g6</b><br/>PGN 1. e4 g6<br/>FEN rnbqkbnr/pppppp1p/6p1/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -<br/>Polyglot 6b88c80b869ed3dd<br/>미탐색 (unexplored)"]
  n3["<b>2. d4</b><br/>PGN 1. e4 g6 2. d4<br/>FEN rnbqkbnr/pppppp1p/6p1/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3<br/>Polyglot aebde7a19757fe9f<br/>미탐색 (unexplored)"]
  n4["<b>2... Bg7</b><br/>PGN 1. e4 g6 2. d4 Bg7<br/>FEN rnbqk1nr/ppppppbp/6p1/8/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -<br/>Polyglot 1e01da176c103535<br/>미탐색 (unexplored)"]
  n5["<b>3. Nc3</b><br/>PGN 1. e4 g6 2. d4 Bg7 3. Nc3<br/>FEN rnbqk1nr/ppppppbp/6p1/8/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -<br/>Polyglot e596c2b5aef2b7ec<br/>미탐색 (unexplored)"]
  n6["<b>3... d6</b><br/>PGN 1. e4 g6 2. d4 Bg7 3. Nc3 d6<br/>FEN rnbqk1nr/ppp1ppbp/3p2p1/8/3PP3/2N5/PPP2PPP/R1BQKBNR w KQkq -<br/>Polyglot dc2c54d47c8afe81<br/>미탐색 (unexplored)"]
  n7["<b>4. f4</b><br/>PGN 1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4<br/>FEN rnbqk1nr/ppp1ppbp/3p2p1/8/3PPP2/2N5/PPP3PP/R1BQKBNR b KQkq f3<br/>Polyglot 213a29d9651bc308<br/>미탐색 (unexplored)"]
  n8["<b>4... Nf6</b><br/>PGN 1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6<br/>FEN rnbqk2r/ppp1ppbp/3p1np1/8/3PPP2/2N5/PPP3PP/R1BQKBNR w KQkq -<br/>Polyglot 7ad41d2cc8e1829e<br/>미탐색 (unexplored)"]
  n9["<b>5. Nf3</b><br/>PGN 1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6 5. Nf3<br/>FEN rnbqk2r/ppp1ppbp/3p1np1/8/3PPP2/2N2N2/PPP3PP/R1BQKB1R b KQkq -<br/>Polyglot a1b0f1daa007e3a3<br/>미탐색 (unexplored)"]
  n10["<b>5... O-O</b><br/>PGN 1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6 5. Nf3 O-O<br/>FEN rnbq1rk1/ppp1ppbp/3p1np1/8/3PPP2/2N2N2/PPP3PP/R1BQKB1R w KQ -<br/>Polyglot ab181c6d755e0a48<br/>미탐색 (unexplored)"]
  n11["<b>6. Bd3</b><br/>PGN 1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6 5. Nf3 O-O 6. Bd3<br/>FEN rnbq1rk1/ppp1ppbp/3p1np1/8/3PPP2/2NB1N2/PPP3PP/R1BQK2R b KQ -<br/>Polyglot fe15bdcf4cdec83b<br/>미탐색 (unexplored)"]
  n12["<b>6... Nc6</b><br/>PGN 1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6 5. Nf3 O-O 6. Bd3 Nc6<br/>FEN r1bq1rk1/ppp1ppbp/2np1np1/8/3PPP2/2NB1N2/PPP3PP/R1BQK2R w KQ -<br/>Polyglot 55f8652d5d4f6d38<br/>미탐색 (unexplored)"]
  n0 -->|e4| n1
  n1 -.->|g6| n2
  n2 -.->|d4| n3
  n3 -.->|Bg7| n4
  n4 -.->|Nc3| n5
  n5 -.->|d6| n6
  n6 -.->|f4| n7
  n7 -.->|Nf6| n8
  n8 -.->|Nf3| n9
  n9 -.->|O-O| n10
  n10 -.->|Bd3| n11
  n11 -.->|Nc6| n12
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... g6 | `1. e4 g6` | `rnbqkbnr/pppppp1p/6p1/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -` | `6b88c80b869ed3dd` | -/-/- | - | 미탐색 |
| 3 | 2. d4 | `1. e4 g6 2. d4` | `rnbqkbnr/pppppp1p/6p1/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq d3` | `aebde7a19757fe9f` | -/-/- | - | 미탐색 |
| 4 | 2... Bg7 | `1. e4 g6 2. d4 Bg7` | `rnbqk1nr/ppppppbp/6p1/8/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -` | `1e01da176c103535` | -/-/- | - | 미탐색 |
| 5 | 3. Nc3 | `1. e4 g6 2. d4 Bg7 3. Nc3` | `rnbqk1nr/ppppppbp/6p1/8/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -` | `e596c2b5aef2b7ec` | -/-/- | - | 미탐색 |
| 6 | 3... d6 | `1. e4 g6 2. d4 Bg7 3. Nc3 d6` | `rnbqk1nr/ppp1ppbp/3p2p1/8/3PP3/2N5/PPP2PPP/R1BQKBNR w KQkq -` | `dc2c54d47c8afe81` | -/-/- | - | 미탐색 |
| 7 | 4. f4 | `1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4` | `rnbqk1nr/ppp1ppbp/3p2p1/8/3PPP2/2N5/PPP3PP/R1BQKBNR b KQkq f3` | `213a29d9651bc308` | -/-/- | - | 미탐색 |
| 8 | 4... Nf6 | `1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6` | `rnbqk2r/ppp1ppbp/3p1np1/8/3PPP2/2N5/PPP3PP/R1BQKBNR w KQkq -` | `7ad41d2cc8e1829e` | -/-/- | - | 미탐색 |
| 9 | 5. Nf3 | `1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6 5. Nf3` | `rnbqk2r/ppp1ppbp/3p1np1/8/3PPP2/2N2N2/PPP3PP/R1BQKB1R b KQkq -` | `a1b0f1daa007e3a3` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6 5. Nf3 O-O` | `rnbq1rk1/ppp1ppbp/3p1np1/8/3PPP2/2N2N2/PPP3PP/R1BQKB1R w KQ -` | `ab181c6d755e0a48` | -/-/- | - | 미탐색 |
| 11 | 6. Bd3 | `1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6 5. Nf3 O-O 6. Bd3` | `rnbq1rk1/ppp1ppbp/3p1np1/8/3PPP2/2NB1N2/PPP3PP/R1BQK2R b KQ -` | `fe15bdcf4cdec83b` | -/-/- | - | 미탐색 |
| 12 | 6... Nc6 | `1. e4 g6 2. d4 Bg7 3. Nc3 d6 4. f4 Nf6 5. Nf3 O-O 6. Bd3 Nc6` | `r1bq1rk1/ppp1ppbp/2np1np1/8/3PPP2/2NB1N2/PPP3PP/R1BQK2R w KQ -` | `55f8652d5d4f6d38` | -/-/- | - | 미탐색 |
