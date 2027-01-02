# Join the deep-50 wave (second machine)

*Status: the steps below use commands that exist in this repository. The intake
folder and the sha256 publication are proposals, not yet in place.*

The wave loop computes Stockfish 19 evaluations for the frontier positions of the
book, appends them to one master file and builds the `.bin`. Another machine can
compute part of a wave and hand the result back. Nothing is automatic: the
maintainer merges what arrives.

## What you need

- Stockfish 19 whose SHA-256 matches `profiles/engine_pins.json`. Other engines
  are refused by the strict-engine default.
- The maintainer's master evaluation file and frequency table, with the sha256 the
  maintainer publishes. Without the same inputs your frontier will differ.
- `cargo build --release` in this repository.

## Run a slice (PowerShell)

```powershell
# 1) the same frontier the maintainer plans (deterministic for identical inputs)
.\target\release\polywdl.exe plan-doe .\master.jsonl --profile tier-s --max-ply 50 `
    --max-evals 100000 --max-tasks 3000 --mode freq-novelty --freq .\gm.freq.jsonl `
    --tasks .\tasks.jsonl --summary .\plan.json
python .\scripts\frontier_todo.py .\tasks.jsonl -o .\todo.jsonl --max-ply 50

# 2) evaluate a slice (one thread keeps the values reproducible)
python .\scripts\run_stockfish_todo.py .\todo.jsonl -o .\my_wave.jsonl `
    --engine "C:\path\to\stockfish.exe" --threads 1 --hash 256 --limit 300

# 3) check your file before you send it
.\target\release\polywdl.exe check-evals .\my_wave.jsonl --min-depth 14
```

`check-evals` reports lines, rejected lines, duplicate positions, the depth range,
and how many positions have 7 pieces or fewer. Send the file unchanged, with the
engine name and SHA-256 that produced it.

## Merge (maintainer)

```powershell
.\target\release\polywdl.exe merge-evals -o .\master.jsonl .\master.jsonl .\incoming\*.jsonl
.\target\release\polywdl.exe build-book .\master.jsonl -o .\book.bin --profile tier-s --max-ply 50
```

`build-book` keeps the **first** record for each position key. `merge-evals` keeps
the **deepest** record per key (an equal depth keeps the earlier record), so run
it before `build-book`. Appending a deeper file after the master does not replace
the shallower record.

## Endgames: what is and is not possible

- A `.bin` can hold endgame positions, but a complete 7-piece book is far too
  large (see `docs/SYZYGY_AND_POLYGLOT_BIN_20270101.md`). Exact 7-piece results
  come from Syzygy tablebases at run time, not from the book.
- The current master has no position with 7 pieces or fewer: its smallest
  position has 15 pieces (`check-evals` reports this). The frontier stops at
  ply 50 and reaches the middlegame, not the endgame.
- `plan-doe --endgame-pieces N --endgame-boost B` raises the priority of
  positions with at most `N` pieces. It only changes the order of positions the
  planner already reaches. Raising `--max-ply` is the lever that brings endgames
  into the tree, and it costs far more evaluations.

## Trust

A record is a claim by whoever computed it. The maintainer re-checks a sample
with `scripts/spot_recheck.py` (see `docs/SPOT_CHECK.md`) before a wave is
published. Keep the engine name, version and SHA-256 with every file.
