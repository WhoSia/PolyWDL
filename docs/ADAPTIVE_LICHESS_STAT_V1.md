# Adaptive width and depth from Lichess statistics (`polywdl.adaptive.v1`)

The v0.10.0 `server-deep50-w66` book showed the cost of a fixed top-k cap. Built
with `tier-s` (`top_k: 2`, `cutoff_delta_u: 1.5`, MultiPV 5, depth 14) the book
holds only `e4` at the root, only `c5` / `e5` after `1. e4`, and at the Najdorf
`5...a6` only `h3` / `Nb3`: the main line `6. Bg5 e6 7. f4` is cut at move 6
while a rare `6. h3` sideline runs 13 plies deep. `1. d4`, `1. c4` and `1. Nf3`
do not exist in the book at all.

This guide describes the v0.11 additions that replace that cap:

- **Statistics cache** — Lichess Opening Explorer answers in an offline JSONL
  cache (`scripts/lichess_fetch.py`).
- **`polywdl plan-adaptive`** — per-position evaluation width (`MultiPV`) and
  depth from the value of information of the position, for any opening.
- **`polywdl history-append` / `history-materialize`** — the append-only
  `eval_history.jsonl` ledger: every evaluation pass is kept, server and laptop
  written into one ledger, with a multi-pass agreement report and a consensus
  view.
- **`profile adaptive`** — the recommended build profile: no top-k cap, no
  blunder cut, every PV line of every record kept (compressed only by the
  `u16` weight ratio).
- **`scripts/check_classical_coverage.py`** — the opening-coverage gate that
  turns the human chess-common-sense checklist into a build check.
- **Phase rules** — the opening/middlegame keeps the full sigmoid distribution;
  `pieces <= 7` is a tablebase answer (one exact move); the 8-piece bridge band
  searches for a forced capture down to the tablebase.

Everything is std-only Rust and Python 3 stdlib (`lichess_fetch.py`) or
python-chess (`check_classical_coverage.py`); the v0.2 default build, `plan-doe`
and `plan-lanes` are unchanged (`tests/reach_phase.rs` still pins their hashes).

## 1. What the book looked like: measured coverage

`scripts/check_classical_coverage.py` walks a 30-line classical suite
(`fixtures/classical_lines.tsv`: Sicilian Najdorf `6. Bg5 / Be3 / Be2 / f3 / h3`
and Dragon, Ruy Lopez, Italian, Scotch, Four Knights, Vienna, Caro-Kann,
French, Scandinavian, Pirc, Modern, Alekhine, QGD/QGA/Slav, Dutch, Queen's
Indian, King's Indian, Nimzo-Indian, English, Reti, King's Fianchetto,
Nimzo-Larsen, Bird, London) through the `.bin` and asks one question per ply:
is this move in the book at this position?

| Book (2027-01-02 assets) | lines fully covered | focus moves present | first miss kind |
|---|---:|---:|---|
| `server-deep50-w66` (tier-s, top-2) | **0 / 30** | 3 / 30 | every miss `move_missing` |
| `laptop_deep50` (rolling, no top-k, MultiPV 5) | **5 / 30** | 13 / 30 | 13 `position_absent`, 12 `move_missing` |

`w66` misses `c6`, `e6`, `d5`, `d6`, `g6` after `1. e4` (only `c5` 56 % and
`e5` 44 %), `6. Bg5` is absent, and 13 lines are empty from the first move
(`1. d4`, `1. c4`, `1. Nf3`, `1. g3`, `1. b3`, `1. f4` are not in the book).
The laptop book is wider (no cap) yet still misses `e6` / `d5` after `1. e4`
and `Nf6` / `f5` / `g3` / `b3` / `f4` at the root: its records were evaluated
with MultiPV 5, so the engine never returned those moves at all.

That is the difference between the two ways a move can be missing, and the gate
reports which one it is when it is given the eval JSONL the book was built from
(`--evals`):

- **`rebuild_recoverable`** — the eval record of the position already holds the
  move (another PV line), the build filter (top-k cap, Δu/Δcp cutoff or
  `--multipv`) dropped it. Rebuild with the adaptive profile and it is back:
  `polywdl build-book master.jsonl -o book.bin --profile adaptive --max-ply 50`
