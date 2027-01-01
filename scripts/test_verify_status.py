#!/usr/bin/env python3
"""verify_status.py: a status JSON checked against its .bin."""

import contextlib
import io
import json
import os
import struct
import tempfile
import unittest

import verify_status as vs

ENTRY = struct.Struct(">QHHI")


def write_book(path, rows):
    with open(path, "wb") as f:
        for key, move, weight in rows:
            f.write(ENTRY.pack(key, move, weight, 0))


def status_for(path, **over):
    with open(path, "rb") as f:
        data = f.read()
    import hashlib
    status = {"bin_bytes": len(data), "entries": len(data) // 16, "positions": 2,
              "bin_sha256": hashlib.sha256(data).hexdigest()}
    status.update(over)
    return status


ROWS = [(1, 1, 300), (1, 2, 100), (2, 3, 7)]


class VerifyStatusTest(unittest.TestCase):
    def run_cli(self, status, book, extra=()):
        sp = book + ".status.json"
        with open(sp, "w", encoding="utf-8") as f:
            json.dump(status, f)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = vs.main([sp, book, *extra])
        return rc, out.getvalue()

    def test_matching_status_is_ok(self):
        with tempfile.TemporaryDirectory() as tmp:
            book = os.path.join(tmp, "b.bin")
            write_book(book, ROWS)
            rc, text = self.run_cli(status_for(book), book)
        self.assertEqual(rc, 0)
        self.assertIn("verify-status: OK bytes=48 entries=3 positions=2", text)

    def test_byte_count_and_hash_mismatch_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            book = os.path.join(tmp, "b.bin")
            write_book(book, ROWS)
            rc, text = self.run_cli(status_for(book, bin_bytes=32, bin_sha256="0" * 64), book)
        self.assertEqual(rc, 1)
        self.assertIn("problem: bin_bytes", text)
        self.assertIn("problem: bin_sha256", text)

    def test_position_count_mismatch_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            book = os.path.join(tmp, "b.bin")
            write_book(book, ROWS)
            rc, text = self.run_cli(status_for(book, positions=3), book)
        self.assertEqual(rc, 1)
        self.assertIn("problem: positions: status=3 book=2", text)

    def test_bom_status_and_json_report(self):
        with tempfile.TemporaryDirectory() as tmp:
            book = os.path.join(tmp, "b.bin")
            report = os.path.join(tmp, "r.json")
            write_book(book, ROWS)
            sp = book + ".status.json"
            with open(sp, "w", encoding="utf-8-sig", newline="\n") as f:
                json.dump(status_for(book), f)
            rc = vs.main([sp, book, "--json", report])
            with open(report, encoding="utf-8") as f:
                data = json.load(f)
        self.assertEqual(rc, 0)
        self.assertTrue(data["ok"])
        self.assertEqual(data["book_facts"]["positions"], 2)

    def test_unsorted_keys_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            book = os.path.join(tmp, "b.bin")
            write_book(book, [(2, 1, 10), (1, 2, 10)])
            rc, text = self.run_cli(status_for(book), book)
        self.assertEqual(rc, 1)
        self.assertIn("keys are not ascending", text)

    def test_missing_field_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            book = os.path.join(tmp, "b.bin")
            write_book(book, ROWS)
            status = status_for(book)
            status.pop("entries")
            rc, text = self.run_cli(status, book)
        self.assertEqual(rc, 1)
        self.assertIn("problem: missing entries", text)


if __name__ == "__main__":
    unittest.main()
