"""Schema, identity, and parent acceptance checks for the Program12 screen."""
from __future__ import annotations

import hashlib
import json
import math
import random
from collections import Counter
from datetime import datetime, timezone
from typing import Any

from .program_screen_metrics import (
    ACTION_SPACE_ID, DEVELOPMENT_MAPS, EXCHANGE_CAP, EXPECTED_BINARY_SHA256,
    EXPECTED_COHORTS_SHA256, EXPECTED_SOURCE, EXPECTED_VOCABULARY_SHA256,
    INTERACTIVE_TEST, POLICY_SEED, REQUIRED_PYTHON_SOURCES, UPDATE_CAP, case_manifest,
)


def _integer(value: Any, name: str, minimum: int, maximum: int) -> int:
    if type(value) is not int or not minimum <= value <= maximum:
        raise ValueError(f"{name} must be an integer in {minimum}..{maximum}")
    return value


def _number(value: Any, name: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
        raise ValueError(f"{name} must be a finite number")
    return float(value)


def _histogram(value: Any, name: str, length: int) -> list[int]:
    if not isinstance(value, list) or len(value) != length:
        raise ValueError(f"{name} must have {length} entries")
    return [_integer(item, name, 0, EXCHANGE_CAP) for item in value]


def _expected_draws(count: int, choices: int) -> tuple[list[int], list[int]]:
    rng = random.Random(POLICY_SEED)
    draws = [rng.randrange(choices) for _ in range(count)]
    histogram = [draws.count(index) for index in range(choices)]
    return draws, histogram


def _validate_program_history(row: dict[str, Any], exchanges: int, updates: int,
                              primitive_counts: list[int], program_counts: list[int],
                              vocabulary: list[list[int]]) -> None:
    selections = _integer(row.get("programSelections"), "programSelections", 1, exchanges)
    completions = _integer(row.get("programCompletions"), "programCompletions", 0, selections)
    mandatory = _integer(row.get("mandatoryStopRequests"),
                         "mandatoryStopRequests", 0, selections)
    if not 4 * (selections - 1) < exchanges <= 4 * selections:
        raise ValueError("program exchange prefix is impossible")
    if mandatory != exchanges // 4:
        raise ValueError("mandatory Stop count disagrees with the program prefix")
    expected_completions = selections if updates == 12 * selections else selections - 1
    if completions != expected_completions:
        raise ValueError("program completion count disagrees with elapsed updates")

    draws, expected_programs = _expected_draws(selections, 25)
    if program_counts != expected_programs:
        raise ValueError("program histogram is not the fixed-seed sampling prefix")
    final_length = exchanges - 4 * (selections - 1)
    actions = [action for program_id in draws[:-1] for action in vocabulary[program_id]]
    actions.extend(vocabulary[draws[-1]][:final_length])
    expected_primitives = [actions.count(action) for action in range(10)]
    if primitive_counts != expected_primitives:
        raise ValueError("primitive histogram is not the selected-program prefix")


def _validate_evidence(row: dict[str, Any], exchanges: int, updates: int,
                       bomb_requests: int, outcome: str) -> None:
    evidence = row.get("engineEvidence")
    if not isinstance(evidence, dict):
        raise ValueError("engineEvidence must be an object")
    expected = {
        "decisions": exchanges, "physicsUpdates": updates, "resets": 1,
        "bombRequests": bomb_requests, "wins": int(outcome == "win"),
        "losses": int(outcome == "loss"), "draws": int(outcome == "draw"),
        "censored": int(outcome == "censored"),
    }
    for key, expected_value in expected.items():
        if type(evidence.get(key)) is not int or evidence[key] != expected_value:
            raise ValueError(f"engineEvidence.{key} disagrees with the case")
    if not isinstance(evidence.get("bombMetricAssurance"), str):
        raise ValueError("engineEvidence assurance is missing")


def validate_case_row(row: Any, expected: dict[str, Any],
                      vocabulary: list[list[int]]) -> None:
    if not isinstance(row, dict):
        raise ValueError("case row must be an object")
    if any(row.get(key) != value for key, value in expected.items()):
        raise ValueError("case identity differs from the frozen manifest")
    if row.get("nativeFinalized") is not True:
        raise ValueError("native finalization was not verified")
    updates = _integer(row.get("actualUpdates"), "actualUpdates", 1, UPDATE_CAP)
    exchanges = _integer(row.get("primitiveExchanges"), "primitiveExchanges", 1, EXCHANGE_CAP)
    reservations = _integer(row.get("reservations"), "reservations", 1, EXCHANGE_CAP)
    if reservations != exchanges or not exchanges <= updates <= 3 * exchanges:
        raise ValueError("update, exchange, and reservation counts disagree")
    primitive_counts = _histogram(row.get("primitiveActionCounts"),
                                  "primitiveActionCounts", 10)
    program_counts = _histogram(row.get("programActionCounts"), "programActionCounts", 25)
    if sum(primitive_counts) != exchanges:
        raise ValueError("primitive action histogram disagrees with exchanges")

    if expected["mode"] == "primitive10":
        for field in ("programSelections", "programCompletions", "mandatoryStopRequests"):
            if _integer(row.get(field), field, 0, 0) != 0:
                raise ValueError("primitive arm contains program accounting")
        if sum(program_counts):
            raise ValueError("primitive arm contains program selections")
        _, expected_primitives = _expected_draws(exchanges, 10)
        if primitive_counts != expected_primitives:
            raise ValueError("primitive histogram is not the fixed-seed sampling prefix")
    else:
        _validate_program_history(
            row, exchanges, updates, primitive_counts, program_counts, vocabulary)

    bombs = _integer(row.get("bombRequests"), "bombRequests", 0, exchanges)
    if bombs != sum(primitive_counts[5:]):
        raise ValueError("bomb request count disagrees with action histogram")
    rate = _number(row.get("bombRequestsPerUpdate"), "bombRequestsPerUpdate")
    if not math.isclose(rate, bombs / updates, rel_tol=0.0, abs_tol=1e-15):
        raise ValueError("bomb request rate disagrees with counts")
    full = _integer(row.get("fullNonterminalSamples"),
                    "fullNonterminalSamples", 0, exchanges)
    endings = _integer(row.get("excludedTerminalSamples"),
                       "excludedTerminalSamples", 1, 1)
    partial = _integer(row.get("excludedPartialSamples"),
                       "excludedPartialSamples", 0, endings)
    changes = _integer(row.get("sampledRecipientPositionChanges"),
                       "sampledRecipientPositionChanges", 0, full)
    cells = _integer(row.get("distinctObservedOwnCells"),
                     "distinctObservedOwnCells", 1, full + 1)
    if full + endings != exchanges or changes > full or cells > full + 1:
        raise ValueError("observation sample counts are inconsistent")
    if ((partial == 0 and updates != 3 * exchanges)
            or (partial == 1 and not 3 * exchanges - 2 <= updates < 3 * exchanges)):
        raise ValueError("update count disagrees with the ending quantum")
    if row.get("initialFairFrameIncluded") is not True:
        raise ValueError("initial fair frame inclusion is missing")
    if not isinstance(row.get("terminalObservationLimitation"), str):
        raise ValueError("terminal observation limitation is missing")

    outcome = row.get("outcome")
    censored = row.get("censored")
    reward = _number(row.get("reward"), "reward")
    expected_rewards = {"win": 1.0, "loss": -1.0, "draw": 0.0, "censored": 0.0}
    if outcome not in expected_rewards or reward != expected_rewards[outcome]:
        raise ValueError("outcome and reward disagree")
    if type(censored) is not bool or censored != (outcome == "censored"):
        raise ValueError("outcome and censoring disagree")
    if censored and updates != UPDATE_CAP:
        raise ValueError("censoring must occur at the frozen update cap")
    _validate_evidence(row, exchanges, updates, bombs, outcome)


def _sha256(value: Any, name: str) -> str:
    if (not isinstance(value, str) or len(value) != 64
            or any(character not in "0123456789abcdef" for character in value)):
        raise ValueError(f"{name} must be a lowercase SHA-256")
    return value


def validate_identity(identity: Any) -> list[list[int]]:
    if not isinstance(identity, dict):
        raise ValueError("identity must be an object")
    native = identity.get("nativeEngine")
    if not isinstance(native, dict) or native.get("acceptedBinarySha256") != EXPECTED_BINARY_SHA256:
        raise ValueError("native engine identity changed")
    _sha256(native.get("provenanceSha256"), "provenanceSha256")
    provenance = native.get("provenance")
    frozen = {
        "source": EXPECTED_SOURCE, "binarySha256": EXPECTED_BINARY_SHA256,
        "interactiveTest": INTERACTIVE_TEST, "featureVersion": 1,
        "featureSize": 1576, "policyHistorySize": 3162, "fixedUpdatesPerDecision": 3,
    }
    if not isinstance(provenance, dict) or any(provenance.get(k) != v for k, v in frozen.items()):
        raise ValueError("native provenance content changed")
    binary = provenance.get("binary")
    if not isinstance(binary, str) or native.get("command") != [
            binary, INTERACTIVE_TEST, "--exact", "--ignored", "--nocapture",
            "--test-threads=1", "--quiet"]:
        raise ValueError("native command identity changed")
    vocabulary = identity.get("vocabulary")
    if not isinstance(vocabulary, dict) or vocabulary.get("actionSpaceId") != ACTION_SPACE_ID:
        raise ValueError("action-space identity changed")
    actions = vocabulary.get("programActions")
    if (not isinstance(actions, list) or len(actions) != 25
            or any(not isinstance(row, list) or len(row) != 4 for row in actions)):
        raise ValueError("program vocabulary table is malformed")
    encoded = json.dumps(actions, separators=(",", ":")).encode()
    if (vocabulary.get("sha256") != EXPECTED_VOCABULARY_SHA256
            or hashlib.sha256(encoded).hexdigest() != EXPECTED_VOCABULARY_SHA256):
        raise ValueError("program vocabulary digest changed")
    if identity.get("cohortsSha256") != EXPECTED_COHORTS_SHA256:
        raise ValueError("cohort identity changed")
    sources = identity.get("pythonSources")
    if not isinstance(sources, dict) or set(sources) != set(REQUIRED_PYTHON_SOURCES):
        raise ValueError("Python source identity is incomplete")
    for name in REQUIRED_PYTHON_SOURCES:
        _sha256(sources[name], name)
    runtime = identity.get("runtimeVersions")
    if (not isinstance(runtime, dict)
            or any(not isinstance(runtime.get(name), str) or not runtime[name]
                   for name in ("python", "platform", "numpy", "gymnasium"))):
        raise ValueError("runtime identity is incomplete")
    if identity.get("policyHistoryUsed") is not False:
        raise ValueError("policy history must remain unused")
    return actions


def _totals(rows: list[dict[str, Any]]) -> dict[str, Any]:
    scalar_names = (
        "actualUpdates", "primitiveExchanges", "reservations", "programSelections",
        "programCompletions", "mandatoryStopRequests", "bombRequests",
        "fullNonterminalSamples", "sampledRecipientPositionChanges",
        "excludedTerminalSamples", "excludedPartialSamples",
    )
    totals = {name: sum(row[name] for row in rows) for name in scalar_names}
    totals["distinctObservedOwnCellsEpisodeSum"] = sum(
        row["distinctObservedOwnCells"] for row in rows)
    totals["primitiveActionCounts"] = [
        sum(row["primitiveActionCounts"][index] for row in rows) for index in range(10)]
    totals["programActionCounts"] = [
        sum(row["programActionCounts"][index] for row in rows) for index in range(25)]
    totals["bombRequestsPerUpdate"] = (
        totals["bombRequests"] / totals["actualUpdates"] if totals["actualUpdates"] else 0.0)
    totals["episodes"] = len(rows)
    totals["outcomes"] = {name: sum(row["outcome"] == name for row in rows)
                          for name in ("win", "loss", "draw", "censored")}
    return totals


def build_report(rows: list[Any], failures: list[dict[str, Any]],
                 identity: dict[str, Any]) -> dict[str, Any]:
    manifest = case_manifest({
        "developmentMaps": list(DEVELOPMENT_MAPS), "initialOpponent": "Hard70"})
    expected = {item["caseId"]: item for item in manifest}
    expected_counts = Counter(expected.keys())
    actual = Counter(row.get("caseId") if isinstance(row, dict) else None for row in rows)
    coverage_errors: list[Any] = []
    if actual != expected_counts:
        coverage_errors.append({"expected": dict(expected_counts), "actual": dict(actual)})
    try:
        vocabulary = validate_identity(identity)
    except Exception as error:
        vocabulary = []
        coverage_errors.append({"identity": str(error)})
    valid_rows = []
    for index, row in enumerate(rows):
        try:
            case_id = row.get("caseId") if isinstance(row, dict) else None
            validate_case_row(row, expected.get(case_id, {}), vocabulary)
            valid_rows.append(row)
        except Exception as error:
            coverage_errors.append({"row": index, "error": str(error)})
    totals = _totals(valid_rows)
    modes = {mode: _totals([row for row in valid_rows if row["mode"] == mode])
             for mode in ("primitive10", "program25")}
    return {
        "schemaVersion": 1,
        "complete": not failures and not coverage_errors,
        "generatedAt": datetime.now(timezone.utc).isoformat(),
        "scope": {
            "split": "development", "heldoutUsed": False, "training": False,
            "episodes": 16, "pairedPriorChanged": True, "updateCapPerEpisode": UPDATE_CAP,
            "claim": "sampled movement facts only; no stall, bomb-utility, strength, or timing claim",
        },
        "identity": identity, "totals": totals, "modes": modes,
        "coverageErrors": coverage_errors, "confidenceIntervalsComputed": False,
        "failures": failures, "cases": rows,
    }


def finalize_parent_report(report: dict[str, Any], worker_complete: Any,
                           supervision: dict[str, Any],
                           expected_native: dict[str, Any] | None = None) -> dict[str, Any]:
    report["supervision"] = supervision
    clean_supervision = (
        type(supervision.get("returncode")) is int
        and supervision["returncode"] == 0
        and supervision.get("timeLimitReached") is False
        and supervision.get("remainingGroupKilled") is False
    )
    parent_errors = []
    if worker_complete is not True:
        parent_errors.append("worker did not claim a complete report")
    if not clean_supervision:
        parent_errors.append("worker supervision was not clean")
    if (expected_native is not None
            and report.get("identity", {}).get("nativeEngine") != expected_native):
        parent_errors.append("worker native identity differs from parent preflight")
    report["parentErrors"] = parent_errors
    report["complete"] = report.get("complete") is True and not parent_errors
    return report
