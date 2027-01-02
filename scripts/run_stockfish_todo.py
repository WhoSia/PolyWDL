#!/usr/bin/env python3
"""Evaluate stockfish_todo.jsonl and write Lichess-schema eval JSONL.

One record per position, appended and flushed, so an interrupted run resumes
where it stopped, and only with the engine and options recorded in
`<out>.engine.json`. `cp` and `mate` are written from White's point of view.

Requires: pip install chess, and a UCI engine.
"""

import argparse
import json
import os
import sys
import time

import chess
import chess.engine
import chess.polyglot

import engine_meta
from uci_records import board_for, evaluate, needed_lines


def start_engine(args):
    """Start the UCI engine and apply the Threads/Hash options."""
    engine = chess.engine.SimpleEngine.popen_uci(args.engine, timeout=args.timeout)
    options = {"Threads": args.threads, "Hash": args.hash}
    engine.configure({k: v for k, v in options.items() if k in engine.options})
    return engine


def close_quietly(engine):
    """Close the engine; an engine that already died is not an error here."""
    try:
        engine.close()
    except Exception:
        pass


def finished_keys(path, rows):
    """Keys already in `path`. A torn last line (killed run) is cut off."""
    if not os.path.exists(path):
        return set()
    with open(path, "rb+") as f:
        data = f.read()
        keep = data.rfind(b"\n") + 1
        if keep != len(data):
            f.truncate(keep)
    wanted = {int(r["key"], 16): r for r in rows}
    done = set()
    for number, line in enumerate(data[:keep].splitlines(), 1):
        try:
            record = json.loads(line)
            board = chess.Board(record["fen"] + " 0 1")
            block = record["evals"][0]
            key = chess.polyglot.zobrist_hash(board)
        except (ValueError, KeyError, IndexError, TypeError) as err:
            raise SystemExit(f"{path}:{number}: not a result record ({err})")
        row = wanted.get(key)
        if row and (
            block["depth"] < row["min_depth"] or len(block["pvs"]) < needed_lines(board, row)
        ):
            # build-book keeps the first record of a key, so appending cannot fix it.
            raise SystemExit(f"{path}:{number}: weaker than requested; use a new --out")
        done.add(key)
    return done


def parse_args(argv):
    ap = argparse.ArgumentParser(description="Run stockfish_todo.jsonl through a UCI engine.")
    ap.add_argument("todo")
    ap.add_argument("-o", "--out", required=True, help="result JSONL (appended to)")
    ap.add_argument("--engine", nargs="+", default=["stockfish"], help="engine command")
    ap.add_argument("--depth", type=int, help="search depth (default: each row's min_depth)")
    ap.add_argument("--threads", type=int, default=1, help="1 keeps runs reproducible")
    ap.add_argument("--hash", type=int, default=128, help="hash size in MB")
    ap.add_argument("--limit", type=int, default=20, help="positions this run; 0 = all")
    ap.add_argument("--timeout", type=float, default=60.0, help="engine handshake seconds")
    args = ap.parse_args(argv)
    if args.limit < 0:
        ap.error("--limit must be >= 0")
    return args


def main(argv=None):
    args = parse_args(argv)
    with open(args.todo, encoding="utf-8") as f:
        rows = [json.loads(line) for line in f if line.strip()]
    wanted = engine_meta.identity(args.engine, args.threads, args.hash, args.depth, rows)
    meta = engine_meta.check(args.out, wanted)  # before the output is touched
    done = finished_keys(args.out, rows)
    pending = [r for r in rows if int(r["key"], 16) not in done]
    batch = pending[: args.limit] if args.limit else pending
    written = failed = 0
    began = None
    if batch:
        engine = start_engine(args)
        try:
            name = engine.id.get("name", "unknown")
            meta = engine_meta.start(meta, wanted, name)
            engine_meta.save(args.out, meta)
            began = time.monotonic()
            with open(args.out, "a", encoding="utf-8", newline="\n") as out:
                for row in batch:
                    try:
                        depth = max(args.depth or 0, row["min_depth"])
                        record = evaluate(
                            engine, board_for(row), row, chess.engine.Limit(depth=depth)
                        )
                    except ValueError as err:
                        failed += 1
                        print(f"failed {row['key']}: {err}", file=sys.stderr)
                        continue
                    out.write(json.dumps(record, separators=(",", ":")) + "\n")
                    out.flush()
                    written += 1
        finally:
            close_quietly(engine)
            if meta is not None and began is not None:
                meta["runs"][-1].update(
                    seconds=round(time.monotonic() - began, 3), written=written, failed=failed
                )
                engine_meta.save(args.out, meta)
        print(f"engine: {name}")
    print(
        f"todo={len(rows)} already_done={len(rows) - len(pending)} written={written} "
        f"failed={failed} remaining={len(pending) - written} -> {args.out}"
    )
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
