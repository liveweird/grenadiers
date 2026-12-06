"""Inactive Program12 wrapper for a public owned-bomb survival witness."""
from __future__ import annotations

from collections.abc import Mapping
from dataclasses import asdict
from numbers import Integral
from types import MappingProxyType
from typing import Never

import gymnasium as gym
import numpy as np

from .environment import FEATURE_SIZE, ProtocolError
from .owned_bomb_skill import OwnedBombSkill, decode_own_bomb_facts
from .program_environment import ACTION_SPACE_ID, ProgramEnvironment, ProgramStep
from .program_transition import (
    HISTORY_ID,
    HISTORY_SIZE,
    aggregate_program_reward,
    combine_macro_history,
    copy_fair_frame,
)


OBJECTIVE_ID = "owned-bomb-survival-v1"
UPDATE_CAP = 10_800
PRELUDE_UPDATES = 72
SPAWN_CENTER = 1536
SPAWN_TOLERANCE = 256
OWN_X_INDEX = 1560
OWN_Y_INDEX = 1561
BOMB_PLANE_START = 2 * 195
PRELUDE_PROGRAMS = MappingProxyType({
    "east-bomb": (2, 2, 2, 8, 4, 4),
    "south-bomb": (3, 3, 3, 5, 1, 1),
})
_ADJACENT_BOMB = MappingProxyType({
    "east-bomb": (2, 1),
    "south-bomb": (1, 2),
})


