# Ruy Lopez Closed

출처: `fixtures/classical_lines.tsv` (Ruy Lopez Closed) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... e5</b><br/>PGN 1. e4 e5<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6<br/>Polyglot 0844931a6ef4b9a0<br/>W/D/L 6/93/1% · d14"]
  n3["<b>2. Nf3</b><br/>PGN 1. e4 e5 2. Nf3<br/>FEN rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -<br/>Polyglot d3207fec0612d89d<br/>W/D/L 6/93/1% · d14"]
  n4["<b>2... Nc6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6<br/>FEN r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -<br/>Polyglot 78cda70e17837d9e<br/>W/D/L 6/93/1% · d14"]
  n5["<b>3. Bb5</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5<br/>FEN r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq -<br/>Polyglot 4b1376a17217ee1d<br/>W/D/L 5/94/1% · d14"]
  n6["<b>3... a6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6<br/>FEN r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq -<br/>Polyglot 99e48752953716c1<br/>W/D/L 8/92/0% · d14"]
  n7["<b>4. Ba4</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4<br/>FEN r1bqkbnr/1ppp1ppp/p1n5/4p3/B3P3/5N2/PPPP1PPP/RNBQK2R b KQkq -<br/>Polyglot a8e7c91161416feb<br/>W/D/L 7/93/0% · d14"]
  n8["<b>4... Nf6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6<br/>FEN r1bqkb1r/1ppp1ppp/p1n2n2/4p3/B3P3/5N2/PPPP1PPP/RNBQK2R w KQkq -<br/>Polyglot f309fde4ccbb2e7d<br/>W/D/L 7/93/0% · d14"]
  n9["<b>5. O-O</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O<br/>FEN r1bqkb1r/1ppp1ppp/p1n2n2/4p3/B3P3/5N2/PPPP1PPP/RNBQ1RK1 b kq -<br/>Polyglot 8d7c86d0b048f56d<br/>W/D/L 8/92/0% · d14"]
  n10["<b>5... Be7</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7<br/>FEN r1bqk2r/1pppbppp/p1n2n2/4p3/B3P3/5N2/PPPP1PPP/RNBQ1RK1 w kq -<br/>Polyglot 99b0f53f7ae359fc<br/>W/D/L 4/95/1% · d14"]
  n11["<b>6. Re1</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1<br/>FEN r1bqk2r/1pppbppp/p1n2n2/4p3/B3P3/5N2/PPPP1PPP/RNBQR1K1 b kq -<br/>Polyglot 1d04fbb4fd4bf2e8<br/>W/D/L 9/91/0% · d14"]
  n12["<b>6... b5</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5<br/>FEN r1bqk2r/2ppbppp/p1n2n2/1p2p3/B3P3/5N2/PPPP1PPP/RNBQR1K1 w kq b6<br/>Polyglot 7d0091a166e64fd5<br/>W/D/L 7/93/0% · d14"]
  n13["<b>7. Bb3</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3<br/>FEN r1bqk2r/2ppbppp/p1n2n2/1p2p3/4P3/1B3N2/PPPP1PPP/RNBQR1K1 b kq -<br/>Polyglot 2dbc8cedfb46a637<br/>W/D/L 6/93/1% · d14"]
  n14["<b>7... d6</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6<br/>FEN r1bqk2r/2p1bppp/p1np1n2/1p2p3/4P3/1B3N2/PPPP1PPP/RNBQR1K1 w kq -<br/>Polyglot 14061a8c293eef5a<br/>W/D/L 7/93/0% · d14"]
  n15["<b>8. c3</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6 8. c3<br/>FEN r1bqk2r/2p1bppp/p1np1n2/1p2p3/4P3/1BP2N2/PP1P1PPP/RNBQR1K1 b kq -<br/>Polyglot 62dce214f94ee0dc<br/>W/D/L 10/90/0% · d14"]
  n16["<b>8... O-O</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6 8. c3 O-O<br/>FEN r1bq1rk1/2p1bppp/p1np1n2/1p2p3/4P3/1BP2N2/PP1P1PPP/RNBQR1K1 w - -<br/>Polyglot 68740fa32c170937<br/>W/D/L 5/94/1% · d14"]
  n17["<b>9. h3</b><br/>PGN 1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6 8. c3 O-O 9. h3<br/>FEN r1bq1rk1/2p1bppp/p1np1n2/1p2p3/4P3/1BP2N1P/PP1P1PP1/RNBQR1K1 b - -<br/>Polyglot 8087d21deeb4c0c5<br/>W/D/L 7/93/0% · d14"]
  n0 -->|e4| n1
  n1 -->|e5| n2
  n2 -->|Nf3| n3
  n3 -->|Nc6| n4
  n4 -->|Bb5| n5
  n5 -->|a6| n6
  n6 -->|Ba4| n7
  n7 -->|Nf6| n8
  n8 -->|O-O| n9
  n9 -->|Be7| n10
  n10 -->|Re1| n11
  n11 -->|b5| n12
  n12 -->|Bb3| n13
  n13 -->|d6| n14
  n14 -->|c3| n15
  n15 -->|O-O| n16
  n16 -->|h3| n17
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... e5 | `1. e4 e5` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6` | `0844931a6ef4b9a0` | 6/93/1 | 14 | 탐색됨 |
| 3 | 2. Nf3 | `1. e4 e5 2. Nf3` | `rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -` | `d3207fec0612d89d` | 6/93/1 | 14 | 탐색됨 |
| 4 | 2... Nc6 | `1. e4 e5 2. Nf3 Nc6` | `r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -` | `78cda70e17837d9e` | 6/93/1 | 14 | 탐색됨 |
| 5 | 3. Bb5 | `1. e4 e5 2. Nf3 Nc6 3. Bb5` | `r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq -` | `4b1376a17217ee1d` | 5/94/1 | 14 | 탐색됨 |
| 6 | 3... a6 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6` | `r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq -` | `99e48752953716c1` | 8/92/0 | 14 | 탐색됨 |
| 7 | 4. Ba4 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4` | `r1bqkbnr/1ppp1ppp/p1n5/4p3/B3P3/5N2/PPPP1PPP/RNBQK2R b KQkq -` | `a8e7c91161416feb` | 7/93/0 | 14 | 탐색됨 |
| 8 | 4... Nf6 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6` | `r1bqkb1r/1ppp1ppp/p1n2n2/4p3/B3P3/5N2/PPPP1PPP/RNBQK2R w KQkq -` | `f309fde4ccbb2e7d` | 7/93/0 | 14 | 탐색됨 |
| 9 | 5. O-O | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O` | `r1bqkb1r/1ppp1ppp/p1n2n2/4p3/B3P3/5N2/PPPP1PPP/RNBQ1RK1 b kq -` | `8d7c86d0b048f56d` | 8/92/0 | 14 | 탐색됨 |
| 10 | 5... Be7 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7` | `r1bqk2r/1pppbppp/p1n2n2/4p3/B3P3/5N2/PPPP1PPP/RNBQ1RK1 w kq -` | `99b0f53f7ae359fc` | 4/95/1 | 14 | 탐색됨 |
| 11 | 6. Re1 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1` | `r1bqk2r/1pppbppp/p1n2n2/4p3/B3P3/5N2/PPPP1PPP/RNBQR1K1 b kq -` | `1d04fbb4fd4bf2e8` | 9/91/0 | 14 | 탐색됨 |
| 12 | 6... b5 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5` | `r1bqk2r/2ppbppp/p1n2n2/1p2p3/B3P3/5N2/PPPP1PPP/RNBQR1K1 w kq b6` | `7d0091a166e64fd5` | 7/93/0 | 14 | 탐색됨 |
| 13 | 7. Bb3 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3` | `r1bqk2r/2ppbppp/p1n2n2/1p2p3/4P3/1B3N2/PPPP1PPP/RNBQR1K1 b kq -` | `2dbc8cedfb46a637` | 6/93/1 | 14 | 탐색됨 |
| 14 | 7... d6 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6` | `r1bqk2r/2p1bppp/p1np1n2/1p2p3/4P3/1B3N2/PPPP1PPP/RNBQR1K1 w kq -` | `14061a8c293eef5a` | 7/93/0 | 14 | 탐색됨 |
| 15 | 8. c3 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6 8. c3` | `r1bqk2r/2p1bppp/p1np1n2/1p2p3/4P3/1BP2N2/PP1P1PPP/RNBQR1K1 b kq -` | `62dce214f94ee0dc` | 10/90/0 | 14 | 탐색됨 |
| 16 | 8... O-O | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6 8. c3 O-O` | `r1bq1rk1/2p1bppp/p1np1n2/1p2p3/4P3/1BP2N2/PP1P1PPP/RNBQR1K1 w - -` | `68740fa32c170937` | 5/94/1 | 14 | 탐색됨 |
| 17 | 9. h3 | `1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6 8. c3 O-O 9. h3` | `r1bq1rk1/2p1bppp/p1np1n2/1p2p3/4P3/1BP2N1P/PP1P1PP1/RNBQR1K1 b - -` | `8087d21deeb4c0c5` | 7/93/0 | 14 | 탐색됨 |
