"""Frozen manifest and episode measurement for the Program12 screen."""
from __future__ import annotations

import random
from dataclasses import dataclass
from typing import Any


DEVELOPMENT_MAPS = (11, 17, 23, 29, 31, 37, 41, 43)
SIMULATION_SEED = 101
OPPONENT_SEED = 31
POLICY_SEED = 1001
UPDATE_CAP = 1200
EXCHANGE_CAP = 6400
ACTION_SPACE_ID = "program12-v1"
EXPECTED_SOURCE = "402bf31131093332566cf51907a2d88553e83e78"
EXPECTED_BINARY_SHA256 = "e4be65bd709faa81056e868b1368e5979c2a3c5c7ebf3bf5febef970dfb0d4fa"
EXPECTED_VOCABULARY_SHA256 = "00d07c7b858bf92b18ec838268d033b5fd565d15c12a17c3ffab6797e19faa02"
EXPECTED_COHORTS_SHA256 = "bc231d1f0dcde53fd775a7157af3ef28a4ee4bb827793e6f15767f109607b525"
INTERACTIVE_TEST = (
    "game::rooms::roster_owner::cpu_challenger::bridge::tests::cpu_lab_v1_interactive"
)
REQUIRED_PYTHON_SOURCES = (
    "screen_programs.py", "cpu_learning/program_screen_metrics.py",
    "cpu_learning/program_screen_report.py", "cpu_learning/program_environment.py",
    "cpu_learning/action_program.py", "cpu_learning/config.py",
    "cpu_learning/environment.py", "cpu_learning/evidence.py", "cpu_learning/control.py",
    "cpu_learning/budget.py", "cpu_learning/transport.py", "cpu_learning/supervision.py",
)


@dataclass(slots=True)
class PrimitiveSample:
    action: int
    observation: Any
    reward: float
    terminated: bool
    truncated: bool
    running_updates: Any
    physical_tick: Any
    elapsed_updates: Any


def case_manifest(cohorts: dict[str, Any]) -> list[dict[str, Any]]:
    if (tuple(cohorts.get("developmentMaps", ())) != DEVELOPMENT_MAPS
            or cohorts.get("initialOpponent") != "Hard70"):
        raise ValueError("only the frozen canonical development maps are allowed")
    return [{
        "caseId": f"{mode}-development-map-{arena}",
        "mode": mode,
        "arenaSeed": arena,
        "simulationSeed": SIMULATION_SEED,
        "opponentSeed": OPPONENT_SEED,
        "policySeed": POLICY_SEED,
        "updateCap": UPDATE_CAP,
    } for arena in DEVELOPMENT_MAPS for mode in ("primitive10", "program25")]


def _position(observation: Any) -> tuple[float, float]:
    offset = 8 * 195
    return float(observation[offset]), float(observation[offset + 1])


def _cell(position: tuple[float, float]) -> tuple[int, int]:
    return (min(14, max(0, int(position[0] * 15))),
            min(12, max(0, int(position[1] * 13))))


def measure_episode(mode: str, env: Any, seed: int = POLICY_SEED) -> dict[str, Any]:
    if mode not in ("primitive10", "program25"):
        raise ValueError("unknown exploration mode")
    observed, info = env.reset()
    previous_updates = info.get("runningUpdates")
    previous_tick = info.get("physicalTick")
    if type(previous_updates) is not int or previous_updates != 0:
        raise ValueError("reset returned an invalid running-update clock")
    if type(previous_tick) is not int or previous_tick < 0:
        raise ValueError("reset returned an invalid physical clock")

    rng = random.Random(seed)
    primitive_counts = [0] * 10
    program_counts = [0] * 25
    exchanges = selections = completions = mandatory_stops = 0
    full_samples = ending_samples = partial_samples = changes = 0
    previous_position = _position(observed)
    cells = {_cell(previous_position)}
    reward = 0.0
    terminated = truncated = False

    while not (terminated or truncated):
        if exchanges >= EXCHANGE_CAP:
            raise RuntimeError("total primitive exchange bound exceeded")
        if mode == "primitive10":
            action = rng.randrange(10)
            result = env.step(action)
            current_updates = result[4].get("runningUpdates")
            elapsed = (current_updates - previous_updates
                       if type(current_updates) is int else None)
            records = [PrimitiveSample(
                action, result[0], result[1], result[2], result[3], current_updates,
                result[4].get("physicalTick"), elapsed,
            )]
            reward, terminated, truncated = result[1:4]
        else:
            program_id = rng.randrange(25)
            program_counts[program_id] += 1
            selections += 1
            result = env.step(program_id)
            records = list(result.primitives)
            reward, terminated, truncated = result.reward, result.terminated, result.truncated
            completions += int(result.completed)

        for index, record in enumerate(records):
            elapsed = record.elapsed_updates
            if type(elapsed) is not int or not 1 <= elapsed <= 3:
                raise ValueError("primitive elapsed-update clock is invalid")
            if elapsed != 3 and not (record.terminated or record.truncated):
                raise ValueError("short nonterminal primitive clock is invalid")
            previous_updates += elapsed
            if record.running_updates != previous_updates:
                raise ValueError("primitive running-update clock diverged")
            if type(record.physical_tick) is not int or record.physical_tick - previous_tick != elapsed:
                raise ValueError("primitive physical clock diverged")
            previous_tick = record.physical_tick
            exchanges += 1
            if exchanges > EXCHANGE_CAP:
                raise RuntimeError("total primitive exchange bound exceeded")
            primitive_counts[record.action] += 1
            mandatory_stops += int(mode == "program25" and index == 3 and record.action == 0)

            ending = record.terminated or record.truncated
            ending_samples += int(ending)
            partial_samples += int(elapsed != 3)
            if not ending and elapsed == 3:
                position = _position(record.observation)
                full_samples += 1
                changes += int(position != previous_position)
                cells.add(_cell(position))
                previous_position = position
        if previous_updates > UPDATE_CAP:
            raise ValueError("episode exceeded its engine-update cap")

    outcome = "censored"
    if terminated:
        outcome = "win" if reward > 0 else "loss" if reward < 0 else "draw"
    bomb_requests = sum(primitive_counts[5:])
    return {
        "outcome": outcome,
        "reward": float(reward),
        "censored": bool(truncated),
        "actualUpdates": previous_updates,
        "primitiveExchanges": exchanges,
        "reservations": exchanges,
        "programSelections": selections,
        "programCompletions": completions,
        "primitiveActionCounts": primitive_counts,
        "programActionCounts": program_counts,
        "mandatoryStopRequests": mandatory_stops,
        "bombRequests": bomb_requests,
        "bombRequestsPerUpdate": bomb_requests / previous_updates,
        "fullNonterminalSamples": full_samples,
        "sampledRecipientPositionChanges": changes,
        "distinctObservedOwnCells": len(cells),
        "initialFairFrameIncluded": True,
        "excludedTerminalSamples": ending_samples,
        "excludedPartialSamples": partial_samples,
        "terminalObservationLimitation": (
            "terminal samples are excluded because the last fair vector may be retained and stale"
        ),
    }
