#!/usr/bin/env python3
"""Audit a Polyglot (.bin) opening book.

Structural checks use only the standard library. When ``python-chess`` is
installed, the script also walks the book from the starting position over
legal moves to measure reachability, illegal entries and depth, and prints
the starting-position move probability table.

Usage:
    python3 scripts/audit_book.py BOOK.bin [--json OUT.json] [--no-bfs] [--strict]

Exit status: 0 when no structural violation is found, 1 otherwise. With
``--strict``, any unreachable book key or illegal move also fails the audit.
"""

import argparse
import collections
import json
import struct
import sys

ENTRY = struct.Struct(">QHHI")
ENTRY_SIZE = ENTRY.size
START_KEY = 0x463B96181691FC9C
MAX_U16_SUM = 65535
HEADROOM_SUM = 65000
CASTLING_RAW = {(4, 7), (4, 0), (60, 63), (60, 56)}  # e1h1 e1a1 e8h8 e8a8


def load_entries(path):
    """Read the whole book; returns (file_size, [(key, move, weight, learn), ...])."""
    with open(path, "rb") as f:
        data = f.read()
    usable = len(data) - (len(data) % ENTRY_SIZE)
    entries = list(ENTRY.iter_unpack(data[:usable]))
    return len(data), entries


def raw_move_fields(raw):
    """Split a Polyglot move into (from_square, to_square, promotion_code)."""
    return (raw >> 6) & 0x3F, raw & 0x3F, (raw >> 12) & 0x7