- **`needs_eval`** — the engine never returned that move (it was ranked below
  the MultiPV of the record). Only a new evaluation of that position brings it
  in: `polywdl plan-adaptive tasks.jsonl --stats lichess_stats.jsonl -o todo.jsonl`
  then `run_stockfish_todo.py todo.jsonl -o wave.jsonl ...`, append with
  `history-append`, rebuild.

Two silent cuts made the missing moves hard to see:

1. `build-book` keeps at most `--multipv` PV lines of a record (default **5**).
   A record holding 9 candidates lost 4 of them without a word. The `adaptive`
   profile sets `multipv: 0` — every PV line of the record is kept
   (`pv_limit(0) == usize::MAX`, pinned by a unit test).
2. `tier-s` / `tier-m` / `tier-l` cap the kept moves at 2 / 3 / 3
   (`profiles/tier_profiles.json`, `src/profile.rs`). They stay for
   reproduction only; the recommended build profile is `adaptive`.

### Run the gate

```sh
python3 scripts/check_classical_coverage.py BOOK.bin
python3 scripts/check_classical_coverage.py BOOK.bin --evals master.jsonl --json coverage.json
```

Exit status 0 only when every line of the suite is fully in the book (or no more
than `--max-missing N` lines are missing). It is the opening-coverage stage of
the build pipeline (§8) — not an optional extra.

## 2. Lichess statistics cache

### Explorer API (public, key-less)

`GET https://explorer.lichess.ovh/masters?fen=<FEN>&topGames=0&recentGames=0`
answers with games from the masters database:

```json
{"white":958331,"draws":1346565,"black":692516,
 "moves":[{"uci":"e2e4","san":"e4","averageRating":2390,
           "white":431551,"draws":610338,"black":326236,"game":null}],
 "topGames":[],"opening":null}
```

The rated-human endpoint is `/lichess` with `variant=standard` and optional
`speeds` / `ratings` filters; `topGames=0&recentGames=0` drops the game lists.
Checked on 2027-01-02: `/masters` answered 200 with the shape above
(start position: 2,997,412 games; after `1. e4` 1,368,125; Najdorf `5...a6`
134,173; after `6. Bg5` 27,803 with `e6` 21,945, `Nbd7` 5,195, `Nc6` 569);
`/lichess` answered **401 Authorization Required** from that network on that
day, so the cache script treats any HTTP error as a counted failure and keeps
going. No key is needed.

Lichess asks for gentle use: `scripts/lichess_fetch.py` sends one request at a
time, `--delay 1.1` s apart by default, and skips FENs already cached.

### Offline cache format (`polywdl.lichess_stats.v1`)

One JSON object per line, appended as answers arrive:

```json
{"schema":"polywdl.lichess_stats.v1","endpoint":"masters","fen":"rnbqkb1r/1p2pppp/p2p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R w KQkq - 0 5",
 "white":0,"draws":0,"black":0,"total":134173,
 "moves":[{"uci":"c1e3","san":"Be3","white":0,"draws":0,"black":0,"averageRating":0}],
 "fetched":"2027-01-02T10:15:00Z"}
```

The loader (`src/adaptive.rs`, `StatsTable`) also accepts an Explorer answer
verbatim (`white/draws/black` plus `moves:[{uci,white,draws,black}]`), the
`polywdl.freq.v1` shape (`total` and `moves:{uci:games}`) and a `key` instead of
a `fen`. The total of a position is its explicit `total`, else
`white+draws+black`, else the sum of its moves; the first record of a key wins;
`root_total` is the start position's total when the cache holds it, else the
largest total in the table.

```sh
python3 scripts/lichess_fetch.py tasks.jsonl -o lichess_stats.jsonl --endpoint masters
python3 scripts/lichess_fetch.py tasks.jsonl -o lichess_stats.jsonl --endpoint both --limit 500
```

## 3. The value-of-information plan

For a task position `s` (a `plan-doe --tasks` row, or any `{fen, ply?}` row):

