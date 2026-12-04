from __future__ import annotations

import unittest
import numpy as np
import torch

from cpu_learning.environment import GrenadiersEnv
from cpu_learning.history import ProposalHistory
from cpu_learning.policy import build_policy, actor_work
from test_environment import FakeEngine


class PolicyTests(unittest.TestCase):
    def test_cpu_policy_predicts_ordinary_actions_within_structural_work_target(self):
        env = ProposalHistory(GrenadiersEnv(FakeEngine([])))
        model = build_policy(env, seed=7)
        self.assertEqual(model.device.type, "cpu")
        self.assertEqual(torch.get_num_threads(), 1)
        action, _ = model.predict(np.zeros(env.observation_space.shape, np.float32), deterministic=True)
        self.assertTrue(env.action_space.contains(action))
        work = actor_work(model)
        self.assertLessEqual(work["multiplyAccumulates"], 65_536)
        self.assertEqual(work["observationValues"], 3162)
        self.assertEqual(work["actionClasses"], 10)
        self.assertEqual(model.num_timesteps, 0)

    def test_environment_seed_changes_world_inputs_without_changing_policy_weights(self):
        from test_environment import frame
        policy_engine, expected_engine = FakeEngine([frame()]), FakeEngine([frame()])
        env = ProposalHistory(GrenadiersEnv(policy_engine))
        model = build_policy(env, seed=1001)
        weights = {name: value.clone() for name, value in model.policy.state_dict().items()}
        model.get_env().seed(4001)
        model.get_env().reset()
        GrenadiersEnv(expected_engine).reset(seed=4001)
        self.assertEqual(policy_engine.commands, expected_engine.commands)
        self.assertEqual(model.seed, 1001)
        for name, value in model.policy.state_dict().items():
            self.assertTrue(torch.equal(value, weights[name]), name)

    def test_initial_weights_repeat_for_the_same_policy_seed(self):
        def make():
            env = ProposalHistory(GrenadiersEnv(FakeEngine([])))
            return build_policy(env, seed=17)
        first, second = make(), make()
        for name, value in first.policy.state_dict().items():
            self.assertTrue(torch.equal(value, second.policy.state_dict()[name]), name)


if __name__ == "__main__":
    unittest.main()
