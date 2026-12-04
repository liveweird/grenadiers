from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from cpu_learning.training import main
from cpu_learning.config import load_cohorts, parse_config


class CompletionTests(unittest.TestCase):
    def test_worker_zero_exit_does_not_make_an_incomplete_pilot_successful(self):
        for claim in [False, True]:
            with tempfile.TemporaryDirectory() as directory:
                output = Path(directory)/"pilot"
                def incomplete(*_args, **_kwargs):
                    (output/"worker.json").write_text(json.dumps({
                        "schemaVersion": 1, "seeds": [], "allThreeSeedsComplete": claim,
                    }))
                    return {"returncode": 0, "timeLimitReached": False, "seconds": .1}
                with patch("cpu_learning.training.supervise", incomplete):
                    result = main(["--engine-binary", "/usr/bin/true", "--output", str(output),
                                   "--seconds", "60", "--samples-per-seed", "512"])
                self.assertNotEqual(result, 0)

    def test_alternate_valid_split_cannot_relabel_current_holdout_as_training(self):
        default = parse_config(["--engine-binary", "/usr/bin/true", "--output", "/tmp/unused-pilot"])
        data = load_cohorts(default.cohorts)
        data["trainingMaps"][0], data["heldoutMaps"][0] = data["heldoutMaps"][0], data["trainingMaps"][0]
        with tempfile.TemporaryDirectory() as directory:
            alternate = Path(directory)/"cohorts.json"
            alternate.write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                load_cohorts(alternate)


if __name__ == "__main__":
    unittest.main()
