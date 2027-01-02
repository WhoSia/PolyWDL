#!/usr/bin/env python3
"""PolyWDL@home tests: shard leases, bundles, verifier and leaderboard.

Run with: python3 -m pytest -q scripts/test_at_home.py
The fixture has two shards of five positions and a shell wrapper around the mock engine.
"""

import contextlib
import datetime
import hashlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

import chess
import chess.polyglot

import grid_common as grid
import render_leaderboard
import shard_claim

HERE = os.path.dirname(os.path.abspath(__file__))
MOCK = os.path.join(HERE, "mock_uci_engine.py")
GAMES = [["e2e4", "e7e5", "g1f3", "b8c6"], ["d2d4", "d7d5", "c2c4", "e7e6"]]
PARAMS = {"depth": 4, "multipv": 2, "lichess_min_depth": 0, "lichess_min_mpv": 0}


def positions():
    """Ten positions: the five of each game, in order, split into two shards."""
    rows = []
    for moves in GAMES:
        board = chess.Board()
        for ply in range(len(moves) + 1):
            if ply:
                board.push_uci(moves[ply - 1])
            key = format(chess.polyglot.zobrist_hash(board), "016x")
            rows.append({"key": key, "fen": board.fen(), "ply": ply, "eco": ""})
    return rows


def make_engine(base):
    """An executable whose SHA-256 is the pin: it runs the mock engine in 'ok' mode."""
    path = os.path.join(base, "engine.sh")
    with open(path, "w", encoding="utf-8") as f:
        f.write(f'#!/bin/sh\nexec "{sys.executable}" "{MOCK}" ok\n')
    os.chmod(path, 0o755)
    return path


