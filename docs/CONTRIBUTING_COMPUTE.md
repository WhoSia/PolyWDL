# Contributing compute (zero-server grid)

**Status: design and tools only.** No shard manifest is published, no engine is
pinned, no CI job exists and nobody has contributed yet.

## Hard invariants

- **(a) No duplicated work.** `scripts/plan_shards.py` splits the seed queue in
  (ECO, ply, key) order into shards of 201-400 positions (one shard if the queue
  is smaller). A manifest is never regenerated in place. Shard states:
  `unclaimed -> claimed -> submitted -> verified`; a claim expires after 48 h.
- **(b) Sources stay apart.** Every record has `source`: `pinned_sf` or
  `lichess_cloud`. A `lichess_cloud` record is only a prior or fallback, only
  with `depth >= 14` and 5 PV lines (all legal moves if fewer), and never
  replaces a `pinned_sf` record.
- **(c) Honest metadata.** `pinned_sf` records carry engine name, version,
  SHA-256, depth, MultiPV, nodes, hash, threads, FEN, per-line WDL, timestamp.
  Engine versions are never mixed (`--strict-engine` is the default).
- **(d) Opt-in only.** No background run, hidden install, telemetry, download
  or automatic start of an external binary. The worker needs `--threads`,
  `--max-minutes`, `--max-shards`, starts nothing without `--run`, and resumes
  after Ctrl+C.
- **(e) Contamination defence.** Append-only JSONL pull requests, the verifier,
  and a random spot-check. Hidden canaries alone are not enough in an open
  repository.

## For contributors

```sh
pip install chess jsonschema
python3 scripts/worker_stub.py --contributor HANDLE --engine /path/to/stockfish \
    --threads 1 --max-minutes 30 --max-shards 1          # dry run
# add --run to start
```

The engine file must have a SHA-256 listed in the manifest. A finished shard is
moved to `grid/submissions/`; open a pull request with that file and your claim
in `grid/claims/`. `--max-minutes` is checked between positions, so the last
search can run past it. Use `--threads 1` so your values can be reproduced.

Claims are advisory: without a server, others see a claim only after it is
merged. Two people can compute one shard; that wastes time but corrupts nothing.

## For the maintainer

1. Reject a pull request that edits or deletes an existing submission
   (`git diff --diff-filter=MD --name-only main -- grid/submissions` is empty).
2. `python3 scripts/verify_shard.py grid/submissions/<file>`.
3. Spot-check (`docs/SPOT_CHECK.md`). Only then run step 2 again with `--receipt`.
4. `python3 scripts/render_progress.py`.

A receipt is a statement by whoever wrote it, not proof. Accept receipts only
from the maintainer. "Verified" does not mean CI verified: there is no workflow.

## Spot-check

Automated since 0.9.1: see `docs/SPOT_CHECK.md`. Contributors commit to a
finished file before the maintainer draws the positions to re-evaluate.
