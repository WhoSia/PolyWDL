import contextlib
import io
import os
import re
import tempfile
import unittest

import grid_common as grid
import plan_shards

PINS = os.path.join(os.path.dirname(__file__), "..", "profiles", "engine_pins.json")


class EnginePinsTest(unittest.TestCase):
    def test_both_manifest_forms_give_the_accepted_binaries(self):
        self.assertEqual(grid.pins({"sha256": ["a", "b"]}), {"a", "b"})
        self.assertEqual(grid.pins({"sha256": {"windows": "a", "linux": "b"}}), {"a", "b"})

    def test_the_committed_pins_are_two_distinct_sha256(self):
        sha = grid.read_json(PINS)["sha256"]
        self.assertEqual(sorted(sha), ["linux", "windows"])
        self.assertEqual(len(set(sha.values())), 2)
        for value in sha.values():
            self.assertRegex(value, r"^[0-9a-f]{64}$")

    def test_the_windows_pin_is_the_official_sf_19_exe(self):
        pins = grid.read_json(PINS)
        self.assertEqual((pins["name"], pins["version"]), ("Stockfish 19", "19"))
        self.assertEqual(
            pins["sha256"]["windows"],
            "45bc8e4969147db9c2eb533810637994619bff0eacc81ccfd9854394901bcbd0",
        )
        self.assertNotEqual(pins["sha256"]["linux"], pins["sha256"]["windows"])

    def test_planning_from_the_pin_file_writes_the_platform_map(self):
        with tempfile.TemporaryDirectory() as root:
            queue = os.path.join(root, "queue.jsonl")
            fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
            with open(queue, "w", encoding="utf-8") as f:
                f.write('{"key": "463b96181691fc9c", "fen": "%s", "ply": 0, "eco": "A00"}\n' % fen)
            with contextlib.redirect_stdout(io.StringIO()):
                plan_shards.main([queue, "--root", root, "--engine-pins", PINS, "--depth", "14"])
            engine = grid.read_json(grid.manifest_path(root))["engine"]
            self.assertEqual(engine["sha256"], grid.read_json(PINS)["sha256"])

    def test_the_pin_file_and_a_manual_hash_do_not_mix(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            plan_shards.main(["q", "--engine-pins", PINS, "--engine-sha256", "a" * 64,
                              "--depth", "14"])


if __name__ == "__main__":
    unittest.main()