```text
P_reach(s)   = total(s) / root_total          games reaching s / all games
max_share(s) = max over moves of games(m) / total(s)
k_practical  = number of moves with share >= min_share          (0.01)
Ambiguity(s) = 1 - max_share(s)                practical spread; 0 when unseen
VOI(s)       = P_reach(s) * Ambiguity(s)       expected value of an eval here
```

`VOI` is the budget-allocation score: it ranks the tasks (the plan is emitted
in VOI order) and picks the **evaluation width and depth** of each one.

### Width (`MultiPV`; the book keeps every evaluated line)

| Class | Rule | MultiPV |
|---|---|---:|
| `core` | `ply <= 16` (early game, always) or `P_reach >= 0.005` or `k_practical >= 5` | `clamp(k_practical + 1, early_min (4) in ply<=16, 8)` |
| `main` | otherwise, more than one practical move | `clamp(k_practical + 1, 2, 5)` |
| `rare` | unseen in the cache past ply 16, `P_reach < 0.0002`, or one practical move | 2 |
| `exact` | `pieces <= 7` | 1 (tablebase, §5) |

There is no top-k cap anywhere in the profile: the width is how many lines the
engine evaluates, and `build-book --profile adaptive` keeps all of them.
`early_min_multipv = 4` is the hard floor of the early game, so a fixed top-2
book cannot come back. At `1. e4` the masters answer lists 8 replies at 1 % or
more and the plan asks for `MultiPV 8`; at the Najdorf `5...a6` (10 played
moves, `6. Bg5` 20.7 % second) it asks for `MultiPV 8`; after `6. Bg5`
(3 replies: `e6`, `Nbd7`, `Nc6`) `MultiPV 4`.

### Depth (discrete VOI ladder)

```text
min_voi  0.20  0.05  0.01   0.002   0.0004   0.0
depth    20    18    16     14      12       10
```

A popular position with ambiguous replies gets depth 20 (the root 0.544,
`1. e4` 0.313); the Najdorf after `5...a6` 0.0298 → depth 16; after `6. Bg5`
0.00196 → depth 12 (slanted 79 % `e6`); a rare line or an unseen position →
depth 10. The ladder is the discretized argmax of `VOI(s) / Cost(depth)` with
`Cost(depth) ~ multipv * depth^2` (see the cost model below).

### Cost simulation on real masters data

A 144-position sample was fetched from `/masters` on 2027-01-02: the first
three levels of the tree from the start position (one + four + twenty +
fifty-seven positions at ply 2..6, 1 % share cutoff) plus 14-ply main-line
walks of the Najdorf `6. Bg5`, Ruy Lopez Closed, QGD and King's Indian
(`evidence`: run in the task folder, not committed).

| | positions | adaptive cost | flat `d14 x m5` | ratio |
|---|---:|---:|---:|---:|
| whole sample | 144 | 125,236 | 141,120 | **0.887 (11.3 % saved)** |
| `ply <= 16` | 101 | 107,296 | 98,980 | 1.084 (8.4 % more invested in the core) |
| `ply > 16` | 43 | 17,940 | 42,140 | **0.426 (57.4 % saved)** |

`cost = multipv * depth^2`. Classes: 109 core, 17 main, 18 rare; depth
histogram 10:56, 12:33, 14:35, 16:12, 18:6, 20:2; MultiPV histogram 2:18, 3:9,
4:27, 5:31, 6:26, 7:17, 8:16. The plan spends more where the tree is played and
less where it is not: the whole-book saving over a 50-ply build (most of its
20,094 positions are far past ply 16) is larger than the sample's 11 %.

## 4. `plan-adaptive`

```sh
polywdl plan-adaptive tasks.jsonl --stats lichess_stats.jsonl -o todo.jsonl \
    [--summary summary.json] [--max-ply 50] [--limit N]
```

One todo row (`polywdl.adaptive_todo.v1`) per task, in VOI order:

```json
{"schema":"polywdl.adaptive_todo.v1","key":"9a2250f4dfc8f82","fen":"...","ply":10,"pieces":24,
 "multipv":8,"min_depth":16,"target_depth":16,"target_multipv":8,"class":"core","exact":false,
 "bridge":false,"voi_score":0.0298,"p_reach":0.0448,"total":134173,"k_practical":10,
 "max_share":0.335,"ambiguity":0.665}
```

