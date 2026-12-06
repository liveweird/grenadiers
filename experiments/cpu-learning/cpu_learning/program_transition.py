"""Shared transition helpers for Program12-v1 PPO experiments."""
from __future__ import annotations

import numpy as np

from .environment import FEATURE_SIZE, ProtocolError
from .program_environment import ProgramStep


HISTORY_ID = "program12-history-v1"
HISTORY_SIZE = 2 * FEATURE_SIZE + 25
PRIMITIVE_GAMMA = 0.995


def copy_fair_frame(observation) -> np.ndarray:
    copied = np.asarray(observation, dtype=np.float32)
    if copied.shape != (FEATURE_SIZE,) or not np.isfinite(copied).all() \
            or (copied < -1).any() or (copied > 1).any():
        raise ProtocolError("program boundary observation is not a fair feature vector")
    return copied.copy()


def combine_macro_history(
    previous: np.ndarray | None, current: np.ndarray, program_id: int | None
) -> np.ndarray:
    previous_frame = current if previous is None else previous
    requested = np.zeros(25, dtype=np.float32)
    if program_id is not None:
        requested[program_id] = 1
    return np.concatenate((previous_frame, current, requested), dtype=np.float32)


def aggregate_program_reward(result: ProgramStep) -> float:
    preceding_updates = 0
    reward = 0.0
    for primitive in result.primitives:
        reward += (PRIMITIVE_GAMMA ** (preceding_updates / 3)) * primitive.reward
        preceding_updates += primitive.elapsed_updates
    return reward
