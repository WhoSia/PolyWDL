# Najdorf 6.f3

출처: `fixtures/classical_lines.tsv` (Najdorf 6.f3) · 평가: `laptop_deep40_master.jsonl`. 점선 = 평가 없음(미탐색).

```mermaid
graph TD
  n0["시작 국면<br/><b>시작</b><br/>PGN -<br/>FEN rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -<br/>Polyglot 463b96181691fc9c<br/>W/D/L 4/95/1% · d14"]
  n1["<b>1. e4</b><br/>PGN 1. e4<br/>FEN rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3<br/>Polyglot 823c9b50fd114196<br/>W/D/L 6/93/1% · d14"]
  n2["<b>1... c5</b><br/>PGN 1. e4 c5<br/>FEN rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6<br/>Polyglot 644d4afe02564aeb<br/>W/D/L 5/94/1% · d14"]
  n3["<b>2. Nf3</b><br/>PGN 1. e4 c5 2. Nf3<br/>FEN rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -<br/>Polyglot bf29a6086ab02bd6<br/>W/D/L 8/92/0% · d14"]
  n4["<b>2... d6</b><br/>PGN 1. e4 c5 2. Nf3 d6<br/>FEN rnbqkbnr/pp2pppp/3p4/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -<br/>Polyglot 86933069b8c862bb<br/>W/D/L 8/92/0% · d14"]
  n5["<b>3. d4</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4<br/>FEN rnbqkbnr/pp2pppp/3p4/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq d3<br/>Polyglot 43a61fc3a9014ff9<br/>W/D/L 5/94/1% · d14"]
  n6["<b>3... cxd4</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4<br/>FEN rnbqkbnr/pp2pppp/3p4/8/3pP3/5N2/PPP2PPP/RNBQKB1R w KQkq -<br/>Polyglot 1cb8a5f6d4f5263f<br/>W/D/L 9/91/0% · d14"]
  n7["<b>4. Nxd4</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4<br/>FEN rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R b KQkq -<br/>Polyglot 7b2cf8abc5c4b411<br/>W/D/L 8/92/0% · d14"]
  n8["<b>4... Nf6</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6<br/>FEN rnbqkb1r/pp2pppp/3p1n2/8/3NP3/8/PPP2PPP/RNBQKB1R w KQkq -<br/>Polyglot 20c2cc5e683ef587<br/>W/D/L 6/94/0% · d14"]
  n9["<b>5. Nc3</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3<br/>FEN rnbqkb1r/pp2pppp/3p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R b KQkq -<br/>Polyglot db55d4fcaadc775e<br/>W/D/L 7/93/0% · d14"]
  n10["<b>5... a6</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6<br/>FEN rnbqkb1r/1p2pppp/p2p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R w KQkq -<br/>Polyglot 09a2250f4dfc8f82<br/>W/D/L 8/92/0% · d14"]
  n11["<b>6. f3</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3<br/>FEN rnbqkb1r/1p2pppp/p2p1n2/8/3NP3/2N2P2/PPP3PP/R1BQKB1R b KQkq -<br/>Polyglot 6713c33eed3660f3<br/>W/D/L 5/95/0% · d14"]
  n12["<b>6... e5</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3 e5<br/>FEN rnbqkb1r/1p3ppp/p2p1n2/4p3/3NP3/2N2P2/PPP3PP/R1BQKB1R w KQkq e6<br/>Polyglot ed6bcb747ed398c5<br/>W/D/L 7/93/0% · d14"]
  n13["<b>7. Nb3</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3 e5 7. Nb3<br/>FEN rnbqkb1r/1p3ppp/p2p1n2/4p3/4P3/1NN2P2/PPP3PP/R1BQKB1R b KQkq -<br/>Polyglot 791af3596fc45e0f<br/>W/D/L 6/94/0% · d14"]
  n14["<b>7... Be6</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3 e5 7. Nb3 Be6<br/>FEN rn1qkb1r/1p3ppp/p2pbn2/4p3/4P3/1NN2P2/PPP3PP/R1BQKB1R w KQkq -<br/>Polyglot 2da2618d27712507<br/>W/D/L 8/92/0% · d14"]
  n15["<b>8. Be3</b><br/>PGN 1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3 e5 7. Nb3 Be6 8. Be3<br/>FEN rn1qkb1r/1p3ppp/p2pbn2/4p3/4P3/1NN1BP2/PPP3PP/R2QKB1R b KQkq -<br/>Polyglot 5eaada61a64b3e89<br/>W/D/L 4/95/1% · d14"]
  n0 -->|e4| n1
  n1 -->|c5| n2
  n2 -->|Nf3| n3
  n3 -->|d6| n4
  n4 -->|d4| n5
  n5 -->|cxd4| n6
  n6 -->|Nxd4| n7
  n7 -->|Nf6| n8
  n8 -->|Nc3| n9
  n9 -->|a6| n10
  n10 -->|f3| n11
  n11 -->|e5| n12
  n12 -->|Nb3| n13
  n13 -->|Be6| n14
  n14 -->|Be3| n15
```

| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |
|---|---|---|---|---|---|---|---|
| 1 | 1. e4 | `1. e4` | `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3` | `823c9b50fd114196` | 6/93/1 | 14 | 탐색됨 |
| 2 | 1... c5 | `1. e4 c5` | `rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6` | `644d4afe02564aeb` | 5/94/1 | 14 | 탐색됨 |
| 3 | 2. Nf3 | `1. e4 c5 2. Nf3` | `rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -` | `bf29a6086ab02bd6` | 8/92/0 | 14 | 탐색됨 |
| 4 | 2... d6 | `1. e4 c5 2. Nf3 d6` | `rnbqkbnr/pp2pppp/3p4/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -` | `86933069b8c862bb` | 8/92/0 | 14 | 탐색됨 |
| 5 | 3. d4 | `1. e4 c5 2. Nf3 d6 3. d4` | `rnbqkbnr/pp2pppp/3p4/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq d3` | `43a61fc3a9014ff9` | 5/94/1 | 14 | 탐색됨 |
| 6 | 3... cxd4 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4` | `rnbqkbnr/pp2pppp/3p4/8/3pP3/5N2/PPP2PPP/RNBQKB1R w KQkq -` | `1cb8a5f6d4f5263f` | 9/91/0 | 14 | 탐색됨 |
| 7 | 4. Nxd4 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4` | `rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R b KQkq -` | `7b2cf8abc5c4b411` | 8/92/0 | 14 | 탐색됨 |
| 8 | 4... Nf6 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6` | `rnbqkb1r/pp2pppp/3p1n2/8/3NP3/8/PPP2PPP/RNBQKB1R w KQkq -` | `20c2cc5e683ef587` | 6/94/0 | 14 | 탐색됨 |
| 9 | 5. Nc3 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3` | `rnbqkb1r/pp2pppp/3p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R b KQkq -` | `db55d4fcaadc775e` | 7/93/0 | 14 | 탐색됨 |
| 10 | 5... a6 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6` | `rnbqkb1r/1p2pppp/p2p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R w KQkq -` | `09a2250f4dfc8f82` | 8/92/0 | 14 | 탐색됨 |
| 11 | 6. f3 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3` | `rnbqkb1r/1p2pppp/p2p1n2/8/3NP3/2N2P2/PPP3PP/R1BQKB1R b KQkq -` | `6713c33eed3660f3` | 5/95/0 | 14 | 탐색됨 |
| 12 | 6... e5 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3 e5` | `rnbqkb1r/1p3ppp/p2p1n2/4p3/3NP3/2N2P2/PPP3PP/R1BQKB1R w KQkq e6` | `ed6bcb747ed398c5` | 7/93/0 | 14 | 탐색됨 |
| 13 | 7. Nb3 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3 e5 7. Nb3` | `rnbqkb1r/1p3ppp/p2p1n2/4p3/4P3/1NN2P2/PPP3PP/R1BQKB1R b KQkq -` | `791af3596fc45e0f` | 6/94/0 | 14 | 탐색됨 |
| 14 | 7... Be6 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3 e5 7. Nb3 Be6` | `rn1qkb1r/1p3ppp/p2pbn2/4p3/4P3/1NN2P2/PPP3PP/R1BQKB1R w KQkq -` | `2da2618d27712507` | 8/92/0 | 14 | 탐색됨 |
| 15 | 8. Be3 | `1. e4 c5 2. Nf3 d6 3. d4 cxd4 4. Nxd4 Nf6 5. Nc3 a6 6. f3 e5 7. Nb3 Be6 8. Be3` | `rn1qkb1r/1p3ppp/p2pbn2/4p3/4P3/1NN1BP2/PPP3PP/R2QKB1R b KQkq -` | `5eaada61a64b3e89` | 4/95/1 | 14 | 탐색됨 |