`multipv` and `min_depth` are the fields `scripts/run_stockfish_todo.py` reads:
a row's own `depth` (else its `min_depth`) and `multipv` win over the CLI
default (`engine_meta.row_depth`). `--summary` writes
`polywdl.adaptive_summary.v1` with class, depth and MultiPV histograms and the
cost model (`multipv*depth^2`, baseline `d14 x m5`, ratio, saving_pct).

The profile is `profiles/adaptive_profiles.json` (`adaptive-v1`), embedded in
the binary with `include_str!`, so code and JSON cannot drift; a unit test
parses it and checks it carries no numeric top-k cap.

## 5. Phase rules: sigmoid opening, exact endgame, 8-piece bridge

The rules above are one general algorithm — phase (`ply`, `pieces`), Lichess
frequency and the WDL sigmoid — not a list of openings. The same statement is
true of every opening: `1. e4`, `1. d4`, `1. c4`, `1. Nf3`, `1. g3`, `1. b3`,
`1. f4`, open, semi-open, closed, Indian and flank systems all go through
`plan_position`.

- **Opening and early middlegame (`pieces > 8`)** — keep the whole WDL sigmoid
  distribution. No top-k cut and no blunder cut (`cutoff_delta_u 100`,
  `cutoff_delta_cp 10000`): every evaluated line is in the book and only its
  sigmoid weight compresses it. Quantization to `u16` with a 65,000 sum is the
  compression: a 0.01 % line keeps weight 1 (~0.0015 %), a move that the
  sigmoid puts at nothing disappears by itself. The target scale is
  GMopenings-class: `GMopenings.bin` is **12.83 MB, 801,899 entries**
  (754,337 keys) while PolyWDL today is **0.50 MB / 31,251 entries** for `w66`
  and **1.45 MB** for the laptop rolling asset — the gap is evaluation volume,
  not the weight format.
- **Endgame (`pieces <= exact_pieces = 7`)** — the answer is known, not a
  distribution. The plan is `class: exact`, `multipv: 1`, `depth: 0`: one move,
  the tablebase optimum, tie broken by the shortest DTZ. Data route: the Lichess
  tablebase API `https://tablebase.lichess.ovh/standard?fen=<FEN>` (7 pieces,
  no key) and optionally a local 3-4-5-piece Syzygy set; a local 7-piece Syzygy
  set is about 17 TB and is not a practical download, so the API is the 7-piece
  path. The tablebase fetch is not wired into a command yet — see **NEXT_TASK**
  below; the plan already separates those positions (`exact: true`).
- **Bridge band (`pieces == bridge_pieces = 8`)** — `bridge: true`. The task is
  to find a capture or forcing exchange that leads to a `pieces <= 7` position
  whose tablebase answer is won/drawn for us, then verify that line with one
  single-PV Stockfish evaluation. Concretely: generate the capture children
  first, look each one up in the tablebase, keep the best W/D/L (shortest DTZ on
  ties) as the single move, and record the Stockfish PV as the search check.
  This is the algorithmic fight (8-piece search over 7-piece answers), not a
  filter.

The `plan_position(profile, ply, pieces, stats, root_total)` signature carries
`pieces` for exactly this; `tests/adaptive_plan.rs` pins `pieces 6 -> exact`
(one move, depth 0) and `pieces 8 -> bridge`.

## 6. ChessBase-style candidates: child positions, not one MultiPV pass

One MultiPV pass cannot see a move the engine ranked below its MultiPV — the
laptop book's `1. e4` missing `e6` (French) and `d5` is that failure, and it is
why `w66` had only `c5`/`e5` after `1. e4` even before its top-2 cap. The
`candidate_policy` block of the profile is the design contract:

- **Candidate generation** — the union of the Lichess played moves
  (`share >= min_share`) and, at `ply <= 4`, every legal move (the full seed).
  Opening names never appear in code; the seed is by ply, not by line.
