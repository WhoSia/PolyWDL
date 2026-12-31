# Spot-check: commit-reveal and partial re-evaluation

Since 0.9.1. Instead of computing every shard three times, the maintainer
re-evaluates a small drawn part of each submission.

## Steps

```bash
# contributor, on a finished submission: open a PR with grid/commits/ only
python3 scripts/commit_submission.py commit grid/submissions/s0001.HANDLE.jsonl
# after it is merged: PR with the submission and grid/reveals/
python3 scripts/commit_submission.py reveal grid/submissions/s0001.HANDLE.jsonl

# maintainer
polywdl spot-check plan --root . --shard s0001 \
    --submission s0001.HANDLE.jsonl --seed "$(openssl rand -hex 32)" -o tasks.jsonl
python3 scripts/spot_recheck.py tasks.jsonl --shard s0001 \
    --engine /path/to/stockfish --contributor MAINTAINER --run
polywdl spot-check verify --root . --shard s0001
python3 scripts/verify_shard.py grid/submissions/s0001.HANDLE.jsonl --receipt
polywdl build-book --shards . --require-spot-check -o book.bin
```

## What is drawn

- `commitment = SHA-256(nonce "\n" file)`, fixed before the seed exists.
- Plies 0-9, 10-19 and 20+ are strata; each gets `ceil(epsilon * size)`
  positions (`--epsilon`, default 0.02, minimum 0.01), ordered by
  `SHA-256(seed:shard:commitment:key)`.
- Every suspicious position: a mate in the two best lines, best minus second
  `>= --gap-cp` (150), or `|best| >= --blunder-cp` (150).

Each drawn position is computed once more (quorum 2). Moves, scores, WDL,
depth and nodes must be equal. Another binary, another hash size or more than
one thread is inconclusive, never a pass.

## What the builder does

It does not trust a stored verdict: it repeats the draw from the plan in
`grid/spot_checks/<shard>.json` and compares `<shard>.jsonl`. A shard with a
mismatch, a broken commitment or a damaged receipt or file is quarantined: left
out, printed and listed in `sources.quarantined`. No file is moved or deleted.
Unaudited and inconclusive shards are built unless `--require-spot-check`.
Counts are in `sources.spot_check`.

## What this does not catch

- A forger who changes a few values that stay unremarkable. With 400 positions
  and 9 random draws, the chance to hit one of `k` such changes is about 2% for
  `k = 1`, 21% for 10, 62% for 40 and 93% for 100. It deters bulk fabrication,
  not targeted poisoning.
- Ordering. The tool cannot see whether the commit was public before the seed
  was chosen; the maintainer's git history has to show it.
- Files under `grid/spot_checks/`, `grid/verified/` and `grid/failed/` are
  trusted. Reject any pull request that touches them.
- Without `--quarantine-contributor`, one failed shard does not mark the
  contributor's other shards.

## One failure, all shards of that handle

Since 0.9.2, `--quarantine-contributor` (off by default) leaves out every shard
of a handle with a mismatch, in all `--shards` roots. A mismatch is one found
in this build or recorded by `spot-check verify` in
`grid/failed/<shard>.<handle>.json`, which stays when the plan files are deleted
to hand the shard to someone else. Delete that file to lift a ban. Incomplete
and inconclusive audits ban nobody. Handles compare without case, and each
record must name the handle of its file.

A handle is self-chosen: a forger can return under another one, or submit under
someone else's to get it banned. Match it to the pull request's author.

## If `--require-spot-check` becomes the default

It is still opt-in. As the default it would mean:

- A shard without a passed audit is not built. A grid with no audit at all
  fails with `no verified record to build from`.
- Each shard needs a commit, a reveal, a plan, a recheck and a verify. A shard
  submitted without a commit cannot be planned until one is made; a commit
  made afterwards by the submitter proves nothing about the order.
- A recheck needs the submitter's binary, hash size and one thread. A Windows
  submission rechecked with the Linux build is inconclusive, so it never
  passes. Exact equality across platforms has not been measured.
- The maintainer's engine time grows with the number of shards.
- Scripts that call `build-book --shards` without audits stop working, and
  there is no opt-out flag yet. Add one before switching.

## Measured

Stockfish 16, depth 14, Threads 1, one machine: every drawn value of a
60-position shard was reproduced exactly (two seeds). On 400 random opening
seeds, 5.5% were suspicious (11 by gap, 12 by score, one by both). Stockfish 19,
other machines and other platform builds have not been checked.
