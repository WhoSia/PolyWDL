"""Turn one UCI analysis of a todo row into a Lichess-schema eval record."""

import chess
import chess.polyglot


def board_from_fen(fen):
    """Board of a 4-field or 6-field FEN.

    A 4-field FEN gets the default clocks `0 1`. A 6-field FEN is used as is.
    The one malformed shape seen in practice, a 6-field FEN with `0 1` appended
    again (8 fields), is cut back to its 6 fields. Any other field count is an error.
    """
    fields = fen.split()
    if len(fields) == 8 and fields[6:] == ["0", "1"]:
        fields = fields[:6]
    if len(fields) == 4:
        fields += ["0", "1"]
    if len(fields) != 6:
        raise ValueError(f"FEN must have 4 or 6 fields: {fen!r}")
    return chess.Board(" ".join(fields))


def board_for(row):
    """Board of a todo row, checked against its Polyglot key."""
    board = board_from_fen(row["fen"])
    if not board.is_valid():
        raise ValueError(f"invalid position: {row['fen']}")
    if chess.polyglot.zobrist_hash(board) != int(row["key"], 16):
        raise ValueError(f"key does not match FEN: {row['fen']}")
    return board


def needed_lines(board, row):
    return min(row["multipv"], board.legal_moves.count())


def deepest_lines(engine, board, row, limit):
    """`(depth, infos)` of the deepest iteration with every line exact."""
    need = needed_lines(board, row)
    depths = {}
    # A fresh `game` object per position sends ucinewgame: no carried-over hash.
    with engine.analysis(board, limit, multipv=need, game=object()) as analysis:
        for info in analysis:
            exact = not (info.get("lowerbound") or info.get("upperbound"))
            if exact and {"depth", "score", "pv"} <= info.keys() and info["pv"]:
                depths.setdefault(info["depth"], {})[info.get("multipv", 1)] = dict(info)
    complete = [d for d, lines in depths.items() if set(range(1, need + 1)) <= lines.keys()]
    if not complete:
        raise ValueError(f"no depth with {need} exact lines")
    depth = max(complete)
    if depth < row["min_depth"]:
        raise ValueError(f"reached depth {depth}, need {row['min_depth']}")
    return depth, [depths[depth][i] for i in range(1, need + 1)]


def evaluate(engine, board, row, limit):
    return to_record(board, row["fen"], *deepest_lines(engine, board, row, limit))


def to_record(board, fen, depth, infos):
    pvs, seen = [], set()
    for info in infos:
        move = info["pv"][0]
        if move not in board.legal_moves or move in seen:
            raise ValueError(f"illegal or repeated PV move {move.uci()}")
        seen.add(move)
        score = info["score"].white()
        line, walk = [], board.copy(stack=False)
        for step in info["pv"]:
            if step not in walk.legal_moves:
                break
            line.append(step.uci())
            walk.push(step)
        kind = {"mate": score.mate()} if score.is_mate() else {"cp": score.score()}
        pvs.append({**kind, "line": " ".join(line)})
    nodes = max(info.get("nodes", 0) for info in infos)
    return {"fen": fen, "evals": [{"pvs": pvs, "knodes": nodes // 1000, "depth": depth}]}
