#!/usr/bin/env python3
"""make_freq_table.py: Polyglot book and explorer cache become freq rows."""

import contextlib
import io
import json
import os
import struct
import tempfile
import unittest

import make_freq_table as mft

ENTRY = struct.Struct(">QHHI")


def raw_move(uci):
    from_sq = (ord(uci[0]) - 97) + 8 * (ord(uci[1]) - 49)
    to_sq = (ord(uci[2]) - 97) + 8 * (ord(uci[3]) - 49)
    return (from_sq << 6) | to_sq


class MakeFreqTableTest(unittest.TestCase):
    def test_book_rows_sum_weights_and_name_moves(self):
        with tempfile.TemporaryDirectory() as tmp:
            book = os.path.join(tmp, "b.bin")
            with open(book, "wb") as f:
                # e2e4 (w 300) and d2d4 (w 100) under key 1; g1f3 (w 7) under key 2
                f.write(ENTRY.pack(1, raw_move("e2e4"), 300, 0))
                f.write(ENTRY.pack(1, raw_move("d2d4"), 100, 0))
                f.write(ENTRY.pack(2, raw_move("g1f3"), 7, 0))
                f.write(ENTRY.pack(3, raw_move("c2c4"), 0, 0))  # zero weight: dropped
            rows = list(mft.rows_from_book(book))
        self.assertEqual([r["key"] for r in rows], ["0000000000000001", "0000000000000002"])
        self.assertEqual(rows[0]["total"], 400)
        self.assertEqual(rows[0]["moves"], {"e2e4": 300, "d2d4": 100})

    def test_explorer_rows_accept_key_rows_and_explorer_responses(self):
        key_row = {"key": "0xABC", "total": 50, "moves": {"e2e4": 50}}
        explorer = {
            "key": "0000000000000002",
            "moves": [
                {"uci": "e2e4", "white": 10, "draws": 5, "black": 5},
                {"uci": "d2d4", "white": 0, "draws": 0, "black": 0},
            ],
        }
        self.assertEqual(mft._explorer_row(key_row)["total"], 50)
        row = mft._explorer_row(explorer)
        self.assertEqual((row["key"], row["total"], row["moves"]), ("0000000000000002", 20, {"e2e4": 20}))
        self.assertIsNone(mft._explorer_row({"moves": []}))

    def test_cli_writes_deduped_jsonl(self):
        with tempfile.TemporaryDirectory() as tmp:
            src = os.path.join(tmp, "e.jsonl")
            out = os.path.join(tmp, "f.jsonl")
            with open(src, "w", encoding="utf-8") as f:
                f.write(json.dumps({"key": "0000000000000001", "total": 9,
                                    "moves": {"e2e4": 9}}) + "\n")
                f.write("not json\n")
                f.write(json.dumps({"key": "0000000000000001", "total": 99}) + "\n")
                f.write(json.dumps({"key": "0000000000000002", "total": 3}) + "\n")
            with contextlib.redirect_stdout(io.StringIO()) as buf:
                code = mft.main(["--explorer", src, "-o", out])
            self.assertEqual(code, 0)
            self.assertIn("2 positions", buf.getvalue())
            with open(out, encoding="utf-8") as f:
                rows = [json.loads(line) for line in f]
        self.assertEqual([r["total"] for r in rows], [9, 3])
        self.assertEqual(rows[0]["key"], "0000000000000001")

    def test_fen_rows_use_python_chess_when_present(self):
        try:
            import chess  # noqa: F401
        except ImportError:  # pragma: no cover
            self.skipTest("python-chess not installed")
        row = mft._explorer_row({
            "fen": "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "moves": [{"uci": "e2e4", "white": 1, "draws": 0, "black": 0}],
        })
        self.assertEqual(row["key"], "463b96181691fc9c")
        self.assertEqual(row["total"], 1)


if __name__ == "__main__":
    unittest.main()
