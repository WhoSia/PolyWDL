# Progress report

`python3 scripts/render_progress.py [--root DIR]` writes `grid/status.json`
(`polywdl.progress.v1`) and `grid/PROGRESS.md`. Both are derived files.

## State of a shard

The first rule that applies, counted per position:

1. `verified`: a receipt matches the current submission file and manifest.
2. `submitted`: a submission file exists (not checked).
3. `claimed`: a claim at most 48 h old. Claims dated more than 5 minutes in the
   future are ignored.
4. `unclaimed`.

Editing a submission or the manifest voids the receipt. No daemon expires
claims; the age is computed when the report is made.

`lichess_prior` is a separate count, not a state: positions with a
`lichess_cloud` record that passes the schema, `depth >= 14` and 5 lines. It
never counts as submitted or verified.

## status.json

| key | value |
|---|---|
| `generated_at` | UTC time of the report |
| `total` | positions per state and `lichess_prior` |
| `eco` | the same per ECO letter (`-` for tasks without an ECO code, e.g. frontier tasks) |
| `ply` | the same per seed ply |

In the bar, `#` is verified, `+` submitted, `-` claimed, `.` unclaimed.
Segments are rounded down.
