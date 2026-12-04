"""Opt-in end-to-end checkpoint test against a compiled, real Rust engine."""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from stable_baselines3 import PPO


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine-binary", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="grenadiers-learning-check-") as temporary:
        output = Path(temporary)/"pilot"
        subprocess.run([
            sys.executable, "-B", str(Path(__file__).with_name("train.py")),
            "--engine-binary", str(args.engine_binary.resolve()), "--output", str(output),
            "--seconds", "60", "--samples-per-seed", "512",
        ], check=True)
        report = json.loads((output/"pilot.json").read_text())
        assert report["supervision"]["returncode"] == 0
        assert report["supervision"]["timeLimitReached"] is False
        assert len(report["seeds"]) == 3
        for seed in report["seeds"]:
            assert seed["engineFinalized"] is True
            assert seed["measurement"]["decisions"] == 512
            assert seed["collectedTransitions"] == 512
            assert seed["optimizerEpochs"] > 0
            checkpoint = output/seed["checkpoint"]
            assert checkpoint.is_file()
            model = PPO.load(checkpoint, device="cpu")
            action, _ = model.predict(np.zeros(3162, dtype=np.float32), deterministic=True)
            assert model.action_space.contains(action)
        print("PASS: three bounded real-engine seeds, 512 transitions each, verified cleanup and reloadable checkpoints")


if __name__ == "__main__":
    main()
