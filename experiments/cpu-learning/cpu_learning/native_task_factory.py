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
DEVELOPMENT_ARENA_SEED = 11


class _ManagedOwnedBombTask(gym.Wrapper):
    def __init__(
        self, env: OwnedBombSkillEnv, engine: RustEngine, owner, token: object,
        budgeted: BudgetedEnv, evidence: EvidenceEnv,
    ) -> None:
        super().__init__(env)
        self._engine = engine
        self._owner = owner
        self._token = token
        self._budgeted = budgeted
        self._evidence = evidence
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
            self._owner._release(
                self._token, clean=False,
                budgeted=self._budgeted, evidence=self._evidence,
            )
            if len(errors) == 1:
                raise errors[0]
            raise BaseExceptionGroup("native task cleanup failed", errors)
        self._owner._release(
            self._token, clean=True,
            budgeted=self._budgeted, evidence=self._evidence,
        )


class NativeOwnedBombTaskFactory:
    """Validate once, then defer one fixed native process until a child is requested."""

    def __init__(
        self, engine_binary: Path, engine_provenance: Path, budget: PilotBudget,
        *, _arena_seed: int = ARENA_SEED,
    ) -> None:
        if not isinstance(budget, PilotBudget):
            raise ValueError("a shared PilotBudget is required")
        cohorts = load_cohorts(CANONICAL_COHORTS)
        expected_key = "trainingMaps" if _arena_seed == ARENA_SEED else "developmentMaps"
        expected_seed = ARENA_SEED if expected_key == "trainingMaps" else DEVELOPMENT_ARENA_SEED
        maps = cohorts.get(expected_key)
        if _arena_seed != expected_seed or not isinstance(maps, list) or not maps \
                or type(maps[0]) is not int or maps[0] != expected_seed:
            raise ValueError(f"first canonical {expected_key} map must remain {expected_seed}")
        command, provenance = validate_engine(engine_binary, engine_provenance)
        if provenance.get("binarySha256") != EXPECTED_BINARY_SHA256:
            raise ValueError("native task factory requires the frozen bridge binary")
        self.command = tuple(command)
        self.budget = budget
        self.arena_seed = _arena_seed
        self._active_token: object | None = None
        self._active_accounting: tuple[BudgetedEnv, EvidenceEnv] | None = None
        self._children_started = 0
        self._children_finalized = 0
        self._final_reservations = 0
        self._final_exchanges = 0
        self._final_updates = 0
        self._poisoned = False

    @classmethod
    def for_development(
        cls, engine_binary: Path, engine_provenance: Path, budget: PilotBudget,
    ) -> NativeOwnedBombTaskFactory:
        """Create the separately admitted, first-development-map evaluation factory."""
        return cls(
            engine_binary, engine_provenance, budget,
            _arena_seed=DEVELOPMENT_ARENA_SEED,
        )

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
        self._children_started += 1
        cleanup: Any = engine
        try:
            fixed = {
                "arenaSeed": self.arena_seed,
                "simulationSeed": SIMULATION_SEED,
                "opponentSeed": OPPONENT_SEED,
            }
            base = GrenadiersEnv(
                FixedCaseEngine(engine, fixed),
                arena_seeds=(self.arena_seed,),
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
            managed = _ManagedOwnedBombTask(
                skill, engine, self, token, budgeted, evidence,
            )
        except BaseException as error:
            self._construction_failed(error, cleanup, engine)
        self._active_token = token
        self._active_accounting = (budgeted, evidence)
        return managed

    def accounting(self) -> dict[str, int | bool]:
        reservations = self._final_reservations
        exchanges = self._final_exchanges
        updates = self._final_updates
        if self._active_accounting is not None:
            budgeted, evidence = self._active_accounting
            reservations += budgeted.reserved
            summary = evidence.summary()
            exchanges += int(summary["decisions"])
            updates += int(summary["physicsUpdates"])
        return {
            "reservations": reservations,
            "primitiveExchanges": exchanges,
            "nativeRunningUpdates": updates,
            "childrenStarted": self._children_started,
            "childrenFinalized": self._children_finalized,
            "allChildrenFinalized": (
                self._active_token is None
                and self._children_started == self._children_finalized
            ),
        }

    def _release(
        self, token: object, *, clean: bool,
        budgeted: BudgetedEnv, evidence: EvidenceEnv,
    ) -> None:
        if token is not self._active_token:
            self._poisoned = True
            return
        self._final_reservations += budgeted.reserved
        summary = evidence.summary()
        self._final_exchanges += int(summary["decisions"])
        self._final_updates += int(summary["physicsUpdates"])
        self._children_finalized += int(clean)
        self._active_token = None
        self._active_accounting = None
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
        self._children_finalized += int(clean)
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