- **Evaluation** — evaluate the child position (`pos after m`) as its own
  single-PV search, or `go searchmoves <m>` on the parent, instead of splitting
  one parent MultiPV across N lines. `MultiPV` dilution becomes zero (each
  search gives the move its full depth), and a transposition (`Nc6` first vs
  `Nf6` first reaching the same board) shares one Polyglot key: the eval record
  of the transposed position is already cached in `eval_history.jsonl` and is
  never paid for twice.
- **Scope** — the planner, the ledger and the child-key sharing were Q522;
  the standalone child-evaluation scripts are now on `main`
  (`scripts/seed_opening_candidates.py`, `scripts/eval_children_single_pv.py`,
  `scripts/check_opening_coverage.py`, `docs/CHESSBASE_CHILD_EVAL_DESIGN.md`).
  The CLI does not call them yet; see NEXT_TASK.

An optional practical blend (`w(m|s) ∝ SF_WDL(m|s) * (P_lichess(m|s) + eps)^alpha`,
with the blunder guard `Δcp <= cp_guard` kept so the most popular trap never
becomes the top move) is **not** enabled: the default stays the pure Stockfish
19 WDL sigmoid. `WeightConfig.beta` with `Candidate.popularity` is the hook if
it is ever switched on.

## 7. The append-only ledger `eval_history.jsonl`

Every evaluation pass is one line (`polywdl.history.v1`); nothing is
overwritten:

```json
{"schema":"polywdl.history.v1","key":"463b96181691fc9c","fen":"rnbqkbnr/... w KQkq - 0 1",
 "depth":14,"knodes":282,"sf_ver":"sf_19","source":"server","ts":"2027-01-02T10:00:00Z",
 "multipv":5,"pvs":[{"line":"e2e4 e7e5","cp":36},{"line":"d2d4 e7e6","cp":31}]}
```

- `history-append -o LEDGER IN...` accepts Lichess-schema eval lines
  (`{fen, evals:[...]}`, the selected block becomes the pass) and ledger lines
  themselves, so server and laptop ledgers merge without loss. `--source`
  (`server`, `laptop`, ...), `--sf-ver` and `--ts` label the imported eval
  lines. A pass whose fingerprint (`key | sf_ver | depth | knodes | pvs`)
  is already in the ledger or earlier in the batch is counted as a duplicate;
  anything else — deeper, more nodes, another engine, another line order — is
  appended. Non-eval lines (task rows, todo rows) are counted as skipped.
- `history-materialize LEDGER -o OUT.jsonl [--report R.json]` is the
  `build-book` view: the strongest pass of each position (deepest, then most
  knodes, then newest `ts`), in first-seen order, as Lichess-schema lines. The
  report (`polywdl.history_report.v1`) carries `records`, `keys`,
  `multi_pass_keys`, `unanimous_keys`, `split_keys`, `agreement_mean` (fraction
  of passes whose top move equals the selected one), `cp_spread_mean`,
  `cp_spread_max`, `by_source`, `by_depth` and up to five split samples
  (`top_moves`, `top_cps`).
- `history-materialize LEDGER --consensus [--depth-window N] [--max-lines M]`
  builds one stable record per position: every move seen in any PV within `N`
  plies of the deepest pass gets the `depth^2 * knodes`-weighted mean score of
  its passes (a mate counts as +/- 10000), ranked by that mean. Repeated
  evaluations and their spread therefore converge into one WDL input instead of
  overwriting each other.

Transpositions are automatic: two move orders that reach the same board have
the same Polyglot key and are the same ledger key and `build-book` node.

### Laptop integration (all files in the cycle folders at once)

`auto_frontier.py` writes `wave*.jsonl` (fresh evaluations) and
`master.next.jsonl` (the whole master of that cycle) into `auto\cycleNNNN\`.
Appending every file at once is lossless — identical passes collapse in the
ledger, and the snapshot of the cycle that was lost in the double-run accident
(`cycle0014`, master 27,471 lines; the master was later overwritten to 26,831)
is recovered as ledger passes:

```powershell
$Data = Join-Path $env:USERPROFILE 'Documents\PolyWDL_DATA'
$polywdl = '<repo>\target\release\polywdl.exe'      # or your built binary
$Ledger = Join-Path $Data 'eval_history.jsonl'
# 1) every eval JSONL of every cycle (wave files and master.next.jsonl; task
#    and todo rows are counted as skipped, identical passes as duplicates)
& $polywdl history-append -o $Ledger (Get-ChildItem "$Data\auto\cycle*\*.jsonl" | ForEach-Object FullName) `
    --source laptop --sf-ver sf_19
# 2) the current master next to it
& $polywdl history-append -o $Ledger "$Data\<master>.jsonl" --source laptop --sf-ver sf_19
# 3) build view + agreement report
& $polywdl history-materialize $Ledger -o (Join-Path $Data 'master_from_history.jsonl') `
    --report (Join-Path $Data 'history_report.json')
