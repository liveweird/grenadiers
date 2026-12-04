from __future__ import annotations

import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from cpu_learning.config import CANONICAL_COHORTS, load_cohorts
import numpy as np

from cpu_learning.environment import FEATURE_SIZE
from screen import (
    FixedCaseEngine, build_results, candidate_specs, development_cases,
    evaluate_episode, screening_sources, validated_checkpoints, validated_engine,
)


class FakeEngine:
    def __init__(self):
        self.commands = []
        self.closed = False

    def exchange(self, command):
        self.commands.append(command)
        return {"accepted": True}

    def close(self):
        self.closed = True


class ScreenTests(unittest.TestCase):
    def test_fixed_case_engine_overrides_only_reset_case_seeds(self):
        inner = FakeEngine()
        engine = FixedCaseEngine(
            inner, arena_seed=29, simulation_seed=211, opponent_seed=31,
        )
        original = {
            "op": "reset", "arenaSeed": 1, "simulationSeed": 2,
            "opponentSeed": 3, "updateCap": 10_800,
        }
        self.assertEqual(engine.exchange(original), {"accepted": True})
        self.assertEqual(original["arenaSeed"], 1)
        self.assertEqual(inner.commands[-1], {
            "op": "reset", "arenaSeed": 29, "simulationSeed": 211,
            "opponentSeed": 31, "updateCap": 10_800,
        })
        step = {"op": "step", "action": 9}
        engine.exchange(step)
        self.assertIs(inner.commands[-1], step)
        engine.close()
        self.assertTrue(inner.closed)

    def test_scope_is_only_frozen_development_maps_and_two_streams(self):
        cases = development_cases(load_cohorts(CANONICAL_COHORTS))
        expected = [
            (arena, simulation, 31)
            for arena in (11, 17, 23, 29, 31, 37, 41, 43)
            for simulation in (101, 211)
        ]
        self.assertEqual(
            [(case["arenaSeed"], case["simulationSeed"], case["opponentSeed"])
             for case in cases], expected,
        )
        self.assertEqual(len({case["caseId"] for case in cases}), 16)
        self.assertFalse({80, 160} & {case["arenaSeed"] for case in cases})

    def test_only_completed_in_directory_checkpoints_with_recorded_hashes_load(self):
        with tempfile.TemporaryDirectory() as directory:
            pilot = Path(directory)
            seeds = []
            for seed in (1001, 1002, 1003):
                checkpoint = pilot / f"seed-{seed}.zip"
                checkpoint.write_bytes(f"checkpoint-{seed}".encode())
                report = {
                    "seed": seed, "checkpoint": checkpoint.name,
                    "checkpointSha256": hashlib.sha256(checkpoint.read_bytes()).hexdigest(),
                    "collectedTransitions": 100_000, "engineFinalized": True,
                    "measurement": {"wins": 0},
                }
                (pilot / f"seed-{seed}.json").write_text(json.dumps(report))
                seeds.append(report)
            (pilot / "pilot.json").write_text(json.dumps({
                "schemaVersion": 1, "complete": True, "seeds": seeds,
                "worker": {"allThreeSeedsComplete": True},
            }))

            accepted = validated_checkpoints(pilot)
            self.assertEqual([item["seed"] for item in accepted], [1001, 1002, 1003])
            self.assertTrue(all(item["path"].parent == pilot.resolve() for item in accepted))

            (pilot / "seed-1002.zip").write_bytes(b"tampered")
            with self.assertRaisesRegex(ValueError, "hash"):
                validated_checkpoints(pilot)

    def test_episode_metrics_use_only_policy_view_and_keep_bomb_claim_a_lower_bound(self):
        own_x = 8 * 195
        own_bombs = own_x + 14
        initial = np.zeros(FEATURE_SIZE, dtype=np.float32)
        bomb_live = initial.copy()
        bomb_live[own_bombs] = 0.125
        moved = bomb_live.copy()
        moved[own_x] = 0.1

        class FakeEnv:
            def __init__(self):
                self.steps = 0

            def reset(self):
                return np.concatenate((initial, initial, np.zeros(10, dtype=np.float32))), {
                    "physicalTick": 180, "runningUpdates": 0,
                }

            def step(self, action):
                self.steps += 1
                fair = bomb_live if self.steps == 1 else moved
                history = np.zeros(10, dtype=np.float32)
                history[action] = 1
                observed = np.concatenate((initial if self.steps == 1 else bomb_live, fair, history))
                return observed, 0.0 if self.steps == 1 else 1.0, self.steps == 2, False, {
                    "physicalTick": 180 + 3 * self.steps,
                    "runningUpdates": 3 if self.steps == 1 else 5,
                }

        class FakeModel:
            def __init__(self):
                self.observed = []

            def predict(self, observation, deterministic):
                self.observed.append((observation.copy(), deterministic))
                return np.asarray(9 if len(self.observed) == 1 else 2), None

        model = FakeModel()
        result = evaluate_episode(model, FakeEnv(), {
            "caseId": "development-map-11-simulation-101",
            "arenaSeed": 11, "simulationSeed": 101, "opponentSeed": 31,
        })
        self.assertEqual(result["outcome"], "win")
        self.assertEqual(result["runningUpdates"], 5)
        self.assertEqual(result["rawStationaryDecisionSamples"], 1)
        self.assertEqual(result["requestedBombs"], 1)
        self.assertEqual(result["ownedBombCountIncreaseLowerBound"], 1)
        self.assertIn("not actual placement", result["bombMetricAssurance"])
        self.assertEqual(len(result["terrainHash"]), 64)
        self.assertEqual(len(result["recipientTrajectoryHash"]), 64)
        self.assertTrue(all(len(item[0]) == 3162 and item[1] for item in model.observed))

    def test_candidates_pair_trained_and_fresh_untrained_policies_by_seed(self):
        checkpoints = [
            {"seed": seed, "path": Path(f"/pilot/seed-{seed}.zip"), "sha256": str(seed)}
            for seed in (1001, 1002, 1003)
        ]
        candidates = candidate_specs(checkpoints)
        self.assertEqual(len(candidates), 6)
        self.assertEqual(
            [(item["policySeed"], item["trained"]) for item in candidates],
            [(1001, True), (1002, True), (1003, True),
             (1001, False), (1002, False), (1003, False)],
        )
        self.assertTrue(all(item["checkpoint"] is not None for item in candidates[:3]))
        self.assertTrue(all(item["checkpoint"] is None for item in candidates[3:]))

    def test_results_separate_outcomes_and_expose_duplicate_hash_groups_without_ci(self):
        def candidate(identifier, trained, outcomes):
            episodes = []
            for index, outcome in enumerate(outcomes):
                episodes.append({
                    "caseId": f"case-{index}", "outcome": outcome,
                    "runningUpdates": 10 + index, "decisionSamples": 4,
                    "rawStationaryDecisionSamples": 2, "requestedBombs": 1,
                    "ownedBombCountIncreaseLowerBound": 1,
                    "terrainHash": f"terrain-{index % 2}",
                    "recipientTrajectoryHash": f"trajectory-{index}",
                })
            return {"candidateId": identifier, "trained": trained,
                    "policySeed": 1001, "episodes": episodes}

        report = build_results([
            candidate("trained-1001", True, ["win", "loss", "draw", "censored"]),
            candidate("untrained-1001", False, ["loss", "loss", "draw", "censored"]),
        ])
        self.assertEqual(report["candidates"][0]["summary"]["wins"], 1)
        self.assertEqual(report["candidates"][0]["summary"]["censored"], 1)
        self.assertEqual(report["comparison"]["trained"]["episodes"], 4)
        self.assertEqual(report["comparison"]["untrained"]["losses"], 2)
        self.assertEqual(report["hashGroups"]["distinctTerrainHashes"], 2)
        self.assertEqual(report["hashGroups"]["distinctRecipientTrajectoryHashes"], 4)
        self.assertFalse(report["confidenceIntervalsComputed"])
        self.assertIn("not independent", report["statisticalLimitation"])

    def test_engine_command_is_bound_to_exact_local_binary_and_provenance(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binary = root / "engine"
            binary.write_bytes(b"trusted-local-engine")
            binary.chmod(0o500)
            sha = hashlib.sha256(binary.read_bytes()).hexdigest()
            test_name = (
                "game::rooms::roster_owner::cpu_challenger::bridge::tests::"
                "cpu_lab_v1_interactive"
            )
            command = [str(binary), test_name, "--exact", "--ignored", "--nocapture",
                       "--test-threads=1", "--quiet"]
            command_path = root / "engine-command.json"
            provenance_path = root / "engine-provenance.json"
            command_path.write_text(json.dumps(command))
            provenance_path.write_text(json.dumps({
                "binarySha256": sha, "interactiveTest": test_name,
                "featureVersion": 1, "featureSize": 1576, "policyHistorySize": 3162,
                "fixedUpdatesPerDecision": 3,
            }))
            accepted, provenance = validated_engine(command_path, provenance_path)
            self.assertEqual(Path(accepted[0]), binary.resolve())
            self.assertEqual(accepted[1:], command[1:])
            self.assertEqual(provenance["binarySha256"], sha)
            binary.chmod(0o700)
            binary.write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "hash"):
                validated_engine(command_path, provenance_path)

    def test_provenance_hashes_every_reused_screening_source(self):
        self.assertEqual(
            {path.name for path in screening_sources()},
            {"screen.py", "test_screen.py", "config.py", "environment.py", "evidence.py",
             "history.py", "policy.py", "transport.py"},
        )


if __name__ == "__main__":
    unittest.main()
