from __future__ import annotations

import tempfile
import unittest
from pathlib import Path
from cpu_learning.config import parse_config, load_cohorts


class ConfigTests(unittest.TestCase):
    def arguments(self, *tail):
        return ["--engine-binary", "/usr/bin/true", "--output", "/tmp/unused-pilot", *tail]

    def test_initial_training_is_limited_before_worker_starts(self):
        for tail in [("--seconds", "7201"), ("--seconds", "29"),
                     ("--samples-per-seed", "100001"), ("--samples-per-seed", "0")]:
            with self.subTest(tail=tail), self.assertRaises(ValueError):
                parse_config(self.arguments(*tail))
        config = parse_config(self.arguments("--seconds", "60", "--samples-per-seed", "512"))
        self.assertEqual(config.samples_per_seed, 512)
        self.assertEqual(config.seconds, 60)

    def test_frozen_map_splits_are_disjoint_and_three_seeds_are_independent(self):
        data = load_cohorts(parse_config(self.arguments()).cohorts)
        self.assertEqual(len(data["trainingSeeds"]), 3)
        pools = [set(data[key]) for key in ["trainingMaps", "developmentMaps", "heldoutMaps"]]
        for i in range(3):
            for j in range(i):
                self.assertFalse(pools[i] & pools[j])

    def test_invalid_engine_path_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaises(ValueError):
                parse_config(["--engine-binary", directory, "--output", "/tmp/unused-pilot"])


if __name__ == "__main__":
    unittest.main()
