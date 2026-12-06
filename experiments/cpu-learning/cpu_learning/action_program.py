"""Inactive bounded command programs compiled to bridge-v1 primitive actions."""
from __future__ import annotations

from dataclasses import dataclass
from enum import IntEnum


class Movement(IntEnum):
    STOP = 0
    NORTH = 1
    EAST = 2
    SOUTH = 3
    WEST = 4


@dataclass(frozen=True, slots=True)
class Segment:
    movement: Movement
    chunks: int

    def __post_init__(self) -> None:
        if type(self.movement) is not Movement:
            raise ValueError("movement must be a Movement member")
        if type(self.chunks) is not int or not 1 <= self.chunks <= 3:
            raise ValueError("chunks must be an integer from one to three")


@dataclass(frozen=True, slots=True)
class ActionProgram:
    segments: tuple[Segment, ...]
    bomb_on_start: bool = False

    def __post_init__(self) -> None:
        if type(self.segments) is not tuple or not 1 <= len(self.segments) <= 3:
            raise ValueError("segments must be a tuple containing one to three segments")
        if any(type(segment) is not Segment for segment in self.segments):
            raise ValueError("segments must contain only Segment values")
        if sum(segment.chunks for segment in self.segments) > 3:
            raise ValueError("programs may contain at most three total chunks")
        if type(self.bomb_on_start) is not bool:
            raise ValueError("bomb_on_start must be a boolean")

    def compile(self) -> tuple[int, ...]:
        actions: list[int] = []
        for segment in self.segments:
            movement = int(segment.movement)
            actions.extend(movement for _ in range(segment.chunks))
        if self.bomb_on_start:
            actions[0] += 5
        actions.append(int(Movement.STOP))
        return tuple(actions)
