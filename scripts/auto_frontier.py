#!/usr/bin/env python3
"""Self-driving frontier loop: plan -> evaluate -> merge -> build, repeated.

Two policies (`--policy`):

  legacy       the v0.9.8 loop: `plan-doe --mode freq-novelty` orders the
               frontier under the endgame ply rule, the first N tasks are
               evaluated at one depth, merged into the master and the book is
               rebuilt every cycle.
  reach-phase  the v1.0 three-lane loop: `plan-lanes` splits the frontier into
               an opening lane (ply <= 24), a core middlegame lane (top reach
               x sharpness) and an endgame tunnel lane (beam descent toward
               <= 12 pieces). The cycle budget is split 60/25/15 and any
               unused part is handed to lanes that still have tasks. Opening
               and tunnel tasks go straight to the deep depth; middlegame
               tasks are screened at `--screen-depth` and only the top
               `--promote-ratio` are promoted to `--deep-depth` (successive
               halving). The book is rebuilt only when enough new positions
               arrived (`--build-every-new`, `--build-every-cycles`) or on
               exit.

One cycle: plan, evaluate, merge-evals into the master (a rolling
`master.bak` keeps the previous master), then apply the build policy. The
per-cycle `limit` adapts to the yield of the last cycle. Stops on a stop
file, a cycle cap, an evaluation budget, or an empty frontier. State is kept
in JSON so a restarted run resumes the cycle count. Stdlib only; policy
helpers are pure so tests can exercise them directly.
"""
import argparse
import atexit
import errno
import json
import math
import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)

# Reach-phase lanes: budget share, evaluation MultiPV and the depth stage
# ("deep" = straight to --deep-depth, "screen" = screen then promote).
LANES = ("opening", "middlegame", "endgame")
LANE_SHARES = {"opening": 0.60, "middlegame": 0.25, "endgame": 0.15}
LANE_MULTIPV = {"opening": 5, "middlegame": 3, "endgame": 2}
LANE_STAGE = {"opening": "deep", "middlegame": "screen", "endgame": "deep"}
CYCLE_HISTORY = 20
# A Windows file lock (Defender, the indexer, a backup tool) holds the master
# for a moment and os.replace fails with a sharing/access error; retry with
# backoff instead of killing the whole night's loop.
REPLACE_ATTEMPTS = 8
REPLACE_DELAYS = (0.25, 0.5, 1.0, 2.0, 4.0, 4.0, 4.0, 4.0)
# One loop per --work directory: a second live run exits 2 instead of writing
# the same cycle (two PowerShell windows once merged cycle0016 twice).
LOCK_NAME = ".auto_frontier.lock"
LOCK_WINERRORS = (5, 32, 33)
LOCK_ERRNOS = (errno.EACCES, errno.EBUSY, errno.EPERM)


def pid_alive(pid):
    """True when a process with `pid` exists (POSIX and Windows)."""
    if pid <= 0:
        return False
    if os.name == "nt":
        import ctypes

        kernel32 = ctypes.windll.kernel32
        handle = kernel32.OpenProcess(0x00100000, False, pid)  # SYNCHRONIZE
        if not handle:
            return False
        kernel32.CloseHandle(handle)
        return True
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    return True


def acquire_lock(work):
    """Take `work/.auto_frontier.lock` for this process and return its path.

    The lock records our PID. Another live owner stops the run with exit 2; a
    lock left by a dead process (stale PID) is replaced.
    """
    path = os.path.join(work, LOCK_NAME)
    for _ in range(2):
        try:
            fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o644)
        except FileExistsError:
            try:
                with open(path, encoding="utf-8") as f:
                    owner = int(f.read().strip() or "0")
            except (OSError, ValueError):
                owner = 0
            if pid_alive(owner):
                print(f"auto_frontier: {path} is held by a running process (pid {owner}); "
                      f"another loop already uses --work {work}", file=sys.stderr)
                raise SystemExit(2)
            os.remove(path)  # stale lock of a dead run
            continue
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            f.write(str(os.getpid()))
        return path
    print(f"auto_frontier: could not take {path}; another run started at the same time",
          file=sys.stderr)
    raise SystemExit(2)


