# v0.9.5: `grid-audit` — preflight and post-build audit of grid roots

When the evaluation results of a grid root (for example the 18-shard Wave 2
frontier, `docs/WAVE2_18SHARDS_V0_9_4.md`) come back, `build-book --shards`
decides on its own which shards it admits. `polywdl grid-audit` shows that
decision before (and after) the merge:

```sh
polywdl grid-audit --shards grid --shards wave2_grid [--book book.bin]
```

It reads every root's manifest and task files, runs the same admission as
`build-book --shards` (`--source-mode`, `--require-spot-check`,
`--quarantine-contributor` and the tuning flags apply), and prints one line
per root — manifest shards, verification receipts, missing shards, quarantined
shards, task count, `ply` range and tasks at `ply >= max_ply` — plus a total.
A missing or quarantined shard, duplicate task keys across roots, a task at
the ply boundary (it can never add an entry, see v0.9.4) and an unverified
submission are listed as `problem:` lines and exit with status 2. A shard
whose positions are all outside the book is a `warning:` (zero yield).

With `--book <BOOK.bin>` it also:

- rebuilds the same records in memory and compares the SHA-256 with the book
  on disk (`reproducible=true|false`),
- reports per root how many task positions are book positions
  (`yield root N: hit/total`) and warns about each zero-yield shard.

Example — the Q300 Wave 1 grid (15 shards) and the Wave 2 frontier (18 shards)
of `docs/WAVE2_18SHARDS_V0_9_4.md` with their merged book:

```text
grid-audit: roots=2 mode=pinned-only engine=Stockfish 19 19 max_ply=30
root 0: shards=15 receipts=15 missing=0 quarantined=0 tasks=5573 ply=0..0 boundary=0
root 1: shards=18 receipts=18 missing=0 quarantined=0 tasks=6996 ply=2..29 boundary=0
total: tasks=12569 records=12569 positions=12569 duplicates=0 cross_root=0 unverified_submissions=0
book: bytes=641408 sha256=4be43092… reproducible=true rebuild_sha256=4be43092…
yield root 0: 2695/5573 (48.36%)
yield root 1: 6996/6996 (100.00%)
audit: problems=0 warnings=0
```

2,695 of the 5,573 Wave 1 positions are in the merged book (2,878 unreachable),
and every Wave 2 task is. The Wave 1 task files carry no `ply` field, so their
range is `0..0`. `build-book --shards`, the `.bin` format and its manifest are
unchanged.