class OwnedBombSkillEnv(gym.Env[np.ndarray, int]):
    """Run an immutable native prefix before exposing the Program12 ABI."""

    metadata = {"render_modes": []}

    def __init__(self, program_env: ProgramEnvironment, *, prelude_id: str) -> None:
        super().__init__()
        if prelude_id not in PRELUDE_PROGRAMS:
            program_env.close()
            raise ValueError("unsupported owned-bomb prelude")
        primitive_wrapper = getattr(program_env, "inner_env", None)
        primitive_env = getattr(primitive_wrapper, "unwrapped", primitive_wrapper)
        if type(getattr(primitive_env, "update_cap", None)) is not int \
                or primitive_env.update_cap != UPDATE_CAP:
            program_env.close()
            raise ValueError("owned-bomb skill requires the actual 10800-update cap")
        self.program_env = program_env
        self.prelude_id = prelude_id
        self.observation_space = gym.spaces.Box(
            -1.0, 1.0, (HISTORY_SIZE,), dtype=np.float32
        )
        self.action_space = gym.spaces.Discrete(25)
        self.skill = OwnedBombSkill()
        self._generation = -1
        self._previous: np.ndarray | None = None
        self._native_updates = 0
        self._native_tick = 0
        self._policy_elapsed = 0
        self._active = False
        self._closed = False
        self._diagnostic_initial: dict | None = None
        self._diagnostic_trace: list[dict] = []
        self._prefix_witness: dict | None = None

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        if self._closed:
            raise RuntimeError("owned-bomb skill environment is closed")
        if options:
            raise ValueError("reset options are not part of the owned-bomb skill")
        self._active = False
        self._diagnostic_initial = None
        self._diagnostic_trace = []
        self._prefix_witness = None
        self._generation += 1
        self.skill.reset(self._generation)
        try:
            initial, reset_info = self.program_env.reset(seed=seed)
            initial = copy_fair_frame(initial)
            self._set_reset_clocks(reset_info)
            initial_facts = decode_own_bomb_facts(initial)
            self.skill.observe(
                generation=self._generation,
                running_updates=0,
                facts=initial_facts,
                bomb_requested=False,
                native_terminated=False,
                native_truncated=False,
            )
            initial_public = {
                "generation": self._generation,
                "runningUpdates": 0,
                "physicalTick": reset_info["physicalTick"],
                "ownBombs": initial_facts.own_bombs,
                "ownAlive": initial_facts.own_alive,
                "requestedBomb": False,
                "nativeTerminated": False,
                "nativeTruncated": False,
                **self._pose(initial),
            }
            self._diagnostic_initial = dict(initial_public)
            trace = []
            current = initial
            for program_id in PRELUDE_PROGRAMS[self.prelude_id]:
                result = self.program_env.step(program_id)
                trace.extend(self._observe_records(result))
                if result.terminated or result.truncated or not result.completed \
                        or result.elapsed_updates != 12:
                    raise ProtocolError("owned-bomb prelude did not complete normally")
                current = copy_fair_frame(result.observation)
            self._validate_prefix(current, trace)
        except Exception as error:
            self._fail_closed(error)

        self._previous = current.copy()
        self._policy_elapsed = 0
        self._active = True
        return combine_macro_history(None, current, None), self._info(
            task_terminated=False,
            task_succeeded=False,
            task_outcome=None,
            raw_task_reward=0.0,
            native_terminated=False,
            native_truncated=False,
            native_outcome=None,
            trace=trace,
            initial_public=initial_public,
        )

    def step(self, action):
        if isinstance(action, bool) or not isinstance(action, Integral) \
                or not 0 <= action < self.action_space.n:
            raise ValueError("program action must be an integer in 0..24")
        if self._closed:
            raise RuntimeError("owned-bomb skill environment is closed")
        if not self._active or self._previous is None:
            raise RuntimeError("reset is required before step")
        program_id = int(action)
        self._diagnostic_trace = []
        try:
            result = self.program_env.step(program_id)
            trace = self._observe_records(result)
            if not (result.terminated or result.truncated) and (
                    not result.completed or result.elapsed_updates != 12):
                raise ProtocolError("nonending skill programs must complete all twelve updates")
            if result.truncated and (
                    not result.completed or len(result.primitives) != 4
                    or result.elapsed_updates != 12 or self._native_updates != UPDATE_CAP):
                raise ProtocolError("skill truncation must be a full program at the native cap")
            if self._native_updates > UPDATE_CAP or (
                    not result.terminated and not result.truncated
                    and self._native_updates == UPDATE_CAP):
                raise ProtocolError("skill transition exceeded its native cap semantics")
            current = copy_fair_frame(result.observation)
            succeeded = self.skill.succeeded_at_boundary(completed=result.completed)
            outcome = self._outcome(result, succeeded)
        except Exception as error:
            self._fail_closed(error)

        self._policy_elapsed += result.elapsed_updates
        observation = combine_macro_history(self._previous, current, program_id)
        self._previous = current.copy()
        task_terminated, truncated, task_succeeded, task_outcome, reward, raw_reward = outcome
        if task_terminated or truncated:
            self._active = False
        native_outcome = None
        if result.terminated:
            native_outcome = "win" if result.reward > 0 else "loss" if result.reward < 0 else "draw"
        return observation, reward, task_terminated, truncated, self._info(
            task_terminated=task_terminated,
            task_succeeded=task_succeeded,
            task_outcome=task_outcome,
            raw_task_reward=raw_reward,
            native_terminated=result.terminated,
            native_truncated=result.truncated,
            native_outcome=native_outcome,
            trace=trace,
        )

    def close(self) -> None:
        if self._closed:
            return
        self._active = False
        self._closed = True
        self.program_env.close()

    def failure_diagnostics(self) -> dict:
        """Return bounded public facts observed during the latest reset or step operation."""
        return {
            "initialPublicFacts": (
                None if self._diagnostic_initial is None else dict(self._diagnostic_initial)
            ),
            "publicTrace": [dict(item) for item in self._diagnostic_trace],
            "prefixWitness": self._copy_prefix_witness(),
        }

    def _set_reset_clocks(self, info: Mapping) -> None:
        if not isinstance(info, Mapping) or type(info.get("runningUpdates")) is not int \
                or info["runningUpdates"] != 0 or type(info.get("physicalTick")) is not int \
                or info["physicalTick"] < 0:
            raise ProtocolError("owned-bomb native reset clocks are invalid")
        self._native_updates = 0
        self._native_tick = info["physicalTick"]

    def _observe_records(self, result: ProgramStep) -> list[dict]:
        trace = []
        for record in result.primitives:
            if type(record.running_updates) is not int or type(record.physical_tick) is not int \
                    or type(record.elapsed_updates) is not int:
                raise ProtocolError("owned-bomb primitive clocks must be integers")
            if record.running_updates - self._native_updates != record.elapsed_updates \
                    or record.physical_tick - self._native_tick != record.elapsed_updates:
                raise ProtocolError("owned-bomb primitive clocks diverged")
            frame = copy_fair_frame(record.observation)
            facts = decode_own_bomb_facts(frame)
            self.skill.observe(
                generation=self._generation,
                running_updates=record.running_updates,
                facts=facts,
                bomb_requested=record.action >= 5,
                native_terminated=record.terminated,
                native_truncated=record.truncated,
            )
            self._native_updates = record.running_updates
            self._native_tick = record.physical_tick
            item = {
                "generation": self._generation,
                "action": record.action,
                "runningUpdates": record.running_updates,
                "physicalTick": record.physical_tick,
                "elapsedUpdates": record.elapsed_updates,
                "ownBombs": facts.own_bombs,
                "ownAlive": facts.own_alive,
                "requestedBomb": record.action >= 5,
                "nativeTerminated": record.terminated,
                "nativeTruncated": record.truncated,
                **self._pose(frame),
            }
            trace.append(item)
            self._diagnostic_trace.append(dict(item))
        return trace

    def _validate_prefix(self, observation: np.ndarray, trace: list[dict]) -> None:
        if self._native_updates != PRELUDE_UPDATES or len(trace) != 24:
            raise ProtocolError("owned-bomb prelude must consume exactly 72 updates")
        facts = decode_own_bomb_facts(observation)
        pose = self._pose(observation)
        column, row = _ADJACENT_BOMB[self.prelude_id]
        bomb = float(observation[BOMB_PLANE_START + row * 15 + column])
        self._prefix_witness = {
            "preludeId": self.prelude_id,
            "expectedBombCell": [column, row],
            "actualBombValue": bomb,
        }
        if not facts.own_alive or facts.own_bombs != 1 or bomb <= 0 \
                or abs(pose["ownX"] - SPAWN_CENTER) > SPAWN_TOLERANCE \
                or abs(pose["ownY"] - SPAWN_CENTER) > SPAWN_TOLERANCE:
            raise ProtocolError("owned-bomb prelude public witness does not match")

    @staticmethod
    def _pose(observation: np.ndarray) -> dict[str, float]:
        return {
            "ownX": float(observation[OWN_X_INDEX]) * 15 * 1024,
            "ownY": float(observation[OWN_Y_INDEX]) * 13 * 1024,
        }

    @staticmethod
    def _outcome(result: ProgramStep, succeeded: bool):
        if result.terminated:
            if result.reward < 0:
                return True, False, False, "nativeLoss", aggregate_program_reward(result), -1.0
            return True, False, False, "interrupted", 0.0, 0.0
        if result.truncated:
            return False, True, False, "censored", 0.0, 0.0
        if succeeded:
            return True, False, True, "success", 0.995 ** 3, 1.0
        return False, False, False, None, 0.0, 0.0

    def _info(
        self, *, task_terminated, task_succeeded, task_outcome, raw_task_reward,
        native_terminated, native_truncated, native_outcome, trace, initial_public=None,
    ) -> dict:
        result = {
            "objectiveId": OBJECTIVE_ID,
            "preludeId": self.prelude_id,
            "actionSpaceId": ACTION_SPACE_ID,
            "historyId": HISTORY_ID,
            "generation": self._generation,
            "taskTerminated": task_terminated,
            "taskSucceeded": task_succeeded,
            "taskOutcome": task_outcome,
            "rawTaskReward": raw_task_reward,
            "nativeTerminated": native_terminated,
            "nativeTruncated": native_truncated,
            "nativeOutcome": native_outcome,
            "nativeRunningUpdates": self._native_updates,
            "nativePhysicalTick": self._native_tick,
            "policyElapsedUpdates": self._policy_elapsed,
            "observerProgress": asdict(self.skill.progress()),
            "publicTrace": trace,
            "prefixWitness": self._copy_prefix_witness(),
        }
        if initial_public is not None:
            result["initialPublicFacts"] = initial_public
        return result

    def _copy_prefix_witness(self) -> dict | None:
        if self._prefix_witness is None:
            return None
        return {
            **self._prefix_witness,
            "expectedBombCell": list(self._prefix_witness["expectedBombCell"]),
        }

    def _fail_closed(self, error: Exception) -> Never:
        self._active = False
        self._closed = True
        try:
            self.program_env.close()
        except Exception as cleanup_error:
            raise ExceptionGroup(
                "owned-bomb skill failed and cleanup also failed",
                (error, cleanup_error),
            )
        raise error
