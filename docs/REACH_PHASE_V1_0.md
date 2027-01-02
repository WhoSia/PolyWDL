# Reach-phase planning (v1.0): three lanes, successive halving, endgame tunnel

`plan-doe` ranks the whole frontier by one score. On the deep-50 master that
score stayed in the middlegame: every cycle spent its budget on shallow
middlegame branches, no frontier position ever had `<= 12` pieces (so
`--endgame-boost` never fired), there was no phase statistic to see this, the
book was rebuilt every cycle, and a broken merge could overwrite the master.
This guide describes the v1.0 additions:

- `polywdl plan-lanes` — log reach, sharpness, phases, the endgame tunnel and
  three task lanes (`opening`, `middlegame`, `endgame`).
- `scripts/auto_frontier.py --policy reach-phase` — a 3-lane budget split,
  2-stage depth (screen then promote), a rolling `master.bak`, a build policy
  and phase statistics in `state.json`.

The default `plan-doe`, `build-book` and `--policy legacy` behaviour is
unchanged; `tests/reach_phase.rs` pins the default output hashes.

## `polywdl plan-lanes`

```sh
polywdl plan-lanes master.jsonl --out lanes.json --summary lanes.summary.json \
    --mode freq-novelty --freq gm.freq.jsonl \
    --max-ply 50 --endgame-pieces 12 --endgame-max-ply 120 --endgame-boost 2.0 \
    --gap-scale 1.0 --tunnel-anchors 8 --tunnel-beam 2 --tunnel-min-depth 0 \
    --max-tasks 500
```

It reads the eval master JSONL and runs the v0.9 DAG expansion (same
`--mode`, `--freq`, `--alpha`, `--lambda`, `--depth`, `--multipv` and ply-rule
flags as `plan-doe`), then adds:

| Flag | Default | Meaning |
|---|---:|---|
| `--gap-scale` | 1.0 | scale (WDL `u` points) of `sharp = 1/(1+gap/scale)` |
| `--tunnel-anchors` | 8 | highest-reach middlegame nodes to tunnel from |
| `--tunnel-beam` | 2 | tunnel beam width (paths kept per ply) |
| `--tunnel-min-depth` | 0 | records shallower than this become re-evaluation tasks (0 = off) |
| `--tunnel-max-steps` | 128 | tunnel step cap from one anchor |
| `--tunnel-max-tasks` | 0 | tunnel task cap over all anchors (0 = no cap) |
| `--max-tasks` | 500 | most tasks kept in each lane list |

### Reach in log space

`R(s)` is the book reach probability: the sum over every book path from the
start position of the product of the kept-move probabilities `q(m|p) =
weight / quant_sum` (the WDL softmax of `weighting.rs`). `plan-lanes` merges
paths with `log_sum_exp` while walking the DAG in `(ply, key)` order, so
`log_r(s) = ln R(s)` stays finite for a deep node whose linear product
underflows to 0 (`log_reach` in `src/reach.rs`).

### Gap, sharpness and the reach x sharpness score

`gap(s)` is `u(top1) - u(top2)` of the position's stored eval record in WDL
expected-score points (`u = 100 * (W + D/2)`, SF19 model); `None` for a
single-candidate (forced) move. A small gap is a sharp contest:

```text
sharp(s) = 1 / (1 + gap(s) / gap_scale)      # 0 for a forced move
score(s) = ln R(s) + ln sharp(s)             # -inf when sharp is 0
```

For a pending (unevaluated) task the gap of its **parent** — the evaluated
position whose kept move created it — is used: the decision that produced the
child was sharp or forced.

### Phases

`Phase::classify(ply, pieces, endgame_pieces)` checks material first, then ply:

| Phase | Rule |
|---|---|
| `endgame` | `pieces <= endgame_pieces` (default 12) |
| `opening` | otherwise, `ply <= 24` |
| `middlegame` | otherwise |

The summary counts every unique DAG node by phase (`phase_counts`), and
reports `min_pieces` and `max_ply_seen`. `min_pieces` also takes the tunnel
tasks, which lie past the DAG's `max_ply` cap, so it keeps moving (15 → 14 →
… → 12) as the tunnel walks down to the endgame.

### Endgame tunnel

The tunnel is a beam descent from a high-reach **anchor** — an evaluated
middlegame node (`ply > 24`, `pieces > endgame_pieces`), highest `log_r`
first:

1. Children of a node are the kept weighted moves, ordered **capture first**
   (the move lowers the piece count), then higher weight (the top PV), then
   lower move code.
2. The beam keeps the `--tunnel-beam` lowest-material paths of each ply.
3. A path reaching `pieces <= endgame_pieces` wins: `reached: true`, and
   `path` is that FEN chain.
4. A position **not in the master** stops its path. A position whose record is
   shallower than `--tunnel-min-depth` also stops (reason `shallow`: a
   re-evaluation candidate). The deepest blocked positions, at most `beam`,
   become the tunnel `tasks`. Anchors share paths, so a blocked position that
   another anchor's tunnel already emitted is kept once: the endgame lane and
   `tunnels.tasks` count distinct positions, and one cycle walks one ply
   further along each of them.
