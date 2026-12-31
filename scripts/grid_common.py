"""Shared grid layout and shard state. Standard library only.

    tasks/shards/manifest.json, sNNNN.jsonl   deterministic tasks
    grid/claims/<shard>.<who>.json            claim, expires after 48 h
    grid/submissions/<shard>.<who>.jsonl      submitted records
    grid/priors/*.jsonl                       lichess_cloud records
    grid/verified/<shard>.json                verifier receipt
"""

import datetime
import glob
import hashlib
import json
import os
import re

TTL = datetime.timedelta(hours=48)
SKEW = datetime.timedelta(minutes=5)
HANDLE = re.compile(r"[A-Za-z0-9-]{1,39}")


def read_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def read_jsonl(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def sha256_file(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def pins(engine):
    """Accepted binaries: `engine.sha256` is a list or a {platform: hash} map."""
    sha = engine["sha256"]
    return set(sha.values() if isinstance(sha, dict) else sha)


def manifest_path(root):
    return os.path.join(root, "tasks", "shards", "manifest.json")


def task_path(root, shard):
    return os.path.join(root, "tasks", "shards", shard["file"])


def now():
    return datetime.datetime.now(datetime.timezone.utc)


def parse_time(text):
    stamp = datetime.datetime.fromisoformat(text)
    if stamp.tzinfo is None:
        raise ValueError(f"timestamp without a time zone: {text}")
    return stamp


def submissions(root, shard_id):
    return sorted(glob.glob(os.path.join(root, "grid", "submissions", shard_id + ".*.jsonl")))


def claimant(root, shard_id, at):
    """Holder of the earliest unexpired claim, or None."""
    live = []
    for path in glob.glob(os.path.join(root, "grid", "claims", shard_id + ".*.json")):
        try:
            claim = read_json(path)
            stamp = parse_time(claim["claimed_at"])
            who = claim["contributor"]
        except (ValueError, KeyError, TypeError):
            continue
        if stamp <= at + SKEW and at - stamp <= TTL:
            live.append((stamp, who))
    return min(live)[1] if live else None


def verified(root, shard_id):
    """True if the receipt matches a submission and the current manifest."""
    path = os.path.join(root, "grid", "verified", shard_id + ".json")
    if not os.path.exists(path):
        return False
    receipt = read_json(path)
    target = os.path.join(root, "grid", "submissions", os.path.basename(receipt["submission"]))
    return (
        os.path.exists(target)
        and sha256_file(target) == receipt["sha256"]
        and sha256_file(manifest_path(root)) == receipt["manifest_sha256"]
    )


def state(root, shard_id, at):
    if verified(root, shard_id):
        return "verified"
    if submissions(root, shard_id):
        return "submitted"
    return "claimed" if claimant(root, shard_id, at) else "unclaimed"