def release_lock(path):
    """Remove the lock file when this process still owns it."""
    try:
        with open(path, encoding="utf-8") as f:
            owner = int(f.read().strip() or "0")
        if owner == os.getpid():
            os.remove(path)
    except (OSError, ValueError):
        pass


def plan_argv(bin_, master, freq, work, cfg):
    """argv for plan-doe under the endgame ply rule."""
    return [
        bin_, "plan-doe", master,
        "--mode", "freq-novelty", "--freq", freq,
        "--max-ply", str(cfg["max_ply"]),
        "--endgame-pieces", str(cfg["endgame_pieces"]),
        "--endgame-max-ply", str(cfg["endgame_max_ply"]),
        "--endgame-boost", str(cfg["endgame_boost"]),
        "--max-tasks", str(cfg["max_tasks"]),
        "--tasks", os.path.join(work, "tasks.jsonl"),
        "--summary", os.path.join(work, "plan.summary.json"),
    ]


def build_argv(bin_, master, book, cfg):
    """argv for build-book; the ply flags must match plan_argv."""
    return [
        bin_, "build-book", master, "-o", book,
        "--max-ply", str(cfg["max_ply"]),
        "--endgame-pieces", str(cfg["endgame_pieces"]),
        "--endgame-max-ply", str(cfg["endgame_max_ply"]),
        "--multipv", str(cfg["multipv"]),
    ]


def lanes_argv(bin_, master, work, cfg):
    """argv for plan-lanes (reach-phase): the same ply rule as build_argv."""
    return [
        bin_, "plan-lanes", master,
        "--out", os.path.join(work, "lanes.json"),
        "--summary", os.path.join(work, "plan.summary.json"),
        "--mode", "freq-novelty", "--freq", cfg["freq"],
        "--max-ply", str(cfg["max_ply"]),
        "--endgame-pieces", str(cfg["endgame_pieces"]),
        "--endgame-max-ply", str(cfg["endgame_max_ply"]),
        "--endgame-boost", str(cfg["endgame_boost"]),
        "--multipv", "5",
        "--gap-scale", str(cfg["gap_scale"]),
        "--tunnel-anchors", str(cfg["tunnel_anchors"]),
        "--tunnel-beam", str(cfg["tunnel_beam"]),
        "--tunnel-min-depth", str(cfg["tunnel_min_depth"]),
        "--max-tasks", str(cfg["plan_max_tasks"]),
    ]


def next_limit(prev, new_positions, evaluated, lo, hi):
    """Adapt the per-cycle evaluation limit to last cycle's yield.

    yield = new positions per evaluation. Above 0.5 the frontier is still
    productive, so grow 25%. Below 0.1 it is saturating, so shrink 25%.
    Otherwise hold. The result is clamped to [lo, hi].
    """
    if evaluated <= 0:
        return max(lo, min(hi, prev))
    y = new_positions / evaluated
    if y > 0.5:
        nxt = int(prev * 1.25) + 1
    elif y < 0.1:
        nxt = int(prev * 0.75)
    else:
        nxt = prev
    return max(lo, min(hi, nxt))


def budget_exhausted(state, cfg):
    """True when the cycle cap or the total evaluation budget is used up."""
    if cfg["max_cycles"] and state["cycles"] >= cfg["max_cycles"]:
        return "max_cycles"
    if cfg["max_total_evals"] and state["total_evals"] >= cfg["max_total_evals"]:
        return "max_total_evals"
    return None


def count_lines(path):
    if not os.path.exists(path):
        return 0
    with open(path, "rb") as f:
        return sum(1 for line in f if line.strip())


def load_state(path):
    if os.path.exists(path):
        with open(path) as f:
            return json.load(f)
    return {"cycles": 0, "total_evals": 0, "limit": None}


def save_state(path, state):
    tmp = path + ".tmp"
    with open(tmp, "w") as f:
        json.dump(state, f, indent=2)
    os.replace(tmp, path)


