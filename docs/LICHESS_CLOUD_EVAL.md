# Lichess cloud eval and dump filter

Two ways to get Lichess evaluations. Both write the eval-record schema
(`fen`, `evals[{pvs, knodes, depth}]`). Both label their output
`sf_ver: lichess_cloud_mixed`, so they are never mixed with `sf_19` records.

## Small lookups: `fetch_lichess_cloud_eval.py`

- `GET https://lichess.org/api/cloud-eval?fen=<FEN>&multiPv=<N>`.
- Each answer is cached once in `data/lichess_cloud_cache.jsonl` (ignored by git),
  keyed by the Polyglot key. A cached position is never requested again.
- 429 honours `Retry-After`; 5xx and network errors back off 2 s, 4 s, ... up to 120 s.
  404 means the position is not in the cloud, and it is not cached.
- Every PV move is checked for legality before a record is written.
- Not verified here: the live rate limit. The default `--delay` is 1 s between requests.

## Bulk: `filter_lichess_eval_dump.py`

- The dump `lichess_db_eval.jsonl.zst` (about 22.6 GB) is streamed and never
  written out in full. Only lines whose first four FEN fields match a target are kept.
- A position can have several `evals`. The entry with the greatest `depth` is kept,
  not the first one.
- Read the dump with `--fen-file` only. Do not run it over a full download on a laptop
  without `zstandard` installed.

## Depth policy: `adaptive_depth.py` (adaptive-v2)

- A contested position (two candidates within 25 cp, or two Masters moves
  each at least 25 % of games) gets depth 18 (two moves) or 22 (three or more).
- A forced position (one legal move, or the best move 150 cp or more ahead)
  gets the base depth. With `--lower-forced` it gets base minus 4.
- Reference policy only. Scheduling uses the Rust `plan-adaptive` command
  (adaptive-v1, VOI depth ladder in `profiles/adaptive_profiles.json`). Nothing calls this file.