def raw_to_uci(raw):
    """Render a Polyglot move code as standard UCI (castling e1h1 -> e1g1)."""
    from_sq, to_sq, promo = raw_move_fields(raw)
    if promo == 0:
        to_sq = {(4, 7): 6, (4, 0): 2, (60, 63): 62, (60, 56): 58}.get((from_sq, to_sq), to_sq)
    s = "{}{}{}{}".format(
        chr(97 + from_sq % 8),
        chr(49 + from_sq // 8),
        chr(97 + to_sq % 8),
        chr(49 + to_sq // 8),
    )
    if promo:
        s += " nbrq"[promo] if promo <= 4 else "?"
    return s


def analyze(entries, size_bytes, top_n=5):
    """Structural checks and statistics. Returns (report, by_key)."""
    n = len(entries)
    sorted_ok = True
    first_unsorted = None
    seen_keys = set()
    non_contiguous = 0
    weight_zero = 0
    learn_nonzero = 0
    move_zero = 0
    move_high_bits = 0
    castling = 0
    promotion = 0
    weight_order_violations = 0
    duplicate_moves = 0
    single_move = 0
    max_branch = 0
    sum_max = 0
    sum_max_key = None
    over_u16 = []
    over_headroom = 0
    group_sums = []
    branch_hist = collections.Counter()
    weights = collections.Counter()
    weight_min = None
    weight_max = None
    by_key = {}
    i = 0
    while i < n:
        key = entries[i][0]
        if i > 0 and key < entries[i - 1][0] and sorted_ok:
            sorted_ok = False
            first_unsorted = i
        j = i
        group_sum = 0
        prev_w = None
        moves_in_group = set()
        group_rows = []
        while j < n and entries[j][0] == key:
            _, mv, w, learn = entries[j]
            from_sq, to_sq, promo = raw_move_fields(mv)
            if mv == 0:
                move_zero += 1
            if mv >> 15:
                move_high_bits += 1
            if promo:
                promotion += 1
            if promo == 0 and (from_sq, to_sq) in CASTLING_RAW:
                castling += 1
            if w == 0:
                weight_zero += 1
            if learn != 0:
                learn_nonzero += 1
            if prev_w is not None and w > prev_w:
                weight_order_violations += 1
            prev_w = w
            if mv in moves_in_group:
                duplicate_moves += 1
            moves_in_group.add(mv)
            group_sum += w
            weights[w] += 1
            weight_min = w if weight_min is None or w < weight_min else weight_min
            weight_max = w if weight_max is None or w > weight_max else weight_max
            group_rows.append((mv, w))
            j += 1
        branch = j - i
        branch_hist[branch] += 1
        if branch == 1:
            single_move += 1
        if branch > max_branch:
            max_branch = branch
        if group_sum > sum_max:
            sum_max, sum_max_key = group_sum, key
        if group_sum > MAX_U16_SUM:
            over_u16.append((key, group_sum))
        if group_sum > HEADROOM_SUM:
            over_headroom += 1
        group_sums.append((group_sum, key))
        if key in seen_keys:
            non_contiguous += 1
        seen_keys.add(key)
        by_key[key] = group_rows
        i = j

    total_w = sum(weights.values())
    mean = median = None
    if total_w:
        mean = sum(w * c for w, c in weights.items()) / total_w
        acc = 0
        for w in sorted(weights):
            acc += weights[w]
            if acc * 2 >= total_w:
                median = w
                break
    group_sums.sort(key=lambda x: (-x[0], x[1]))
    unique = len(seen_keys)
    report = {
        "size_bytes": size_bytes,
        "size_mod_16": size_bytes % ENTRY_SIZE,
        "entries": n,
        "unique_keys": unique,
        "sorted_by_key_ascending": sorted_ok,
        "first_unsorted_index": first_unsorted,
        "non_contiguous_key_groups": non_contiguous,
        "duplicate_key_move": duplicate_moves,
        "weight_zero": weight_zero,
        "learn_nonzero": learn_nonzero,
        "move_zero": move_zero,
        "move_high_bits": move_high_bits,
        "within_key_weight_desc_violations": weight_order_violations,
        "weight_min": weight_min,
        "weight_max": weight_max,
        "weight_mean": round(mean, 3) if mean is not None else None,
        "weight_median": median,
        "weight_1_count": weights.get(1, 0),
        "position_sum_max": sum_max,
        "position_sum_max_key": hex(sum_max_key) if sum_max_key is not None else None,
        "positions_sum_gt_65535": len(over_u16),
        "positions_sum_gt_65535_keys": [[hex(k), s] for k, s in over_u16[:20]],
        "positions_sum_gt_65000": over_headroom,
        "branching_max": max_branch,
        "branching_mean": round(n / unique, 3) if unique else 0.0,
        "single_move_positions": single_move,
        "single_move_pct": round(100.0 * single_move / unique, 2) if unique else 0.0,
        "branching_histogram": {str(k): v for k, v in sorted(branch_hist.items())},
        "castling_entries": castling,
        "promotion_entries": promotion,
        "top_weight_sums": [[hex(k), s] for s, k in group_sums[:top_n]],
    }
    return report, by_key


def raw_to_move(board, raw):
    """Decode a Polyglot move for ``python-chess`` (castling king -> rook square)."""
    import chess

    from_sq, to_sq, promo = raw_move_fields(raw)
    promotion = promo + 1 if promo else None  # Polyglot 1..4 = chess KNIGHT..QUEEN (2..5)
    if promotion is None:
        if from_sq == chess.E1 and board.piece_type_at(chess.E1) == chess.KING:
            if to_sq == chess.H1:
                to_sq = chess.G1
            elif to_sq == chess.A1:
                to_sq = chess.C1
        elif from_sq == chess.E8 and board.piece_type_at(chess.E8) == chess.KING:
            if to_sq == chess.H8:
                to_sq = chess.G8
            elif to_sq == chess.A8:
                to_sq = chess.C8
    return chess.Move(from_sq, to_sq, promotion=promotion)


def reachability(by_key):
    """Walk the book from the starting position. Returns None without python-chess."""
    try:
        import chess
        import chess.polyglot
    except ImportError:
        return None

    board = chess.Board()
    start_key = chess.polyglot.zobrist_hash(board)
    visited = {start_key: 0}
    depth_hist = collections.Counter({0: 1})
    branch_hist = collections.Counter()
    illegal = 0
    illegal_samples = []
    transpositions = 0
    max_depth = 0
    leaves = 0
    branch_nodes = 0

    def children_of(key):
        out = []
        for raw, weight in by_key.get(key, []):
            mv = raw_to_move(board, raw)
            out.append((mv, raw, board.is_legal(mv)))
        return out

    root_kids = children_of(start_key)
    branch_hist[len(root_kids)] += 1
    if len(root_kids) > 1:
        branch_nodes += 1
    frames = [[start_key, 0, root_kids, 0]]
    while frames:
        frame = frames[-1]
        key, depth, kids, idx = frame
        if idx >= len(kids):
            frames.pop()
            if frames:
                board.pop()
            continue
        frame[3] += 1
        mv, raw, legal = kids[idx]
        if not legal:
            illegal += 1
            if len(illegal_samples) < 10:
                illegal_samples.append({"key": hex(key), "raw": raw, "uci": raw_to_uci(raw)})
            continue
        board.push(mv)
        child_key = chess.polyglot.zobrist_hash(board)
        if child_key in visited:
            transpositions += 1
            board.pop()
            continue
        d = depth + 1
        visited[child_key] = d
        depth_hist[d] += 1
        if d > max_depth:
            max_depth = d
        child_kids = children_of(child_key)
        branch_hist[len(child_kids)] += 1
        if len(child_kids) > 1:
            branch_nodes += 1
        if not child_kids:
            leaves += 1
            board.pop()
            continue
        frames.append([child_key, d, child_kids, 0])

    unique = len(by_key)
    reachable_with_entries = sum(1 for k in visited if k in by_key)
    unreachable = unique - reachable_with_entries
    return {
        "reachable_positions": len(visited),
        "reachable_positions_with_entries": reachable_with_entries,
        "reachable_leaves_no_entries": leaves,
        "unreachable_key_groups": unreachable,
        "unreachable_pct": round(100.0 * unreachable / unique, 2) if unique else 0.0,
        "illegal_moves_on_reachable": illegal,
        "illegal_samples": illegal_samples,
        "transposition_edges": transpositions,
        "max_depth_ply": max_depth,
        "branch_nodes_ge2": branch_nodes,
        "reachable_branching_histogram": {str(k): v for k, v in sorted(branch_hist.items())},
        "depth_histogram": {str(k): v for k, v in sorted(depth_hist.items())},
    }


def root_table(by_key):
    """Starting-position entries with weights and probabilities."""
    rows = by_key.get(START_KEY)
    if not rows:
        return None
    total = sum(w for _, w in rows)
    try:
        import chess

        board = chess.Board()
    except ImportError:
        board = None
    entries = []
    for raw, w in rows:
        row = {"uci": raw_to_uci(raw), "weight": w, "pct": round(100.0 * w / total, 2)}
        if board is not None:
            mv = raw_to_move(board, raw)
            row["legal"] = board.is_legal(mv)
            if row["legal"]:
                row["san"] = board.san(mv)
        entries.append(row)
    return {"key": hex(START_KEY), "sum": total, "entries": entries}


def structural_ok(report):
    return (
        report["size_mod_16"] == 0
        and report["sorted_by_key_ascending"]
        and report["non_contiguous_key_groups"] == 0
        and report["duplicate_key_move"] == 0
        and report["weight_zero"] == 0
        and report["within_key_weight_desc_violations"] == 0
        and report["move_zero"] == 0
        and report["move_high_bits"] == 0
        and report["positions_sum_gt_65535"] == 0
    )


def print_report(path, report, reach, root):
    print(f"file: {path}")
    print(f"bytes: {report['size_bytes']} (mod 16 = {report['size_mod_16']})")
    print(f"entries: {report['entries']}")
    print(
        f"positions: {report['unique_keys']} "
        f"(non-contiguous key groups: {report['non_contiguous_key_groups']})"
    )
    print(
        f"key_order: ascending={report['sorted_by_key_ascending']} "
        f"first_violation={report['first_unsorted_index']} "
        f"duplicate_key_move={report['duplicate_key_move']}"
    )
    print(
        "entry_checks: weight_zero={weight_zero} learn_nonzero={learn_nonzero} "
        "within_key_weight_violations={within_key_weight_desc_violations} "
        "move_zero={move_zero} move_high_bits={move_high_bits}".format(**report)
    )
    print(
        f"weight_stats: min={report['weight_min']} max={report['weight_max']} "
        f"mean={report['weight_mean']} median={report['weight_median']} "
        f"weight_1={report['weight_1_count']}"
    )
    print(
        f"position_weight_sum: max={report['position_sum_max']} "
        f"(key={report['position_sum_max_key']}) "
        f"over_65535={report['positions_sum_gt_65535']} "
        f"over_65000={report['positions_sum_gt_65000']}"
    )
    if report["positions_sum_gt_65535_keys"]:
        print(f"  over_65535: {report['positions_sum_gt_65535_keys']}")
    print(
        f"branching: max={report['branching_max']} mean={report['branching_mean']} "
        f"single_move={report['single_move_pct']}% "
        f"({report['single_move_positions']} of {report['unique_keys']})"
    )
    print(
        f"castling_entries: {report['castling_entries']} "
        f"promotion_entries: {report['promotion_entries']}"
    )
    if reach is not None:
        print("reachability (from start position, legal moves only):")
        print(
            f"  reachable_positions: {reach['reachable_positions']} "
            f"(with entries: {reach['reachable_positions_with_entries']}, "
            f"leaves without entries: {reach['reachable_leaves_no_entries']})"
        )
        print(
            f"  unreachable_key_groups: {reach['unreachable_key_groups']} "
            f"of {report['unique_keys']} ({reach['unreachable_pct']}%)"
        )
        print(
            f"  illegal_moves_on_reachable: {reach['illegal_moves_on_reachable']} "
            f"transposition_edges: {reach['transposition_edges']} "
            f"max_depth_ply: {reach['max_depth_ply']}"
        )
    elif not reach:
        print("reachability: skipped (install python-chess: pip install chess, or --no-bfs was used)")
    if root:
        print(f"starting position ({root['key']}) weight sum {root['sum']}:")
        for row in root["entries"]:
            san = row.get("san", "")
            print(f"  {row['uci']} {san:<6} weight={row['weight']:<6} {row['pct']:6.2f}%")
    print(f"structural: {'PASS' if structural_ok(report) else 'FAIL'}")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Audit a Polyglot (.bin) opening book.")
    ap.add_argument("book")
    ap.add_argument("--json", metavar="OUT.json", help="write the full report as JSON")
    ap.add_argument("--no-bfs", action="store_true", help="skip the reachability walk")
    ap.add_argument(
        "--strict",
        action="store_true",
        help="fail when book keys are unreachable or reachable entries are illegal",
    )
    args = ap.parse_args(argv)

    size_bytes, entries = load_entries(args.book)
    report, by_key = analyze(entries, size_bytes)
    root = root_table(by_key)
    reach = None
    if not args.no_bfs:
        reach = reachability(by_key)
    report["reachability"] = reach
    report["root"] = root
    report["structural_ok"] = structural_ok(report)

    print_report(args.book, report, reach, root)

    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump(report, f, indent=2)
            f.write("\n")

    ok = report["structural_ok"]
    if args.strict and reach is not None:
        ok = ok and reach["unreachable_key_groups"] == 0 and reach["illegal_moves_on_reachable"] == 0
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
