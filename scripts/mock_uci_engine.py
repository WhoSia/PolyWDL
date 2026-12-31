#!/usr/bin/env python3
"""A tiny fake UCI engine for runner tests. It does not analyse anything.

The first argument picks a behaviour: ok, mate, bounds, short, illegal,
shallow or crash. Scores are from the side to move, as UCI requires.
"""

import sys

import chess


def search(board, mode, multipv, depth):
    if mode == "crash":
        sys.exit(3)
    moves = sorted(board.legal_moves, key=lambda m: m.uci())[:multipv]
    if mode == "short":
        moves = moves[:-1]
    if mode == "shallow":
        depth = 3
    for d in (depth - 1, depth):
        for rank, move in enumerate(moves, 1):
            score = "mate 2" if mode == "mate" and rank == 1 else f"cp {100 - 10 * rank}"
            uci = "a1a1" if mode == "illegal" else move.uci()
            wdl = "wdl 500 400 100"
            print(f"info depth {d} multipv {rank} score {score} {wdl} nodes {d * 1000} pv {uci}")
    if mode == "bounds":
        # A deeper, unfinished iteration that must not be reported.
        print(f"info depth {depth + 1} multipv 1 score cp 999 lowerbound pv {moves[0].uci()}")
    print(f"bestmove {moves[0].uci()}")


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "ok"
    board, multipv = chess.Board(), 1
    for raw in sys.stdin:
        words = raw.split()
        if not words:
            continue
        if words[0] == "uci":
            print("id name MockEngine")
            print("option name MultiPV type spin default 1 min 1 max 500")
            print("option name UCI_ShowWDL type check default false")
            print("uciok")
        elif words[0] == "isready":
            print("readyok")
        elif words[:3] == ["setoption", "name", "MultiPV"]:
            multipv = int(words[-1])
        elif words[0] == "position":
            end = words.index("moves") if "moves" in words else len(words)
            board = chess.Board() if words[1] == "startpos" else chess.Board(" ".join(words[2:end]))
            for move in words[end + 1 :]:
                board.push_uci(move)
        elif words[0] == "go":
            search(board, mode, multipv, int(words[words.index("depth") + 1]))
        elif words[0] == "quit":
            return
        sys.stdout.flush()


if __name__ == "__main__":
    main()
