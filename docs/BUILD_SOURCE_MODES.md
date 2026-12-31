# `build-book` source modes

Since 0.7.0 `build-book` can read verified shards of the compute grid.

```bash
polywdl build-book --shards . -o book.bin
polywdl build-book --shards . --source-mode pinned-plus-lichess-prior -o book.bin
```

`--shards <ROOT>` is a directory holding `tasks/shards/` and `grid/`. It can be
repeated, and cannot be combined with an input JSONL. Plain Lichess JSONL input
works as before.

| `--source-mode` | positions used |
|---|---|
| `pinned-only` (default) | `pinned_sf` from verified shards |
| `pinned-plus-lichess-prior` | the same, plus `grid/priors/*.jsonl` for keys without a pinned record |

## What is read

- A submission is read only through its receipt in `grid/verified/`. The
  builder checks the manifest, task file and submission hashes, then every
  record again (fields, key, legal moves, engine pin, depth, line count).
  Since 0.9.1 a shard with a mismatch is quarantined, not built, and the
  other shards go on. See `docs/SPOT_CHECK.md`.
- Submissions without a receipt are not opened. They are only counted.
- All roots must pin the same engine name and version, or the build stops.

## Priority

1. `pinned_sf` always wins over `lichess_cloud` for the same key.
2. Among `pinned_sf` records: higher `depth`, then higher `nodes`, then the
   lexicographically smallest record line. Root order does not matter.
3. A prior is used only with `depth >= lichess_min_depth` and
   `min(lichess_min_mpv, legal moves)` distinct lines (manifest values, 14 and
   5 by default; the largest across roots). Others are skipped and counted.
   A damaged prior file stops the build.
4. Among usable priors of one key the order of rule 2 applies, with unknown
   `nodes` ranked as 0.

## Output

The `.bin` stays plain Polyglot. The manifest, and the sidecar with `--sidecar`,
get a `sources` object: mode, pinned engine, positions per source and skip
counts. `--selected-out <FILE>` writes the chosen records verbatim, so unknown
values stay `null`.

For weighting only `move`, `cp`/`mate`, `depth` and `nodes / 1000` are used.
Unknown `nodes` count as 0 knodes, so `--min-knodes` drops those priors.
`eval_wdl` is not used.

## Limits

- A receipt shows that `verify_shard.py --strict-engine` passed on someone's
  machine. It is not signed and does not prove the engine really ran.
- One receipt per shard per root: a second submission for a shard is compared
  only when it sits in another root.
