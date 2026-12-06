"""Opt-in four-case native conformance check for the owned-bomb skill."""
from __future__ import annotations

import argparse
import importlib.metadata
import json
import os
import platform
import sys
from pathlib import Path
from typing import Any

from screen_programs import (
    FixedCaseEngine,
    digest,
    prepare_output,
    supervise_worker,
    validate_engine,
)
from cpu_learning.owned_bomb_skill_check import (
    ARENA_SEED,
    CASE_UPDATE_CAP,
    EXPECTED_BINARY_SHA256,
    GLOBAL_EXCHANGE_CAP,
    OPPONENT_SEED,
    SIMULATION_SEED,
    SOURCE_FILES,
    UPDATE_CAP,
    WATCHDOG_SECONDS,
    build_report,
    case_manifest,
)


def _cell(trace: dict[str, Any]) -> list[int]:
    return [int(float(trace["ownX"]) // 1024), int(float(trace["ownY"]) // 1024)]


def _source_identity(provenance: dict[str, Any], provenance_path: Path) -> dict[str, Any]:
    base = Path(__file__).parent
    return {
        "nativeEngine": {
            "acceptedBinarySha256": EXPECTED_BINARY_SHA256,
            "provenanceSha256": digest(provenance_path.resolve()),
            "provenance": provenance,
        },
        "pythonSources": {name: digest(base / name) for name in SOURCE_FILES},
        "fixedCases": case_manifest(),
        "runtimeVersions": {
            "python": sys.version,
            "platform": platform.platform(),
            "numpy": importlib.metadata.version("numpy"),
            "gymnasium": importlib.metadata.version("gymnasium"),
        },
        "policyUsed": False,
    }


def _engine_finalization(engine: Any) -> dict[str, Any]:
    return {
        "closed": getattr(engine, "closed", False),
        "broken": getattr(engine, "broken", True),
        "returncode": getattr(getattr(engine, "process", None), "returncode", None),
    }


def failure_record(
    case_id: str,
    error: BaseException,
    initial_public: dict | None,
    trace: list[dict],
    diagnostics: dict,
    finalization: dict,
    policy_steps: list[dict] | None = None,
) -> dict[str, Any]:
    diagnostic_trace = diagnostics.get("publicTrace", [])
    merged_trace = [dict(item) for item in trace]
    if isinstance(diagnostic_trace, list):
        additions = [dict(item) for item in diagnostic_trace if isinstance(item, dict)]
        if not additions or merged_trace[-len(additions):] != additions:
            merged_trace.extend(additions)
    diagnostic_initial = diagnostics.get("initialPublicFacts")
    return {
        "caseId": case_id,
        "error": repr(error),
        "initialPublicFacts": initial_public or diagnostic_initial,
        "publicTrace": merged_trace,
        "policySteps": [dict(item) for item in (policy_steps or [])],
        "nativeFinalization": dict(finalization),
        "prefixWitness": diagnostics.get("prefixWitness"),
    }


def _fixed_case(arena_seed: int = ARENA_SEED) -> dict[str, int]:
    if type(arena_seed) is not int or not 0 <= arena_seed <= 255:
        raise ValueError("arena_seed must be an integer byte")
    return {
        "arenaSeed": arena_seed,
        "simulationSeed": SIMULATION_SEED,
        "opponentSeed": OPPONENT_SEED,
    }


def run_worker(
    binary: Path, provenance_path: Path, output: Path, *,
    manifest_builder=case_manifest, report_builder=build_report,
    identity_builder=_source_identity, controller_factory=None,
    decorate_row=None, accept_row=None, arena_seed: int = ARENA_SEED,
) -> dict[str, Any]:
    from cpu_learning.budget import PilotBudget
    from cpu_learning.control import BudgetedEnv
    from cpu_learning.environment import GrenadiersEnv
    from cpu_learning.evidence import EvidenceEnv
    from cpu_learning.owned_bomb_skill_env import OwnedBombSkillEnv
    from cpu_learning.program_environment import ProgramEnvironment
    from cpu_learning.transport import RustEngine

    fixed_case = _fixed_case(arena_seed)
    command, provenance = validate_engine(binary, provenance_path)
    if provenance.get("binarySha256") != EXPECTED_BINARY_SHA256:
        raise ValueError("checker requires the frozen v71 native binary")
    budget = PilotBudget(
        seconds=WATCHDOG_SECONDS,
        max_samples=GLOBAL_EXCHANGE_CAP,
        parent_deadline_monotonic=float(os.environ["GRENADIERS_PILOT_DEADLINE_MONOTONIC"]),
        parent_deadline_wall=float(os.environ["GRENADIERS_PILOT_DEADLINE_WALL"]),
    )
    identity = identity_builder(provenance, provenance_path)
    rows = []
    failures = []
    with (output / "progress.jsonl").open("x") as progress:
        for case in manifest_builder():
            engine = RustEngine(command)
            fixed = dict(fixed_case)
            base = GrenadiersEnv(
                FixedCaseEngine(engine, fixed),
                arena_seeds=(arena_seed,),
                update_cap=UPDATE_CAP,
            )
            evidence = EvidenceEnv(base)
            inner = BudgetedEnv(evidence, budget, seed_limit=GLOBAL_EXCHANGE_CAP)
            env = OwnedBombSkillEnv(
                ProgramEnvironment(inner),
                prelude_id=case["preludeId"],
            )
            reserved_before = inner.reserved
            trace = []
            initial_public = None
            prefix_witness = None
            policy_steps = []
            target_entered = False
            last_info = None
            finalized = False
            finalization = None
            controller = controller_factory(case) if controller_factory else None
            clearance_boundaries = []
            try:
                observation, reset_info = env.reset()
                trace.extend(reset_info["publicTrace"])
                initial_public = reset_info["initialPublicFacts"]
                prefix_witness = reset_info["prefixWitness"]
                selections = 0
                if controller is not None:
                    from cpu_learning.owned_bomb_clearance import decision_evidence
                    decision = controller.reset(observation, reset_info["nativeRunningUpdates"])
                    clearance_boundaries.append(decision_evidence(decision))
                while reset_info["nativeRunningUpdates"] < CASE_UPDATE_CAP:
                    action = (
                        decision.action if controller is not None else
                        case["escapeProgramId"]
                        if case["control"] == "positive" and selections < 2 else 0
                    )
                    observation, reward, terminated, truncated, last_info = env.step(action)
                    selections += 1
                    trace.extend(last_info["publicTrace"])
                    policy_steps.append({
                        "action": action,
                        "reward": reward,
                        "returnedTerminated": terminated,
                        "returnedTruncated": truncated,
                        **{key: last_info[key] for key in (
                            "taskTerminated", "taskSucceeded", "taskOutcome",
                            "rawTaskReward", "nativeTerminated", "nativeTruncated",
                            "nativeOutcome", "nativeRunningUpdates", "nativePhysicalTick",
                            "policyElapsedUpdates", "observerProgress",
                        )},
                    })
                    if len(policy_steps) > 24:
                        raise RuntimeError("case exceeded its bounded policy-step count")
                    if case.get("targetCell") is not None:
                        target_entered = target_entered or any(
                            _cell(item) == case.get("targetCell")
                            for item in last_info["publicTrace"]
                        )
                    reset_info = last_info
                    if controller is not None and not (
                            last_info["nativeTerminated"] or last_info["nativeTruncated"]):
                        decision = controller.advance(
                            observation, last_info["nativeRunningUpdates"],
                            native_ending=False,
                        )
                        clearance_boundaries.append(decision_evidence(decision))
                    if terminated or truncated:
                        break
                env.close()
                finalization = _engine_finalization(engine)
                finalized = finalization == {
                    "closed": True, "broken": False, "returncode": 0,
                }
                if not finalized:
                    raise RuntimeError("frozen native bridge did not finalize cleanly")
                if last_info is None:
                    last_info = reset_info
                summary = evidence.summary()
                exchanges = inner.reserved - reserved_before
                if summary["decisions"] != exchanges \
                        or summary["physicsUpdates"] != last_info["nativeRunningUpdates"]:
                    raise RuntimeError("checker and native evidence accounting diverged")
                facts = last_info["observerProgress"]
                row = {
                    **case,
                    "arenaSeed": arena_seed,
                    "simulationSeed": SIMULATION_SEED,
                    "opponentSeed": OPPONENT_SEED,
                    "updateCap": UPDATE_CAP,
                    "nativeUpdates": last_info["nativeRunningUpdates"],
                    "primitiveExchanges": exchanges,
                    "reservations": exchanges,
                    "taskSucceeded": last_info["taskSucceeded"],
                    "taskOutcome": last_info["taskOutcome"],
                    "taskTerminated": last_info["taskTerminated"],
                    "rawTaskReward": last_info["rawTaskReward"],
                    "reward": policy_steps[-1]["reward"],
                    "policyElapsedUpdates": last_info["policyElapsedUpdates"],
                    "observerProgress": last_info["observerProgress"],
                    "nativeOutcome": last_info["nativeOutcome"],
                    "nativeTerminated": last_info["nativeTerminated"],
                    "nativeTruncated": last_info["nativeTruncated"],
                    "targetCellEntered": target_entered,
                    "ownBombLifecycleWitnessed": facts["owned_bomb_observed"],
                    "ownAlive": trace[-1]["ownAlive"],
                    "nativeFinalized": finalized,
                    "nativeFinalization": finalization,
                    "prefixWitness": prefix_witness,
                    "initialPublicFacts": initial_public,
                    "publicTrace": trace,
                    "engineEvidence": summary,
                    "policySteps": policy_steps,
                }
                if controller is not None:
                    row["clearanceBoundaries"] = clearance_boundaries
                    row["clearanceWitnessed"] = controller.clearance_witnessed
                if decorate_row is not None:
                    decorate_row(row, case)
                rows.append(row)
                progress.write(json.dumps({"accepted": row}, allow_nan=False) + "\n")
                progress.flush()
                if accept_row is not None:
                    accept_row(row, case)
                elif case["control"] == "positive" and not (
                        row["taskSucceeded"] and row["targetCellEntered"]
                        and row["ownBombLifecycleWitnessed"] and row["ownAlive"]):
                    raise RuntimeError("positive owned-bomb witness failed")
            except BaseException as error:
                try:
                    env.close()
                except BaseException as close_error:
                    error = RuntimeError(f"{error}; native close failed: {close_error}")
                diagnostics = env.failure_diagnostics()
                failure = failure_record(
                    case["caseId"], error, initial_public, trace, diagnostics,
                    _engine_finalization(engine), policy_steps,
                )
                if controller is not None:
                    failure["clearanceBoundaries"] = clearance_boundaries
                failures.append(failure)
                progress.write(json.dumps({"failure": failure}) + "\n")
                progress.flush()
                break
    try:
        post_identity = identity_builder(provenance, provenance_path)
    except BaseException as error:
        failures.append({"error": f"post-run identity failed: {error!r}"})
    else:
        if post_identity != identity:
            failures.append({"error": "checker source identity changed during execution"})
    return report_builder(rows, failures, identity)


def _worker_main(args: argparse.Namespace) -> int:
    try:
        report = run_worker(args.engine_binary, args.engine_provenance, args.output)
    except BaseException as error:
        report = build_report([], [{"error": repr(error)}], {})
    (args.output / "worker-result.json").write_text(
        json.dumps(report, allow_nan=False) + "\n", encoding="utf-8"
    )
    return 0 if report["complete"] else 125


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Frozen owned-bomb skill conformance check")
    parser.add_argument("--run", action="store_true")
    parser.add_argument("--engine-binary", type=Path)
    parser.add_argument("--engine-provenance", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--_worker", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    if not args._worker and not args.run:
        parser.error("the real checker is opt-in; pass --run")
    if not all((args.engine_binary, args.engine_provenance, args.output)):
        parser.error("--engine-binary, --engine-provenance, and --output are required")
    if args._worker:
        return _worker_main(args)

    _, provenance = validate_engine(args.engine_binary, args.engine_provenance)
    expected_provenance_hash = digest(args.engine_provenance.resolve())
    expected_identity = _source_identity(provenance, args.engine_provenance)
    output = prepare_output(args.output)
    command = [
        sys.executable,
        "-B",
        str(Path(__file__).resolve()),
        "--_worker",
        "--engine-binary",
        str(args.engine_binary.resolve()),
        "--engine-provenance",
        str(args.engine_provenance.resolve()),
        "--output",
        str(output),
    ]
    supervision = supervise_worker(command, WATCHDOG_SECONDS, output / "worker.log")
    try:
        report = json.loads((output / "worker-result.json").read_text(encoding="utf-8"))
        if not isinstance(report, dict):
            raise ValueError("malformed worker result")
    except Exception as error:
        report = build_report([], [{"error": repr(error)}], {})
    worker_native = report.get("identity", {}).get("nativeEngine", {})
    if report.get("identity") != expected_identity \
            or worker_native.get("acceptedBinarySha256") != EXPECTED_BINARY_SHA256 \
            or worker_native.get("provenanceSha256") != expected_provenance_hash:
        report["complete"] = False
        report.setdefault("coverageErrors", []).append("worker native identity diverged")
    if supervision["returncode"] != 0 or supervision["timeLimitReached"] \
            or supervision.get("remainingGroupKilled"):
        report["complete"] = False
        report.setdefault("coverageErrors", []).append("worker supervision was incomplete")
    report["supervision"] = supervision
    report["parentValidatedProvenanceSha256"] = expected_provenance_hash
    (output / "owned-bomb-skill.json").write_text(
        json.dumps(report, indent=2, allow_nan=False) + "\n", encoding="utf-8"
    )
    print(json.dumps({"output": str(output / "owned-bomb-skill.json"),
                      "complete": report.get("complete", False)}))
    if report.get("complete"):
        return 0
    return 124 if supervision["timeLimitReached"] else 125


if __name__ == "__main__":
    raise SystemExit(main())
