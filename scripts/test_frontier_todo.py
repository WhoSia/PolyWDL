#!/usr/bin/env python3
"""Frontier task rows become stockfish_todo rows the runner accepts."""

import contextlib
import io
import json
import os
import tempfile
import unittest

import frontier_todo

FEN = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -"


def task(ply, key):
    return {"key": key, "fen": FEN, "ply": ply, "r_dag": 0.5, "priority": 0.25}


class FrontierTodoTest(unittest.TestCase):
    def test_rows_keep_plan_order_and_carry_the_runner_fields(self):
        rows = [task(9, "0000000000000009"), task(2, "0000000000000002")]
        todo = frontier_todo.convert(rows, multipv=5, min_depth=14)
        self.assertEqual([r["key"] for r in todo], [r["key"] for r in rows])
        for r in todo:
            self.assertEqual((r["multipv"], r["min_depth"], r["fen"]), (5, 14, FEN))
            self.assertEqual(r["ply"], int(r["key"], 16))

    def test_the_ply_boundary_task_is_dropped(self):
        rows = [task(39, "0000000000000027"), task(40, "0000000000000028")]
        todo = frontier_todo.convert(rows, 5, 14, max_ply=40)
        self.assertEqual([r["ply"] for r in todo], [39])

    def test_cli_writes_jsonl_and_honours_limit(self):
        with tempfile.TemporaryDirectory() as tmp:
            src = os.path.join(tmp, "tasks.jsonl")
            out = os.path.join(tmp, "todo.jsonl")
            with open(src, "w", encoding="utf-8") as f:
                for i, ply in enumerate((5, 7, 9), 1):
                    f.write(json.dumps(task(ply, f"{i:016x}")) + "\n")
            with contextlib.redirect_stdout(io.StringIO()):
                code = frontier_todo.main([src, "-o", out, "--limit", "2", "--min-depth", "16"])
            self.assertEqual(code, 0)
            with open(out, encoding="utf-8") as f:
                rows = [json.loads(line) for line in f]
            self.assertEqual([r["ply"] for r in rows], [5, 7])
            self.assertEqual({r["min_depth"] for r in rows}, {16})

    def test_bad_options_are_refused(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            frontier_todo.main(["tasks.jsonl", "-o", "x.jsonl", "--multipv", "0"])


if __name__ == "__main__":
    unittest.main()
