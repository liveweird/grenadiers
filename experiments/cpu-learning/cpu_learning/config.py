"""Initial pilot configuration: frozen splits and bounded local resources."""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
from dataclasses import dataclass
from pathlib import Path

CANONICAL_COHORTS = (Path(__file__).parents[1]/"cohorts.json").resolve()
FROZEN_COHORTS_SHA256 = "bc231d1f0dcde53fd775a7157af3ef28a4ee4bb827793e6f15767f109607b525"

INTERACTIVE_TEST = "game::rooms::roster_owner::cpu_challenger::bridge::tests::cpu_lab_v1_interactive"


@dataclass(frozen=True)
class Config:
    engine_binary: Path
    output: Path
    seconds: float
    samples_per_seed: int
    cohorts: Path


def parse_config(argv=None) -> Config:
    parser = argparse.ArgumentParser(description="Supervised, local CPU learning pilot")
    parser.add_argument("--engine-binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--seconds", type=float, default=7200)
    parser.add_argument("--samples-per-seed", type=int, default=100_000)
    args = parser.parse_args(argv)
    if not args.engine_binary.is_file() or not os.access(args.engine_binary, os.X_OK):
        raise ValueError("a compiled, executable local engine binary is required")
    if not math.isfinite(args.seconds) or not 30 <= args.seconds <= 7200:
        raise ValueError("pilot seconds must be 30..7200")
    if not 1 <= args.samples_per_seed <= 100_000:
        raise ValueError("initial tranche is at most 100000 samples per seed")
    return Config(args.engine_binary.resolve(), args.output.resolve(), args.seconds,
                  args.samples_per_seed, CANONICAL_COHORTS)


def load_cohorts(path: Path) -> dict:
    if path.resolve() != CANONICAL_COHORTS:
        raise ValueError("only the frozen canonical cohort is admitted for this experiment")
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != FROZEN_COHORTS_SHA256:
        raise ValueError("frozen cohort content changed; start a separately reviewed experiment")
    data = json.loads(raw)
    if data.get("schemaVersion") != 1 or data.get("initialOpponent") != "Hard70":
        raise ValueError("unsupported frozen cohort")
    groups = []
    for key in ("trainingMaps", "developmentMaps", "heldoutMaps"):
        values = data.get(key)
        if not isinstance(values, list) or not values \
                or any(type(value) is not int or not 0 <= value <= 255 for value in values) \
                or len(set(values)) != len(values):
            raise ValueError("map cohorts must contain distinct byte seeds")
        groups.append(set(values))
    if any(groups[i] & groups[j] for i in range(3) for j in range(i)):
        raise ValueError("training, development and heldout maps must be disjoint")
    seeds = data.get("trainingSeeds")
    if not isinstance(seeds, list) or len(seeds) != 3 or len(set(seeds)) != 3 \
            or any(type(seed) is not int or not 0 <= seed < 2**32 for seed in seeds):
        raise ValueError("exactly three independent policy seeds are required")
    env_seeds = data.get("trainingEnvironmentSeeds")
    if not isinstance(env_seeds, list) or len(env_seeds) != 3 or len(set(env_seeds)) != 3 \
            or any(type(seed) is not int or not 0 <= seed < 2**32 for seed in env_seeds) \
            or set(env_seeds) & set(seeds):
        raise ValueError("three distinct environment seeds must be separate from policy seeds")
    return data


def engine_command(config: Config) -> list[str]:
    return [str(config.engine_binary), INTERACTIVE_TEST, "--exact", "--ignored",
            "--nocapture", "--test-threads=1", "--quiet"]