```

`cmd.exe` expands the wildcard itself (`for %f in ("%Data%\auto\cycle*\*.jsonl") do ...`),
or pass the file list as PowerShell does above. In one line:
`& $polywdl history-append -o $Ledger (Get-ChildItem "$Data\auto\cycle*\*.jsonl" | % FullName) --source laptop --sf-ver sf_19`.

## 8. Build pipeline with the gate

```sh
# 1) candidates from the current master, then width/depth from Lichess
polywdl plan-doe master.jsonl --tasks tasks.jsonl --max-ply 50
polywdl plan-adaptive tasks.jsonl --stats lichess_stats.jsonl -o todo.jsonl --max-ply 50
# 2) evaluate each row at its own depth and MultiPV (rows carry them)
python3 scripts/run_stockfish_todo.py todo.jsonl -o wave.jsonl --engine stockfish ...
# 3) append the pass to the ledger (never overwrite), materialize the view
polywdl history-append -o eval_history.jsonl wave.jsonl --source server --sf-ver sf_19
polywdl history-materialize eval_history.jsonl -o master_from_history.jsonl --report history_report.json
# 4) build with the adaptive profile: no top-k cap, every PV line kept
polywdl build-book master_from_history.jsonl -o book.bin --profile adaptive --max-ply 50
# 5) the hard gates: structure, reachability, then opening coverage
python3 scripts/audit_book.py book.bin --strict
python3 scripts/check_classical_coverage.py book.bin --evals master_from_history.jsonl
python3 scripts/check_opening_coverage.py book.bin   # per-move classic checklist
```

Step 5 runs two different checks: `check_classical_coverage.py` is the full-line
gate over `fixtures/classical_lines.tsv` (Najdorf `6. Bg5`, `1. e4` defences);
`check_opening_coverage.py` is the per-move checklist report (34 expected moves
+ transposition pairs). A book that does not pass the gate is not done,
whatever its unit tests say.

## 9. NEXT_TASK (designed here, not yet built)

- **Child-position evaluation backend** (`--child-eval`): for each candidate
  move of the candidate policy, queue the child FEN as its own single-PV task
  (or `go searchmoves <m>`) instead of one parent MultiPV pass; store results in
  the same `eval_history.jsonl` so transpositions share one key. Standalone
  scripts exist on `main` (`seed_opening_candidates.py` + `eval_children_single_pv.py`);
  wiring them into the CLI remains.
- **Tablebase fetch for `exact` rows**: `polywdl tablebase-plan` reading
  `exact: true` rows and querying `tablebase.lichess.ovh/standard`, writing a
  single-move record (W/D/L + DTZ) for the book.
- **8-piece bridge solver**: capture-first child generation, tablebase lookup
  of the `<= 7` result, single-PV Stockfish verification.
- **Optional practical blend** (`alpha`), behind a flag, never the default.

## Default flow (recommended)

Use `--consensus` as the standard materialization. It merges every pass of a
position into one WDL input, so repeated evaluations are not overwritten.

```
polywdl history-append -o LEDGER.jsonl EVAL.jsonl --source laptop --sf-ver sf_19
polywdl history-materialize LEDGER.jsonl --consensus -o master_consensus.jsonl --report consensus_report.json
polywdl build-book master_consensus.jsonl --profile adaptive -o book.bin  # add --freq FILE --beta 0.5 for the masters prior
```

Add `--freq data/masters_cache.jsonl --beta 0.5` to `build-book` when the
Masters popularity prior is wanted. Without `--freq`, `--beta > 0` is rejected.
