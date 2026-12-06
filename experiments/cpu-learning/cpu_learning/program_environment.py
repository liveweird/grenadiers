"""Inactive Program12-v1 adapter over the primitive bridge environment."""
from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
import hashlib
import json
from typing import Any, Never

import numpy as np

from .action_program import ActionProgram, Movement, Segment
from .environment import FEATURE_SIZE, ProtocolError


ACTION_SPACE_ID = "program12-v1"

_DIRECTIONS = (
    Movement.NORTH,
    Movement.EAST,
    Movement.SOUTH,
    Movement.WEST,
)
_TURNS = (
    (Movement.NORTH, Movement.EAST),
    (Movement.NORTH, Movement.WEST),
    (Movement.EAST, Movement.NORTH),
    (Movement.EAST, Movement.SOUTH),
    (Movement.SOUTH, Movement.EAST),
    (Movement.SOUTH, Movement.WEST),
    (Movement.WEST, Movement.NORTH),
    (Movement.WEST, Movement.SOUTH),
)


def _programs() -> tuple[ActionProgram, ...]:
    idle = ActionProgram((Segment(Movement.STOP, 3),))
    straights = tuple(
        ActionProgram((Segment(movement, 3),), bomb_on_start=bomb)
        for bomb in (False, True)
        for movement in _DIRECTIONS
    )
    turns = tuple(
        ActionProgram(
            (Segment(root, 2), Segment(turn, 1)),
            bomb_on_start=bomb,
        )
        for bomb in (False, True)
        for root, turn in _TURNS
    )
    return (idle, *straights, *turns)


PROGRAM_ACTIONS = tuple(program.compile() for program in _programs())
VOCABULARY_SHA256 = hashlib.sha256(
    json.dumps(PROGRAM_ACTIONS, separators=(",", ":")).encode()
).hexdigest()


@dataclass(frozen=True, slots=True)
class PrimitiveRecord:
    action: int
    observation: np.ndarray
    reward: float
    terminated: bool
    truncated: bool
    running_updates: int
    physical_tick: int
    elapsed_updates: int


@dataclass(frozen=True, slots=True)
class ProgramStep:
    observation: np.ndarray
    reward: float
    terminated: bool
    truncated: bool
    elapsed_updates: int
    completed: bool
    primitives: tuple[PrimitiveRecord, ...]


class ProgramEnvironment:
    """Execute a frozen command program through ordinary primitive steps."""

    def __init__(self, inner_env: Any) -> None:
        if getattr(getattr(inner_env, "action_space", None), "n", None) != 10:
            raise ValueError("inner environment must retain the ten primitive actions")
        if getattr(getattr(inner_env, "observation_space", None), "shape", None) != (
            FEATURE_SIZE,
        ):
            raise ValueError("inner environment must retain the fair feature vector")
        self.inner_env = inner_env
        self._active = False
        self._closed = False
        self._running_updates = 0
        self._physical_tick = 0

    def reset(self, **kwargs):
        if self._closed:
            raise RuntimeError("program environment is closed")
        self._active = False
        try:
            observation, info = self.inner_env.reset(**kwargs)
            running_updates, physical_tick = self._reset_clocks(info)
        except Exception as error:
            self._fail_closed(error)
        self._running_updates = running_updates
        self._physical_tick = physical_tick
        self._active = True
        return observation, info

    def step(self, program_id: int) -> ProgramStep:
        if type(program_id) is not int or not 0 <= program_id < len(PROGRAM_ACTIONS):
            raise ValueError("program_id must be an integer in 0..24")
        if self._closed:
            raise RuntimeError("program environment is closed")
        if not self._active:
            raise RuntimeError("reset is required before step")

        records: list[PrimitiveRecord] = []
        total_updates = 0
        try:
            for action in PROGRAM_ACTIONS[program_id]:
                observation, reward, terminated, truncated, info = self.inner_env.step(action)
                elapsed, running_updates, physical_tick = self._step_clocks(info)
                if type(terminated) is not bool or type(truncated) is not bool:
                    raise ProtocolError("primitive ending flags must be booleans")
                if terminated and truncated:
                    raise ProtocolError("primitive cannot terminate and truncate together")
                if elapsed < 3 and not (terminated or truncated):
                    raise ProtocolError("short primitive advance requires an ending flag")

                copied = np.array(observation, copy=True)
                records.append(PrimitiveRecord(
                    action=action,
                    observation=copied,
                    reward=reward,
                    terminated=terminated,
                    truncated=truncated,
                    running_updates=running_updates,
                    physical_tick=physical_tick,
                    elapsed_updates=elapsed,
                ))
                self._running_updates = running_updates
                self._physical_tick = physical_tick
                total_updates += elapsed
                if terminated or truncated:
                    self._active = False
                    break
        except Exception as error:
            self._fail_closed(error)

        final = records[-1]
        return ProgramStep(
            observation=np.array(final.observation, copy=True),
            reward=final.reward,
            terminated=final.terminated,
            truncated=final.truncated,
            elapsed_updates=total_updates,
            completed=len(records) == 4 and total_updates == 12,
            primitives=tuple(records),
        )

    def close(self) -> None:
        if self._closed:
            return
        self._active = False
        self._closed = True
        self.inner_env.close()

    @staticmethod
    def _reset_clocks(info: Mapping[str, Any]) -> tuple[int, int]:
        if not isinstance(info, Mapping):
            raise ProtocolError("reset is missing engine clocks")
        running_updates = info.get("runningUpdates")
        physical_tick = info.get("physicalTick")
        if type(running_updates) is not int or running_updates != 0:
            raise ProtocolError("reset must start at zero running updates")
        if type(physical_tick) is not int or physical_tick < 0:
            raise ProtocolError("reset physical tick must be a nonnegative integer")
        return running_updates, physical_tick

    def _step_clocks(self, info: Mapping[str, Any]) -> tuple[int, int, int]:
        if not isinstance(info, Mapping):
            raise ProtocolError("primitive response is missing engine clocks")
        running_updates = info.get("runningUpdates")
        physical_tick = info.get("physicalTick")
        if type(running_updates) is not int or type(physical_tick) is not int:
            raise ProtocolError("primitive clocks must be integers")
        if running_updates < 0 or physical_tick < 0:
            raise ProtocolError("primitive clocks must be nonnegative")
        running_delta = running_updates - self._running_updates
        physical_delta = physical_tick - self._physical_tick
        if not 1 <= running_delta <= 3 or physical_delta != running_delta:
            raise ProtocolError("primitive clocks must advance consistently by one to three")
        return running_delta, running_updates, physical_tick

    def _fail_closed(self, error: Exception) -> Never:
        self._active = False
        self._closed = True
        try:
            self.inner_env.close()
        except Exception as cleanup_error:
            raise ExceptionGroup(
                "program environment failed and cleanup also failed",
                (error, cleanup_error),
            )
        raise error