class Fixture(unittest.TestCase):
    def setUp(self):
        self.base = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.base)
        self.root = os.path.join(self.base, "at_home")
        self.engine = make_engine(self.base)
        os.makedirs(os.path.join(self.root, "tasks", "shards"))
        rows, shards = positions(), []
        for n, start in enumerate((0, 5), 1):
            sid = f"s{n:04d}"
            chunk = rows[start : start + 5]
            path = grid.task_path(self.root, {"file": f"{sid}.jsonl"})
            with open(path, "w", encoding="utf-8", newline="\n") as f:
                for row in chunk:
                    f.write(json.dumps(row, separators=(",", ":")) + "\n")
            shards.append({"id": sid, "file": f"{sid}.jsonl", "count": len(chunk),
                           "sha256": grid.sha256_file(path), "eco": ["", ""]})
        engine = {"name": "MockEngine", "version": None, "sha256": [grid.sha256_file(self.engine)]}
        manifest = {"schema": "polywdl.shards.v1", "engine": engine, "params": PARAMS,
                    "total_positions": len(rows), "shards": shards}
        with open(grid.manifest_path(self.root), "w", encoding="utf-8") as f:
            json.dump(manifest, f, indent=1)

    def cli(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = shard_claim.main(["--root", self.root, *args])
        return code, out.getvalue()

    def write_json(self, rel, data):
        path = os.path.join(self.root, *rel.split("/"))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            json.dump(data, f)

    def write_claim(self, sid, who, stamp):
        self.write_json(f"grid/claims/{sid}.{who}.json",
                        {"shard_id": sid, "contributor": who,
                         "claimed_at": stamp.isoformat(timespec="seconds")})


class ClaimTest(Fixture):
    def test_one_holder_per_shard(self):
        self.assertEqual(self.cli("claim", "--handle", "alice", "--shard", "s0001"), (0, "s0001\n"))
        self.assertEqual(self.cli("claim", "--handle", "bob", "--shard", "s0001")[0], 3)

    def test_same_handle_resumes_its_lease(self):
        self.cli("claim", "--handle", "alice", "--shard", "s0001")
        self.assertEqual(self.cli("claim", "--handle", "alice"), (0, "s0001\n"))
        self.assertEqual(len(os.listdir(os.path.join(self.root, "grid", "claims"))), 1)

    def test_second_lease_for_same_handle_is_refused(self):
        self.cli("claim", "--handle", "alice", "--shard", "s0001")
        with self.assertRaises(SystemExit):
            self.cli("claim", "--handle", "alice", "--shard", "s0002")

    def test_expired_claim_reopens_the_shard(self):
        self.write_claim("s0001", "bob", grid.now() - datetime.timedelta(hours=25))
        self.assertEqual(self.cli("claim", "--handle", "alice", "--shard", "s0001"), (0, "s0001\n"))

    def test_submitted_shard_is_not_open(self):
        self.write_json("grid/submissions/s0001.tester.jsonl", {})
        self.assertEqual(self.cli("claim", "--handle", "alice", "--shard", "s0001")[0], 3)
        self.assertEqual(self.cli("claim", "--handle", "alice"), (0, "s0002\n"))

    def test_banned_handle_cannot_take_the_shard(self):
        self.write_json("grid/failed/s0001.alice.json", {"shard_id": "s0001"})
        self.assertEqual(self.cli("claim", "--handle", "alice", "--shard", "s0001")[0], 3)
        self.assertEqual(self.cli("claim", "--handle", "bob", "--shard", "s0001"), (0, "s0001\n"))

    def test_bad_handle_and_unknown_shard_are_refused(self):
        with self.assertRaises(SystemExit):
            self.cli("claim", "--handle", "bad/name")
        with self.assertRaises(SystemExit):
            self.cli("todo", "--shard", "s9999", "-o", os.path.join(self.base, "t.jsonl"))

    def test_list_reports_states(self):
        self.cli("claim", "--handle", "alice", "--shard", "s0001")
        rows = json.loads(self.cli("list", "--json")[1])
        self.assertEqual({r["shard_id"]: r["state"] for r in rows},
                         {"s0001": "claimed", "s0002": "open"})

    def test_todo_rows_carry_manifest_params(self):
        out = os.path.join(self.base, "todo.jsonl")
        self.assertEqual(self.cli("todo", "--shard", "s0002", "-o", out)[0], 0)
        rows = grid.read_jsonl(out)
        self.assertEqual(len(rows), 5)
        self.assertEqual({(r["multipv"], r["min_depth"]) for r in rows}, {(2, 4)})
        self.assertEqual(set(rows[0]), {"key", "fen", "ply", "multipv", "min_depth"})


class Submitted(Fixture):
    """Runs the real path: claim, todo, runner, bundle, reveal."""

    def submit(self, sid="s0001", who="alice"):
        self.assertEqual(self.cli("claim", "--handle", who, "--shard", sid)[0], 0)
        todo = os.path.join(self.base, f"{sid}.{who}.todo.jsonl")
        self.cli("todo", "--shard", sid, "-o", todo)
        out = os.path.join(self.base, f"{sid}.{who}.jsonl")
        run = [sys.executable, os.path.join(HERE, "run_stockfish_todo.py"), todo, "-o", out,
               "--engine", self.engine, "--threads", "1", "--hash", "64", "--limit", "0"]
        subprocess.run(run, check=True, capture_output=True)
        self.assertEqual(self.cli("bundle", "--shard", sid, "--handle", who, "--evals", out,
                                  "--engine", self.engine, "--hash", "64")[0], 0)
        subprocess.run([sys.executable, os.path.join(HERE, "commit_submission.py"), "reveal",
                        os.path.join(self.root, "grid", "submissions", f"{sid}.{who}.jsonl"),
                        "--root", self.root], check=True, capture_output=True)
        return f"{sid}.{who}"

    def path(self, stem, suffix):
        return os.path.join(self.root, "grid", *suffix.split("/"), stem + ".json")

    def verify(self, stem, *extra):
        sub = os.path.join(self.root, "grid", "submissions", stem + ".jsonl")
        cmd = [sys.executable, os.path.join(HERE, "verify_submission.py"), sub, "--root", self.root]
        return subprocess.run([*cmd, *extra], capture_output=True, text=True)

    def rewrite(self, stem, change):
        """Edit the records, then make commit, reveal and meta agree, as a forger would."""
        sub = os.path.join(self.root, "grid", "submissions", stem + ".jsonl")
        with open(sub, encoding="utf-8") as f:
            recs = [json.loads(line) for line in f if line.strip()]
        recs = change(recs)
        with open(sub, "w", encoding="utf-8", newline="\n") as f:
            for rec in recs:
                f.write(json.dumps(rec, separators=(",", ":")) + "\n")
        with open(sub, "rb") as f:
            raw = f.read()
        nonce = "a" * 64
        with open(self.path(stem, "reveals").replace(".json", ".nonce"), "w", encoding="utf-8") as f:
            f.write(nonce + "\n")
        commit = grid.read_json(self.path(stem, "commits"))
        commit["commitment"] = hashlib.sha256(nonce.encode() + b"\n" + raw).hexdigest()
        self.write_json(f"grid/commits/{stem}.json", commit)
        self.edit_meta(stem, lambda m: m.update(
            jsonl={"name": stem + ".jsonl", "sha256": hashlib.sha256(raw).hexdigest(),
                   "bytes": len(raw), "lines": len(recs)}))
        self.edit_meta(stem, lambda m: m["commit"].update(commitment=commit["commitment"]))

    def edit_meta(self, stem, change):
        meta = grid.read_json(self.path(stem, "submissions").replace(".json", ".meta.json"))
        change(meta)
        self.write_json(f"grid/submissions/{stem}.meta.json", meta)


class VerifyTest(Submitted):
    def test_honest_submission_passes_and_gets_a_receipt(self):
        stem = self.submit()
        result = self.verify(stem, "--recheck", "--engine", self.engine, "--receipt")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(grid.verified(self.root, "s0001"))
        self.assertEqual(shard_claim.state(self.root, "s0001", grid.now()), "verified")
        receipt = grid.read_json(self.path("s0001", "verified"))
        self.assertEqual((receipt["schema"], receipt["strict_engine"], receipt["records"]),
                         ("polywdl.at_home_receipt.v1", True, 5))
        self.assertEqual((receipt["spot_check"]["drawn"], receipt["spot_check"]["mismatched"]), (1, 0))

    def test_altered_values_are_caught_by_recheck(self):
        stem = self.submit()

        def bump(recs):
            for rec in recs:
                for pv in rec["evals"][0]["pvs"]:
                    if "cp" in pv:
                        pv["cp"] += 1
            return recs

        self.rewrite(stem, bump)
        self.assertEqual(self.verify(stem, "--recheck", "--engine", self.engine, "--receipt").returncode, 1)
        failed = grid.read_json(self.path("s0001.alice", "failed"))
        self.assertEqual(len(failed["keys"]), 1)
        self.assertFalse(os.path.exists(self.path("s0001", "verified")))

    def test_other_engine_binary_is_inconclusive_without_ban(self):
        stem = self.submit()
        other = os.path.join(self.base, "other.sh")
        with open(other, "w", encoding="utf-8") as f:
            f.write(f'#!/bin/sh\nexec "{sys.executable}" "{MOCK}" ok\n# another build\n')
        os.chmod(other, 0o755)
        result = self.verify(stem, "--recheck", "--engine", other, "--receipt")
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertFalse(os.path.exists(self.path("s0001.alice", "failed")))
        self.assertFalse(os.path.exists(self.path("s0001", "verified")))


class RejectTest(Submitted):
    def reject(self, change=None, edit=None):
        stem = self.submit()
        if change:
            self.rewrite(stem, change)
        if edit:
            self.edit_meta(stem, edit)
        result = self.verify(stem, "--recheck", "--engine", self.engine, "--receipt")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertTrue(os.path.exists(self.path("s0001.alice", "failed")))
        self.assertFalse(os.path.exists(self.path("s0001", "verified")))

    def test_threads_other_than_one_are_rejected(self):
        self.reject(edit=lambda m: m["engine"].update(threads=2))

    def test_short_depth_is_rejected(self):
        self.reject(edit=lambda m: m["engine"].update(depth=3))

    def test_missing_position_is_rejected(self):
        self.reject(change=lambda recs: recs[:-1])

    def test_duplicate_position_is_rejected(self):
        self.reject(change=lambda recs: recs + [recs[0]])

    def test_illegal_move_is_rejected(self):
        def illegal(recs):
            recs[0]["evals"][0]["pvs"][0]["line"] = "a1a1"
            return recs

        self.reject(change=illegal)

    def test_wrong_nonce_is_rejected(self):
        stem = self.submit()
        with open(self.path(stem, "reveals").replace(".json", ".nonce"), "w", encoding="utf-8") as f:
            f.write("b" * 64 + "\n")
        self.assertEqual(self.verify(stem).returncode, 1)

    def test_quarantine_bans_every_shard_of_the_handle(self):
        stem = self.submit()
        self.rewrite(stem, lambda recs: recs[:-1])
        self.assertEqual(self.verify(stem, "--quarantine-contributor").returncode, 1)
        self.assertTrue(os.path.exists(self.path("s0002.alice", "failed")))
        self.assertEqual(shard_claim.state(self.root, "s0002", grid.now()), "open")


class LeaderboardTest(Submitted):
    def render(self, name="board"):
        out, js = os.path.join(self.base, name + ".md"), os.path.join(self.base, name + ".json")
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = render_leaderboard.main(["--root", self.root, "--out", out, "--json", js,
                                            "--now", "2027-01-03T00:00:00+00:00"])
        self.assertEqual(code, 0)
        with open(out, encoding="utf-8") as f, open(js, encoding="utf-8") as g:
            return f.read(), json.loads(g.read())

    def optin(self, rows):
        self.write_json("contributors.json", rows)

    def test_opted_in_contributor_is_ranked_with_nickname_only(self):
        stem = self.submit()
        self.assertEqual(self.verify(stem, "--recheck", "--engine", self.engine, "--receipt").returncode, 0)
        self.optin([{"handle": "alice", "nickname": "Alice_1", "public": True}])
        text, doc = self.render()
        self.assertIn("| 1 | Alice_1 | 1 | 5 |", text)
        self.assertNotIn("alice", text)
        self.assertEqual(doc["progress"], {"open": 1, "claimed": 0, "submitted": 0, "verified": 1})

    def test_handle_without_opt_in_is_not_shown(self):
        stem = self.submit()
        self.assertEqual(self.verify(stem, "--recheck", "--engine", self.engine, "--receipt").returncode, 0)
        text, doc = self.render()
        self.assertEqual(doc["contributors"], [])
        self.assertIn("No opted-in contributor", text)

    def test_receipt_that_no_longer_matches_is_stale(self):
        stem = self.submit()
        self.assertEqual(self.verify(stem, "--recheck", "--engine", self.engine, "--receipt").returncode, 0)
        self.optin([{"handle": "alice", "nickname": "Alice_1", "public": True}])
        with open(os.path.join(self.root, "grid", "submissions", stem + ".jsonl"), "a", encoding="utf-8") as f:
            f.write("\n")
        _, doc = self.render()
        self.assertEqual((doc["stale_receipts"], doc["contributors"]), (1, []))

    def test_same_now_gives_identical_bytes(self):
        self.submit()
        self.optin([])
        first = self.render("one")[0]
        self.assertEqual(first, self.render("two")[0])

    def test_bad_nickname_is_refused(self):
        self.optin([{"handle": "alice", "nickname": "<b>x", "public": True}])
        with self.assertRaises(SystemExit):
            self.render()


class WorkerTest(Submitted):
    def worker(self, *args, pinned=True):
        pins = os.path.join(self.base, "pins.json")
        sha = grid.sha256_file(self.engine) if pinned else "0" * 64
        with open(pins, "w", encoding="utf-8") as f:
            json.dump({"name": "MockEngine", "sha256": {"linux": sha}}, f)
        env = dict(os.environ, POLYWDL_ROOT=self.root, POLYWDL_PINS=pins)
        script = os.path.join(HERE, "run_worker.sh")
        return subprocess.run(["sh", script, *args], env=env, capture_output=True, text=True)

    def test_dry_run_writes_nothing(self):
        result = self.worker("--handle", "alice", "--engine", self.engine)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(os.path.exists(os.path.join(self.root, "grid", "claims")))

    def test_unpinned_engine_is_refused(self):
        result = self.worker("--handle", "alice", "--engine", self.engine, "--run", pinned=False)
        self.assertEqual(result.returncode, 2)
        self.assertIn("not a pinned", result.stderr)

    def test_run_produces_a_bundle_that_verifies(self):
        result = self.worker("--handle", "alice", "--engine", self.engine, "--run")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("s0001.alice.meta.json", result.stdout)
        subprocess.run([sys.executable, os.path.join(HERE, "commit_submission.py"), "reveal",
                        os.path.join(self.root, "grid", "submissions", "s0001.alice.jsonl"),
                        "--root", self.root], check=True, capture_output=True)
        check = self.verify("s0001.alice", "--recheck", "--engine", self.engine, "--receipt")
        self.assertEqual(check.returncode, 0, check.stderr)


if __name__ == "__main__":
    unittest.main()