def ensure_state(state):
    """Fill the reach-phase keys of a resumable state (older states get defaults)."""
    state.setdefault("cycles", 0)
    state.setdefault("total_evals", 0)
    state.setdefault("limit", None)
    state.setdefault("phase_counts", {})
    state.setdefault("min_pieces", None)
    state.setdefault("max_ply_seen", None)
    state.setdefault("lane_allocs", {})
    state.setdefault("lane_counts", {})
    state.setdefault("tunnels", {})
    state.setdefault("promoted", 0)
    state.setdefault("promoted_last", 0)
    state.setdefault("last_build_evals", 0)
    state.setdefault("evals_since_build", 0)
    state.setdefault("cycles_since_build", 0)
    state.setdefault("cycle_history", [])
    return state


def record_cycle(state, entry, history=CYCLE_HISTORY):
    """Append one cycle summary to `cycle_history`, keeping the last `history`."""
    rows = state.setdefault("cycle_history", [])
    rows.append(entry)
    if len(rows) > history:
        del rows[: len(rows) - history]
    return entry


def allocate_budget(budget, available, shares=None):
    """Split `budget` over the lanes by share; unused parts are redistributed.

    A lane never gets more than its available tasks. Budget left over by an
    empty or short lane is handed to the lanes that still have tasks (largest
    remainder first, deterministic lane order on ties), so no budget is
    wasted while any task remains. Returns {lane: count}.
    """
    shares = LANE_SHARES if shares is None else shares
    lanes = list(shares)
    alloc = {lane: 0 for lane in lanes}
    remaining = max(0, int(budget))
    while remaining > 0:
        active = [l for l in lanes if available.get(l, 0) > alloc[l] and shares[l] > 0]
        if not active:
            break
        total = sum(shares[l] for l in active)
        quotas = {l: remaining * shares[l] / total for l in active}
        given = 0
        for lane in active:
            room = available[lane] - alloc[lane]
            give = min(int(quotas[lane]), room, remaining)
            if give > 0:
                alloc[lane] += give
                given += give
                remaining -= give
        if remaining == 0:
            break
        # Largest fractional remainder first, then lane order; at most one
        # each per pass, so a pass that gave nothing still moves one task.
        order = sorted(
            (l for l in active if available[l] > alloc[l]),
            key=lambda l: (-(quotas[l] - int(quotas[l])), lanes.index(l)),
        )
        for lane in order:
            if remaining == 0:
                break
            if available[lane] > alloc[lane]:
                alloc[lane] += 1
                remaining -= 1
                given += 1
        if given == 0:
            break
    return alloc


def promote_count(n, ratio):
    """How many of `n` screened positions are promoted to the deep depth.

    Ceiling of n * ratio (at least 1 when ratio > 0), so a small screen still
    promotes one task. The tiny epsilon absorbs binary float noise (30 * 0.1).
    """
    if n <= 0 or ratio <= 0:
        return 0
    return max(1, min(n, int(math.ceil(n * ratio - 1e-9))))


def select_promoted(tasks, ratio):
    """The top `ratio` share of `tasks` by plan score (stable on ties)."""
    k = promote_count(len(tasks), ratio)
    if k == 0:
        return []
    ranked = sorted(range(len(tasks)), key=lambda i: (-tasks[i].get("score", float("-inf")), i))
    chosen = {tasks[i]["key"] for i in ranked[:k]}
    return [t for t in tasks if t["key"] in chosen]


def lane_depths(lane, screen_depth, deep_depth):
    """(stage-1 depth, promotion depth or None) for one lane.

    Opening and endgame tasks go straight to `deep_depth`. The middlegame
    lane is screened at `screen_depth` and promoted to `deep_depth`; with
    `screen_depth == 0` (single depth mode) it also goes straight to deep.
    """
    if LANE_STAGE[lane] == "screen" and screen_depth and screen_depth > 0:
        return screen_depth, deep_depth
    return deep_depth, None


