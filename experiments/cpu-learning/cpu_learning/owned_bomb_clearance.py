"""Pure public-frame geometry and fixed owned-bomb clearance controller."""
from __future__ import annotations

from dataclasses import dataclass
from dataclasses import asdict

import numpy as np

from .environment import ProtocolError


HISTORY_SIZE = 3177
FRAME_SIZE = 1576
CURRENT_START = FRAME_SIZE
OWN_ACTOR_START = 975
OWN_ACTOR_END = 1170
OWN_X_INDEX = 1560
OWN_Y_INDEX = 1561
CELL_SIZE = 1024
HALF_FOOTPRINT = 320
BOARD_COLUMNS = 15
BOARD_ROWS = 13
CORRIDOR_MIN = CELL_SIZE + HALF_FOOTPRINT
CORRIDOR_MAX = 2 * CELL_SIZE - HALF_FOOTPRINT
CLEAR_CENTER = 2 * CELL_SIZE + HALF_FOOTPRINT
MAX_ESCAPES = 3


@dataclass(frozen=True)
class Clearance:
    normalized_x: float
    normalized_y: float
    x: int
    y: int
    observed_own_cell: tuple[int, int]
    clearance_margin: int
    corridor_min: int
    corridor_max: int
    corridor_low_margin: int
    corridor_high_margin: int
    clear: bool


@dataclass(frozen=True)
class ClearanceDecision:
    action: int
    decision: str
    escape_count: int
    clearance_witnessed: bool
    native_running_updates: int
    clearance: Clearance


def _decode_coordinate(value: np.float32, denominator: int, name: str) -> int:
    normalized = float(value)
    scaled = normalized * denominator
    candidate = round(scaled)
    error_bound = denominator * (2 ** -24)
    reproduced = np.float32(candidate) / np.float32(denominator)
    if abs(scaled - candidate) >= error_bound or reproduced != value:
        raise ProtocolError(f"{name} is not a frozen integer float32 coordinate")
    return candidate


def decode_clearance(history, prelude_id: str) -> Clearance:
    """Decode one legitimate current macro-boundary frame under frozen M1 geometry."""
    if prelude_id not in ("east-bomb", "south-bomb"):
        raise ValueError("unsupported owned-bomb prelude")
    values = np.asarray(history)
    if values.shape != (HISTORY_SIZE,) or values.dtype != np.float32 \
            or not np.isfinite(values).all() or (values < -1).any() or (values > 1).any():
        raise ProtocolError("clearance input is not a fair 3177-value history")
    current = values[CURRENT_START:CURRENT_START + FRAME_SIZE].astype(np.float32, copy=False)
    normalized_x = current[OWN_X_INDEX]
    normalized_y = current[OWN_Y_INDEX]
    x = _decode_coordinate(normalized_x, BOARD_COLUMNS * CELL_SIZE, "ownX")
    y = _decode_coordinate(normalized_y, BOARD_ROWS * CELL_SIZE, "ownY")
    if not HALF_FOOTPRINT <= x <= BOARD_COLUMNS * CELL_SIZE - HALF_FOOTPRINT \
            or not HALF_FOOTPRINT <= y <= BOARD_ROWS * CELL_SIZE - HALF_FOOTPRINT:
        raise ProtocolError("own footprint exceeds the M1 board")

    own_plane = current[OWN_ACTOR_START:OWN_ACTOR_END]
    occupied = np.flatnonzero(own_plane == 1)
    if ((own_plane != 0) & (own_plane != 1)).any() or len(occupied) != 1:
        raise ProtocolError("clearance requires exactly one living own actor")
    expected_cell = (y // CELL_SIZE) * BOARD_COLUMNS + x // CELL_SIZE
    if int(occupied[0]) != expected_cell:
        raise ProtocolError("living-own plane and decoded center disagree")

    travel, orthogonal = (y, x) if prelude_id == "east-bomb" else (x, y)
    travel_margin = travel - CLEAR_CENTER
    corridor_low_margin = orthogonal - CORRIDOR_MIN
    corridor_high_margin = CORRIDOR_MAX - orthogonal
    return Clearance(
        normalized_x=float(normalized_x), normalized_y=float(normalized_y), x=x, y=y,
        observed_own_cell=(x // CELL_SIZE, y // CELL_SIZE),
        clearance_margin=travel_margin,
        corridor_min=CORRIDOR_MIN, corridor_max=CORRIDOR_MAX,
        corridor_low_margin=corridor_low_margin,
        corridor_high_margin=corridor_high_margin,
        clear=min(travel_margin, corridor_low_margin, corridor_high_margin) >= 0,
    )


class ClearanceController:
    """Fixed M1 controller: at most three perpendicular escapes, then idle."""

    def __init__(self, prelude_id: str, *, positive: bool) -> None:
        if prelude_id not in ("east-bomb", "south-bomb"):
            raise ValueError("unsupported owned-bomb prelude")
        if type(positive) is not bool:
            raise ValueError("positive must be a boolean")
        self.prelude_id = prelude_id
        self.positive = positive
        self.escape_program_id = 3 if prelude_id == "east-bomb" else 2
        self.escape_count = 0
        self.clearance_witnessed = False
        self._running_updates: int | None = None

    def reset(self, history, native_running_updates: int) -> ClearanceDecision:
        if type(native_running_updates) is not int or native_running_updates != 72:
            raise ProtocolError("clearance controller requires the genuine 72-update prefix")
        if self._running_updates is not None:
            raise RuntimeError("clearance controller instances are single-case")
        self._running_updates = native_running_updates
        return self._decide(history)

    def advance(
        self, history, native_running_updates: int, *, native_ending: bool
    ) -> ClearanceDecision:
        if self._running_updates is None:
            raise RuntimeError("reset is required before advance")
        if type(native_ending) is not bool or native_ending:
            raise ProtocolError("ending native frames cannot prove clearance")
        if type(native_running_updates) is not int \
                or native_running_updates - self._running_updates != 12:
            raise ProtocolError("clearance decisions require a fresh full macro boundary")
        self._running_updates = native_running_updates
        return self._decide(history)

    def _decide(self, history) -> ClearanceDecision:
        clearance = decode_clearance(history, self.prelude_id)
        if clearance.corridor_low_margin < 0 or clearance.corridor_high_margin < 0:
            raise ProtocolError("own footprint left the fixed spawn corridor")
        if not self.positive:
            action, decision = 0, "idle-negative"
        elif clearance.clear:
            self.clearance_witnessed = True
            action, decision = 0, "idle-clear"
        elif self.clearance_witnessed:
            raise ProtocolError("measured clearance was lost")
        elif self.escape_count >= MAX_ESCAPES:
            raise ProtocolError("three escape programs did not establish clearance")
        else:
            self.escape_count += 1
            action, decision = self.escape_program_id, "escape"
        return ClearanceDecision(
            action=action, decision=decision, escape_count=self.escape_count,
            clearance_witnessed=self.clearance_witnessed,
            native_running_updates=self._running_updates,
            clearance=clearance,
        )


def decision_evidence(decision: ClearanceDecision) -> dict:
    """Return the bounded JSON-ready public evidence for one boundary decision."""
    value = asdict(decision)
    clearance = value.pop("clearance")
    clearance["observed_own_cell"] = list(clearance["observed_own_cell"])
    return {**value, **clearance}
