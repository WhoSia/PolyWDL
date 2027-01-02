#!/usr/bin/env python3
"""adaptive-v2 policy tests: pure functions, no engine."""

import unittest

import adaptive_depth as ad


class ContestedPositions(unittest.TestCase):
    def test_two_close_candidates_go_to_depth_18(self):
        self.assertEqual(ad.plan_depth([30, 20, -200]), (18, "contested"))

    def test_three_close_candidates_go_to_depth_22(self):
        self.assertEqual(ad.plan_depth([30, 20, 10, -300]), (22, "contested"))

    def test_gap_is_inclusive_at_25_cp(self):
        self.assertEqual(ad.plan_depth([25, 0])[1], "contested")
        self.assertNotEqual(ad.plan_depth([26, 0])[1], "contested")

    def test_two_popular_masters_moves_make_it_contested(self):
        depth, reason = ad.plan_depth([120, -400], masters={"e2e4": 60, "d2d4": 30, "g1f3": 10})
        self.assertEqual((depth, reason), (18, "contested"))

    def test_depth_stays_inside_the_range(self):
        for cps in ([0, 0], [0, 0, 0], [0, 0, 0, 0, 0]):
            depth, _ = ad.plan_depth(cps)
            self.assertTrue(18 <= depth <= 22)


class OneWayPositions(unittest.TestCase):
    def test_a_big_lead_is_forced_and_keeps_base_depth_by_default(self):
        self.assertEqual(ad.plan_depth([300, 0, -50]), (16, "forced-base"))

    def test_lower_forced_option_saves_budget(self):
        self.assertEqual(ad.plan_depth([300, 0], lower_forced=True), (12, "forced"))

    def test_single_legal_move_is_forced(self):
        self.assertEqual(ad.plan_depth([15]), (16, "forced-base"))
        self.assertEqual(ad.plan_depth([15], lower_forced=True), (12, "forced"))


class Default(unittest.TestCase):
    def test_ordinary_position_uses_base_depth(self):
        self.assertEqual(ad.plan_depth([40, 0, -90]), (16, "base"))

    def test_base_is_a_parameter(self):
        self.assertEqual(ad.plan_depth([40, 0], base=14), (14, "base"))


if __name__ == "__main__":
    unittest.main()
