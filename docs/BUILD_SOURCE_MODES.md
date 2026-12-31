# Design: `build-book` source modes

**Not implemented.** `build-book` today reads Lichess-schema JSONL and knows
nothing about sources. Verified shards cannot be fed to it directly yet.

## Flags

| flag | positions used |
|---|---|
| `--only-pinned` (default for shard input) | `pinned_sf` from verified shards |
| `--allow-lichess-prior` | the same, plus `lichess_cloud` for keys without a pinned record |

The flags exclude each other. Plain Lichess JSONL keeps today's behaviour.

## Rules

1. Shard records are read only if their receipt is valid.
2. `pinned_sf` always wins over `lichess_cloud` for the same key, whatever the
   depth and whatever the input order. So priors cannot rely on the current
   "first accepted record wins" rule: pinned input must be loaded first.
3. A prior needs `depth >= 14` and 5 lines (all legal moves if fewer).
4. Two engine names or versions among pinned records stop the build
   (`--strict-engine`, default).
5. The manifest and sidecar record positions per source and the pinned engine.
   The `.bin` stays plain Polyglot.
6. Conversion keeps `move`, `cp`/`mate`, `depth` and `nodes / 1000`. `eval_wdl`
   is not used for weights.

## Tests needed before it ships

Priority in both input orders, shallow prior rejected, mixed engine rejected,
missing or stale receipt, and the same `.bin` hash for the same inputs.
