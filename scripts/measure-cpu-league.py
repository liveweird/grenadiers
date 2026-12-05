#!/usr/bin/env python3
"""Build, freeze, run, and summarize the equal-delivery CPU league."""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import re
import shutil
import statistics
import subprocess
import time
from collections import defaultdict
from collections.abc import Sequence
from pathlib import Path
from typing import Any

from cpu_league_contract import validate_reactive_side, validate_schedule
from cpu_league_programs import program_totals, validate_program_side
from cpu_league_waits import report_sides, validate_wait_report, wait_totals


ROOT = Path(__file__).resolve().parent.parent
REPORT_PREFIX = "GRENADIERS_CPU_LEAGUE_REPORT="
TEST_NAME = (
    "game::rooms::roster_owner::cpu_challenger::league::tests::"
    "cpu_challenger_league_development"
)
ARENAS = (11, 17, 23, 29, 31, 37, 41, 43)
SIMULATIONS = (101, 211)
FOCALS = ("search", "hard70")
SEATS = ("one", "two")
REACTIVE = "aggressive-reactive-v2"
REFERENCES = ("hard-v70-authentic-driver", "standard-v62-authentic-driver", REACTIVE)
EXPECTED_REPORTS = 192


def execute(command: list[str]) -> subprocess.CompletedProcess[str]:
    print("+", " ".join(command), flush=True)
    return subprocess.run(
        command, cwd=ROOT, check=True, text=True,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )


def checked_output(command: list[str]) -> str:
    return execute(command).stdout or ""


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def source_identity() -> dict[str, Any]:
    commit = checked_output(["git", "rev-parse", "HEAD"]).strip()
    if re.fullmatch(r"[0-9a-f]{40}", commit) is None:
        raise ValueError("Git source identity is invalid")
    if checked_output(["git", "status", "--porcelain"]).strip():
        raise ValueError("league source must be committed before measurement")
    rust_sources = sorted((ROOT / "core/src").rglob("*.rs"))
    rust_sources += sorted((ROOT / "server/src").rglob("*.rs"))
    inputs = [ROOT / name for name in (
        "Cargo.toml", "Cargo.lock", "core/Cargo.toml", "server/Cargo.toml",
        "rust-toolchain.toml", "scripts/measure-cpu-league.py", "scripts/cpu_league_contract.py",
        "scripts/cpu_league_programs.py",
        "scripts/cpu_league_waits.py",
    )]
    return {"commit": commit, "dirty": False,
            "rustFiles": {str(path.relative_to(ROOT)): sha256(path) for path in rust_sources},
            "buildInputs": {str(path.relative_to(ROOT)): sha256(path) for path in inputs}}


def require_frozen_source(identity: dict[str, Any]) -> None:
    if source_identity() != identity:
        raise ValueError("league source changed during measurement")


def materialize_binary(source: Path, directory: Path) -> Path:
    digest = sha256(source)
    directory.mkdir(parents=True, exist_ok=True)
    copied = (directory / digest).resolve()
    if copied.exists():
        if copied.is_symlink() or not copied.is_file() or sha256(copied) != digest:
            raise ValueError("content-addressed league binary is unsafe")
    else:
        temporary = directory / f".{digest}.{os.getpid()}.tmp"
        try:
            shutil.copyfile(source, temporary)
            temporary.chmod(0o555)
            os.replace(temporary, copied)
        finally:
            temporary.unlink(missing_ok=True)
    copied.chmod(0o555)
    if sha256(copied) != digest or not os.access(copied, os.X_OK):
        raise ValueError("copied league binary identity changed")
    return copied


def select_binary(output: str) -> Path:
    candidates = []
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        target, profile = message.get("target"), message.get("profile")
        if (message.get("reason") == "compiler-artifact"
                and message.get("executable")
                and isinstance(target, dict)
                and target.get("name") == "grenadiers_server"
                and isinstance(profile, dict) and profile.get("test") is True):
            candidates.append(Path(message["executable"]).resolve())
    if len(candidates) != 1:
        raise ValueError("Cargo did not identify exactly one server test binary")
    binary = candidates[0]
    if binary.is_symlink() or not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError("server league test binary is missing or unsafe")
    return binary


def full_key(report: dict[str, Any]) -> tuple[Any, ...]:
    return (report.get("focal"), report.get("arenaSeed"), report.get("focalSeat"),
            report.get("simulationSeed"), report.get("referenceIdentity"))


