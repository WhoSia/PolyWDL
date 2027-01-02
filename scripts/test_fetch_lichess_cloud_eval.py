#!/usr/bin/env python3
"""Cloud-eval fetcher tests. No network: every answer is a local fake."""

import json
import os
import tempfile
import unittest

import chess

import fetch_lichess_cloud_eval as fc

START = chess.Board()
BODY = {
    "fen": START.fen(),
    "knodes": 9000,
    "depth": 30,
    "pvs": [
        {"moves": "e2e4 e7e5 g1f3", "cp": 20},
        {"moves": "d2d4 d7d5", "mate": 3},
    ],
}


def ok(body):
    return 200, None, json.dumps(body).encode()


class Recorder:
    def __init__(self, replies):
        self.replies, self.urls, self.sleeps = list(replies), [], []

    def fetch(self, url):
        self.urls.append(url)
        reply = self.replies.pop(0) if self.replies else ok(BODY)
        if isinstance(reply, Exception):
            raise reply
        return reply

    def sleep(self, seconds):
        self.sleeps.append(seconds)


class Parsing(unittest.TestCase):
    def test_moves_become_lines_and_label_is_mixed(self):
        rec = fc.parse_response(BODY, START)
        self.assertEqual(rec["sf_ver"], "lichess_cloud_mixed")
        self.assertEqual(rec["fen"], " ".join(START.fen().split()[:4]))
        pvs = rec["evals"][0]["pvs"]
        self.assertEqual(pvs[0], {"cp": 20, "line": "e2e4 e7e5 g1f3"})
        self.assertEqual(pvs[1], {"mate": 3, "line": "d2d4 d7d5"})
        self.assertEqual(rec["evals"][0]["depth"], 30)

    def test_illegal_pv_move_is_rejected(self):
        bad = {**BODY, "pvs": [{"moves": "e2e5", "cp": 0}]}
        with self.assertRaises(ValueError):
            fc.parse_response(bad, START)

    def test_empty_answer_is_rejected(self):
        with self.assertRaises(ValueError):
            fc.parse_response({"depth": 1, "pvs": []}, START)

    def test_query_url_carries_full_fen_and_multipv(self):
        url = fc.query_url(START, 5)
        self.assertTrue(url.startswith("https://lichess.org/api/cloud-eval?fen="))
        self.assertIn("multiPv=5", url)


class Retries(unittest.TestCase):
    def test_429_honours_retry_after(self):
        r = Recorder([(429, "3", b""), ok(BODY)])
        self.assertEqual(fc.get_with_retries("u", r.fetch, r.sleep, 3)["depth"], 30)
        self.assertEqual(r.sleeps, [3.0])

    def test_server_errors_back_off_doubling(self):
        r = Recorder([(503, None, b""), (500, None, b""), ok(BODY)])
        fc.get_with_retries("u", r.fetch, r.sleep, 3)
        self.assertEqual(r.sleeps, [2.0, 4.0])

    def test_network_error_is_retried(self):
        r = Recorder([OSError("reset"), ok(BODY)])
        fc.get_with_retries("u", r.fetch, r.sleep, 3)
        self.assertEqual(r.sleeps, [2.0])

    def test_404_means_not_in_cloud(self):
        r = Recorder([(404, None, b"")])
        self.assertIsNone(fc.get_with_retries("u", r.fetch, r.sleep, 3))

    def test_other_status_fails_loudly(self):
        r = Recorder([(400, None, b"")])
        with self.assertRaises(RuntimeError):
            fc.get_with_retries("u", r.fetch, r.sleep, 3)

    def test_gives_up_after_max_retries(self):
        r = Recorder([(429, None, b"")] * 3)
        with self.assertRaises(RuntimeError):
            fc.get_with_retries("u", r.fetch, r.sleep, 2)
        self.assertEqual(len(r.urls), 3)


class Lookup(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.cache = os.path.join(self.tmp.name, "cache.jsonl")

    def tearDown(self):
        self.tmp.cleanup()

    def run_lookup(self, fens, r, max_requests=10):
        return fc.lookup(fens, self.cache, 5, r.fetch, r.sleep, 1.0, 3, max_requests)

    def test_answers_are_cached_and_resumed_without_requests(self):
        fen = START.fen()
        first = Recorder([ok(BODY)])
        self.assertEqual(len(self.run_lookup([fen], first)), 1)
        second = Recorder([])
        self.assertEqual(len(self.run_lookup([fen], second)), 1)
        self.assertEqual(second.urls, [])

    def test_not_found_is_not_cached(self):
        r = Recorder([(404, None, b"")])
        self.assertEqual(self.run_lookup([START.fen()], r), {})
        self.assertEqual(fc.load_cache(self.cache), {})

    def test_request_budget_stops_the_run(self):
        fens = [START.fen(), "8/8/8/4k3/8/8/8/4K3 w - - 0 1"]
        r = Recorder([ok(BODY), ok(BODY)])
        out = self.run_lookup(fens, r, max_requests=1)
        self.assertEqual(len(out), 1)
        self.assertEqual(len(r.urls), 1)

    def test_torn_cache_line_is_skipped(self):
        with open(self.cache, "w") as f:
            f.write('{"key": "x", "record": {}}\n{"key": "y", "rec')
        self.assertEqual(list(fc.load_cache(self.cache)), ["x"])


if __name__ == "__main__":
    unittest.main()
