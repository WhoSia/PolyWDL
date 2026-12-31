#!/usr/bin/env python3
"""Head-to-head benchmark: a PolyWDL book against GMopenings.bin.

Structure, weight, branching and entropy metrics use only the standard
library. When ``python-chess`` is installed the script also walks the book
from the starting position over legal moves to measure reachability,
transposition convergence, ply depth and a fixed list of opening probes.

Usage:
    python3 scripts/bench_vs_gmopenings.py BOOK.bin [--baseline GM.bin]
        [--json OUT.json] [--md OUT.md] [--top N]

Exit status: 0 on success, 1 when a book cannot be read.
"""

import argparse
import collections
import hashlib
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import audit_book as audit  # noqa: E402

# Fixed opening probes: (label, UCI moves from the start position).
PROBES = [
    ("start", []),
    ("1.e4", ["e2e4"]),
    ("1.d4", ["d2d4"]),
    ("1.c4", ["c2c4"]),
    ("1.Nf3", ["g1f3"]),
    ("1.b3", ["b2b3"]),
    ("1.g3", ["g2g3"]),
    ("1.f4", ["f2f4"]),
    ("1.e4 e5", ["e2e4", "e7e5"]),
    ("Sicilian 1.e4 c5", ["e2e4", "c7c5"]),
    ("French 1.e4 e6", ["e2e4", "e7e6"]),
    ("Caro-Kann 1.e4 c6", ["e2e4", "c7c6"]),
    ("Scandinavian 1.e4 d5", ["e2e4", "d7d5"]),
    ("Pirc 1.e4 d6", ["e2e4", "d7d6"]),
    ("Modern 1.e4 g6", ["e2e4", "g7g6"]),
    ("Ruy Lopez", ["e2e4", "e7e5", "g1f3", "b8c6", "f1b5"]),
    ("Italian", ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4"]),
    ("Petrov", ["e2e4", "e7e5", "g1f3", "g8f6"]),
    ("King's Gambit", ["e2e4", "e7e5", "f2f4"]),
    ("Open Sicilian 3.d4", ["e2e4", "c7c5", "g1f3", "d7d6", "d2d4"]),
    ("Sicilian Najdorf", ["e2e4", "c7c5", "g1f3", "d7d6", "d2d4", "c5d4",
                          "f3d4", "g8f6", "b1c3", "a7a6"]),
    ("Sicilian Dragon", ["e2e4", "c7c5", "g1f3", "d7d6", "d2d4", "c5d4",
                         "f3d4", "g8f6", "b1c3", "g7g6"]),
    ("French 3.Nc3", ["e2e4", "e7e6", "d2d4", "d7d5", "b1c3"]),
    ("French Advance 3.e5", ["e2e4", "e7e6", "d2d4", "d7d5", "e4e5"]),
    ("Caro-Kann 3.Nc3", ["e2e4", "c7c6", "d2d4", "d7d5", "b1c3"]),
    ("Caro-Kann Advance 3.e5", ["e2e4", "c7c6", "d2d4", "d7d5", "e4e5"]),
    ("Panov Attack", ["e2e4", "c7c6", "d2d4", "d7d5", "e4d5", "c6d5", "c2c4"]),
    ("QGD 2.c4", ["d2d4", "d7d5", "c2c4"]),
    ("QGD ...e6", ["d2d4", "d7d5", "c2c4", "e7e6"]),
    ("QGA ...dxc4", ["d2d4", "d7d5", "c2c4", "d5c4"]),
    ("Slav ...c6", ["d2d4", "d7d5", "c2c4", "c7c6"]),
    ("London 2.Bf4", ["d2d4", "g8f6", "c1f4"]),
    ("London 2.Nf3", ["d2d4", "g8f6", "g1f3"]),
    ("King's Indian", ["d2d4", "g8f6", "c2c4", "g7g6", "b1c3", "f8g7"]),
    ("Gruenfeld ...d5", ["d2d4", "g8f6", "c2c4", "g7g6", "b1c3", "d7d5"]),
    ("Nimzo-Indian", ["d2d4", "g8f6", "c2c4", "e7e6", "b1c3", "f8b4"]),
    ("Queen's Indian", ["d2d4", "g8f6", "c2c4", "e7e6", "g1f3", "b7b6"]),
    ("Semi-Slav", ["d2d4", "d7d5", "c2c4", "c7c6", "g1f3", "g8f6",
                   "b1c3", "e7e6"]),
    ("Dutch 1...f5", ["d2d4", "f7f5"]),
    ("Benoni", ["d2d4", "g8f6", "c2c4", "c7c5", "d4d5", "e7e6"]),
    ("Reti 1.Nf3 d5 2.c4", ["g1f3", "d7d5", "c2c4"]),
    ("English 1.c4 e5", ["c2c4", "e7e5"]),
    ("Scotch 3...exd4", ["e2e4", "e7e5", "g1f3", "b8c6", "d2d4", "e5d4"]),
    ("Vienna 2.Nc3", ["e2e4", "e7e5", "b1c3"]),
]


def entropy_bits(weights):
    """Shannon entropy (bits) of one position's weights."""
    total = sum(weights)
    if total <= 0:
        return 0.0
    h = 0.0
    for w in weights:
        if w > 0:
            p = w / total
            h -= p * math.log2(p)
    return h


def percentile(sorted_values, q):
    """Nearest-rank percentile of an ascending list (q in 0..1)."""
    if not sorted_values:
        return None
    idx = min(len(sorted_values) - 1, max(0, int(math.ceil(q * len(sorted_values))) - 1))
    return sorted_values[idx]


def distribution(entries):
    """Per-position branching, weight and entropy statistics."""
    n = len(entries)
    groups = 0
    branch_hist = collections.Counter()
    weights = []
    group_sums = []
    ent_all = []
    ent_branch = []
    single = 0
    max_branch = 0
    i = 0
    while i < n:
        key = entries[i][0]
        j = i
        ws = []
        while j < n and entries[j][0] == key:
            ws.append(entries[j][2])
            j += 1
        branch = j - i
        branch_hist[branch] += 1
        max_branch = max(max_branch, branch)
        if branch == 1:
            single += 1
        h = entropy_bits(ws)
        ent_all.append(h)
        if branch >= 2:
            ent_branch.append(h)
        weights.extend(ws)
        group_sums.append(sum(ws))
        groups += 1
        i = j
    weights.sort()
    ent_branch.sort()
    ent_all_sorted = sorted(ent_all)
    groups_ge2 = sum(v for k, v in branch_hist.items() if k >= 2)
    return {
        "entries": n,
        "positions": groups,
        "branching_max": max_branch,
        "branching_mean": round(n / groups, 4) if groups else 0.0,
        "branching_mean_ge2": round(
            sum(k * v for k, v in branch_hist.items() if k >= 2) / groups_ge2, 4
        ) if groups_ge2 else 0.0,
        "positions_ge2": groups_ge2,
        "single_move_positions": single,
        "single_move_pct": round(100.0 * single / groups, 2) if groups else 0.0,
        "branching_histogram": {str(k): v for k, v in sorted(branch_hist.items())},
        "weight_min": weights[0] if weights else None,
        "weight_p25": percentile(weights, 0.25),
        "weight_median": percentile(weights, 0.50),
        "weight_p75": percentile(weights, 0.75),
        "weight_p90": percentile(weights, 0.90),
        "weight_p99": percentile(weights, 0.99),
        "weight_max": weights[-1] if weights else None,
        "weight_mean": round(sum(weights) / n, 4) if n else None,
        "weight_1_count": weights.count(1),
        "position_sum_max": max(group_sums) if group_sums else 0,
        "positions_sum_gt_65535": sum(1 for s in group_sums if s > 65535),
        "positions_sum_gt_65000": sum(1 for s in group_sums if s > 65000),
        "entropy_mean_all": round(sum(ent_all) / groups, 4) if groups else 0.0,
        "entropy_mean_branching": round(sum(ent_branch) / groups_ge2, 4) if groups_ge2 else 0.0,
        "entropy_median_branching": round(percentile(ent_branch, 0.5), 4) if ent_branch else 0.0,
        "entropy_max": round(ent_all_sorted[-1], 4) if ent_all_sorted else 0.0,
    }


def reach_metrics(by_key):
    """BFS-free DFS walk with python-chess: reachability, depth, transpositions.

    Returns None without python-chess.
    """
    try:
        import chess
        import chess.polyglot
    except ImportError:
        return None
    board = chess.Board()
    start_key = chess.polyglot.zobrist_hash(board)
    visited = {start_key: 0}
    first_parent = {start_key: None}
    multi_parent = set()
    depth_hist = collections.Counter({0: 1})
    reach_branch = collections.Counter()
    illegal = 0
    transposition_edges = 0
    max_depth = 0
    leaves = 0

    def children_of(key):
        out = []
        for raw, weight in by_key.get(key, []):
            mv = audit.raw_to_move(board, raw)
            out.append((mv, raw, board.is_legal(mv)))
        return out

    root_kids = children_of(start_key)
    reach_branch[len(root_kids)] += 1
    frames = [[start_key, 0, root_kids, 0]]
    expanded = {start_key}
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
            continue
        board.push(mv)
        child_key = chess.polyglot.zobrist_hash(board)
        if child_key in visited:
            transposition_edges += 1
            parent = first_parent.get(child_key)
            if parent is not None and parent != key and child_key not in multi_parent:
                multi_parent.add(child_key)
            board.pop()
            continue
        d = depth + 1
        visited[child_key] = d
        first_parent[child_key] = key
        depth_hist[d] += 1
        if d > max_depth:
            max_depth = d
        child_kids = children_of(child_key)
        reach_branch[len(child_kids)] += 1
        if not child_kids:
            leaves += 1
            board.pop()
            continue
        expanded.add(child_key)
        frames.append([child_key, d, child_kids, 0])

    reachable_with_entries = [k for k in visited if k in by_key]
    unreachable_keys = [k for k in by_key if k not in visited]
    reach_entries = sum(len(by_key[k]) for k in reachable_with_entries)
    unreach_entries = sum(len(by_key[k]) for k in unreachable_keys)
    total_entries = sum(len(v) for v in by_key.values())
    reach_single = sum(1 for k in reachable_with_entries if len(by_key[k]) == 1)
    reach_ent = [entropy_bits([w for _, w in by_key[k]]) for k in reachable_with_entries
                 if len(by_key[k]) >= 2]
    unique = len(by_key)
    return {
        "reachable_positions": len(visited),
        "reachable_positions_with_entries": len(reachable_with_entries),
        "reachable_leaves_no_entries": leaves,
        "reachable_entries": reach_entries,
        "unreachable_key_groups": unique - len(reachable_with_entries),
        "unreachable_pct": round(100.0 * (unique - len(reachable_with_entries)) / unique, 2) if unique else 0.0,
        "unreachable_entries": unreach_entries,
        "unreachable_entries_pct": round(100.0 * unreach_entries / total_entries, 2) if total_entries else 0.0,
        "unreachable_bytes": unreach_entries * 16,
        "reachable_bytes": reach_entries * 16,
        "illegal_moves_on_reachable": illegal,
        "transposition_edges": transposition_edges,
        "multi_parent_keys": len(multi_parent),
        "transposition_pct": round(100.0 * len(multi_parent) / len(visited), 2) if visited else 0.0,
        "max_depth_ply": max_depth,
        "depth_histogram": {str(k): v for k, v in sorted(depth_hist.items())},
        "reachable_branching_histogram": {str(k): v for k, v in sorted(reach_branch.items())},
        "reachable_single_move_pct": round(100.0 * reach_single / len(reachable_with_entries), 2) if reachable_with_entries else 0.0,
        "reachable_entropy_mean_branching": round(sum(reach_ent) / len(reach_ent), 4) if reach_ent else 0.0,
    }


def probe_coverage(by_key, probes=PROBES):
    """Book presence and move distribution at each fixed probe position."""
    try:
        import chess
        import chess.polyglot
    except ImportError:
        return None, None
    rows = []
    hit = 0
    for label, ucis in probes:
        board = chess.Board()
        ok = True
        for uci in ucis:
            mv = chess.Move.from_uci(uci)
            if mv not in board.legal_moves:
                ok = False
                break
            board.push(mv)
        if not ok:
            raise ValueError(f"probe line is illegal: {label}")
        key = chess.polyglot.zobrist_hash(board)
        group = by_key.get(key)
        if not group:
            rows.append({"probe": label, "plies": len(ucis), "in_book": False})
            continue
        hit += 1
        total = sum(w for _, w in group)
        top_raw, top_w = group[0]
        rows.append({
            "probe": label,
            "plies": len(ucis),
            "in_book": True,
            "moves": len(group),
            "top_move": audit.raw_to_uci(top_raw),
            "top_san": board.san(audit.raw_to_move(board, top_raw)),
            "top_pct": round(100.0 * top_w / total, 2),
            "entropy_bits": round(entropy_bits([w for _, w in group]), 3),
            "available": [audit.raw_to_uci(raw) for raw, _ in group],
        })
    summary = {
        "probes": len(probes),
        "in_book": hit,
        "coverage_pct": round(100.0 * hit / len(probes), 1) if probes else 0.0,
        "mean_moves_when_present": round(
            sum(r["moves"] for r in rows if r["in_book"]) / hit, 2
        ) if hit else 0.0,
        "mean_top_pct_when_present": round(
            sum(r["top_pct"] for r in rows if r["in_book"]) / hit, 2
        ) if hit else 0.0,
    }
    return rows, summary


def benchmark(path, probes=PROBES):
    """All benchmark metrics for one book file."""
    with open(path, "rb") as f:
        data = f.read()
    size_bytes = len(data)
    sha256 = hashlib.sha256(data).hexdigest()
    entries = list(audit.ENTRY.iter_unpack(data[: size_bytes - size_bytes % 16]))
    report, by_key = audit.analyze(entries, size_bytes)
    dist = distribution(entries)
    reach = reach_metrics(by_key)
    rows, probe_summary = probe_coverage(by_key, probes)
    unique = report["unique_keys"]
    out = {
        "file": path,
        "size_bytes": size_bytes,
        "size_mb": round(size_bytes / 1_000_000, 3),
        "sha256": sha256,
        "entries": report["entries"],
        "unique_keys": unique,
        "structural_ok": audit.structural_ok(report),
        "structural": {
            "sorted_by_key_ascending": report["sorted_by_key_ascending"],
            "non_contiguous_key_groups": report["non_contiguous_key_groups"],
            "weight_zero": report["weight_zero"],
            "learn_nonzero": report["learn_nonzero"],
            "duplicate_key_move": report["duplicate_key_move"],
            "within_key_weight_desc_violations": report["within_key_weight_desc_violations"],
            "positions_sum_gt_65535": report["positions_sum_gt_65535"],
        },
        "distribution": dist,
        "reachability": reach,
        "probes": rows,
        "probe_summary": probe_summary,
        "root": audit.root_table(by_key),
    }
    if reach is not None:
        out["density"] = {
            "reachable_entries_per_mb": round(reach["reachable_entries"] / (size_bytes / 1e6), 1) if size_bytes else 0.0,
            "reachable_keys_per_mb": round(reach["reachable_positions_with_entries"] / (size_bytes / 1e6), 1) if size_bytes else 0.0,
            "entries_per_mb": round(report["entries"] / (size_bytes / 1e6), 1) if size_bytes else 0.0,
            "reachable_bytes_share_pct": round(100.0 * reach["reachable_bytes"] / size_bytes, 2) if size_bytes else 0.0,
        }
    return out


def _metric_rows(book, base):
    """(label, ours, baseline, higher_is_better_or_None) rows for the table."""
    d, bd = book["distribution"], base["distribution"]
    r, br = book["reachability"], base["reachability"]
    rows = [
        ("File size (bytes)", book["size_bytes"], base["size_bytes"], None),
        ("Entries", book["entries"], base["entries"], None),
        ("Unique keys (positions)", book["unique_keys"], base["unique_keys"], None),
        ("Structural strict PASS", book["structural_ok"], base["structural_ok"], True),
        ("Positions with sum > 65,535", d["positions_sum_gt_65535"], bd["positions_sum_gt_65535"], False),
        ("Single-move positions (%)", d["single_move_pct"], bd["single_move_pct"], False),
        ("Branching mean (all)", d["branching_mean"], bd["branching_mean"], True),
        ("Branching mean (k>=2)", d["branching_mean_ge2"], bd["branching_mean_ge2"], True),
        ("Branching max", d["branching_max"], bd["branching_max"], None),
        ("Weight median", d["weight_median"], bd["weight_median"], None),
        ("Weight p99", d["weight_p99"], bd["weight_p99"], None),
        ("Weight max", d["weight_max"], bd["weight_max"], None),
        ("Entropy mean, all positions (bits)", d["entropy_mean_all"], bd["entropy_mean_all"], True),
        ("Entropy mean, branching (bits)", d["entropy_mean_branching"], bd["entropy_mean_branching"], True),
        ("Entropy max (bits)", d["entropy_max"], bd["entropy_max"], True),
    ]
    if r is not None and br is not None:
        rows += [
            ("Reachable keys with entries", r["reachable_positions_with_entries"], br["reachable_positions_with_entries"], True),
            ("Unreachable keys (%)", r["unreachable_pct"], br["unreachable_pct"], False),
            ("Unreachable entries", r["unreachable_entries"], br["unreachable_entries"], False),
            ("Unreachable bytes", r["unreachable_bytes"], br["unreachable_bytes"], False),
            ("Illegal moves on reachable", r["illegal_moves_on_reachable"], br["illegal_moves_on_reachable"], False),
            ("Multi-parent (transposed) keys", r["multi_parent_keys"], br["multi_parent_keys"], True),
            ("Transposition edges", r["transposition_edges"], br["transposition_edges"], None),
            ("Max depth (ply)", r["max_depth_ply"], br["max_depth_ply"], None),
            ("Reachable entries / MB", book["density"]["reachable_entries_per_mb"], base["density"]["reachable_entries_per_mb"], True),
            ("Reachable keys / MB", book["density"]["reachable_keys_per_mb"], base["density"]["reachable_keys_per_mb"], True),
            ("Probe positions in book", book["probe_summary"]["in_book"] if book["probe_summary"] else None,
             base["probe_summary"]["in_book"] if base["probe_summary"] else None, True),
        ]
    return rows


def compare(book, base):
    """Comparison verdict: wins / losses / ties over the directional rows."""
    rows = _metric_rows(book, base)
    verdict = {"wins": 0, "losses": 0, "ties": 0, "rows": []}
    for label, ours, theirs, better in rows:
        if better is None or ours is None or theirs is None:
            outcome = "n/a"
        elif ours == theirs:
            outcome = "tie"
        elif (ours > theirs) == better:
            outcome = "win"
        else:
            outcome = "loss"
        if outcome != "n/a":
            verdict[{"win": "wins", "loss": "losses", "tie": "ties"}[outcome]] += 1
        verdict["rows"].append({"metric": label, "ours": ours, "baseline": theirs, "outcome": outcome})
    return verdict


def fmt(v):
    if v is None:
        return "n/a"
    if isinstance(v, bool):
        return "yes" if v else "no"
    if isinstance(v, float):
        return f"{v:.4f}".rstrip("0").rstrip(".")
    if isinstance(v, int):
        return f"{v:,}"
    return str(v)


def markdown(book, base, verdict):
    lines = [
        "| Metric | PolyWDL (ours) | GMopenings (baseline) | Outcome |",
        "|---|---:|---:|---|",
    ]
    for row in verdict["rows"]:
        lines.append(
            f"| {row['metric']} | {fmt(row['ours'])} | {fmt(row['baseline'])} | {row['outcome']} |"
        )
    lines.append("")
    lines.append(
        f"Directional score: **{verdict['wins']} win / {verdict['losses']} loss / "
        f"{verdict['ties']} tie** (non-directional rows are `n/a`)."
    )
    return "\n".join(lines) + "\n"


def print_summary(name, res):
    d = res["distribution"]
    print(f"== {name}: {res['file']}")
    print(f"   bytes={res['size_bytes']} entries={res['entries']} keys={res['unique_keys']} "
          f"structural_ok={res['structural_ok']}")
    print(f"   branching: mean={d['branching_mean']} max={d['branching_max']} "
          f"single={d['single_move_pct']}% entropy_all={d['entropy_mean_all']} "
          f"entropy_k>=2={d['entropy_mean_branching']} bits")
    r = res["reachability"]
    if r is None:
        print("   reachability: skipped (pip install chess)")
    else:
        print(f"   reachable_keys={r['reachable_positions_with_entries']} unreachable={r['unreachable_key_groups']} "
              f"({r['unreachable_pct']}%) unreachable_bytes={r['unreachable_bytes']} "
              f"transposed_keys={r['multi_parent_keys']} max_depth={r['max_depth_ply']}")
    if res["probe_summary"]:
        s = res["probe_summary"]
        print(f"   probes: {s['in_book']}/{s['probes']} in book ({s['coverage_pct']}%), "
              f"mean moves {s['mean_moves_when_present']}")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Benchmark a Polyglot book against GMopenings.bin.")
    ap.add_argument("book")
    ap.add_argument("--baseline", help="baseline book (e.g. GMopenings.bin)")
    ap.add_argument("--json", metavar="OUT.json", help="write the full report as JSON")
    ap.add_argument("--md", metavar="OUT.md", help="write the comparison table as Markdown")
    args = ap.parse_args(argv)

    book = benchmark(args.book)
    print_summary("ours", book)
    result = {"ours": book}
    if args.baseline:
        base = benchmark(args.baseline)
        print_summary("baseline", base)
        verdict = compare(book, base)
        result["baseline"] = base
        result["comparison"] = verdict
        table = markdown(book, base, verdict)
        print()
        print(table)
        if args.md:
            with open(args.md, "w", encoding="utf-8") as f:
                f.write(table)
    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump(result, f, indent=2)
            f.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
