"""Eval-row schemas, BOM handling, multi-pass sigma and exit codes on small fixtures."""

import contextlib
import io
import json
import os
import tempfile
import unittest

import calibrate_wdl_tau as cli
from calibrate_fit import CalibrationError, build_records
from eval_rows import load_evals, passes_from

START = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
AFTER = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"


def write(lines, bom=False):
    fd, path = tempfile.mkstemp(suffix=".jsonl")
    with os.fdopen(fd, "w", encoding="utf-8-sig" if bom else "utf-8") as f:
        f.write("\n".join(lines) + "\n")
    return path


class Schemas(unittest.TestCase):
    def test_top_level_pvs_and_candidates_rows_are_read(self):
        rows = [
            json.dumps({"fen": START, "depth": 14,
                        "pvs": [{"cp": 20, "line": "e2e4 e7e5"}, {"cp": 5, "line": "d2d4 d7d5"}]}),
            json.dumps({"fen": AFTER, "depth": 14,
                        "candidates": [{"uci": "e7e5", "cp": -10}, {"move": "c7c5", "cp": -30}]}),
        ]
        path = write(rows)
        self.assertEqual(len(list(load_evals(path))), 2)
        self.assertEqual(len(list(passes_from(path))), 2)

    def test_bom_file_reads_like_plain(self):
        path = write([json.dumps({"fen": START, "evals": [{"depth": 14, "pvs": [{"cp": 20, "line": "e2e4"}]}]})], bom=True)
        self.assertEqual(len(list(load_evals(path))), 1)

    def test_multipass_flat_rows_produce_a_sigma(self):
        rows = [json.dumps({"fen": START, "depth": 14, "pvs": [{"cp": cp, "line": "e2e4"}]})
                for cp in (20, 32, 12, 26)]
        path = write(rows)
        table = cli.sigma_by_bin(passes_from(path))
        self.assertTrue(table)
        (sigma, dof), = [v for k, v in table.items() if k[1] == 14]
        self.assertGreater(sigma, 0)
        self.assertEqual(dof, 3)


class ExitCodes(unittest.TestCase):
    def test_empty_eval_file_exits_1_with_the_reason(self):
        path = write([])
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            code = cli.main(["--eval", path])
        self.assertEqual(code, 1)
        self.assertIn("0 eval positions", err.getvalue())

    def test_no_overlap_with_masters_is_a_clear_error(self):
        eval_path = write([json.dumps({"fen": START, "pvs": [{"cp": 20, "line": "e2e4"}, {"cp": 5, "line": "d2d4"}]})])
        masters = write([json.dumps({"key": "0", "fen": AFTER, "moves": [{"uci": "e7e5", "white": 1, "draws": 0, "black": 0}]})])
        with self.assertRaises(CalibrationError):
            build_records(eval_path, masters)
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(cli.main(["--eval", eval_path, "--masters", masters]), 1)
        self.assertIn("0 positions", err.getvalue())


class FlatFit(unittest.TestCase):
    def test_flat_rows_with_masters_run_the_kl_fit(self):
        from calibrate_fit import fit
        eval_path = write([json.dumps({"fen": START, "depth": 14,
                                       "pvs": [{"cp": 30, "line": "e2e4"}, {"cp": 5, "line": "d2d4"}]})])
        masters = write([json.dumps({"key": "0", "fen": START,
                                     "moves": [{"uci": "e2e4", "white": 90, "draws": 0, "black": 10},
                                               {"uci": "d2d4", "white": 10, "draws": 0, "black": 0}]})])
        records = build_records(eval_path, masters)
        result = fit(records)
        for space in ("linear", "logit"):
            self.assertGreater(result[space]["kl"], -1e-12)
            self.assertIn(result[space]["tau"], (1, 2, 3, 4, 5, 6, 8, 10, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0))