5. Positions already in the master are walked through (`in_master`), never
   re-tasked unless shallow.

### Output

`--out PLAN.json` (`polywdl.lanes.v1`):

```json
{"schema":"polywdl.lanes.v1","tool":"polywdl","version":"...",
 "summary":{...},
 "lanes":{"opening":[...],"middlegame":[...],"endgame":[...]},
 "tunnels":[{"anchor_key":"...","anchor_ply":25,"anchor_pieces":19,
             "anchor_log_r":-8.5,"reached":true,
             "path":[{"key":"...","fen":"...","ply":25,"pieces":19,
                      "mv":null,"capture":false,"log_r":-8.5}],
             "tasks":[{"key":"...","fen":"...","ply":36,"pieces":13,
                       "reason":"missing","log_r":-12.8}]}]}
```

One lane task: `key` (16 hex, same as `plan-doe --tasks`), `fen`, `ply`,
`pieces`, `phase`, `lane`, `source` (`frontier` | `tunnel` | `shallow`),
`log_r`, `r`, `gap_u`, `sharpness`, `score`, `priority` (the `plan-doe`
score), `anchor_key`.

Lane order:

- **opening** — frontier tasks with `ply <= 24`, by `plan-doe` priority
  (frequency/novelty weighted when `--mode freq-novelty`).
- **middlegame** — frontier tasks `ply > 24` and `pieces > endgame_pieces`,
  by `score` (reach x sharpness).
- **endgame** — tunnel tasks first (anchor reach order), then endgame
  frontier tasks by priority.

`--summary SUMMARY.json` is the same `summary` object with `params`:

```json
{"phase_counts":{"opening":48,"middlegame":25,"endgame":21},
 "min_pieces":11,"max_ply_seen":47,"nodes":94,"evaluated":47,
 "pending_tasks":47,"lane_counts":{"opening":23,"middlegame":13,"endgame":11},
 "tunnels":{"anchors":3,"reached":3,"tasks":0},
 "max_ply":50,"endgame_pieces":12,"gap_scale":1.0,
 "tunnel_anchors":3,"tunnel_beam":2,"tunnel_min_depth":0}
```

## `auto_frontier.py --policy reach-phase`

`--policy legacy` (the default) is the v0.9.8 loop: `plan-doe --mode
freq-novelty`, one depth, rebuild every cycle. `--policy reach-phase` runs
one `plan-lanes` per cycle and then:

### 3-lane budget

| Lane | Share | MultiPV | Depth |
|---|---:|---:|---|
| `opening` | 60 % | 5 | `--deep-depth` |
| `middlegame` | 25 % | 3 | `--screen-depth`, then promote |
| `endgame` (tunnel tasks first) | 15 % | 2 | `--deep-depth` |

`allocate_budget` splits the cycle `limit` (the same adaptive limit as the
legacy loop) by share, never gives a lane more than its task count, and hands
every unused part to the lanes that still have tasks (largest remainder
first, lane order on ties) — no budget is wasted while any task remains.

### 2-stage depth (successive halving)

A middlegame task is first evaluated at `--screen-depth` (default 10). The
top `--promote-ratio` share of the screened tasks by plan `score` (ceiling,
at least one) is evaluated again at `--deep-depth` (default 16). `merge-evals`
keeps the deepest record per key, so the promotion replaces the screen record.
Opening and tunnel tasks are few and high value, so they go straight to the
deep depth. `--screen-depth 0` is the single depth mode: every lane at
`--deep-depth`, no promotion.

### Safety and cost

- **`master.bak`** — before `master` is replaced, the current master is
  copied to `master.bak` (one rolling backup). A staged merge shorter than the
  master is refused (a merge only adds or replaces records), and the backup
  is restored if the replace fails. A Windows lock on the file (`WinError`
  5/32/33, `EACCES`/`EBUSY`/`EPERM`) is retried up to 8 times with
  0.25–4 s backoff (`replace_retry`) instead of ending the loop.
- **Build policy** — `--build-every-new` (default 200 new positions) and
  `--build-every-cycles` (default 5) avoid a full `build-book` every cycle.
  When the loop stops (stop file, cycle cap, evaluation budget, empty
  frontier) a dirty master is always built: the final `.bin` is never stale.
- **Quiet console** — plan/build stdout is captured per cycle
  (`cycleNNNN/plan.stdout`, `build.log`); only the last line is printed.

### `state.json`

Alongside `cycles`, `total_evals` and `limit`:

| Key | Meaning |
|---|---|
| `phase_counts` | DAG nodes by phase of the last plan |
| `min_pieces`, `max_ply_seen` | lightest material (DAG nodes + tunnel tasks) / depth bound of the last plan |
| `lane_allocs`, `lane_counts` | tasks granted per lane / available per lane |
| `tunnels` | anchors, reached, distinct tunnel tasks of the last plan |
| `promoted`, `promoted_last` | cumulative / last-cycle promoted middlegame tasks |
| `last_build_evals` | master positions at the last `build-book` |
| `evals_since_build`, `cycles_since_build` | build counters |
| `cycle_history` | last 20 cycle summaries (alloc, evaluated, new, promoted, built, phases) |

