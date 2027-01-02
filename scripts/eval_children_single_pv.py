#!/usr/bin/env python3
"""Value each child position alone (MultiPV=1), then join to parent records.

For every candidate move of every parent in the candidate tree, the child
board is valued by a single-PV search. Values are cached by Polyglot key, so
a transposition is searched once and reused by every parent that reaches it.
The join writes one Lichess-schema record per parent, with one PV per
candidate (white POV cp or mate; line = move + child PV). build-book then reads
those records as usual.

build-book keeps only the first --multipv PVs of a record (default 5): build
with --profile adaptive, whose multipv 0 keeps every PV line, or --multipv 0.
A fixed --multipv must be at least the largest candidate count (reported at
the end).

Engine handling (start, timeout, retry, restart) is shared with
run_stockfish_todo.py. Standard library plus python-chess.
"""
import argparse
import json
import os
import sys
import time

import chess
import chess.engine
import chess.polyglot

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import uci_records  # noqa: E402
from run_stockfish_todo import TRANSIENT_ERRORS, close_quietly, retry_delay  # noqa: E402

TERMINAL_DEPTH = 99  # exact: a game-over position needs no search


def fen4(board):
    return " ".join(board.fen().split()[:4])


def terminal_record(board):
    """Record for a game-over child (no engine), or None if the game goes on."""
    if not board.is_game_over(claim_draw=False):
        return None
    if board.is_checkmate():
        score = {"mate": -1 if board.turn == chess.WHITE else 1}
    else:
        score = {"cp": 0}
    pv = {**score, "line": ""}
    return {"fen": fen4(board), "evals": [{"pvs": [pv], "knodes": 0, "depth": TERMINAL_DEPTH}]}


def board_of(fen):
    return uci_records.board_from_fen(fen)


def load_cache(path):
    """Polyglot key -> deepest cached single-PV record."""
    cache = {}
    if not os.path.exists(path):
        return cache
    with open(path, encoding="utf-8") as f:
        for line in f:
            if not line.strip():
                continue
            rec = json.loads(line)
            key = chess.polyglot.zobrist_hash(board_of(rec["fen"]))
            depth = rec["evals"][0]["depth"]
            if key not in cache or depth > cache[key]["evals"][0]["depth"]:
                cache[key] = rec
    return cache


def start_engine(cmd, threads, hash_mb, timeout):
    engine = chess.engine.SimpleEngine.popen_uci(cmd, timeout=timeout)
    options = {"Threads": threads, "Hash": hash_mb}
    engine.configure({k: v for k, v in options.items() if k in engine.options})
    return engine


def value_child(engine, board, depth, restart):
    """(record, engine) for one child: terminal, or a single-PV search with retries.

    `restart(engine)` returns a fresh engine after a transient failure.
    """
    rec = terminal_record(board)
    if rec is not None:
        return rec, engine
    row = {"key": f"{chess.polyglot.zobrist_hash(board):016x}", "fen": fen4(board),
           "multipv": 1, "min_depth": depth}
    limit = chess.engine.Limit(depth=depth)
    retry = 0
    while True:
        try:
            return uci_records.evaluate(engine, board, row, limit), engine
        except ValueError as err:
            print(f"failed {row['key']}: {err}", file=sys.stderr)
            return None, engine
        except TRANSIENT_ERRORS as err:
            close_quietly(engine)
            if retry >= RETRIES:
                print(f"failed {row['key']} after {RETRIES} retries: {err}", file=sys.stderr)
                return None, restart(engine)
            retry += 1
            time.sleep(retry_delay(retry))
            engine = restart(engine)


RETRIES = 3


def child_of(board, uci):
    child = board.copy(stack=False)
    child.push_uci(uci)
    return child


