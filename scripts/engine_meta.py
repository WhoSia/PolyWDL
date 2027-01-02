"""Engine sidecar `<out>.engine.json`: what produced a result file.

A resume with a different engine binary, command, option or script version is
refused, so one JSONL never mixes evaluations. File paths are not recorded:
command parts that are files appear as their SHA-256.
"""

import datetime
import hashlib
import json
import os
import shutil

SCHEMA = "polywdl.engine.v1"
# Bump when the records the runner writes change meaning.
SCRIPT_VERSION = "2"


def meta_path(out):
    return out + ".engine.json"


def fingerprint(part):
    path = shutil.which(part) or part
    if not os.path.isfile(path):
        return part
    with open(path, "rb") as f:
        return "sha256:" + hashlib.file_digest(f, "sha256").hexdigest()


def row_depth(row):
    """Depth a todo row asks for: its own `depth`, else its `min_depth`."""
    value = row.get("depth")
    return row["min_depth"] if value is None else value


def identity(command, threads, hash_mb, depth, rows):
    """The settings that must not change within one result file."""
    return {
        "script_version": SCRIPT_VERSION,
        "command": [fingerprint(part) for part in command],
        "threads": threads,
        "hash_mb": hash_mb,
        "depth": sorted({max(depth or 0, row_depth(row)) for row in rows}),
        "multipv": sorted({row["multipv"] for row in rows}),
    }


def check(out, wanted):
    """Sidecar to continue with, or None for a fresh result file."""
    if not os.path.exists(out) or os.path.getsize(out) == 0:
        return None
    path = meta_path(out)
    if not os.path.exists(path):
        raise SystemExit(f"{out} has results but no {path}; use a new --out")
    try:
        with open(path, encoding="utf-8") as f:
            meta = json.load(f)
        have = meta["identity"]
        meta["engine"]["name"], meta["runs"]
    except (ValueError, KeyError, TypeError) as err:
        raise SystemExit(f"{path}: unreadable engine sidecar ({err!r}); use a new --out")
    changed = sorted(k for k in wanted.keys() | have.keys() if have.get(k) != wanted.get(k))
    if meta.get("schema") != SCHEMA or changed:
        what = ", ".join(changed) or "schema"
        raise SystemExit(f"refusing to mix runs: {what} differs from {path}; use a new --out")
    return meta


def start(meta, wanted, name):
    """Open a run entry; `name` is the UCI `id name`."""
    if meta is None:
        tail = name.split()[-1] if name.split() else ""
        version = tail if any(c.isdigit() for c in tail) else None
        meta = {"schema": SCHEMA, "identity": wanted, "runs": []}
        meta["engine"] = {"name": name, "version": version}
    elif meta["engine"]["name"] != name:
        raise SystemExit(f"refusing to mix runs: engine is now {name!r}; use a new --out")
    now = datetime.datetime.now(datetime.timezone.utc)
    run = {"started_utc": now.isoformat(timespec="seconds"), "seconds": None}
    meta["runs"].append(run)
    return meta


def save(out, meta):
    path = meta_path(out)
    with open(path + ".tmp", "w", encoding="utf-8", newline="\n") as f:
        json.dump(meta, f, indent=2)
        f.write("\n")
    os.replace(path + ".tmp", path)