## Run it on the laptop (Windows PowerShell)

Verified laptop paths (resolve to the same paths on that machine):
`$env:USERPROFILE\Documents\PolyWDL_DATA\PolyWDL` (repo),
`$env:USERPROFILE\Documents\PolyWDL_DATA\gm.freq.jsonl` (frequency table) and
Stockfish 19 at
`$env:LOCALAPPDATA\Programs\LucasChessR\bin\OS\win32\Engines\stockfish\stockfish-windows-x86-64-universal.exe`
(windows SHA-256 pin `45bc8e49…` in `profiles/engine_pins.json`). The snippet
checks that path first, then searches `LucasChessR` and the profile for
`stockfish*.exe` and verifies the pin, and finds the master eval JSONL as the
largest non-frequency `*.jsonl` under the data root (override `$Master`
explicitly if that is not it). Paste the whole block:

```powershell
$ErrorActionPreference = 'Stop'
$Data = Join-Path $env:USERPROFILE 'Documents\PolyWDL_DATA'
$Repo = Join-Path $Data 'PolyWDL'
$Freq = Join-Path $Data 'gm.freq.jsonl'
$Pin  = (Get-Content (Join-Path $Repo 'profiles\engine_pins.json') -Raw | ConvertFrom-Json).sha256.windows

# 1) Stockfish 19: known path first, then a recursive search + SHA-256 pin check
$sfCandidates = @(
    (Join-Path $env:LOCALAPPDATA 'Programs\LucasChessR\bin\OS\win32\Engines\stockfish\stockfish-windows-x86-64-universal.exe')
)
foreach ($root in @((Join-Path $env:LOCALAPPDATA 'Programs\LucasChessR'), $env:USERPROFILE)) {
    if (Test-Path -LiteralPath $root) {
        $sfCandidates += Get-ChildItem -LiteralPath $root -Recurse -Filter 'stockfish*.exe' -ErrorAction SilentlyContinue |
            Sort-Object FullName | ForEach-Object { $_.FullName }
    }
}
$Sf = $sfCandidates | Where-Object { $_ -and (Test-Path -LiteralPath $_ -PathType Leaf) } | Get-Unique |
    Where-Object { (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash.ToLowerInvariant() -eq $Pin } |
    Select-Object -First 1
if (-not $Sf) { throw "Stockfish 19 (windows pin $Pin) not found: print `$sfCandidates" }
Write-Host "stockfish: $Sf"

# 2) master eval JSONL: the largest non-frequency *.jsonl under the data root
$Master = Get-ChildItem -LiteralPath $Data -Recurse -Filter '*.jsonl' |
    Where-Object { $_.Name -notmatch 'freq' -and $_.Name -notmatch 'engine' } |
    Sort-Object Length -Descending | Select-Object -First 1 -ExpandProperty FullName
Write-Host "master: $Master  (set `$Master = '...' first to override)"

# 3) build the CLI if needed, then run the reach-phase loop
if (-not (Test-Path (Join-Path $Repo 'target\release\polywdl.exe'))) {
    Push-Location $Repo; cargo build --release --locked; Pop-Location
}
& python (Join-Path $Repo 'scripts\auto_frontier.py') --policy reach-phase `
    --master $Master --freq $Freq --work (Join-Path $Data 'reach_work') `
    --book (Join-Path $Data 'polywdl_reach_phase.bin') `
    --bin (Join-Path $Repo 'target\release\polywdl.exe') --stockfish $Sf `
    --limit 40 --screen-depth 10 --deep-depth 16 --promote-ratio 0.2 `
    --tunnel-anchors 8 --tunnel-beam 2 --threads 2 --hash 64 `
    --stop-file (Join-Path $Data 'STOP_POLYWDL')
```

Stop after the current cycle with `New-Item (Join-Path $Data 'STOP_POLYWDL')`
(or Ctrl+C; the state is resumable — rerun the same command). Remove the stop
file before the next run.

## Tests

- Rust: `cargo test` — `src/reach.rs` unit tests (log reach, gap/sharpness,
  phase classification, tunnel capture-first descent from the real FEN chain
  in `fixtures/capture_line.tsv`, tunnel tasks, shallow re-evaluation,
  `plan_lanes` lanes/phases) and `tests/reach_phase.rs` (`plan-lanes` CLI,
  default `build-book`/`plan-doe` output hashes unchanged).
- Python: `python3 -m pytest -q scripts` — `scripts/test_reach_phase.py`
  covers budget allocation, redistribution, promotion ratio, depth staging,
  build policy, `.bak` rotation/restore, state resume, plus a **mock-engine**
  end-to-end run of 3 cycles (`mock_uci_engine.py`, not Stockfish).
