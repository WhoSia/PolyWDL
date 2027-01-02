"""Material signatures, size bound and the guard for the local Syzygy -> Polyglot converter."""

import math
import os

ENTRY_BYTES = 16
SHARD_DEFAULT_MB = 1500
GUARD_BYTES = 2 * 1024 ** 3  # above this the output is reported and sharded
LETTERS = "KQRBNP"


def sig_pieces(sig):
    """'KPvK' -> (['K', 'P'], ['K']); exactly one king per side, letters from KQRBNP."""
    if sig.count("v") != 1:
        raise ValueError(f"bad signature {sig!r}: expected WHITEvBLACK, e.g. KPvK")
    white, black = sig.split("v")
    for side in (white, black):
        if not side.startswith("K") or side.count("K") != 1 or any(c not in LETTERS for c in side):
            raise ValueError(f"bad signature {sig!r}: each side needs one K and letters from {LETTERS}")
    return list(white), list(black)


def piece_count(sig):
    white, black = sig_pieces(sig)
    return len(white) + len(black)


def signatures_in(directory, pieces):
    """Signatures with a .rtbw file in `directory` and `pieces` pieces, sorted."""
    names = [n[:-5] for n in os.listdir(directory) if n.endswith(".rtbw")]
    return sorted(n for n in names if piece_count(n) == pieces)


def missing_files(directory, sig):
    """The .rtbw / .rtbz paths of `sig` that do not exist."""
    return [os.path.join(directory, sig + ext) for ext in (".rtbw", ".rtbz")
            if not os.path.isfile(os.path.join(directory, sig + ext))]


def entries_bound(sig):
    """Upper bound on entries: ordered placements of the pieces, times two sides to move."""
    return math.perm(64, piece_count(sig)) * 2


def plan(sigs, max_shard_mb=SHARD_DEFAULT_MB, allow_huge=False):
    """Size plan per signature; raises ValueError for a full 5-piece set without allow_huge."""
    shard_bytes = max_shard_mb * 1024 * 1024
    out = []
    for sig in sigs:
        n = piece_count(sig)
        if n >= 5 and not allow_huge:
            raise ValueError(f"{sig}: {n} pieces is a full enumeration (blocked); pass --allow-huge")
        total = entries_bound(sig) * ENTRY_BYTES
        out.append({"sig": sig, "entries_bound": entries_bound(sig), "bytes_bound": total,
                    "shards": max(1, math.ceil(total / shard_bytes))})
    return out