def build_due(evals_since_build, cycles_since_build, build_every_new, build_every_cycles):
    """Whether to rebuild the book after this cycle (exit always forces one).

    Both thresholds 0 means rebuild every cycle (the legacy behaviour). With a
    threshold set, a build happens when it is reached.
    """
    if build_every_new <= 0 and build_every_cycles <= 0:
        return True
    if build_every_new > 0 and evals_since_build >= build_every_new:
        return True
    if build_every_cycles > 0 and cycles_since_build >= build_every_cycles:
        return True
    return False


def replace_delay(attempt):
    """Seconds to wait before replace retry number `attempt` (1-based)."""
    return REPLACE_DELAYS[min(attempt, len(REPLACE_DELAYS)) - 1]


def is_lock_error(err):
    """True for a transient file lock: PermissionError or a sharing/access code."""
    if isinstance(err, PermissionError):
        return True
    if getattr(err, "winerror", None) in LOCK_WINERRORS:
        return True
    return getattr(err, "errno", None) in LOCK_ERRNOS


def replace_retry(src, dst):
    """`os.replace(src, dst)` retried with backoff on a transient lock."""
    for attempt in range(1, REPLACE_ATTEMPTS + 1):
        try:
            os.replace(src, dst)
            return
        except OSError as err:
            if attempt >= REPLACE_ATTEMPTS or not is_lock_error(err):
                raise
            time.sleep(replace_delay(attempt))


def rotate_backup(master):
    """Keep one rolling `master.bak` copy of the master before it is replaced."""
    if not os.path.exists(master):
        return None
    bak = master + ".bak"
    tmp = bak + ".tmp"
    shutil.copy2(master, tmp)
    replace_retry(tmp, bak)
    return bak


def replace_with_backup(master, staged):
    """Back up `master`, then move `staged` over it; restore from .bak on failure.

    `staged` must hold at least as many rows as the current master: a merge
    only adds or replaces records, so a shorter file means a broken merge.
    A locked replace is retried with backoff (`replace_retry`); the backup is
    written first, so the original master survives a failed replace.
    """
    before = count_lines(master)
    if count_lines(staged) < before:
        raise RuntimeError(
            f"refusing to replace {master}: {count_lines(staged)} rows < {before} rows"
        )
    bak = rotate_backup(master)
    try:
        replace_retry(staged, master)
    except OSError:
        if bak:
            try:
                shutil.copy2(bak, master)
            except OSError:
                pass
        raise
    return bak


def tail_line(path, limit=4096):
    """The last non-empty line of a file (small read from the end)."""
    try:
        with open(path, "rb") as f:
            f.seek(0, os.SEEK_END)
            size = f.tell()
            f.seek(max(0, size - limit))
            data = f.read().decode("utf-8", "replace")
    except OSError:
        return ""
    lines = [line for line in data.splitlines() if line.strip()]
    return lines[-1] if lines else ""


def brief_plan(path):
    """One line from a plan summary JSON (`doe` or `lanes` schema)."""
    try:
        with open(path, encoding="utf-8") as f:
            doc = json.load(f)
    except (OSError, ValueError):
        return ""
    s = doc.get("summary", {})
    if "phase_counts" in s:
        p = s["phase_counts"]
        lc = s.get("lane_counts", {})
        t = s.get("tunnels", {})
        return (
            f"lanes: opening={lc.get('opening', 0)} middlegame={lc.get('middlegame', 0)} "
            f"endgame={lc.get('endgame', 0)} | phases: {p.get('opening', 0)}/"
            f"{p.get('middlegame', 0)}/{p.get('endgame', 0)} min_pieces={s.get('min_pieces')} "
            f"| tunnels: anchors={t.get('anchors', 0)} reached={t.get('reached', 0)} "
            f"tasks={t.get('tasks', 0)}"
        )
    return (
        f"plan-doe: evaluated={s.get('evaluated')} entries={s.get('entries_emitted')} "
        f"unique_keys={s.get('unique_keys')} no_record_leaves={s.get('no_record_leaves')}"
    )


