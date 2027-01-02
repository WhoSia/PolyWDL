# PolyWDL@home — zero-server contributor compute

Status: **design specification (v1, for implementation)**. No @home code exists yet.
Readers: the implementer (Claude) of the MVP (§9) and the maintainer who runs it.
Related: `docs/CONTRIBUTING_COMPUTE.md` (grid invariants a–e), `docs/SHARD_SCHEMA.md`,
`docs/SPOT_CHECK.md`, `docs/PROGRESS_SPEC.md`, `docs/WORKER_PROFILES_V0_9_9.md`, `AGENTS.md`.

**One line.** Anyone with the official Stockfish 19 binary runs one command, leases one
deterministic 201–400 position shard, evaluates it single-threaded, submits the runner
output as a commit-reveal bundle, the maintainer re-evaluates a deterministic 2 % draw,
and verified shards flow into `history-append → history-materialize → build-book`.
Server cost: **$0**. Transport: GitHub Issues, pull requests and Releases only.

## 1. Principles (hard)

| # | Rule |
|---|---|
| P1 | **$0, no server.** No paid host, database, bot or scheduler daemon. State is files in git; Issues carry talk, PRs carry small metadata and per-shard submissions, Releases carry books and merged ledgers. Everything must work from a laptop and the repository alone. |
| P2 | **Single `main`.** Every state change is an additive commit or PR on `main`; no long-lived branches, no force-push. A shard manifest is never regenerated in place (`plan_shards.py` refuses when one exists). |
| P3 | **Pure engine canon.** Weights come from pinned Stockfish evaluations only: `beta = 0.0`, adaptive `tau = 5.0`, `--profile adaptive --max-ply 50`. Lichess Masters / persaperturas are an exploration map only; a `lichess_cloud` record is a prior and never replaces a `pinned_sf` record. |
| P4 | **Stockfish 19 only.** `profiles/engine_pins.json`: `Stockfish 19`, version `19`, windows `45bc8e4969147db9c2eb533810637994619bff0eacc81ccfd9854394901bcbd0`, linux `0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19`. The manifest pins both builds with `--engine-pins profiles/engine_pins.json`. Any other binary (`20 dev`, another hash) is refused; versions are never mixed. |
| P5 | **License boundary.** Code, schemas and docs are `Apache-2.0`. Stockfish is `GPL-3.0`: the repo never holds its source or a binary; the worker executes a binary the contributor already has and records its SHA-256. Per-shard submissions (≤ 400 positions, ≤ 2 MiB) are append-only PR payloads like the existing grid (invariant e). Merged ledgers (`eval_history.jsonl`, `master.jsonl`) and `.bin` books never enter git — Releases only (`*.bin` is already gitignored). |
| P6 | **Opt-in only** (invariant d). Dry run by default; `--run` starts the engine. No download, install, telemetry, background service or automatic upload. `--threads 1` is mandatory so every value can be reproduced. |

## 2. Reused building blocks (do not rewrite)

