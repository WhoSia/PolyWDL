#!/usr/bin/env python3
"""Unit tests for scripts/audit_book.py (standard library only)."""

import os
import struct
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import audit_book  # noqa: E402


def entry(key, mv, weight, learn=0):
    return struct.pack(">QHHI", key, mv, weight, learn)


class AuditBookTests(unittest.TestCase):
    def audit(self, data):
        with tempfile.NamedTemporaryFile(suffix=".bin", delete=False) as f:
            f.write(data)
            path = f.name
        try:
            size, entries = audit_book.load_entries(path)
            return audit_book.analyze(entries, size)
        finally:
            os.unlink(path)

    def test_clean_book_passes(self):
        book = entry(10, 796, 40000) + entry(10, 731, 25000) + entry(20, 4, 65000)
        report, by_key = self.audit(book)
        self.assertTrue(audit_book.structural_ok(report))
        self.assertEqual(report["entries"], 3)
        self.assertEqual(report["unique_keys"], 2)
        self.assertEqual(report["position_sum_max"], 65000)
        self.assertEqual(report["top_weight_sums"], [["0xa", 65000], ["0x14", 65000]])
        self.assertEqual(by_key[10], [(796, 40000), (731, 25000)])

    def test_detects_unsorted_keys(self):
        report, _ = self.audit(entry(20, 4, 100) + entry(10, 5, 100))
        self.assertFalse(report["sorted_by_key_ascending"])
        self.assertEqual(report["first_unsorted_index"], 1)
        self.assertFalse(audit_book.structural_ok(report))

    def test_detects_weight_zero(self):
        report, _ = self.audit(entry(10, 796, 0))
        self.assertEqual(report["weight_zero"], 1)
        self.assertFalse(audit_book.structural_ok(report))

    def test_detects_within_key_weight_order_violation(self):
        report, _ = self.audit(entry(10, 796, 100) + entry(10, 731, 200))
        self.assertEqual(report["within_key_weight_desc_violations"], 1)
        self.assertFalse(audit_book.structural_ok(report))

    def test_detects_position_sum_over_u16(self):
        book = entry(10, 796, 40000) + entry(10, 731, 31431)
        report, _ = self.audit(book)
        self.assertEqual(report["positions_sum_gt_65535"], 1)
        self.assertEqual(report["positions_sum_gt_65535_keys"], [["0xa", 71431]])
        self.assertFalse(audit_book.structural_ok(report))

    def test_detects_bad_length(self):
        report, _ = self.audit(entry(10, 796, 100) + b"\x00")
        self.assertEqual(report["size_mod_16"], 1)
        self.assertEqual(report["entries"], 1)
        self.assertFalse(audit_book.structural_ok(report))

    def test_detects_duplicate_move_and_non_contiguous_key(self):
        report, _ = self.audit(entry(10, 796, 100) + entry(10, 796, 90))
        self.assertEqual(report["duplicate_key_move"], 1)
        report, _ = self.audit(entry(10, 796, 100) + entry(20, 5, 100) + entry(10, 731, 90))
        self.assertEqual(report["non_contiguous_key_groups"], 1)
        self.assertFalse(report["sorted_by_key_ascending"])

    def test_counts_castling_and_promotion_encodings(self):
        castle_e1h1 = 7 | (4 << 6)  # 263
        promo_q = 60 | (52 << 6) | (4 << 12)
        report, _ = self.audit(entry(10, castle_e1h1, 100) + entry(20, promo_q, 100))
        self.assertEqual(report["castling_entries"], 1)
        self.assertEqual(report["promotion_entries"], 1)

    def test_raw_to_uci(self):
        self.assertEqual(audit_book.raw_to_uci(28 | (12 << 6)), "e2e4")
        self.assertEqual(audit_book.raw_to_uci(7 | (4 << 6)), "e1g1")  # e1h1 raw -> O-O
        self.assertEqual(audit_book.raw_to_uci(60 | (52 << 6) | (4 << 12)), "e7e8q")
        self.assertEqual(audit_book.raw_to_uci(56 | (48 << 6) | (1 << 12)), "a7a8n")


if __name__ == "__main__":
    unittest.main()
