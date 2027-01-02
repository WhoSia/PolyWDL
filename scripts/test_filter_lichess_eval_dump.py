#!/usr/bin/env python3
"""Dump-filter tests on local fixtures only. No real dump is downloaded."""

import contextlib
import io
import json
import os
import tempfile
import unittest


import filter_lichess_eval_dump as f

START4 = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -"
OTHER4 = "8/8/8/4k3/8/8/8/4K3 w - -"


def block(depth, line):
    return {"pvs": [{"cp": 10, "line": line}], "knodes": 1, "depth": depth}


def dump_line(fen, evals):
    return json.dumps({"fen": fen, "evals": evals})


# Fixture: the target's first entry is shallow, the second is deeper.
TARGET_LINE = dump_line(START4 + " 0 1", [block(20, "e2e4"), block(30, "d2d4")])
FIXTURE = [
    TARGET_LINE,
    dump_line(OTHER4, [block(40, "e1d1")]),
    dump_line(START4, [block(18, "c2c4")]),  # duplicate position, later in the dump
    dump_line(START4, []),
]


class Selection(unittest.TestCase):
    def test_deepest_entry_wins_over_first(self):
        best = f.best_eval([block(20, "e2e4"), block(30, "d2d4")])
        self.assertEqual(best["depth"], 30)
        self.assertEqual(best["pvs"][0]["line"], "d2d4")

    def test_entries_without_pvs_are_ignored(self):
        best = f.best_eval([{"pvs": [], "depth": 99}, block(12, "e2e4")])
        self.assertEqual(best["depth"], 12)

    def test_no_usable_entry_gives_none(self):
        self.assertIsNone(f.best_eval([{"pvs": [], "depth": 9}]))


class Filtering(unittest.TestCase):
    def test_only_targets_come_out_once_each_with_the_deepest_eval(self):
        targets = {f.target_key(START4)}
        out = list(f.filter_lines(FIXTURE, targets))
        self.assertEqual(len(out), 1)
        rec = out[0]
        self.assertEqual(rec["fen"], START4)
        self.assertEqual(rec["evals"][0]["depth"], 30)
        self.assertEqual(rec["sf_ver"], "lichess_cloud_mixed")

    def test_six_field_targets_match_four_field_dump_keys(self):
        self.assertEqual(f.target_key(START4 + " 0 1"), f.target_key(START4))

    def test_six_field_dump_fen_is_keyed_to_four_fields(self):
        line = dump_line(START4 + " 0 1", [block(14, "e2e4")])
        (rec,) = f.filter_lines([line], {f.target_key(START4)})
        self.assertEqual(rec["fen"], START4)


class Files(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.fen_file = os.path.join(self.tmp.name, "targets.txt")
        with open(self.fen_file, "w") as fh:
            fh.write(START4 + "\n")
        self.dump = os.path.join(self.tmp.name, "dump.jsonl")
        with open(self.dump, "w") as fh:
            fh.write("\n".join(FIXTURE) + "\n")
        self.out = os.path.join(self.tmp.name, "out.jsonl")

    def tearDown(self):
        self.tmp.cleanup()

    def test_plain_jsonl_dump(self):
        with contextlib.redirect_stderr(io.StringIO()):
            f.main([self.dump, "--fen-file", self.fen_file, "-o", self.out])
        rows = [json.loads(line) for line in open(self.out)]
        self.assertEqual([r["evals"][0]["depth"] for r in rows], [30])

    def test_zstd_dump_streams_the_same_result(self):
        try:
            import zstandard
        except ImportError:
            self.skipTest("zstandard not installed")
        zst = self.dump + ".zst"
        with open(self.dump, "rb") as src, open(zst, "wb") as dst:
            dst.write(zstandard.ZstdCompressor().compress(src.read()))
        with contextlib.redirect_stderr(io.StringIO()):
            f.main([zst, "--fen-file", self.fen_file, "-o", self.out])
        rows = [json.loads(line) for line in open(self.out)]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0]["evals"][0]["depth"], 30)


if __name__ == "__main__":
    unittest.main()