def pair_key(report: dict[str, Any]) -> tuple[Any, ...]:
    return (report.get("arenaSeed"), report.get("focalSeat"),
            report.get("simulationSeed"), report.get("referenceIdentity"))


def expected_keys() -> set[tuple[Any, ...]]:
    return {(focal, arena, seat, simulation, reference)
            for focal in FOCALS for arena in ARENAS for seat in SEATS
            for simulation in SIMULATIONS for reference in REFERENCES}


def validate_report(report: dict[str, Any]) -> None:
    focal, _, seat, _, reference = full_key(report)
    expected_focal_identity = {
        "search": "experiment-search-v1",
        "hard70": "hard-v70-authentic-driver",
    }.get(focal)
    identities = report.get("controllerIdentities")
    if not isinstance(identities, list) or len(identities) != 2:
        raise ValueError("league controller identities are missing")
    focal_index = {"one": 0, "two": 1}.get(seat)
    if focal_index is None or identities[focal_index] != expected_focal_identity:
        raise ValueError("league focal identity or rotation is wrong")
    if identities[1 - focal_index] != reference:
        raise ValueError("league reference profile or rotation is wrong")
    queue = report.get("queue", {})
    accounted = sum(queue.get(name, -EXPECTED_REPORTS) for name in
                    ("delivered", "cancelled", "failed", "dropped"))
    terminal, censored = report.get("terminal"), report.get("censored")
    sides = report_sides(report)
    focal_side, reference_side = sides[focal_index], sides[1 - focal_index]
    if (report.get("shadowExact") is not True or report.get("replayExact") is not True
            or report.get("emptyCpuProvenance") is not True
            or report.get("cpuActions") != 0
            or report.get("outstandingControllers") != 0
            or report.get("pendingQueueAfterDrain") != 0
            or queue.get("dequeued") != accounted
            or terminal is censored
            or (censored and report.get("roundResult") is not None)
            or (terminal and report.get("roundResult") is None)
            or re.fullmatch(r"[0-9a-f]{16}", str(report.get("physicalSubsetFingerprint"))) is None):
        raise ValueError("league replay, queue, schedule, censor, or trajectory evidence failed")
    validate_schedule(report)
    validate_wait_report(report)
    if report.get("referenceSeed") != 31 or report.get("focalSeed") != 47:
        raise ValueError("league controller RNG manifest drifted")
    reactive = reference == REACTIVE
    expected_rng = [None, None]
    expected_rng[focal_index] = None if focal == "search" else 47
    expected_rng[1 - focal_index] = None if reactive else 31
    if report.get("controllerRngFingerprints") != expected_rng:
        raise ValueError("league controller RNG manifest drifted")
    if reactive:
        validate_reactive_side(reference_side, publication_count=len(report["schedule"]) // 2)
    for index, side in enumerate(report["sides"]):
        validate_program_side(side, expected=focal == "search" and index == focal_index,
                              publication_count=len(report["schedule"]) // 2)
        if not (reactive and index == 1 - focal_index) and "controllerRefusalReasons" in side:
            raise ValueError("non-reactive refusal-reason attribution is dishonest")
    attribution = str(report.get("controllerCostAttribution"))
    coverage = str(report.get("controllerCostCoverage"))
    if (report.get("referenceDelaysAreIntrinsic") is not (not reactive)
            or report.get("observationIntervalUpdates") != 3
            or report.get("sharedMailboxDelayUpdates") != 1
            or (reactive and ("decision-local" not in attribution
                             or "ingestion" not in attribution or "ingestion" not in coverage))
            or (not reactive and ("per-seat worker execution" not in attribution
                                  or "excludes queue wait" not in coverage))):
        raise ValueError("league delivery or cost attribution is dishonest")
    if (report.get("nonExemptStallMetricsAvailable") is not False
            or any(side.get("controllerWork") is None
                   or side.get("controllerTimeNanos") is None
                   or side.get("plannerJobsTimed", 0) > side.get("plannerJobsDequeued", -1)
                   for side in report.get("sides", []))
            or not isinstance(reference_side.get("routeTiming"), list)):
        raise ValueError("league cost, timing, or stall availability is dishonest")
    for side in report["sides"]:
        admission = side.get("continuationFirstAdmissionTick")
        movement = side.get("continuationFirstMovementTick")
        completion = side.get("continuationFirstCompletionTick")
        if ((admission is None and (movement is not None or completion is not None))
                or (movement is not None and movement < admission)
                or (completion is not None and completion < admission)
                or not all(isinstance(side.get(name), int) for name in (
                    "continuationCumulativeRenewalCommits",
                    "continuationCumulativeMaximumRenewalWork",
                    "continuationCumulativeCommandCommits",
                ))):
            raise ValueError("league continuation timing mixed incompatible lifecycles")


def parse_reports(output: str) -> list[dict[str, Any]]:
    if "test result: ok. 1 passed; 0 failed" not in output:
        raise ValueError("league measurement did not execute exactly one passing test")
    reports = []
    for line in output.splitlines():
        marker = line.find(REPORT_PREFIX)
        if marker >= 0:
            value = json.loads(line[marker + len(REPORT_PREFIX):])
            if not isinstance(value, dict):
                raise ValueError("league report is not a JSON object")
            validate_report(value)
            reports.append(value)
    keys = [full_key(report) for report in reports]
    if len(reports) != EXPECTED_REPORTS or len(set(keys)) != EXPECTED_REPORTS:
        raise ValueError("league reports are missing or duplicated")
    if set(keys) != expected_keys():
        raise ValueError("league development matrix keys drifted")
    paired: dict[tuple[Any, ...], list[dict[str, Any]]] = defaultdict(list)
    for report in reports:
        paired[pair_key(report)].append(report)
    if len(paired) != EXPECTED_REPORTS // 2 or any(
            {item["focal"] for item in pair} != set(FOCALS) for pair in paired.values()):
        raise ValueError("league focal pairs are incomplete")
    for pair in paired.values():
        if pair[0]["spawns"] != pair[1]["spawns"]:
            raise ValueError("paired contenders did not share the generated map")
    return reports


def focal_score(report: dict[str, Any]) -> float | None:
    if report["censored"]:
        return None
    result = report["roundResult"]
    if result.startswith("Draw("):
        return 0.5
    return 1.0 if result == f"Winner({report['focalSeat'].title()})" else 0.0


def summarize(reports: list[dict[str, Any]], *, by_reference: bool = True) -> dict[str, Any]:
    by_focal: dict[str, Any] = {}
    for focal in FOCALS:
        selected = [report for report in reports if report["focal"] == focal]
        scores = [score for report in selected if (score := focal_score(report)) is not None]
        focal_sides = [report["sides"][0 if report["focalSeat"] == "one" else 1]
                       for report in selected]
        by_focal[focal] = {
            "episodes": len(selected), "terminal": len(scores),
            "censored": len(selected) - len(scores),
            "wins": scores.count(1.0), "draws": scores.count(0.5),
            "losses": scores.count(0.0),
            "score": sum(scores) / len(scores) if scores else None,
            "focalRawStationaryUpdates": sum(side["rawStationaryUpdates"] for side in focal_sides),
            "focalPhysicallyPlacedBombs": sum(side["bombsPlaced"] for side in focal_sides),
            "focalPickups": sum(side["pickups"] for side in focal_sides),
            "focalControllerWork": sum(side["controllerWork"] for side in focal_sides),
            "focalControllerTimeNanos": sum(side["controllerTimeNanos"] for side in focal_sides),
            "focalControllerCostKnownEpisodes": sum(
                side["controllerWork"] is not None for side in focal_sides),
            "fullEpisodeQueueWork": sum(report["queue"]["work"] for report in selected),
            "fullEpisodeQueueTimeNanos": sum(report["queue"]["timeNanos"] for report in selected),
        }
        if focal == "search":
            by_focal[focal]["searchProgramDiagnostics"] = program_totals(focal_sides)
        by_focal[focal]["finiteWaitMetrics"] = wait_totals(focal_sides)
        by_focal[focal]["waitMetricStartCaptureTimeNanos"] = sum(report["waitMetricStartCaptureTimeNanos"] for report in selected)
    pairs: dict[tuple[Any, ...], dict[str, dict[str, Any]]] = defaultdict(dict)
    for report in reports:
        pairs[pair_key(report)][report["focal"]] = report
    differences: dict[int, list[float]] = defaultdict(list)
    for key, pair in pairs.items():
        search, hard = focal_score(pair["search"]), focal_score(pair["hard70"])
        if search is not None and hard is not None:
            differences[key[0]].append(search - hard)
    map_means = {arena: statistics.fmean(values) for arena, values in differences.items() if values}
    interval = None
    if set(map_means) == set(ARENAS):
        values = list(map_means.values())
        mean = statistics.fmean(values)
        margin = 2.365 * statistics.stdev(values) / math.sqrt(len(values))
        interval = {"mean": mean, "lower": mean - margin, "upper": mean + margin,
                    "method": "map-clustered t interval; 8 development maps"}
    trajectories: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for report in reports:
        trajectories[report["physicalSubsetFingerprint"]].append({
            "focal": report["focal"], "arenaSeed": report["arenaSeed"],
            "focalSeat": report["focalSeat"], "referenceIdentity": report["referenceIdentity"],
        })
    summary = {
        "byFocal": by_focal,
        "completeTerminalPairs": sum(len(values) for values in differences.values()),
        "totalPairs": len(pairs),
        "mapScoreDifferences": {str(key): value for key, value in sorted(map_means.items())},
        "mapClustered95Interval": interval,
        "promotionGates": {
            "resourceCost": (
                "pending: laboratory ingestion/planning is decision-local; authentic focal costs "
                "exclude queue wait and synchronous renewals; these scopes do not establish parity"
                if all(item["referenceIdentity"] == REACTIVE for item in reports) else
                "pending: laboratory costs include ingestion/planning; authentic per-seat worker "
                "execution excludes queue wait and synchronous renewals; no resource parity"
            ),
            "nonExemptStallRegression": "pending: finite-wait/directional subset has unknown Stops; no universal-stall or death-causality classification",
            "status": "not evaluated",
        },
        "physicalTrajectoryGroups": [
            {"fingerprint": fingerprint, "count": len(members), "membersWithoutSeedLabels": members}
            for fingerprint, members in sorted(trajectories.items())
        ],
        "physicalFingerprintScope": "non-cryptographic actor position/alive and bomb physical subset; seed labels excluded",
    }
    if by_reference:
        summary["byReference"] = {
            reference: summarize([item for item in reports if item["referenceIdentity"] == reference],
                                 by_reference=False)
            for reference in REFERENCES
        }
    return summary


def main(argv: Sequence[str] | None = None) -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--release", action="store_true")
    parser.add_argument("--output", type=Path, default=ROOT / "target/cpu-league-development.json")
    args = parser.parse_args(argv)
    output = args.output.resolve()
    source = source_identity()
    policy_files = {name: digest for name, digest in source["rustFiles"].items()
                    if Path(name).name.startswith("cpu_challenger_reactive")}
    if not policy_files:
        raise ValueError("frozen reactive policy sources are missing")
    build = ["cargo", "test", "-p", "grenadiers-server", "--locked"]
    if args.release:
        build.append("--release")
    build += ["--features", "cpu-experiments", "--lib", "--no-run", "--message-format=json"]
    compiled = select_binary(checked_output(build))
    require_frozen_source(source)
    binary = materialize_binary(compiled, output.parent / "cpu-league-binaries")
    binary_hash = sha256(binary)
    command = [str(binary), TEST_NAME, "--exact", "--ignored", "--show-output", "--test-threads=1"]
    started = time.monotonic()
    reports = parse_reports(checked_output(command))
    elapsed = time.monotonic() - started
    if sha256(binary) != binary_hash:
        raise ValueError("league binary changed during measurement")
    require_frozen_source(source)
    measurement = {
        "schemaVersion": 4, "suite": "development-equal-delivery-league",
        "status": "development evidence; not promotion evidence",
        "profile": "release" if args.release else "debug",
        "source": source,
        "wrapper": {"path": str(Path(__file__).resolve()), "sha256": sha256(Path(__file__).resolve())},
        "toolchain": {"cargo": checked_output(["cargo", "--version"]).strip(),
                      "rustc": checked_output(["rustc", "--version", "--verbose"]).strip()},
        "testBinary": {"path": str(binary), "sha256": binary_hash},
        "testName": TEST_NAME, "testElapsedSeconds": elapsed,
        "manifest": {"arenaSeeds": list(ARENAS), "simulationSeeds": list(SIMULATIONS),
                     "referenceRng": 31, "hard70FocalRng": 47,
                     "references": list(REFERENCES), "expectedReports": EXPECTED_REPORTS,
                     "reactivePolicy": {"identity": REACTIVE, "rng": None,
                                        "rustFiles": policy_files},
                     "heldoutSeedsUntouched": [160, 191]},
        "limitations": ["heldout maps not run",
                        "development maps are not promotion evidence",
                        "test-only default-disabled output sink is not production worker acceptance"],
        "summary": summarize(reports), "reports": reports,
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(measurement, indent=2, sort_keys=True) + "\n")
    print(output)


if __name__ == "__main__":
    main()
