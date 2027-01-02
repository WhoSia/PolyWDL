# Bird

출처: `fixtures/classical_lines.tsv` (Bird) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. f4</b><br/>PGN 1. f4<br/>FEN rnbqkbnr/pppppppp/8/8/5P2/8/PPPPP1PP/RNBQKBNR b KQkq f3<br/>Polyglot bb2deb150f00c115<br/>미탐색 (unexplored)"]
  n2["<b>1... d5</b><br/>PGN 1. f4 d5<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/5P2/8/PPPPP1PP/RNBQKBNR w KQkq d6<br/>Polyglot 3e47c90193d48f33<br/>미탐색 (unexplored)"]
  n3["<b>2. Nf3</b><br/>PGN 1. f4 d5 2. Nf3<br/>FEN rnbqkbnr/ppp1pppp/8/3p4/5P2/5N2/PPPPP1PP/RNBQKB1R b KQkq -<br/>Polyglot e52325f7fb32ee0e<br/>미탐색 (unexplored)"]
  n4["<b>2... Nf6</b><br/>PGN 1. f4 d5 2. Nf3 Nf6<br/>FEN rnbqkb1r/ppp1pppp/5n2/3p4/5P2/5N2/PPPPP1PP/RNBQKB1R w KQkq -<br/>Polyglot becd110256c8af98<br/>미탐색 (unexplored)"]
  n5["<b>3. e3</b><br/>PGN 1. f4 d5 2. Nf3 Nf6 3. e3<br/>FEN rnbqkb1r/ppp1pppp/5n2/3p4/5P2/4PN2/PPPP2PP/RNBQKB1R b KQkq -<br/>Polyglot 13e053b07297273c<br/>미탐색 (unexplored)"]
  n6["<b>3... g6</b><br/>PGN 1. f4 d5 2. Nf3 Nf6 3. e3 g6<br/>FEN rnbqkb1r/ppp1pp1p/5np1/3p4/5P2/4PN2/PPPP2PP/RNBQKB1R w KQkq -<br/>Polyglot fa5400eb0918b577<br/>미탐색 (unexplored)"]
  n7["<b>4. Be2</b><br/>PGN 1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2<br/>FEN rnbqkb1r/ppp1pp1p/5np1/3p4/5P2/4PN2/PPPPB1PP/RNBQK2R b KQkq -<br/>Polyglot 89d48312083dffd4<br/>미탐색 (unexplored)"]
  n8["<b>4... Bg7</b><br/>PGN 1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7<br/>FEN rnbqk2r/ppp1ppbp/5np1/3p4/5P2/4PN2/PPPPB1PP/RNBQK2R w KQkq -<br/>Polyglot 3968bea4f37a347e<br/>미탐색 (unexplored)"]
  n9["<b>5. O-O</b><br/>PGN 1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7 5. O-O<br/>FEN rnbqk2r/ppp1ppbp/5np1/3p4/5P2/4PN2/PPPPB1PP/RNBQ1RK1 b kq -<br/>Polyglot 471dc5908f89ef6e<br/>미탐색 (unexplored)"]
  n10["<b>5... O-O</b><br/>PGN 1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7 5. O-O O-O<br/>FEN rnbq1rk1/ppp1ppbp/5np1/3p4/5P2/4PN2/PPPPB1PP/RNBQ1RK1 w - -<br/>Polyglot 4db528275ad00685<br/>미탐색 (unexplored)"]
  n11["<b>6. d3</b><br/>PGN 1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7 5. O-O O-O 6. d3<br/>FEN rnbq1rk1/ppp1ppbp/5np1/3p4/5P2/3PPN2/PPP1B1PP/RNBQ1RK1 b - -<br/>Polyglot e311ebf21e40bd51<br/>미탐색 (unexplored)"]
  n12["<b>6... c5</b><br/>PGN 1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7 5. O-O O-O 6. d3 c5<br/>FEN rnbq1rk1/pp2ppbp/5np1/2pp4/5P2/3PPN2/PPP1B1PP/RNBQ1RK1 w - c6<br/>Polyglot 05603a5ce107b62c<br/>미탐색 (unexplored)"]
  n0 -.->|f4| n1
  n1 -.->|d5| n2
  n2 -.->|Nf3| n3
  n3 -.->|Nf6| n4
  n4 -.->|e3| n5
  n5 -.->|g6| n6
  n6 -.->|Be2| n7
  n7 -.->|Bg7| n8
  n8 -.->|O-O| n9
  n9 -.->|O-O| n10
  n10 -.->|d3| n11
  n11 -.->|c5| n12
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. f4 | `1. f4` | `rnbqkbnr/pppppppp/8/8/5P2/8/PPPPP1PP/RNBQKBNR b KQkq f3` | `bb2deb150f00c115` | -/-/- | - | 미탐색 |
| 2 | 1... d5 | `1. f4 d5` | `rnbqkbnr/ppp1pppp/8/3p4/5P2/8/PPPPP1PP/RNBQKBNR w KQkq d6` | `3e47c90193d48f33` | -/-/- | - | 미탐색 |
| 3 | 2. Nf3 | `1. f4 d5 2. Nf3` | `rnbqkbnr/ppp1pppp/8/3p4/5P2/5N2/PPPPP1PP/RNBQKB1R b KQkq -` | `e52325f7fb32ee0e` | -/-/- | - | 미탐색 |
| 4 | 2... Nf6 | `1. f4 d5 2. Nf3 Nf6` | `rnbqkb1r/ppp1pppp/5n2/3p4/5P2/5N2/PPPPP1PP/RNBQKB1R w KQkq -` | `becd110256c8af98` | -/-/- | - | 미탐색 |
| 5 | 3. e3 | `1. f4 d5 2. Nf3 Nf6 3. e3` | `rnbqkb1r/ppp1pppp/5n2/3p4/5P2/4PN2/PPPP2PP/RNBQKB1R b KQkq -` | `13e053b07297273c` | -/-/- | - | 미탐색 |
| 6 | 3... g6 | `1. f4 d5 2. Nf3 Nf6 3. e3 g6` | `rnbqkb1r/ppp1pp1p/5np1/3p4/5P2/4PN2/PPPP2PP/RNBQKB1R w KQkq -` | `fa5400eb0918b577` | -/-/- | - | 미탐색 |
| 7 | 4. Be2 | `1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2` | `rnbqkb1r/ppp1pp1p/5np1/3p4/5P2/4PN2/PPPPB1PP/RNBQK2R b KQkq -` | `89d48312083dffd4` | -/-/- | - | 미탐색 |
| 8 | 4... Bg7 | `1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7` | `rnbqk2r/ppp1ppbp/5np1/3p4/5P2/4PN2/PPPPB1PP/RNBQK2R w KQkq -` | `3968bea4f37a347e` | -/-/- | - | 미탐색 |
| 9 | 5. O-O | `1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7 5. O-O` | `rnbqk2r/ppp1ppbp/5np1/3p4/5P2/4PN2/PPPPB1PP/RNBQ1RK1 b kq -` | `471dc5908f89ef6e` | -/-/- | - | 미탐색 |
| 10 | 5... O-O | `1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7 5. O-O O-O` | `rnbq1rk1/ppp1ppbp/5np1/3p4/5P2/4PN2/PPPPB1PP/RNBQ1RK1 w - -` | `4db528275ad00685` | -/-/- | - | 미탐색 |
| 11 | 6. d3 | `1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7 5. O-O O-O 6. d3` | `rnbq1rk1/ppp1ppbp/5np1/3p4/5P2/3PPN2/PPP1B1PP/RNBQ1RK1 b - -` | `e311ebf21e40bd51` | -/-/- | - | 미탐색 |
| 12 | 6... c5 | `1. f4 d5 2. Nf3 Nf6 3. e3 g6 4. Be2 Bg7 5. O-O O-O 6. d3 c5` | `rnbq1rk1/pp2ppbp/5np1/2pp4/5P2/3PPN2/PPP1B1PP/RNBQ1RK1 w - c6` | `05603a5ce107b62c` | -/-/- | - | 미탐색 |