def evaluate_children(parents, cache, cache_path, depth, limit, engine, restart):
    """Search uncached children of the first `limit` parents; append them to the cache file."""
    counts = {"searched": 0, "cached": 0, "failed": 0}
    with open(cache_path, "a", encoding="utf-8", newline="\n") as out:
        for parent in parents[:limit] if limit else parents:
            board = board_of(parent["fen"])
            for cand in parent["candidates"]:
                child = child_of(board, cand["uci"])
                key = chess.polyglot.zobrist_hash(child)
                if key in cache and cache[key]["evals"][0]["depth"] >= depth:
                    counts["cached"] += 1
                    continue
                rec, engine = value_child(engine, child, depth, restart)
                if rec is None:
                    counts["failed"] += 1
                    continue
                cache[key] = rec
                out.write(json.dumps(rec, separators=(",", ":")) + "\n")
                out.flush()
                counts["searched"] += 1
    return counts, engine


def join(parents, cache):
    """One parent record per parent with a PV for every candidate whose child is valued."""
    records, max_pvs, dropped = [], 0, 0
    for parent in parents:
        board = board_of(parent["fen"])
        pvs, depths = [], []
        for cand in parent["candidates"]:
            child = child_of(board, cand["uci"])
            rec = cache.get(chess.polyglot.zobrist_hash(child))
            if rec is None:
                dropped += 1
                continue
            ev = rec["evals"][0]
            pv = ev["pvs"][0]
            line = " ".join([cand["uci"]] + ([pv["line"]] if pv.get("line") else []))
            score = {"mate": pv["mate"]} if "mate" in pv else {"cp": pv["cp"]}
            pvs.append({**score, "line": line})
            depths.append(ev["depth"])
        if not pvs:
            continue
        max_pvs = max(max_pvs, len(pvs))
        records.append({"fen": parent["fen"],
                        "evals": [{"pvs": pvs, "knodes": 0, "depth": min(depths)}]})
    return records, {"parents": len(records), "max_pvs": max_pvs, "children_missing": dropped}


def read_parents(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def parse_args(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--candidates", required=True, help="tree from seed_opening_candidates.py")
    ap.add_argument("--cache", required=True, help="child value cache (JSONL, appended)")
    ap.add_argument("-o", "--join-out", required=True, help="parent records for build-book")
    ap.add_argument("--engine", nargs="+", default=["stockfish"])
    ap.add_argument("--depth", type=int, default=14)
    ap.add_argument("--threads", type=int, default=1)
    ap.add_argument("--hash", type=int, default=128)
    ap.add_argument("--timeout", type=float, default=60.0)
    ap.add_argument("--limit", type=int, default=0, help="parents to search this run (0 = all)")
    ap.add_argument("--join-only", action="store_true", help="skip the engine, join the cache")
    return ap.parse_args(argv)


def main(argv=None):
    args = parse_args(argv)
    parents = read_parents(args.candidates)
    cache = load_cache(args.cache)
    counts = {"searched": 0, "cached": 0, "failed": 0}
    if not args.join_only:
        def restart(_engine):
            return start_engine(args.engine, args.threads, args.hash, args.timeout)

        engine = start_engine(args.engine, args.threads, args.hash, args.timeout)
        try:
            counts, engine = evaluate_children(parents, cache, args.cache, args.depth,
                                               args.limit, engine, restart)
        finally:
            close_quietly(engine)
    records, summary = join(parents, cache)
    with open(args.join_out, "w", encoding="utf-8", newline="\n") as f:
        for rec in records:
            f.write(json.dumps(rec, separators=(",", ":")) + "\n")
    print(f"children: searched={counts['searched']} cached={counts['cached']} "
          f"failed={counts['failed']} cache_size={len(cache)}")
    print(f"join: parents={summary['parents']} children_missing={summary['children_missing']} "
          f"max_pvs={summary['max_pvs']} -> {args.join_out}")
    if summary["max_pvs"]:
        print(f"build-book: keep all {summary['max_pvs']} PV lines with --profile adaptive "
              f"(multipv 0) or --multipv 0; a fixed --multipv needs >= {summary['max_pvs']}")


if __name__ == "__main__":
    main()