def run(argv, log, out_path=None):
    """Run a child command; with `out_path` its stdout goes to that file and
    only the last line is logged (plan output can be tens of thousands of rows)."""
    log(" ".join(argv))
    if out_path is None:
        subprocess.run(argv, check=True)
        return
    with open(out_path, "w", encoding="utf-8") as f:
        subprocess.run(argv, check=True, stdout=f)
    tail = tail_line(out_path)
    if tail:
        log(f"  -> {out_path}: {tail[:200]}")


def build_book(args, cfg, log, logdir=None):
    """Rebuild the .bin from the master atomically; return the master line count."""
    tmp = args.book + ".tmp"
    out = os.path.join(logdir, "build.log") if logdir else None
    run(build_argv(args.bin, args.master, tmp, cfg), log, out)
    os.replace(tmp, args.book)
    return count_lines(args.master)


def write_jsonl(path, rows):
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        for row in rows:
            f.write(json.dumps(row, separators=(",", ":")) + "\n")


def make_todo(tasks, multipv, min_depth):
    """Lane tasks -> run_stockfish_todo rows (the frontier_todo.py schema)."""
    return [
        {"key": t["key"], "fen": t["fen"], "ply": t["ply"], "multipv": multipv,
         "min_depth": min_depth, "r_dag": t.get("r"), "priority": t.get("priority")}
        for t in tasks
    ]


def eval_wave(todo_path, wave_path, stockfish, depth, threads, hash_mb, log):
    """Evaluate one todo into `wave_path`; return the number of rows written."""
    run([sys.executable, os.path.join(HERE, "run_stockfish_todo.py"), todo_path,
         "-o", wave_path, "--engine", *stockfish, "--depth", str(depth),
         "--threads", str(threads), "--hash", str(hash_mb), "--limit", "0"], log)
    return count_lines(wave_path)


def update_state_from_plan(state, summary, alloc):
    """Store the plan statistics and the lane allocation of this cycle."""
    state["phase_counts"] = summary.get("phase_counts", {})
    state["min_pieces"] = summary.get("min_pieces")
    state["max_ply_seen"] = summary.get("max_ply_seen")
    state["lane_allocs"] = dict(alloc)
    state["lane_counts"] = summary.get("lane_counts", {})
    state["tunnels"] = summary.get("tunnels", {})
    return state


def mark_built(state, lines):
    state["last_build_evals"] = lines
    state["evals_since_build"] = 0
    state["cycles_since_build"] = 0
    return state


def final_build(args, cfg, state, log, reason):
    """Guarantee the final .bin matches the master before the loop exits."""
    if state.get("evals_since_build", 0) <= 0 and os.path.exists(args.book):
        log(f"final build: {args.book} is up to date ({reason})")
        return False
    lines = build_book(args, cfg, log, logdir=args.work)
    mark_built(state, lines)
    log(f"final build: {args.book} from {lines} master positions ({reason})")
    return True


def run_legacy_cycle(args, cfg, state, cycle, wdir, log):
    """One legacy cycle (v0.9.8 behaviour); (evaluated, new) or None if empty."""
    run(plan_argv(args.bin, args.master, args.freq, wdir, cfg), log,
        os.path.join(wdir, "plan.jsonl"))
    brief = brief_plan(os.path.join(wdir, "plan.summary.json"))
    if brief:
        log(brief)
    n_tasks = count_lines(os.path.join(wdir, "tasks.jsonl"))
    if n_tasks == 0:
        return None
    todo = os.path.join(wdir, "todo.jsonl")
    run([sys.executable, os.path.join(HERE, "frontier_todo.py"),
         os.path.join(wdir, "tasks.jsonl"), "-o", todo,
         "--multipv", str(args.multipv), "--min-depth", str(args.depth),
         "--limit", str(state["limit"])], log)
    wave = os.path.join(wdir, "wave.jsonl")
    evaluated = eval_wave(todo, wave, args.stockfish, args.depth, args.threads,
                          args.hash, log)
    before = count_lines(args.master)
    merged = os.path.join(wdir, "master.next.jsonl")
    run([args.bin, "merge-evals", "-o", merged, args.master, wave], log)
    replace_with_backup(args.master, merged)
    new_positions = count_lines(args.master) - before
    return evaluated, new_positions


