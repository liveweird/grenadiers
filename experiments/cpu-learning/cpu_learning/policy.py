"""Small maintained PPO baseline; no production policy integration."""
from __future__ import annotations

import torch
from stable_baselines3 import PPO


def build_policy(env, *, seed: int) -> PPO:
    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    return PPO(
        "MlpPolicy", env, seed=seed, device="cpu", verbose=0,
        n_steps=256, batch_size=64, n_epochs=4, learning_rate=0.0003,
        gamma=0.995, ent_coef=0.01,
        policy_kwargs={"net_arch": {"pi": [16, 16], "vf": [16, 16]}},
    )


def actor_work(model: PPO) -> dict[str, int | str]:
    # This is structural actor-only accounting, not an accepted live WorkBudget proof.
    # PPO training also evaluates the critic; record measured optimizer cost separately.
    layers = [layer for layer in model.policy.mlp_extractor.policy_net
              if isinstance(layer, torch.nn.Linear)] + [model.policy.action_net]
    return {
        "multiplyAccumulates": sum(layer.in_features * layer.out_features for layer in layers),
        "biasAdds": sum(layer.out_features for layer in layers),
        "hiddenActivationValues": sum(layer.out_features for layer in layers[:-1]),
        "observationValues": int(model.observation_space.shape[0]),
        "actionClasses": int(model.action_space.n),
        "assurance": "structural estimate; live encoder/inference work admission not implemented",
    }
