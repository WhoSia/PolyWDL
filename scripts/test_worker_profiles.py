#!/usr/bin/env python3
"""Worker routing profiles, deep expansion profiles and the laptop helper contract."""

import json
import os
import unittest

REPO = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


def read(*parts):
    with open(os.path.join(REPO, *parts), encoding="utf-8") as f:
        return f.read()


WORKERS = json.loads(read("profiles", "worker_profiles.json"))
DEEP = json.loads(read("profiles", "deep_profiles.json"))
TIERS = json.loads(read("profiles", "tier_profiles.json"))
PS1 = read("scripts", "run_laptop_worker.ps1")


class WorkerProfilesTest(unittest.TestCase):
    def test_three_selectable_profiles_carry_the_lease_fields(self):
        self.assertEqual(WORKERS["schema"], "polywdl.workers.v1")
        self.assertEqual(sorted(WORKERS["profiles"]), ["both", "laptop", "server"])
        for name, p in WORKERS["profiles"].items():
            for field in ("max_threads", "hash_mb", "default_limit"):
                self.assertIsInstance(p[field], int, (name, field))
                self.assertGreater(p[field], 0, (name, field))
            self.assertEqual(p["work_root"], "Documents/PolyWDL_DATA", name)
            self.assertIs(p["resume_safe"], True, name)

    def test_the_laptop_is_the_small_route_beside_the_server(self):
        server, laptop = WORKERS["profiles"]["server"], WORKERS["profiles"]["laptop"]
        self.assertIn(laptop["max_threads"], (1, 2))
        for field in ("max_threads", "hash_mb", "default_limit"):
            self.assertLessEqual(laptop[field], server[field], field)
        self.assertLessEqual(laptop["hash_mb"], 128)

    def test_both_keeps_the_two_machine_routes(self):
        both = WORKERS["profiles"]["both"]
        for route in ("server", "laptop"):
            caps = both["routes"][route]
            for field in ("max_threads", "hash_mb", "default_limit"):
                self.assertEqual(caps[field], WORKERS["profiles"][route][field], (route, field))
        self.assertEqual(both["max_threads"], both["routes"]["laptop"]["max_threads"])


class DeepProfilesTest(unittest.TestCase):
    def test_deep_profiles_only_move_max_ply_past_the_opening_boundary(self):
        tier_s = next(t for t in TIERS["tiers"] if t["name"] == "tier-s")
        by_name = {p["name"]: p for p in DEEP["profiles"]}
        self.assertEqual(sorted(by_name), ["deep-40", "deep-50"])
        for name, p in by_name.items():
            self.assertEqual(p["base_profile"], "tier-s", name)
            for field in ("wdl_model", "tau", "cutoff_delta_u", "cutoff_delta_cp", "top_k",
                          "multipv", "eval_depth"):
                self.assertEqual(p[field], tier_s[field], (name, field))
            self.assertEqual(p["max_ply"], int(name.split("-")[1]), name)
            self.assertEqual(p["flags"], ["--profile", "tier-s", "--max-ply", str(p["max_ply"])])
            self.assertEqual(p["extra_plies"], p["max_ply"] - tier_s["max_ply"])
            low, high = p["growth_multiplier"]
            self.assertLess(low, high, name)
            self.assertLessEqual(p["from_q300_book_positions"][0], p["from_q300_book_positions"][1])

    def test_published_tiers_and_the_rust_default_stay_at_max_ply_30(self):
        self.assertEqual([t["max_ply"] for t in TIERS["tiers"]], [30, 30, 30])
        self.assertIn("pub const DEFAULT_MAX_PLY: u32 = 30;", read("src", "weighting.rs"))


class LaptopHelperTest(unittest.TestCase):
    def test_the_helper_selects_all_three_profiles_and_defaults_to_a_dry_run(self):
        self.assertIn("[ValidateSet('laptop', 'server', 'both')]", PS1)
        self.assertIn("[switch]$Run", PS1)
        self.assertIn("if ($Run -and $DryRun)", PS1)
        dry = PS1.index("if (-not $Run)")
        self.assertLess(dry, PS1.index("New-Item -ItemType Directory"))
        self.assertLess(dry, PS1.index("& $Python @argv"))
        self.assertLess(PS1.index("if ($sha -ne $pin) { throw"), PS1.index("& $Python @argv"))

    def test_the_helper_reads_the_profiles_and_checks_the_windows_pin(self):
        for needle in ("worker_profiles.json", "engine_pins.json", "sha256.windows",
                       "run_stockfish_todo.py", "--limit", "work_root", "resume_safe"):
            self.assertIn(needle, PS1)
        self.assertNotIn("C:\\Users", PS1)
        self.assertNotIn("kimwo", PS1.lower())

    def test_the_flags_it_passes_exist_in_the_runner(self):
        runner = read("scripts", "run_stockfish_todo.py")
        for flag in ('"-o", "--out"', '"--engine"', '"--threads"', '"--hash"', '"--limit"'):
            self.assertIn(flag, runner, flag)


if __name__ == "__main__":
    unittest.main()
