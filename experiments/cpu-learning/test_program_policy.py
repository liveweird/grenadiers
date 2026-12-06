from __future__ import annotations

import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import gymnasium as gym
import numpy as np
import torch

from cpu_learning.policy import actor_work
from cpu_learning.program_policy import (
    POLICY_ID,
    build_program_policy,
    load_program_policy,
    program_metadata_path,
    program_policy_metadata,
    save_program_policy,
)
from cpu_learning.program_training import HISTORY_SIZE


class StaticProgramEnv(gym.Env[np.ndarray, int]):
    metadata = {"render_modes": []}

    def __init__(self):
        self.observation_space = gym.spaces.Box(
            -1.0, 1.0, (HISTORY_SIZE,), dtype=np.float32
        )
        self.action_space = gym.spaces.Discrete(25)

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        return np.zeros(HISTORY_SIZE, dtype=np.float32), {}

    def step(self, action):
        return np.zeros(HISTORY_SIZE, dtype=np.float32), 0.0, False, False, {}


class ProgramPolicyTests(unittest.TestCase):
    def test_fresh_policy_has_frozen_identity_shapes_and_hyperparameters(self):
        model = build_program_policy(StaticProgramEnv(), seed=71)

        self.assertEqual(POLICY_ID, "program12-ppo-v1")
        self.assertEqual(model.program_policy_identity, POLICY_ID)
        self.assertEqual(model.device.type, "cpu")
        self.assertEqual(model.observation_space.shape, (3177,))
        self.assertEqual(model.action_space.n, 25)
        self.assertEqual(model.n_steps, 64)
        self.assertEqual(model.batch_size, 16)
        self.assertEqual(model.n_epochs, 4)
        self.assertEqual(model.learning_rate, 0.0003)
        self.assertEqual(model.ent_coef, 0.01)
        self.assertAlmostEqual(model.gamma, 0.995 ** 4)
        self.assertAlmostEqual(model.gae_lambda, 0.95 ** 4)
        self.assertEqual(model.num_timesteps, 0)
        work = actor_work(model)
        self.assertEqual(work["observationValues"], 3177)
        self.assertEqual(work["actionClasses"], 25)
        self.assertIn("not implemented", work["assurance"])

    def test_seeded_fresh_policies_repeat_weights_and_predictions(self):
        first = build_program_policy(StaticProgramEnv(), seed=29)
        second = build_program_policy(StaticProgramEnv(), seed=29)
        observation = np.linspace(-1, 1, HISTORY_SIZE, dtype=np.float32)

        first_action, _ = first.predict(observation, deterministic=True)
        second_action, _ = second.predict(observation, deterministic=True)

        self.assertEqual(int(first_action), int(second_action))
        for name, value in first.policy.state_dict().items():
            self.assertTrue(torch.equal(value, second.policy.state_dict()[name]), name)

    def test_mutating_one_models_recipe_cannot_contaminate_later_factories(self):
        first = build_program_policy(StaticProgramEnv(), seed=31)
        first.policy_kwargs["net_arch"]["pi"].append(7)

        second = build_program_policy(StaticProgramEnv(), seed=31)

        self.assertEqual(
            second.policy_kwargs["net_arch"],
            {"pi": [16, 16], "vf": [16, 16]},
        )
        self.assertEqual(
            program_policy_metadata()["network"],
            {"pi": [16, 16], "vf": [16, 16]},
        )

    def test_metadata_binds_program_identity_shapes_discount_and_rollout(self):
        metadata = program_policy_metadata()

        self.assertEqual(metadata["policyId"], "program12-ppo-v1")
        self.assertEqual(metadata["historyId"], "program12-history-v1")
        self.assertEqual(metadata["actionSpaceId"], "program12-v1")
        self.assertEqual(
            metadata["vocabularySha256"],
            "00d07c7b858bf92b18ec838268d033b5fd565d15c12a17c3ffab6797e19faa02",
        )
        self.assertEqual(
            (metadata["featureVersion"], metadata["baseFeatureCount"],
             metadata["inputCount"], metadata["actionCount"], metadata["updateCap"]),
            (1, 1576, 3177, 25, 10_800),
        )
        self.assertEqual(metadata["discount"], {
            "primitiveGamma": 0.995,
            "ppoGamma": 0.995 ** 4,
            "gaeLambda": 0.95 ** 4,
        })
        self.assertEqual(metadata["rollout"], {
            "nSteps": 64, "batchSize": 16, "nEpochs": 4,
        })

    def test_owned_checkpoint_round_trip_validates_sidecar_and_weights(self):
        model = build_program_policy(StaticProgramEnv(), seed=37)
        observation = np.zeros(HISTORY_SIZE, dtype=np.float32)
        expected_action, _ = model.predict(observation, deterministic=True)
        with tempfile.TemporaryDirectory() as directory:
            checkpoint = Path(directory) / "program.zip"

            sidecar = save_program_policy(model, checkpoint)
            loaded = load_program_policy(checkpoint, env=StaticProgramEnv())

            self.assertEqual(sidecar, program_metadata_path(checkpoint))
            payload = json.loads(sidecar.read_text(encoding="utf-8"))
            self.assertEqual(
                payload["checkpointSha256"],
                hashlib.sha256(checkpoint.read_bytes()).hexdigest(),
            )
            loaded_action, _ = loaded.predict(observation, deterministic=True)
            self.assertEqual(int(loaded_action), int(expected_action))
            for name, value in model.policy.state_dict().items():
                self.assertTrue(torch.equal(value, loaded.policy.state_dict()[name]), name)

    def test_stale_identity_or_hash_is_rejected_before_library_load(self):
        model = build_program_policy(StaticProgramEnv(), seed=41)
        with tempfile.TemporaryDirectory() as directory:
            checkpoint = Path(directory) / "program.zip"
            sidecar = save_program_policy(model, checkpoint)
            valid = json.loads(sidecar.read_text(encoding="utf-8"))
            variants = (
                {**valid, "policyId": "legacy-ppo-v1"},
                {**valid, "inputCount": 3162},
                {**valid, "checkpointSha256": "0" * 64},
            )
            for payload in variants:
                with self.subTest(payload=payload):
                    sidecar.write_text(json.dumps(payload), encoding="utf-8")
                    with patch("cpu_learning.program_policy.PPO.load") as library_load:
                        with self.assertRaises(ValueError):
                            load_program_policy(checkpoint)
                        library_load.assert_not_called()

    def test_save_rejects_unmarked_or_misconfigured_models_before_writing(self):
        model = build_program_policy(StaticProgramEnv(), seed=43)
        del model.program_policy_identity
        with tempfile.TemporaryDirectory() as directory:
            checkpoint = Path(directory) / "program.zip"
            with patch.object(model, "save") as library_save:
                with self.assertRaises(ValueError):
                    save_program_policy(model, checkpoint)
                library_save.assert_not_called()
            self.assertFalse(checkpoint.exists())
            self.assertFalse(program_metadata_path(checkpoint).exists())

    def test_save_rejects_mutated_serialized_reconstruction_recipe_before_writing(self):
        model = build_program_policy(StaticProgramEnv(), seed=45)
        model.policy_kwargs["net_arch"]["pi"].append(7)
        with tempfile.TemporaryDirectory() as directory:
            checkpoint = Path(directory) / "program.zip"

            with self.assertRaises(ValueError):
                save_program_policy(model, checkpoint)

            self.assertFalse(checkpoint.exists())
            self.assertFalse(program_metadata_path(checkpoint).exists())

    def test_checkpoint_paths_require_an_explicit_zip_suffix(self):
        model = build_program_policy(StaticProgramEnv(), seed=47)
        with tempfile.TemporaryDirectory() as directory:
            checkpoint = Path(directory) / "program"
            with self.assertRaises(ValueError):
                save_program_policy(model, checkpoint)
            with patch("cpu_learning.program_policy.PPO.load") as library_load:
                with self.assertRaises(ValueError):
                    load_program_policy(checkpoint)
                library_load.assert_not_called()


if __name__ == "__main__":
    unittest.main()