| Existing | Reused as |
|---|---|
| `scripts/plan_shards.py` | Splits a queue or `plan-doe --tasks` rows into deterministic shards of 201–400 (`MAX_SHARD 400`, order `(eco, ply, key)` or `--keep-order`); writes `tasks/shards/manifest.json` (`polywdl.shards.v1`: engine pin, params `depth`/`multipv`/`lichess_min_depth`/`lichess_min_mpv`, per-shard `id`, `file`, `count`, `sha256`, `eco`). Called with `--root at_home --engine-pins profiles/engine_pins.json --depth 14`. |
| `scripts/grid_common.py` | Path helpers, `read_json(l)`, `sha256_file`, `pins()`, `parse_time` (zone required), `HANDLE` `[A-Za-z0-9-]{1,39}`. Its `TTL` (48 h) stays for the legacy grid; @home keeps its own 24 h lease. |
| `scripts/commit_submission.py` | `commit` / `reveal --root at_home`: `commitment = SHA-256(nonce "\n" file)`, nonce in `grid/work/<stem>.nonce`, public `grid/commits/<stem>.json`, reveal `grid/reveals/<stem>.nonce`. |
| `scripts/run_stockfish_todo.py`, `uci_records.py`, `engine_meta.py` | The runner: todo row `{key, fen, ply, multipv, min_depth}` → one Lichess-schema record `{"fen", "evals":[{"pvs":[{"cp"\|"mate", "line"}], "knodes", "depth"}]}`, resumed by key, plus sidecar `<out>.engine.json` (`polywdl.engine.v1`: `identity {script_version, command[sha256:…], threads, hash_mb, depth[], multipv[]}`, `engine {name, version}`, `runs[]`). |
| `scripts/worker_stub.py`, `worker_loop.py`, `verify_shard.py`, `spot_recheck.py`, `shard_checks.py`, `schemas/eval_shard_v1.json` | The v0.6 `polywdl.eval_shard.v1` grid for maintainer shards and `build-book --shards`. Unchanged; @home is a thin separate layer because the ledger input is runner output. |
| `scripts/render_progress.py`, `run_laptop_worker.ps1`, `profiles/worker_profiles.json` | Legacy progress (48 h TTL) and the dry-run-first, pin-verdict pattern the new worker copies; profiles stay the maintainer's own machine caps. |
| `polywdl history-append` / `history-materialize`, `build-book`, `audit_book.py`, `check_classical_coverage.py` | Merge path (§9). `history-append` accepts runner lines (`{fen, evals}`) as they are. |

## 3. Layout (root `at_home/`)

```text
at_home/tasks/shards/manifest.json             polywdl.shards.v1                git (maintainer)
at_home/tasks/shards/sNNNN.jsonl               key, fen, ply, eco               git (maintainer)
at_home/grid/claims/sNNNN.<handle>.json        lease, 24 h                      git (PR / maintainer)
at_home/grid/commits/sNNNN.<handle>.json       commitment                       git (PR / maintainer)
at_home/grid/reveals/sNNNN.<handle>.nonce      nonce                            git (PR / maintainer)
at_home/grid/submissions/sNNNN.<handle>.jsonl  runner output, byte-identical    git (PR)
at_home/grid/submissions/sNNNN.<handle>.meta.json   polywdl.at_home_submission.v1  git (PR)
at_home/grid/submissions/sNNNN.<handle>.engine.json runner sidecar, as written  git (PR)
at_home/grid/verified/sNNNN.json               polywdl.at_home_receipt.v1       git (maintainer only)
at_home/grid/failed/sNNNN.<handle>.json        mismatch record                  git (maintainer only)
at_home/grid/spot_checks/sNNNN.json            draw plan + seed (audit trail)   git (maintainer only)
at_home/contributors.json                      opt-in public registry           git (PR / maintainer)
at_home/grid/work/                             local checkpoints                never git
docs/LEADERBOARD.md, docs/leaderboard.json     generated ranking                git (maintainer)
```

- Every `grid_common`-based script runs with `--root at_home`; paths keep the existing
  `grid/<kind>/<shard>.<handle>.<ext>` shape. `.gitignore` gains `at_home/grid/work/`.
- Only the maintainer writes `verified/`, `failed/`, `spot_checks/`. A PR touching those
  or `at_home/tasks/` is rejected unread (the rule `docs/SPOT_CHECK.md` already states).
- Size ceilings, checked **before** parsing: `.jsonl` ≤ 2 MiB and ≤ 400 lines;
  `.meta.json` / `.engine.json` ≤ 16 KiB; no symlinks; regular files only.
- Sizes here stay git-sized: a 400-position shard is a few hundred KiB. When a wave grows
  past ~50 shards, its queue moves to a Release asset (`queue-wNN.zip`) and git keeps only
  the manifest hashes; the layout above does not change.

## 4. Shard lifecycle

`open → claimed → submitted → verified → merged`

State is a pure function of the files at HEAD — `shard_claim.state(root, shard, now)` — and
the first matching rule wins (same spirit as `scripts/render_progress.py`):