def run_reach_cycle(args, cfg, state, cycle, wdir, log):
    """One reach-phase cycle; None when the three lanes are all empty."""
    run(lanes_argv(args.bin, args.master, wdir, cfg), log,
        os.path.join(wdir, "plan.stdout"))
    brief = brief_plan(os.path.join(wdir, "plan.summary.json"))
    if brief:
        log(brief)
    with open(os.path.join(wdir, "lanes.json"), encoding="utf-8") as f:
        plan = json.load(f)
    summary = plan["summary"]
    lanes = plan["lanes"]
    available = {lane: len(lanes.get(lane, [])) for lane in LANES}
    alloc = allocate_budget(state["limit"], available, LANE_SHARES)
    if sum(alloc.values()) == 0:
        update_state_from_plan(state, summary, alloc)
        return None
    log("alloc: " + " ".join(f"{l}={alloc[l]}/{available[l]}" for l in LANES))
    selected = {lane: lanes.get(lane, [])[: alloc[lane]] for lane in LANES}
    waves = []
    evaluated = 0
    promoted = 0
    for lane in ("opening", "endgame"):
        if not selected[lane]:
            continue
        todo = os.path.join(wdir, f"todo_{lane}.jsonl")
        write_jsonl(todo, make_todo(selected[lane], LANE_MULTIPV[lane], cfg["deep_depth"]))
        wave = os.path.join(wdir, f"wave_{lane}.jsonl")
        evaluated += eval_wave(todo, wave, args.stockfish, cfg["deep_depth"],
                               args.threads, args.hash, log)
        if count_lines(wave) > 0:
            waves.append(wave)
    mid = selected["middlegame"]
    if mid:
        screen_depth, promote_depth = lane_depths(
            "middlegame", cfg["screen_depth"], cfg["deep_depth"])
        todo = os.path.join(wdir, "todo_middlegame_screen.jsonl")
        write_jsonl(todo, make_todo(mid, LANE_MULTIPV["middlegame"], screen_depth))
        wave = os.path.join(wdir, "wave_middlegame_screen.jsonl")
        evaluated += eval_wave(todo, wave, args.stockfish, screen_depth,
                               args.threads, args.hash, log)
        if count_lines(wave) > 0:
            waves.append(wave)
        if promote_depth is not None:
            chosen = select_promoted(mid, cfg["promote_ratio"])
            promoted = len(chosen)
            if chosen:
                todo = os.path.join(wdir, "todo_middlegame_deep.jsonl")
                write_jsonl(todo, make_todo(chosen, LANE_MULTIPV["middlegame"], promote_depth))
                wave = os.path.join(wdir, "wave_middlegame_deep.jsonl")
                evaluated += eval_wave(todo, wave, args.stockfish, promote_depth,
                                       args.threads, args.hash, log)
                if count_lines(wave) > 0:
                    waves.append(wave)
            log(f"promote: {promoted}/{len(mid)} middlegame tasks -> depth {promote_depth}")
    before = count_lines(args.master)
    new_positions = 0
    if waves:
        merged = os.path.join(wdir, "master.next.jsonl")
        run([args.bin, "merge-evals", "-o", merged, args.master, *waves], log)
        replace_with_backup(args.master, merged)
        new_positions = count_lines(args.master) - before
    state["cycles"] = cycle
    state["total_evals"] = state.get("total_evals", 0) + evaluated
    state["promoted"] = state.get("promoted", 0) + promoted
    state["promoted_last"] = promoted
    state["evals_since_build"] = state.get("evals_since_build", 0) + new_positions
    state["cycles_since_build"] = state.get("cycles_since_build", 0) + 1
    update_state_from_plan(state, summary, alloc)
    built = False
    if build_due(state["evals_since_build"], state["cycles_since_build"],
                 cfg["build_every_new"], cfg["build_every_cycles"]):
        mark_built(state, build_book(args, cfg, log, logdir=wdir))
        built = True
    state["limit"] = next_limit(state["limit"], new_positions, evaluated,
                                args.limit_min, args.limit_max)
    entry = {
        "cycle": cycle, "next_limit": state["limit"], "lane_allocs": dict(alloc),
        "evaluated": evaluated, "new_positions": new_positions,
        "promoted": promoted, "built": built,
        "phase_counts": summary.get("phase_counts", {}),
        "min_pieces": summary.get("min_pieces"),
        "tunnels": summary.get("tunnels", {}),
    }
    log(f"cycle {cycle} done: evaluated={evaluated} new={new_positions} "
        f"promoted={promoted} built={built} next_limit={state['limit']} "
        f"total_evals={state['total_evals']}")
    return record_cycle(state, entry)


