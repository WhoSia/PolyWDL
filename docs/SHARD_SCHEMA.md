# Shard schema

Machine-readable record schema: `schemas/eval_shard_v1.json`.

## Layout

| path | content |
|---|---|
| `tasks/shards/manifest.json` | engine pin, parameters, shard list with hashes |
| `tasks/shards/sNNNN.jsonl` | `key`, `fen`, `eco`, `ply` per task |
| `grid/claims/<shard>.<who>.json` | `shard_id`, `contributor`, `claimed_at` |
| `grid/submissions/<shard>.<who>.jsonl` | records, one per task |
| `grid/priors/*.jsonl` | `lichess_cloud` records |
| `grid/verified/<shard>.json` | receipt with submission and manifest SHA-256 |
| `grid/commits/`, `grid/reveals/` | commit-reveal of a submission |
| `grid/spot_checks/` | audit plan and re-evaluations, maintainer only |
| `grid/work/` | local checkpoints, not committed |

## Manifest

```sh
polywdl seed-openings a.tsv b.tsv c.tsv d.tsv e.tsv -o queue.jsonl
python3 scripts/plan_shards.py queue.jsonl --engine-name "Stockfish 19" \
    --engine-version 19 --engine-sha256 <HEX> --depth <N>
```

`engine.sha256` is a list or a `{platform: hash}` map, so builds of one version
for several platforms can be pinned. `--engine-pins profiles/engine_pins.json`
replaces the three engine options with the official sf_19 Windows and Linux
binaries. Name and version must always match. Changing the pin of an existing
manifest voids its receipts.

## Record

| field | `pinned_sf` | `lichess_cloud` |
|---|---|---|
| `shard_id`, `contributor` | required | `null` allowed |
| `engine_name/version/sha256` | required | `null` (not published) |
| `nodes`, `hash_mb`, `threads` | required | `null` allowed |
| `key`, `fen`, `depth`, `multipv`, `timestamp` | required | required |
| `pvs[].move`, `cp` or `mate` | required | required |
| `pvs[].eval_wdl` | `[w, d, l]` permille | `null` (not published) |

Scores and WDL are White's point of view. `eval_wdl` is what the engine reported;
book weights are still computed by PolyWDL from `cp`. Moves are UCI with
standard castling (`e1g1`). Unknown values are `null`, never filled in.

## What the verifier rejects

Schema violations, a key that does not match the FEN, illegal or repeated moves,
a wrong line count, WDL not summing to 1000, a timestamp without a zone, a
changed task file, a position outside the shard, duplicates, missing positions,
a contributor that differs from the file name, `lichess_cloud` in a submission,
depth or MultiPV below the pin, and another engine name, version or binary.
`--no-strict-engine` skips only the engine checks and cannot write a receipt.