1. **verified** — `grid/verified/<shard>.json` exists and its `sha256` equals the SHA-256 of
   `grid/submissions/<receipt.submission>`, its `meta_sha256` equals that meta, and its
   `manifest_sha256` equals the current manifest (editing either file voids the receipt,
   exactly as in `grid_common.verified()`).
2. **submitted** — a `grid/submissions/<shard>.<handle>.jsonl` exists and is not yet audited.
3. **claimed** — a `grid/claims/<shard>.<handle>.json` has `claimed_at` at most 5 minutes in
   the future and at most **24 h** old; the earliest live claim is the holder; expired claims
   are ignored.
4. **open** — none of the above. A handle named in a `grid/failed/<shard>.<handle>.json`
   (or in a handle-wide ban) is refused by `shard_claim.blocked(root, shard, handle)` and
   cannot claim the shard; the shard itself stays open to everyone else.

- **Lease: 24 h, 1-shot.** `claimed_at` is ISO-8601 UTC, zone required. A claim file is
  write-once (`open(..., "x")`); a handle holds at most one live lease at a time. A lease
  never renews: after 24 h the shard is `open` to any other handle even if the first worker
  still runs. A late submission still verifies — duplicate work wastes compute, never
  corrupts (the legacy grid's rule). `verified` is terminal: a verified shard is never
  leased again.
- **Quarantine.** A spot-check mismatch writes `grid/failed/<shard>.<handle>.json`; that
  handle can never submit that shard again and the shard returns to `open` for everyone
  else. `--quarantine-contributor` (off by default, as in `docs/SPOT_CHECK.md`) writes the
  same record for every shard of the handle. Inconclusive audits ban nobody; deleting the
  record lifts the ban.
- **merged** is not a file state: a verified submission that passed the spot-check is
  appended to the ledger and built into a `.bin` release (§9).
- **Leasing without a server.** The worker writes `grid/claims/<shard>.<handle>.json` locally;
  an outside contributor opens a PR with that single file, the maintainer's own machines
  commit it directly. Merge order is the lock: if two PRs claim one shard, the first merged
  wins and the other is closed. `claim` refuses a shard that is not open and prints the
  holder and `expires_at`.
- **Claim file:** `{"shard_id":"s0001","contributor":"alice","claimed_at":"2027-01-03T01:00:00Z"}`
  — the legacy `grid_common` claim shape, so old tools can read it.

## 5. Submission bundle

Stem `<shard>.<handle>` (e.g. `s0001.alice`). Three files in `grid/submissions/`, plus the
existing commit-reveal pair:

1. **`s0001.alice.jsonl` — the runner output, byte-for-byte unchanged.** One Lichess-schema
   record per task position:
   `{"fen":"…","evals":[{"pvs":[{"cp":36,"line":"e2e4 e7e5 …"}],"knodes":282,"depth":14}]}`
   (a mate line uses `"mate"` instead of `"cp"`). No re-encoding and no edits: the spot-check
   re-runs the same runner settings and compares values exactly. 4-field FENs stay as the
   runner wrote them; key checks use `uci_records.board_from_fen`.
2. **`s0001.alice.meta.json` — `polywdl.at_home_submission.v1`:**

```json
{"schema":"polywdl.at_home_submission.v1","shard_id":"s0001","contributor":"alice",
 "claimed_at":"2027-01-03T01:00:00Z","submitted_at":"2027-01-03T01:41:09Z",
 "manifest_sha256":"…","shard_sha256":"…",
 "jsonl":{"name":"s0001.alice.jsonl","sha256":"…","bytes":412345,"lines":312},
 "engine":{"name":"Stockfish 19","version":"19","sha256":"…","threads":1,"hash_mb":64,"depth":14,"multipv":5},
 "engine_meta":{"file":"s0001.alice.engine.json","sha256":"…"},
 "commit":{"file":"at_home/grid/commits/s0001.alice.json","commitment":"…"}}
```

3. **`s0001.alice.engine.json`** — the runner's `evals.jsonl.engine.json` sidecar copied
   unchanged. Its `identity.command` must contain `"sha256:<engine.sha256>"`.
4. **`grid/commits/s0001.alice.json` + `grid/reveals/s0001.alice.nonce`** — the existing
   `commit_submission.py` pair. The commit PR is merged **before** the maintainer draws the
   seed; the reveal travels with the submission. Git history is the ordering evidence.

`shard_claim.py bundle` copies the runner file, copies the sidecar, writes the meta and runs
`commit_submission.py commit`; it never edits a value. On the maintainer's own machines the
maintainer commits the bundle directly; an outside contributor commits it on their branch
and opens the PR.

## 6. Verification and anti-cheat

```sh
python3 scripts/verify_submission.py at_home/grid/submissions/s0001.alice.jsonl \
    --root at_home [--recheck --engine /path/sf19] [--seed 64hex] [--receipt] [--quarantine-contributor]
```

Exit codes: **0** pass (a receipt is written only with `--receipt` after a passed recheck;
`--receipt` without `--recheck` is an error), **1** reject (static problem or mismatch →
`failed/` record), **2** inconclusive (engine missing or another binary → no receipt, no ban).

**Static checks** (no engine; every one must hold):

- Names: `<shard>.<handle>` matches the path, `handle` matches `HANDLE`, `meta.contributor`,
  the meta's file names and the claim's holder; `meta.claimed_at == claim.claimed_at`;
  the shard is in the manifest; `sha256(tasks/shards/<file>) == manifest shard sha256`.
- Size and line ceilings from §3 hold; `jsonl.sha256/bytes/lines` equal the real file;
  `manifest_sha256`, `shard_sha256`, `engine_meta.sha256` equal the real files.
- Commit-reveal: commit file exists, `commitment == SHA-256(nonce "\n" filebytes)`, reveal
  exists, `committed_at ≤ submitted_at`, both timestamps have a zone. A handle with
  `failed/<shard>.<handle>.json` is refused immediately.
- Engine: name and version equal the manifest pin; `engine.sha256 ∈ pins(manifest.engine)`;
  `threads == 1`; `depth ≥ params.depth`; `multipv ≥ params.multipv`; `1 ≤ hash_mb ≤ 4096`.
  Sidecar: schema `polywdl.engine.v1`, `identity.command` contains `sha256:<engine.sha256>`,
  `identity.threads == 1`, `identity.hash_mb == engine.hash_mb`, `max(identity.depth) ≥
  params.depth`, `max(identity.multipv) ≥ params.multipv`, `identity.script_version` present,
  sidecar engine name equals the pin name.
- Records: each line is JSON with one `evals[0]` block; block `depth ≥ params.depth`;
  `len(pvs) == min(params.multipv, legal move count)`; `board_from_fen(fen)` is valid;
  `zobrist(fen) == task key`; each PV's first UCI token is a legal, distinct move and every
  later token is a legal continuation; each PV has `cp` or `mate`; the key set equals the
  shard's task keys exactly — no duplicate, no missing position, nothing outside the shard.

**Deterministic 2 % spot-check** (`--recheck`; quorum 2, the rule of `docs/SPOT_CHECK.md`):

- Draw: strata ply 0–9, 10–19, 20+; `ceil(0.02 × n)` positions per non-empty stratum (at
  least 1), ordered by `SHA-256(seed ":" shard ":" commitment ":" key)` hex ascending.
  A 312-position shard (strata 80/150/82) draws 2 + 3 + 2 = 7 positions.
- Seed: 32 random bytes (64 hex), drawn **after** the commit is merged; recorded in the plan
  and the receipt so anyone can repeat the draw. Recheck: the drawn todo rows go through
  `run_stockfish_todo.evaluate` with the maintainer's `--engine`, whose SHA-256 must equal
  `engine.sha256` (another binary → exit 2), `Threads 1`, `Hash = engine.hash_mb`,
  `depth = params.depth`, a fresh `game=object()` per position. `depth`, `knodes` and every
  `pvs[]` entry (`line`, `cp`/`mate`) must be equal. Any difference → reject and write
  `grid/failed/<shard>.<handle>.json` `{shard_id, contributor, submission_sha256, keys:[…],
  reason, at}`.
- Stated limits (measured numbers from `docs/SPOT_CHECK.md`): this deters bulk fabrication,
  not a forger who edits a few unremarkable values (≈ 2 % hit chance for 1 edit, 93 % for
  100 edits in 400 positions); a handle is self-chosen — match it to the PR author;
  cross-platform equality is unmeasured, so a Windows submission is only rechecked with the
  Windows binary (and a Linux one with the Linux binary).

**Receipt** — `grid/verified/<shard>.json`, `polywdl.at_home_receipt.v1`: `shard_id,
contributor, submission, sha256, meta_sha256, records, manifest_sha256, engine_sha256,
depth, multipv, spot_check {seed, epsilon, drawn, strata, matched, mismatched},
strict_engine: true, verified_at`. The names `submission`, `sha256` and `manifest_sha256`
keep `grid_common.verified()` working unchanged.

**Trust boundary.** The verifier parses JSON only — no `eval`, no `exec`, no subprocess on
anything a submission names; the engine binary is always the maintainer's own `--engine`
argument checked against the pin. Receipts are the maintainer's statements; a PR never
writes `verified/`, `failed/` or `spot_checks/`.

## 7. Contributor experience ("the fun part")

- **One-line worker** — dry run by default; `-Run` / `--run` starts the engine:

```powershell
.\scripts\run_worker.ps1 -Handle alice -Engine C:\sf19\stockfish-windows-x86-64-universal.exe -Run
```
```sh
./scripts/run_worker.sh --handle alice --engine /opt/sf19/stockfish --hash 64 --run
```

  Steps: pin verdict (`sha256` ∈ `profiles/engine_pins.json`) → `shard_claim.py claim`
  → `shard_claim.py todo -o work/todo.jsonl` → `run_stockfish_todo.py todo.jsonl -o
  work/<stem>.jsonl --engine … --threads 1 --hash <h> --max-retries 3` → `shard_claim.py
  bundle` → `commit_submission.py commit`. An interrupted run resumes on the same command
  (the runner checkpoints by key). It prints the files to commit and nothing else: no
  network, no install. `-Shard s0001` picks a shard; without it the lowest open shard is
  leased. `-Hash` defaults to 64 and is held to 1–4096.
- **Leaderboard** — `python3 scripts/render_leaderboard.py --root at_home` writes
  `docs/leaderboard.json` (`polywdl.leaderboard.v1`) and `docs/LEADERBOARD.md`: rank,
  nickname or handle, verified shards, verified positions, engine version, last verified
  date; totals plus the state bar (`#` verified, `+` submitted, `-` claimed, `.` open, as in
  `docs/PROGRESS_SPEC.md`). Only handles listed in `at_home/contributors.json` as
  `{"handle":"alice","nickname":"…","public":true}` are ranked — opt-in, no entry means not
  shown. Deterministic: `--now ISO` pins `generated_at`. Receipts that no longer match
  their files are skipped and counted as stale.
- **Live progress without a server** — `docs/leaderboard.json` is static, so GitHub Pages
  (branch `/docs`, free) can render a small `docs/at_home.html` from it; turning Pages on is
  a settings toggle, not part of the MVP. The JSON carries
  `progress {open, claimed, submitted, verified}` over shards and `failed_records`, counted
  with `shard_claim.state()` so the numbers cannot drift from the lease rules.

## 8. Pool options compared (why @home first)

| | **PolyWDL@home v1 (this spec)** | **BOINC Central (BUDA)** | **Fishtest (Stockfish)** |
|---|---|---|---|
| Cost to us | $0 — GitHub Issues, PRs, Releases | $0 to the scientist (UC Berkeley runs the server); needs an accepted application: scientific or non-profit goal, open-source app, public non-sensitive data, published conclusions | we host it: server + MongoDB → real cost |
| Work unit | 201–400-position shard, depth 14, one thread | batch of independent Docker jobs, minutes to a day, fleet is GPU-heavy | game batches (SPRT) through fastchess |
| Worker | one script + the SF19 binary you already have | BOINC client + a Docker image (a Dockerfile whose `CMD` runs the app with `${ARGS}`) | `worker.py` builds SF from source and uploads PGN |
| Validity | commit-reveal + exact 2 % re-evaluation | BOINC replication/quorum | server-side statistics across workers |
| Fit | opening evaluation, live now | wave 2: wrap the worker as a Docker `CMD` and submit a batch zip; single-CPU jobs rarely use the GPU fleet, so expect slow pickup | reference only: task queue, heartbeat, reassignment |

## 9. Implementation checklist for Claude (MVP)

New files only; `src/` and existing scripts unchanged. Python stdlib + `chess` (already
required by the runner). One commit = one file, ≤ 100 added lines, author `WhoSia`, no AI
trailers, `main` direct.

| # | File | Contract |
|---|---|---|
| 1 | `scripts/shard_claim.py` | `list [--json]` · `claim --handle H [--shard S]` · `todo --shard S -o FILE` · `bundle --shard S --handle H --evals FILE --engine PATH --hash MB`; importable `state(root, shard, now)` and `blocked(root, shard, handle)`. Writes the claim (24 h, `"x"`), todo rows `{key, fen, ply, multipv, min_depth}` from the manifest params, the three submission files, then runs `commit_submission.py commit`. Exit 3 when no shard is open. `.gitignore` gains `at_home/grid/work/` in its own one-line commit. |
| 2 | `scripts/verify_submission.py` | CLI of §6: static checks, optional recheck, `--receipt`, `failed/` on mismatch. Caps first; never imports or executes anything from the submission. |
| 3 | `scripts/render_leaderboard.py` | `--root at_home --out docs/LEADERBOARD.md --json docs/leaderboard.json [--now ISO]`; opt-in via `at_home/contributors.json`; byte-deterministic with `--now`. |
| 4 | `scripts/run_worker.ps1`, `scripts/run_worker.sh` | Dry-run default, `-Run` / `--run` gate, pin verdict, command echoed; calls only items 1, `commit_submission.py`, `run_stockfish_todo.py`; threads 1 hard-coded; no network. |
| 5 | `scripts/test_at_home.py` (pytest) | 2-shard fixture on a tiny pinned mock engine (`scripts/mock_uci_engine.py`): claim/TTL/terminal; todo rows; bundle hashes; PASS receipt fields; tampered value → mismatch + `failed/`; wrong pin, `threads 2`, short depth, missing/duplicate/illegal move → exit 1; other binary → exit 2; wrong nonce → reject; leaderboard order, opt-in, stale receipt, `--now` determinism. |
| 6 | *(wave 2, optional)* `.github/workflows/verify-shard.yml` | `pull_request` on `at_home/grid/submissions/**` running static checks only — no engine, no secrets, no receipt. Add only if the token has `workflows` permission (`AGENTS.md`); the repo has no workflow today and "verified" means maintainer-verified. |
| 7 | *(wave 2, optional)* Docker worker | `Dockerfile` whose `CMD` calls `run_worker.sh`; the BOINC (BUDA) route reuses it unchanged. |

**Done means:** `python3 -m pytest -q scripts/test_at_home.py` green; existing tests
untouched and passing; a synthetic E2E log `claim → run → bundle → verify (pass, fail,
inconclusive) → leaderboard`, and one real contributor command shown.

**Merge path (maintainer, unchanged production route):**

```sh
polywdl history-append -o eval_history.jsonl at_home/grid/submissions/s0001.alice.jsonl … --source at_home --sf-ver sf_19
polywdl history-materialize eval_history.jsonl -o master.jsonl --consensus --depth-window 8 --max-lines 20 --report history_report.json
polywdl build-book master.jsonl -o book.bin --profile adaptive --max-ply 50
python3 scripts/audit_book.py book.bin --strict
python3 scripts/check_classical_coverage.py book.bin --evals master.jsonl
```

Only shards with a valid receipt (spot-check passed, `strict_engine: true`) are appended; the
book is published as a Release asset — never committed.

**Out of scope for v1:** a server or bot; Docker/BOINC images; automatic PR upload (the
contributor pushes and opens the PR with their own git credentials); GPU jobs; changes to
the v0.6 `eval_shard_v1` grid; any weight, prior or temperature change.
