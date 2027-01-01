# v0.9.4: the 18-shard Wave 2 frontier and the ply-30 boundary

After v0.9.3 (`plan-doe --tasks`) the 5,573-record server set has 6,996 pending
frontier positions. `plan_shards.py --keep-order` splits them into 18 shards
(6 × 388, 12 × 389 positions):

```sh
python3 scripts/plan_shards.py tasks.jsonl --root wave2_grid --keep-order \
    --engine-name "Stockfish 19" --engine-version 19 \
    --engine-sha256 45bc8e4969147db9c2eb533810637994619bff0eacc81ccfd9854394901bcbd0 \
    --depth 14 --multipv 5
```

(`--engine-pins profiles/engine_pins.json` writes the same task files with the
platform map form of `engine.sha256`; a grid consumer that expects a list of
hashes needs the `--engine-sha256` form above.)

- The tasks are in plan priority order: shard `s0001` holds the 388 highest
  priority positions, so a partial batch merges the best remaining moves first.
- Tasks span ply 2..29 (4 at ply 29); none is at `ply == max_ply` (30):
  `build-book` pass 2 stops before expanding depth 30, so such a position can
  never add an entry. v0.9.4 applies the same rule to the budget path:
  `plan-doe --max-evals` no longer lists a heap frontier node at ply 30.

## Measured with sf_19 (depth 14, MultiPV 5, 1 thread, Hash 128 MB)

All 18 shards evaluated (6,996 records), merged with the 5,573-record set
through `build-book --shards`:

| | records | book positions | entries |
|---|---:|---:|---:|
| first 15 shards (seed queue) | 5,573 | 2,585 | 10,036 |
| + 6,996 frontier records | 12,569 | **9,691** | **40,088** |

Every frontier task entered the book (0 missing, zero yield 0), and 110 of the
2,988 records that were unreachable in v0.9.3 became reachable through the new
positions (2,878 unreachable left). The book is 641,408 B (SHA-256
`4be43092…f3b9`), identical on a re-run and identical between the `--shards`
and the plain JSONL path; `audit_book.py --strict` passes (0 unreachable,
0 illegal, weights 152..65,000, weight-1 entries 0).

Partial batches (first 1, 3, 6, 9, 12, 15 shards) also lose nothing: every
evaluated task is in the book at every cut point (zero yield 0), and the
rescued count grows 10, 28, 75, 83, 95, 99, 110.

`render_progress.py` counts the ECO-less frontier tasks (`eco: ""`) in the `-`
bucket, so `grid/status.json` and `grid/PROGRESS.md` render for such a grid.
