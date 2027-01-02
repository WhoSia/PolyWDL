#!/usr/bin/env python3
"""Cloud-eval lookups for a small set of positions (free, CC0 data).

GET https://lichess.org/api/cloud-eval?fen=<FEN>&multiPv=<N>
Each answer is stored once in a JSONL cache, keyed by the Polyglot key, and
labelled `sf_ver: lichess_cloud_mixed` so it is never mixed with sf_19 records.
Bulk work belongs in filter_lichess_eval_dump.py, not here.
"""

import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

import chess
import chess.polyglot

from uci_records import board_from_fen

API = "https://lichess.org/api/cloud-eval"
SF_VER = "lichess_cloud_mixed"


def board_key(board):
    return f"{chess.polyglot.zobrist_hash(board):016x}"


def query_url(board, multipv):
    return API + "?" + urllib.parse.urlencode({"fen": board.fen(), "multiPv": multipv})


def parse_response(body, board):
    """Schema-compatible record; every PV move must be legal from `board`."""
    pvs = []
    for item in body.get("pvs") or []:
        walk, line = board.copy(stack=False), []
        for text in item["moves"].split():
            move = chess.Move.from_uci(text)
            if move not in walk.legal_moves:
                raise ValueError(f"illegal move {text} in cloud PV")
            line.append(text)
            walk.push(move)
        kind = {"mate": item["mate"]} if "mate" in item else {"cp": item["cp"]}
        pvs.append({**kind, "line": " ".join(line)})
    if not pvs:
        raise ValueError("cloud answer has no PV")
    block = {"pvs": pvs, "knodes": body.get("knodes", 0), "depth": body["depth"]}
    fen4 = " ".join(board.fen().split()[:4])
    return {"fen": fen4, "evals": [block], "sf_ver": SF_VER, "source": "lichess_cloud_api"}


def http_fetch(url):
    """(status, retry_after_seconds, body_bytes). Network errors raise OSError."""
    req = urllib.request.Request(url, headers={"User-Agent": "polywdl-cloud-eval/1.0"})
    try:
        with urllib.request.urlopen(req, timeout=30) as resp:
            return resp.status, resp.headers.get("Retry-After"), resp.read()
    except urllib.error.HTTPError as err:
        return err.code, err.headers.get("Retry-After"), b""


def get_with_retries(url, fetch, sleep, max_retries):
    """Body dict, or None for 404 (not in the cloud). Backs off on 429/5xx."""
    wait = 2.0
    for attempt in range(max_retries + 1):
        try:
            status, retry_after, body = fetch(url)
        except OSError:
            status, retry_after, body = 0, None, b""
        if status == 200:
            return json.loads(body)
        if status == 404:
            return None
        if status == 429 or status == 0 or status >= 500:
            if attempt == max_retries:
                break
            delay = float(retry_after) if retry_after and retry_after.isdigit() else wait
            sleep(min(delay, 120.0))
            wait = min(wait * 2, 120.0)
            continue
        raise RuntimeError(f"cloud-eval HTTP {status}")
    raise RuntimeError("cloud-eval gave up after retries")


def load_cache(path):
    cache = {}
    if os.path.exists(path):
        with open(path) as f:
            for line in f:
                try:
                    rec = json.loads(line)
                except ValueError:
                    continue  # torn last line from a killed run
                cache[rec["key"]] = rec["record"]
    return cache


def lookup(fens, cache_path, multipv, fetch, sleep, delay, max_retries, max_requests):
    cache, out, requests = load_cache(cache_path), {}, 0
    with open(cache_path, "a") as cache_file:
        for fen in fens:
            board = board_from_fen(fen)
            key = board_key(board)
            if key in cache:
                out[key] = cache[key]
                continue
            if requests >= max_requests:
                break
            if requests:
                sleep(delay)
            requests += 1
            body = get_with_retries(query_url(board, multipv), fetch, sleep, max_retries)
            if body is None:
                continue
            record = parse_response(body, board)
            cache[key] = out[key] = record
            cache_file.write(json.dumps({"key": key, "record": record}) + "\n")
            cache_file.flush()
    return out


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("fens", nargs="*", help="4- or 6-field FENs")
    p.add_argument("--fen-file", help="one FEN per line")
    p.add_argument("--cache", default="data/lichess_cloud_cache.jsonl")
    p.add_argument("--multipv", type=int, default=5)
    p.add_argument("--delay", type=float, default=1.0)
    p.add_argument("--max-retries", type=int, default=5)
    p.add_argument("--max-requests", type=int, default=100)
    args = p.parse_args(argv)
    fens = list(args.fens)
    if args.fen_file:
        with open(args.fen_file) as f:
            fens += [line.strip() for line in f if line.strip()]
    os.makedirs(os.path.dirname(os.path.abspath(args.cache)), exist_ok=True)
    out = lookup(fens, args.cache, args.multipv, http_fetch, time.sleep,
                 args.delay, args.max_retries, args.max_requests)
    print(f"answers: {len(out)} of {len(fens)} -> {args.cache}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
