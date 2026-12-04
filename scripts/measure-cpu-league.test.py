#!/usr/bin/env python3
"""Parser regressions for measure-cpu-league.py."""
import copy
import importlib.util
import json
import sys
import tempfile
from pathlib import Path


HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("measure_cpu_league", HERE / "measure-cpu-league.py")
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


def report(focal, arena, seat, simulation, reference):
    focal_identity = "experiment-search-v1" if focal == "search" else "hard-v70-authentic-driver"
    identities = [reference, reference]
    identities[0 if seat == "one" else 1] = focal_identity
    return {
        "focal": focal, "arenaSeed": arena, "focalSeat": seat,
        "simulationSeed": simulation, "referenceIdentity": reference,
        "referenceSeed": 31, "focalSeed": 47, "controllerIdentities": identities,
        "shadowExact": True, "replayExact": True, "emptyCpuProvenance": True,
        "cpuActions": 0, "outstandingControllers": 0, "pendingQueueAfterDrain": 0,
        "queue": {"dequeued": 2, "delivered": 2, "cancelled": 0, "failed": 0,
                  "dropped": 0, "work": 10, "timeNanos": 20},
        "schedule": [{"observedTick": 180, "earliestMailboxTick": 181}],
        "controllerCostAttribution": "search is decision-local; authentic reference planning is per-seat worker execution",
        "controllerCostCoverage": "reference excludes queue wait and synchronous route/continuation renewal work",
        "nonExemptStallMetricsAvailable": False,
        "terminal": True, "censored": False, "roundResult": f"Winner({seat.title()})",
        "physicalSubsetFingerprint": f"{arena:02x}{simulation:04x}{0 if seat == 'one' else 1:01x}000000000",
        "spawns": [{"seat": "one", "x": 1, "y": 1}, {"seat": "two", "x": 2, "y": 2}],
        "sides": [
            {"rawStationaryUpdates": 1, "bombsPlaced": 1, "pickups": 0,
             "controllerWork": 0, "controllerTimeNanos": 0, "plannerJobsDequeued": 1,
             "plannerJobsTimed": 1, "routeTiming": [{"tick": 181, "phase": "Poll",
                                                       "status": "Controlled"}],
             "continuationFirstAdmissionTick": None, "continuationFirstMovementTick": None,
             "continuationFirstCompletionTick": None,
             "continuationCumulativeRenewalCommits": 0,
             "continuationCumulativeMaximumRenewalWork": 0,
             "continuationCumulativeCommandCommits": 0},
            {"rawStationaryUpdates": 1, "bombsPlaced": 1, "pickups": 0,
             "controllerWork": 0, "controllerTimeNanos": 0, "plannerJobsDequeued": 1,
             "plannerJobsTimed": 1, "routeTiming": [{"tick": 181, "phase": "Poll",
                                                       "status": "Controlled"}],
             "continuationFirstAdmissionTick": None, "continuationFirstMovementTick": None,
             "continuationFirstCompletionTick": None,
             "continuationCumulativeRenewalCommits": 0,
             "continuationCumulativeMaximumRenewalWork": 0,
             "continuationCumulativeCommandCommits": 0},
        ],
    }


def with_focal_cost(value):
    if value["focal"] == "search":
        side = value["sides"][0 if value["focalSeat"] == "one" else 1]
        side["controllerWork"] = 1
        side["controllerTimeNanos"] = 2
    return value


REPORTS = [with_focal_cost(report(focal, arena, seat, simulation, reference))
           for focal in MODULE.FOCALS for arena in MODULE.ARENAS for seat in MODULE.SEATS
           for simulation in MODULE.SIMULATIONS for reference in MODULE.REFERENCES]


def output(reports, passed=1):
    lines = [MODULE.REPORT_PREFIX + json.dumps(value) for value in reports]
    lines.append(f"test result: ok. {passed} passed; 0 failed")
    return "\n".join(lines)


assert len(MODULE.parse_reports(output(REPORTS))) == 128
assert MODULE.summarize(REPORTS)["completeTerminalPairs"] == 64


def rejected(mutator, expected):
    values = copy.deepcopy(REPORTS)
    mutator(values)
    try:
        MODULE.parse_reports(output(values))
    except ValueError as error:
        assert expected in str(error), error
    else:
        raise AssertionError(f"invalid league measurement accepted: {expected}")


rejected(lambda values: values.pop(), "missing or duplicated")
rejected(lambda values: values.__setitem__(-1, copy.deepcopy(values[-2])), "missing or duplicated")
rejected(lambda values: values[-1].__setitem__("focalSeat", "one"), "rotation")
rejected(lambda values: values[-1]["controllerIdentities"].__setitem__(0, "wrong"), "profile")
rejected(lambda values: values[-1].__setitem__("replayExact", False), "evidence")
rejected(lambda values: values[-1].__setitem__("censored", True), "evidence")
rejected(lambda values: values[-1]["sides"][0].__setitem__("controllerWork", None), "dishonest")
rejected(lambda values: values[-1]["schedule"][0].pop("earliestMailboxTick"), "evidence")
rejected(lambda values: values[-1]["sides"][0].update({
    "continuationFirstAdmissionTick": 50,
    "continuationFirstMovementTick": 23,
}), "incompatible lifecycles")

try:
    MODULE.parse_reports(output(REPORTS, passed=0))
except ValueError as error:
    assert "exactly one" in str(error)
else:
    raise AssertionError("zero-test league output was accepted")

with tempfile.TemporaryDirectory(prefix="cpu-league-binary-") as temporary:
    root = Path(temporary)
    source = root / "source"
    source.write_bytes(b"immutable league fixture")
    source.chmod(0o755)
    copied = MODULE.materialize_binary(source, root / "copies")
    assert copied.read_bytes() == source.read_bytes()
    assert copied.stat().st_mode & 0o222 == 0
    assert copied.name == MODULE.sha256(source)
