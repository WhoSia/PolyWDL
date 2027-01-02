#!/usr/bin/env python3
"""Calibration tests on synthetic fixtures only (no real or network data)."""

import random
import unittest

import chess

import calibrate_wdl_tau as cal
from wdl_data import candidates, material_of, sigma_by_bin
from wdl_model import distribution, u_linear, u_logit

FENS = [
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4",
    "8/8/4k3/8/3p4/4K3/8/8 w - - 0 1",
]


def synthetic_records(true_tau, n=120, seed=7):
    """Positions whose Masters distribution is exactly the model at `true_tau`."""
    rng = random.Random(seed)
    records = []
    for i in range(n):
        fen = FENS[i % len(FENS)]
        board = chess.Board(fen)
        material = material_of(board)
        cps = sorted(rng.randint(-80, 80) for _ in range(5))
        target = distribution(cps, material, true_tau, "linear")
        records.append((cps, material, target, target.index(max(target))))
    return records


class Fit(unittest.TestCase):
    def test_grid_recovers_the_temperature_that_generated_the_masters_data(self):
        best = cal.fit(synthetic_records(true_tau=4.0))
        self.assertEqual(best["linear"]["tau"], 4)
        self.assertEqual(best["linear"]["beta"], 0.0)
        self.assertLess(best["linear"]["kl"], 1e-9)
        self.assertAlmostEqual(best["linear"]["top1"], 1.0)

    def test_kl_is_zero_only_at_the_true_distribution(self):
        records = synthetic_records(true_tau=4.0)
        right = cal.score_setting(records, "linear", 4)[0]
        wrong = cal.score_setting(records, "linear", 1)[0]
        self.assertLess(right, 1e-9)
        self.assertGreater(wrong, right)

    def test_adaptive_fit_returns_a_finite_best_k(self):
        records = synthetic_records(true_tau=4.0)
        res = cal.fit_adaptive(records, lambda m: cal.slope_sigma(m, 10.0))
        self.assertIn(res["k"], cal.K_GRID)
        self.assertGreaterEqual(res["kl"], 0.0)


class Sigma(unittest.TestCase):
    def test_pooled_sigma_recovers_the_injected_noise(self):
        rng = random.Random(3)
        board = chess.Board(FENS[0])
        material = material_of(board)
        true_cp_sd = 12.0
        rows, centres = [], []
        for i in range(400):
            centre = rng.randint(-60, 60)
            centres.append(centre)
            for _ in range(2):
                rows.append((f"pos{i}", material, 14, centre + round(rng.gauss(0, true_cp_sd))))
        got, dof = sigma_by_bin(rows)[(material // 10 * 10, 14)]
        # Expected: RMS of the local slope du/dcp at each centre, times the injected cp sd.
        local = [(u_linear(c + 1, material) - u_linear(c - 1, material)) / 2 * true_cp_sd
                 for c in centres]
        expected = (sum(x * x for x in local) / len(local)) ** 0.5
        self.assertEqual(dof, 400)
        self.assertLess(abs(got - expected) / expected, 0.1)

    def test_positions_with_one_pass_are_ignored(self):
        rows = [("a", 78, 14, 10), ("b", 78, 14, -5)]
        self.assertEqual(sigma_by_bin(rows), {})


class Spaces(unittest.TestCase):
    def test_linear_and_logit_preserve_the_cp_ranking(self):
        cps = [40, 10, -20, 0]
        for space in ("linear", "logit"):
            dist = distribution(cps, 78, 1.0, space)
            order = sorted(range(4), key=lambda i: -cps[i])
            self.assertEqual(sorted(range(4), key=lambda i: -dist[i]), order)

    def test_logit_is_the_log_odds_of_the_expected_score(self):
        s = (u_linear(30, 78) / 100.0)
        self.assertAlmostEqual(u_logit(30, 78), __import__("math").log(s / (1 - s)), places=9)


class Candidates(unittest.TestCase):
    def test_white_pov_cp_flips_for_black_to_move(self):
        board = chess.Board("4k3/8/8/8/8/8/8/4K3 b - - 0 1")
        block = {"pvs": [{"cp": 50, "line": "e8d8 e1d1"}]}
        self.assertEqual(candidates(block, board), [("e8d8", -50)])


if __name__ == "__main__":
    unittest.main()
