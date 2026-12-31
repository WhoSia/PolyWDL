# MultiPV 5 / 8 / 10 on the 207-position fixture

Reproduce: `python3 scripts/compare_multipv.py fixtures/openings_sample.tsv --work <DIR>`

Each column uses the same N for the engine search and for `build-book`.
Stockfish 16, depth 14, Threads 1, Hash 128, one run each, 2-core cloud machine.

| | MultiPV 5 | MultiPV 8 | MultiPV 10 |
|---|---|---|---|
| seeds in book (of 207) | 67 | 82 | 93 |
| lost: `not_in_pv` (outside MultiPV) | 119 | 95 | 66 |
| lost: `cutoff` | 21 | 30 | 48 |
| book entries | 311 | 537 | 729 |
| moves cut in book positions | 24 | 113 | 189 |
| of which Δu only / Δcp only / both | 23 / 0 / 1 | 111 / 0 / 2 | 187 / 0 / 2 |
| runner wall time, s | 145.6 | 219.3 | 260.5 |
| engine knodes | 87,167 | 132,371 | 160,174 |

"Cut" means removed by `Δu <= 5 AND Δcp <= 150`; it is not proof of a blunder.

## Limits

- 35 opening lines, including gambits: the fixture is not representative.
- Stockfish 16, while the weights use the SF19 WDL model.
- Depth 14 only; a larger MultiPV also changes the scores of the top moves.
- Reuse of Lichess records was not measured. A larger N requires more PV lines,
  so fewer records may qualify and the Stockfish queue may grow.

## Advice (the default stays MultiPV = 5)

If seed coverage is the goal, MultiPV 8 is the first candidate to re-test
(+15 seeds for about 1.5x the search). 10 adds 11 more. Decide after an SF19 run
on a wider sample, together with a measurement of Lichess reuse.
