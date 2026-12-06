"""Deferred, single-owner native assembly for the inactive alternating task."""
from __future__ import annotations

from pathlib import Path
from typing import Any, Never

import gymnasium as gym

from screen_programs import FixedCaseEngine, validate_engine

from .budget import PilotBudget
from .config import CANONICAL_COHORTS, load_cohorts
from .control import BudgetedEnv, BudgetStop
from .environment import GrenadiersEnv, ProtocolError
from .evidence import EvidenceEnv
from .owned_bomb_skill_check import (
    EXPECTED_BINARY_SHA256,
    OPPONENT_SEED,
    SIMULATION_SEED,
    UPDATE_CAP,
)
from .owned_bomb_skill_env import OwnedBombSkillEnv, PRELUDE_PROGRAMS
from .program_environment import ProgramEnvironment
from .transport import RustEngine


ARENA_SEED = 80


class _ManagedOwnedBombTask(gym.Wrapper):
    def __init__(self, env: OwnedBombSkillEnv, engine: RustEngine, owner, token: object) -> None:
        super().__init__(env)
        self._engine = engine
        self._owner = owner
        self._token = token
        self._managed_closed = False

    def close(self) -> None:
        if self._managed_closed:
            return
        self._managed_closed = True
        errors: list[BaseException] = []
        try:
            self.env.close()
        except BaseException as error:
            errors.append(error)
        if not getattr(self._engine, "closed", False) and not errors:
            errors.append(ProtocolError("delegated task cleanup did not close the engine"))
        if errors or not getattr(self._engine, "closed", False):
            try:
                self._engine.close()
            except BaseException as error:
                errors.append(error)
        clean = _engine_is_clean(self._engine)
        if not clean:
            errors.append(ProtocolError("native task engine did not finalize cleanly"))
        if errors:
            self._owner._release(self._token, clean=False)
            if len(errors) == 1:
                raise errors[0]
            raise BaseExceptionGroup("native task cleanup failed", errors)
        self._owner._release(self._token, clean=True)


class NativeOwnedBombTaskFactory:
    """Validate once, then defer one fixed native process until a child is requested."""

    def __init__(
        self, engine_binary: Path, engine_provenance: Path, budget: PilotBudget
    ) -> None:
        if not isinstance(budget, PilotBudget):
            raise ValueError("a shared PilotBudget is required")
        cohorts = load_cohorts(CANONICAL_COHORTS)
        training_maps = cohorts.get("trainingMaps")
        if not isinstance(training_maps, list) or not training_maps \
                or type(training_maps[0]) is not int or training_maps[0] != ARENA_SEED:
            raise ValueError("first canonical training map must remain 80")
        command, provenance = validate_engine(engine_binary, engine_provenance)
        if provenance.get("binarySha256") != EXPECTED_BINARY_SHA256:
            raise ValueError("native task factory requires the frozen bridge binary")
        self.command = tuple(command)
        self.budget = budget
        self._active_token: object | None = None
        self._poisoned = False

    def __call__(self, prelude_id: str) -> gym.Env:
        if prelude_id not in PRELUDE_PROGRAMS:
            raise ValueError("unsupported owned-bomb prelude")
        if self._poisoned:
            raise RuntimeError("native task factory is poisoned")
        if self._active_token is not None:
            raise RuntimeError("previous native task has not finalized")
        if not self.budget.available():
            raise BudgetStop("shared pilot budget is exhausted before native launch")

        engine = RustEngine(self.command)
        cleanup: Any = engine
        try:
            fixed = {
                "arenaSeed": ARENA_SEED,
                "simulationSeed": SIMULATION_SEED,
                "opponentSeed": OPPONENT_SEED,
            }
            base = GrenadiersEnv(
                FixedCaseEngine(engine, fixed),
                arena_seeds=(ARENA_SEED,),
                update_cap=UPDATE_CAP,
            )
            cleanup = base
            evidence = EvidenceEnv(base)
            cleanup = evidence
            budgeted = BudgetedEnv(
                evidence, self.budget, seed_limit=self.budget.max_samples
            )
            cleanup = budgeted
            program = ProgramEnvironment(budgeted)
            cleanup = program
            skill = OwnedBombSkillEnv(program, prelude_id=prelude_id)
        except BaseException as error:
            self._construction_failed(error, cleanup, engine)

        token = object()
        cleanup = skill
        try:
            managed = _ManagedOwnedBombTask(skill, engine, self, token)
        except BaseException as error:
            self._construction_failed(error, cleanup, engine)
        self._active_token = token
        return managed

    def _release(self, token: object, *, clean: bool) -> None:
        if token is not self._active_token:
            self._poisoned = True
            return
        self._active_token = None
        if not clean:
            self._poisoned = True

    def _construction_failed(
        self, original: BaseException, cleanup: Any, engine: RustEngine
    ) -> Never:
        errors: list[BaseException] = [original]
        fallback_attempted = False
        try:
            cleanup.close()
        except BaseException as error:
            errors.append(error)
            fallback_attempted = True
            try:
                engine.close()
            except BaseException as fallback_error:
                errors.append(fallback_error)
        if not getattr(engine, "closed", False) and not fallback_attempted:
            errors.append(ProtocolError("delegated construction cleanup did not close engine"))
            try:
                engine.close()
            except BaseException as fallback_error:
                errors.append(fallback_error)
        clean = _engine_is_clean(engine)
        if not clean:
            errors.append(ProtocolError("failed construction left a dirty native engine"))
        if len(errors) > 1:
            self._poisoned = True
            raise BaseExceptionGroup("native task construction and cleanup failed", errors)
        raise original


def _engine_is_clean(engine: Any) -> bool:
    process = getattr(engine, "process", None)
    return getattr(engine, "closed", False) is True \
        and getattr(engine, "broken", True) is False \
        and getattr(process, "returncode", None) == 0