def parse_args(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--master", required=True, help="evaluation master JSONL (updated in place)")
    ap.add_argument("--freq", required=True, help="gm.freq.jsonl from make_freq_table.py")
    ap.add_argument("--work", required=True, help="scratch directory for this loop")
    ap.add_argument("--book", required=True, help="Polyglot .bin to rebuild")
    ap.add_argument("--bin", default=os.path.join(ROOT, "target", "release", "polywdl"))
    ap.add_argument("--stockfish", nargs="+", default=["stockfish"])
    ap.add_argument("--policy", choices=("legacy", "reach-phase"), default="legacy",
                    help="legacy = v0.9.8 loop; reach-phase = v1.0 three-lane loop")
    ap.add_argument("--stop-file", default=None, help="touch this file to stop after the current cycle")
    ap.add_argument("--max-ply", type=int, default=50)
    ap.add_argument("--endgame-pieces", type=int, default=12)
    ap.add_argument("--endgame-max-ply", type=int, default=120)
    ap.add_argument("--endgame-boost", type=float, default=2.0)
    ap.add_argument("--multipv", type=int, default=5, help="legacy MultiPV (and build-book MultiPV)")
    ap.add_argument("--max-tasks", type=int, default=3000, help="legacy plan-doe task cap")
    ap.add_argument("--limit", type=int, default=40, help="starting evaluations per cycle")
    ap.add_argument("--limit-min", type=int, default=20)
    ap.add_argument("--limit-max", type=int, default=400)
    ap.add_argument("--depth", type=int, default=14, help="legacy evaluation depth")
    ap.add_argument("--threads", type=int, default=2)
    ap.add_argument("--hash", type=int, default=64)
    ap.add_argument("--max-cycles", type=int, default=0, help="0 = no cycle cap")
    ap.add_argument("--max-total-evals", type=int, default=0, help="0 = no evaluation cap")
    # reach-phase options (ignored by the legacy policy)
    ap.add_argument("--screen-depth", type=int, default=10,
                    help="reach-phase: middlegame screen depth (0 = single depth mode)")
    ap.add_argument("--deep-depth", type=int, default=16,
                    help="reach-phase: deep depth (opening, tunnel, promoted middlegame)")
    ap.add_argument("--promote-ratio", type=float, default=0.2,
                    help="reach-phase: top share of screened middlegame tasks promoted to deep")
    ap.add_argument("--gap-scale", type=float, default=1.0,
                    help="reach-phase: gap scale (u points) of sharpness = 1/(1+gap/scale)")
    ap.add_argument("--tunnel-anchors", type=int, default=8)
    ap.add_argument("--tunnel-beam", type=int, default=2)
    ap.add_argument("--tunnel-min-depth", type=int, default=0,
                    help="reach-phase: tunnel records shallower than this are re-evaluation tasks (0 = off)")
    ap.add_argument("--plan-max-tasks", type=int, default=500,
                    help="reach-phase: most tasks kept per lane by plan-lanes")
    ap.add_argument("--build-every-new", type=int, default=None,
                    help="rebuild when this many new positions arrived (reach-phase default 200)")
    ap.add_argument("--build-every-cycles", type=int, default=None,
                    help="rebuild after this many cycles (reach-phase default 5)")
    return ap.parse_args(argv)


def ap_error(message):
    print(f"auto_frontier: {message}", file=sys.stderr)
    raise SystemExit(2)


def main(argv=None):
    args = parse_args(argv)
    reach = args.policy == "reach-phase"
    cfg = {
        "max_ply": args.max_ply, "endgame_pieces": args.endgame_pieces,
        "endgame_max_ply": args.endgame_max_ply, "endgame_boost": args.endgame_boost,
        "multipv": args.multipv, "max_tasks": args.max_tasks,
        "max_cycles": args.max_cycles, "max_total_evals": args.max_total_evals,
    }
    if reach:
        if args.screen_depth and args.deep_depth <= args.screen_depth:
            ap_error("--deep-depth must be > --screen-depth")
        if args.promote_ratio <= 0 or args.promote_ratio > 1:
            ap_error("--promote-ratio must be in (0, 1]")
        cfg.update({
            "freq": args.freq, "screen_depth": args.screen_depth,
            "deep_depth": args.deep_depth, "promote_ratio": args.promote_ratio,
            "gap_scale": args.gap_scale, "tunnel_anchors": args.tunnel_anchors,
            "tunnel_beam": args.tunnel_beam, "tunnel_min_depth": args.tunnel_min_depth,
            "plan_max_tasks": args.plan_max_tasks,
            "build_every_new": 200 if args.build_every_new is None else args.build_every_new,
            "build_every_cycles": 5 if args.build_every_cycles is None else args.build_every_cycles,
        })
    else:
        cfg["build_every_new"] = args.build_every_new or 0
        cfg["build_every_cycles"] = args.build_every_cycles or 0
    os.makedirs(args.work, exist_ok=True)
    atexit.register(release_lock, acquire_lock(args.work))
    state_path = os.path.join(args.work, "state.json")
    state = ensure_state(load_state(state_path))
    if state["limit"] is None:
        state["limit"] = args.limit

    def log(msg):
        print(time.strftime("%H:%M:%S"), msg, flush=True)

    reason = None
    while True:
        if args.stop_file and os.path.exists(args.stop_file):
            log("stop file present; exiting")
            reason = "stop file"
            break
        why = budget_exhausted(state, cfg)
        if why:
            log(f"budget reached: {why}; exiting")
            reason = why
            break
        cycle = state["cycles"] + 1
        wdir = os.path.join(args.work, f"cycle{cycle:04d}")
        os.makedirs(wdir, exist_ok=True)
        log(f"cycle {cycle}: limit={state['limit']} policy={args.policy}")
        if reach:
            entry = run_reach_cycle(args, cfg, state, cycle, wdir, log)
            if entry is None:
                log("frontier empty; exiting")
                reason = "frontier empty"
                save_state(state_path, state)
                break
        else:
            out = run_legacy_cycle(args, cfg, state, cycle, wdir, log)
            if out is None:
                log("frontier empty; exiting")
                reason = "frontier empty"
                save_state(state_path, state)
                break
            evaluated, new_positions = out
            state["cycles"] = cycle
            state["total_evals"] = state.get("total_evals", 0) + evaluated
            state["evals_since_build"] = state.get("evals_since_build", 0) + new_positions
            state["cycles_since_build"] = state.get("cycles_since_build", 0) + 1
            if build_due(state["evals_since_build"], state["cycles_since_build"],
                         cfg["build_every_new"], cfg["build_every_cycles"]):
                mark_built(state, build_book(args, cfg, log, logdir=wdir))
            state["limit"] = next_limit(state["limit"], new_positions, evaluated,
                                        args.limit_min, args.limit_max)
            save_state(state_path, state)
            log(f"cycle {cycle} done: evaluated={evaluated} new={new_positions} "
                f"next_limit={state['limit']} total_evals={state['total_evals']}")
            continue
        save_state(state_path, state)
    final_build(args, cfg, state, log, reason or "loop end")
    save_state(state_path, state)
    log(f"exit: {reason} cycles={state['cycles']} total_evals={state['total_evals']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
