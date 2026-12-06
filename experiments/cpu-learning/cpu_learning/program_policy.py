"""Fresh untrained PPO factory and trusted-local Program12 checkpoint metadata."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
from typing import Any

from stable_baselines3 import PPO
import torch

from .environment import FEATURE_SIZE
from .policy import actor_work
from .program_environment import ACTION_SPACE_ID, VOCABULARY_SHA256
from .program_training import HISTORY_ID, HISTORY_SIZE, UPDATE_CAP


POLICY_ID = "program12-ppo-v1"
PPO_GAMMA = 0.995 ** 4
GAE_LAMBDA = 0.95 ** 4
N_STEPS = 64
BATCH_SIZE = 16
N_EPOCHS = 4
LEARNING_RATE = 0.0003
ENTROPY_COEFFICIENT = 0.01
NETWORK_LAYERS = (16, 16)


def _network_recipe() -> dict[str, list[int]]:
    return {
        "pi": list(NETWORK_LAYERS),
        "vf": list(NETWORK_LAYERS),
    }


def program_policy_metadata() -> dict[str, Any]:
    return {
        "schemaVersion": 1,
        "policyId": POLICY_ID,
        "historyId": HISTORY_ID,
        "actionSpaceId": ACTION_SPACE_ID,
        "vocabularySha256": VOCABULARY_SHA256,
        "featureVersion": 1,
        "baseFeatureCount": FEATURE_SIZE,
        "inputCount": HISTORY_SIZE,
        "actionCount": 25,
        "updateCap": UPDATE_CAP,
        "discount": {
            "primitiveGamma": 0.995,
            "ppoGamma": PPO_GAMMA,
            "gaeLambda": GAE_LAMBDA,
        },
        "rollout": {
            "nSteps": N_STEPS,
            "batchSize": BATCH_SIZE,
            "nEpochs": N_EPOCHS,
        },
        "optimizer": {
            "learningRate": LEARNING_RATE,
            "entropyCoefficient": ENTROPY_COEFFICIENT,
        },
        "network": _network_recipe(),
    }


def build_program_policy(env, *, seed: int) -> PPO:
    _validate_spaces(env.observation_space, env.action_space)
    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    model = PPO(
        "MlpPolicy",
        env,
        seed=seed,
        device="cpu",
        verbose=0,
        n_steps=N_STEPS,
        batch_size=BATCH_SIZE,
        n_epochs=N_EPOCHS,
        learning_rate=LEARNING_RATE,
        gamma=PPO_GAMMA,
        gae_lambda=GAE_LAMBDA,
        ent_coef=ENTROPY_COEFFICIENT,
        policy_kwargs={"net_arch": _network_recipe()},
    )
    model.program_policy_identity = POLICY_ID
    return model


def program_metadata_path(checkpoint: Path | str) -> Path:
    path = Path(checkpoint)
    return path.with_suffix(path.suffix + ".metadata.json")


def save_program_policy(model: PPO, checkpoint: Path | str) -> Path:
    path = _checkpoint_path(checkpoint)
    _validate_model(model)
    model.save(path)
    payload = {
        **program_policy_metadata(),
        "checkpointSha256": _digest(path),
    }
    sidecar = program_metadata_path(path)
    temporary = sidecar.with_suffix(sidecar.suffix + ".tmp")
    temporary.write_text(
        json.dumps(payload, indent=2, sort_keys=True, allow_nan=False) + "\n",
        encoding="utf-8",
    )
    temporary.replace(sidecar)
    return sidecar


def load_program_policy(checkpoint: Path | str, *, env=None) -> PPO:
    """Load only a caller-trusted local checkpoint after compatibility checks."""
    path = _checkpoint_path(checkpoint)
    sidecar = program_metadata_path(path)
    try:
        payload = json.loads(sidecar.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise ValueError("missing or malformed Program12 checkpoint metadata") from error
    expected = program_policy_metadata()
    checkpoint_hash = payload.pop("checkpointSha256", None) if isinstance(payload, dict) else None
    if payload != expected:
        raise ValueError("Program12 checkpoint compatibility metadata does not match")
    if type(checkpoint_hash) is not str or checkpoint_hash != _digest(path):
        raise ValueError("Program12 checkpoint byte hash does not match metadata")
    model = PPO.load(path, env=env, device="cpu")
    _validate_model(model)
    return model


def _checkpoint_path(checkpoint: Path | str) -> Path:
    path = Path(checkpoint)
    if path.suffix != ".zip":
        raise ValueError("Program12 checkpoints require an explicit .zip suffix")
    return path


def _validate_spaces(observation_space, action_space) -> None:
    if getattr(observation_space, "shape", None) != (HISTORY_SIZE,) \
            or getattr(action_space, "n", None) != 25:
        raise ValueError("Program12 policy requires 3177 observations and 25 actions")


def _validate_model(model: PPO) -> None:
    _validate_spaces(model.observation_space, model.action_space)
    expected = (
        getattr(model, "program_policy_identity", None) == POLICY_ID
        and model.device.type == "cpu"
        and model.n_steps == N_STEPS
        and model.batch_size == BATCH_SIZE
        and model.n_epochs == N_EPOCHS
        and model.learning_rate == LEARNING_RATE
        and model.gamma == PPO_GAMMA
        and model.gae_lambda == GAE_LAMBDA
        and model.ent_coef == ENTROPY_COEFFICIENT
        and model.policy_kwargs == {"net_arch": _network_recipe()}
    )
    policy_layers = [
        (layer.in_features, layer.out_features)
        for layer in model.policy.mlp_extractor.policy_net
        if isinstance(layer, torch.nn.Linear)
    ]
    value_layers = [
        (layer.in_features, layer.out_features)
        for layer in model.policy.mlp_extractor.value_net
        if isinstance(layer, torch.nn.Linear)
    ]
    if not expected or policy_layers != [(HISTORY_SIZE, 16), (16, 16)] \
            or value_layers != [(HISTORY_SIZE, 16), (16, 16)] \
            or (model.policy.action_net.in_features, model.policy.action_net.out_features) != (16, 25):
        raise ValueError("model is not the frozen Program12 PPO configuration")


def _digest(path: Path) -> str:
    digest = hashlib.sha256()
    try:
        with path.open("rb") as source:
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                digest.update(chunk)
    except OSError as error:
        raise ValueError("Program12 checkpoint is unavailable") from error
    return digest.hexdigest()


__all__ = [
    "POLICY_ID",
    "actor_work",
    "build_program_policy",
    "load_program_policy",
    "program_metadata_path",
    "program_policy_metadata",
    "save_program_policy",
]
