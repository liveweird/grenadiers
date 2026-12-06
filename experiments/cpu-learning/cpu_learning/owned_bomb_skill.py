"""Pure public-observation witness for the inactive owned-bomb survival skill."""
from __future__ import annotations

from dataclasses import dataclass
import math

import numpy as np

from .environment import FEATURE_SIZE


OWN_ACTOR_START = 975
OWN_ACTOR_END = 1170
OWN_BOMB_COUNT_INDEX = 1574
ZERO_WINDOW_UPDATES = 30


class SkillObservationError(RuntimeError):
    """A public observation cannot belong to the configured skill history."""


@dataclass(frozen=True)
class OwnedBombFacts:
    own_bombs: int
    own_alive: bool

    def __post_init__(self) -> None:
        if type(self.own_bombs) is not int or not 0 <= self.own_bombs <= 8:
            raise ValueError("own_bombs must be an integer in 0..8")
        if type(self.own_alive) is not bool:
            raise ValueError("own_alive must be a boolean")


@dataclass(frozen=True)
class SkillProgress:
    generation: int | None
    phase: str
    last_updates: int | None
    zero_since: int | None
    owned_bomb_observed: bool
    valid: bool
    ended: bool


def decode_own_bomb_facts(features) -> OwnedBombFacts:
    """Decode only public bridge-v1 facts needed by the survival witness."""
    try:
        values = np.asarray(features)
    except Exception as error:
        raise SkillObservationError("features are not a fair feature vector") from error
    if values.shape != (FEATURE_SIZE,):
        raise SkillObservationError("features are not a 1576-value fair vector")
    if values.dtype.kind not in "iuf" or not np.isfinite(values).all():
        raise SkillObservationError("features must contain finite numbers")
    if (values < -1).any() or (values > 1).any():
        raise SkillObservationError("features are outside the fair feature range")

    normalized_count = float(values[OWN_BOMB_COUNT_INDEX])
    scaled_count = normalized_count * 8
    own_bombs = round(scaled_count)
    if not 0 <= own_bombs <= 8 or not math.isclose(
        scaled_count, own_bombs, rel_tol=0.0, abs_tol=1e-6
    ):
        raise SkillObservationError("own bomb count is not an integer eighth-step")

    own_plane = values[OWN_ACTOR_START:OWN_ACTOR_END]
    occupied = np.count_nonzero(own_plane == 1)
    if ((own_plane != 0) & (own_plane != 1)).any() or occupied > 1:
        raise SkillObservationError("living-own plane is unsupported")
    return OwnedBombFacts(own_bombs=own_bombs, own_alive=bool(occupied == 1))


class OwnedBombSkill:
    """Track a bounded lifecycle witness without identifying or modeling a bomb."""

    def __init__(self) -> None:
        self._generation: int | None = None
        self._last_updates: int | None = None
        self._last_count: int | None = None
        self._own_alive = False
        self._owned_bomb_observed = False
        self._zero_since: int | None = None
        self._valid = False
        self._ended = False

    def reset(self, generation: int) -> None:
        if type(generation) is not int:
            raise ValueError("generation must be an integer")
        self._generation = generation
        self._last_updates = None
        self._last_count = None
        self._own_alive = False
        self._owned_bomb_observed = False
        self._zero_since = None
        self._valid = True
        self._ended = False

    def observe(
        self,
        *,
        generation: int,
        running_updates: int,
        facts: OwnedBombFacts,
        bomb_requested: bool,
        native_terminated: bool,
        native_truncated: bool,
    ) -> None:
        if not self._valid:
            raise SkillObservationError("reset is required before observing")
        try:
            self._validate_observation(
                generation,
                running_updates,
                facts,
                bomb_requested,
                native_terminated,
                native_truncated,
            )
        except SkillObservationError:
            self._valid = False
            raise

        self._last_updates = running_updates
        self._last_count = facts.own_bombs
        self._own_alive = facts.own_alive
        ending_now = native_terminated or native_truncated
        self._ended = self._ended or ending_now

        if bomb_requested:
            self._owned_bomb_observed = False
            self._zero_since = None

        eligible = facts.own_alive and not self._ended
        if not eligible:
            self._owned_bomb_observed = False
            self._zero_since = None
        elif facts.own_bombs > 0:
            self._owned_bomb_observed = True
            self._zero_since = None
        elif self._owned_bomb_observed and self._zero_since is None:
            self._zero_since = running_updates

    def succeeded_at_boundary(self, *, completed: bool) -> bool:
        if type(completed) is not bool:
            raise ValueError("completed must be a boolean")
        return bool(
            completed
            and self._valid
            and not self._ended
            and self._own_alive
            and self._last_count == 0
            and self._owned_bomb_observed
            and self._zero_since is not None
            and self._last_updates is not None
            and self._last_updates - self._zero_since >= ZERO_WINDOW_UPDATES
        )

    def progress(self) -> SkillProgress:
        return SkillProgress(
            generation=self._generation,
            phase=self._phase(),
            last_updates=self._last_updates,
            zero_since=self._zero_since,
            owned_bomb_observed=self._owned_bomb_observed,
            valid=self._valid,
            ended=self._ended,
        )

    def _validate_observation(
        self,
        generation,
        running_updates,
        facts,
        bomb_requested,
        native_terminated,
        native_truncated,
    ) -> None:
        if type(generation) is not int or generation != self._generation:
            raise SkillObservationError("observation generation does not match reset")
        if type(running_updates) is not int or running_updates < 0:
            raise SkillObservationError("running_updates must be a nonnegative integer")
        if type(facts) is not OwnedBombFacts:
            raise SkillObservationError("facts must be exact OwnedBombFacts")
        flags = (bomb_requested, native_terminated, native_truncated)
        if any(type(flag) is not bool for flag in flags):
            raise SkillObservationError("request and ending flags must be booleans")
        if native_terminated and native_truncated:
            raise SkillObservationError("native ending flags cannot both be true")
        if self._last_updates is None:
            if running_updates != 0:
                raise SkillObservationError("first observation must use clock zero")
        else:
            delta = running_updates - self._last_updates
            if not 1 <= delta <= 3:
                raise SkillObservationError("observation clock must advance by 1..3")

    def _phase(self) -> str:
        if not self._valid:
            return "invalid"
        if self._ended:
            return "ended"
        if self._last_updates is None:
            return "unobserved"
        if self._zero_since is not None:
            return "zero-window"
        if self._owned_bomb_observed:
            return "owned"
        return "unarmed"
