#!/usr/bin/env python3
"""Frontier task rows (no ECO, priority order) as a shard queue."""

import contextlib
import io
import json
import os
import tempfile
import unittest

import grid_common as grid
import plan_shards

PINS = os.path.join(os.path.dirname(__file__), "..", "profiles", "engine_pins.json")
FEN = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -"


class PlanShardsFrontierTest(unittest.TestCase):
    def rows(self):
        # priority order is not (ECO, ply, key) order
        return [{"key": f"{i:016x}", "fen": FEN, "ply": i, "priority": 1.0 / i}
                for i in (9, 4, 7, 2)]

    def test_keep_order_keeps_the_priority_order(self):
        chunks = plan_shards.split(self.rows(), keep_order=True)
        self.assertEqual([r["key"] for c in chunks for r in c], [r["key"] for r in self.rows()])
        eco_sorted = plan_shards.split(self.rows())
        expected = [r["key"] for r in sorted(self.rows(), key=lambda r: (r["ply"], r["key"]))]
        self.assertEqual([r["key"] for c in eco_sorted for r in c], expected)

    def test_frontier_rows_without_eco_write_a_manifest(self):
        with tempfile.TemporaryDirectory() as root:
            queue = os.path.join(root, "tasks.jsonl")
            with open(queue, "w", encoding="utf-8") as f:
                f.write("".join(json.dumps(r) + "\n" for r in self.rows()))
            with contextlib.redirect_stdout(io.StringIO()):
                plan_shards.main([queue, "--root", root, "--engine-pins", PINS,
                                  "--depth", "14", "--keep-order"])
            manifest = grid.read_json(grid.manifest_path(root))
            self.assertEqual(manifest["total_positions"], 4)
            self.assertIsInstance(manifest["engine"]["sha256"], dict)
            shard = manifest["shards"][0]
            self.assertEqual(shard["eco"], ["", ""])
            tasks = grid.read_jsonl(grid.task_path(root, shard))
            self.assertEqual([t["key"] for t in tasks], [r["key"] for r in self.rows()])
            self.assertTrue(all(t["eco"] == "" and t["fen"] == FEN for t in tasks))


if __name__ == "__main__":
    unittest.main()
