#!/usr/bin/env python3
"""Parser regressions for measure-cpu-league.py."""
import copy
import importlib.util
import json
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch


HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("measure_cpu_league", HERE / "measure-cpu-league.py")
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
REFERENCES = (
    "hard-v70-authentic-driver", "standard-v62-authentic-driver", "aggressive-reactive-v2",
)
PROGRAM_COUNTERS = (
    "decisionsWithCoreDiagnostics", "selectionMove", "selectionPlant",
    "selectionObservedRecovery", "selectionRetained", "noSelection",
    "boundEarlyDetonationPredictions", "renewalAttempted", "renewalAccepted", "renewalRefused",
    "commandRoot", "commandTurn", "commandStopTail", "commandUnknown",
)
WAIT_COUNTERS = (
    "controllableUpdates", "deadAtStartUpdates", "frozenAtStartUpdates",
    "witnessedWaitUpdates", "knownDirectionalUpdates", "unknownWaitUpdates",
    "witnessedStationaryUpdates", "nonExemptStationaryUpdates", "unknownStationaryUpdates",
    "currentNonExemptStationarySpan", "longestNonExemptStationarySpan",
    "evaluatorClassifications", "evaluatorTimeNanos",
)
WAIT_SOURCES = ("searchRetainedTail", "certifiedRoute", "certifiedPulse", "continuationGrant")


def report(focal, arena, seat, simulation, reference):
    focal_identity = "experiment-search-v1" if focal == "search" else "hard-v70-authentic-driver"
    identities = [reference, reference]
    focal_index = 0 if seat == "one" else 1
    identities[focal_index] = focal_identity
    reactive = reference == "aggressive-reactive-v2"
    fingerprints = [None, None]
    fingerprints[focal_index] = None if focal == "search" else 47
    fingerprints[1 - focal_index] = None if reactive else 31
    value = {
        "focal": focal, "arenaSeed": arena, "focalSeat": seat,
        "simulationSeed": simulation, "referenceIdentity": reference,
        "referenceSeed": 31, "focalSeed": 47, "controllerIdentities": identities,
        "controllerRngFingerprints": fingerprints,
        "referenceDelaysAreIntrinsic": not reactive,
        "observationIntervalUpdates": 3, "sharedMailboxDelayUpdates": 1,
        "shadowExact": True, "replayExact": True, "emptyCpuProvenance": True,
        "cpuActions": 0, "outstandingControllers": 0, "pendingQueueAfterDrain": 0,
        "queue": {"dequeued": 2, "delivered": 2, "cancelled": 0, "failed": 0,
                  "dropped": 0, "work": 10, "timeNanos": 20},
        "runningUpdates": 4,
        "schedule": [{"seat": physical, "publicationTick": tick,
                      "observedTick": tick, "earliestMailboxTick": tick + 1}
                     for tick in (180, 183) for physical in ("one", "two")],
        "controllerCostAttribution": "search is decision-local; authentic reference planning is per-seat worker execution",
        "controllerCostCoverage": "reference excludes queue wait and synchronous route/continuation renewal work",
        "nonExemptStallMetricsAvailable": False,
        "finiteWaitMetricsAvailable": True,
        "waitMetricStartCaptureTimeNanos": 0,
        "waitMetricCostCoverage": "per-side lookup and classification; shared start capture; excludes admission and authority-tracker overhead, Driver.tick and controller work",
        "terminal": True, "censored": False, "roundResult": f"Winner({seat.title()})",
        "physicalSubsetFingerprint": f"{arena:02x}{simulation:04x}{0 if seat == 'one' else 1:01x}000000000",
        "spawns": [{"seat": "one", "x": 1, "y": 1}, {"seat": "two", "x": 2, "y": 2}],
        "sides": [
            {"rawStationaryUpdates": 1, "bombsPlaced": 1, "pickups": 0, "refusals": 0,
             "controllerWork": 0, "controllerTimeNanos": 0, "plannerJobsDequeued": 1,
             "rngDraws": 0, "continuationLaterAdmissionObserved": False,
             "plannerJobsTimed": 1, "routeTiming": [{"tick": 181, "phase": "Poll",
                                                       "status": "Controlled"}],
             "continuationFirstAdmissionTick": None, "continuationFirstMovementTick": None,
             "continuationFirstCompletionTick": None,
             "continuationCumulativeRenewalCommits": 0,
             "continuationCumulativeMaximumRenewalWork": 0,
             "continuationCumulativeCommandCommits": 0},
            {"rawStationaryUpdates": 1, "bombsPlaced": 1, "pickups": 0, "refusals": 0,
             "controllerWork": 0, "controllerTimeNanos": 0, "plannerJobsDequeued": 1,
             "rngDraws": 0, "continuationLaterAdmissionObserved": False,
             "plannerJobsTimed": 1, "routeTiming": [{"tick": 181, "phase": "Poll",
                                                       "status": "Controlled"}],
             "continuationFirstAdmissionTick": None, "continuationFirstMovementTick": None,
             "continuationFirstCompletionTick": None,
             "continuationCumulativeRenewalCommits": 0,
             "continuationCumulativeMaximumRenewalWork": 0,
             "continuationCumulativeCommandCommits": 0},
        ],
    }
    if reactive:
        value["controllerCostAttribution"] = (
            "laboratory controllers use decision-local ingestion/planning; "
            "authentic focal uses per-seat worker execution"
        )
        value["controllerCostCoverage"] = (
            "laboratory timing includes decision and ingestion; "
            "authentic focal excludes queue wait and synchronous renewals"
        )
        value["sides"][1 - focal_index].update({
            "plannerJobsDequeued": 0, "plannerJobsTimed": 0, "routeTiming": [],
            "controllerRefusalReasons": {"unsupportedScene": 0, "strategic": 0,
                                         "workExhausted": 0, "boundaryOther": 0},
        })
    for side in value["sides"]:
        side["decisions"] = 2
        side["finiteWaitMetrics"] = dict.fromkeys(WAIT_COUNTERS, 0)
        side["finiteWaitMetrics"].update({
            "controllableUpdates": 4, "knownDirectionalUpdates": 2, "unknownWaitUpdates": 2,
            "nonExemptStationaryUpdates": 1, "unknownStationaryUpdates": 1,
            "longestNonExemptStationarySpan": 1, "evaluatorClassifications": 4,
            "sources": dict.fromkeys(WAIT_SOURCES, 0),
        })
    if focal == "search":
        value["sides"][focal_index]["searchProgramDiagnostics"] = dict.fromkeys(PROGRAM_COUNTERS, 0)
    return value


def with_focal_cost(value):
    if value["focal"] == "search":
        side = value["sides"][0 if value["focalSeat"] == "one" else 1]
        side["controllerWork"] = 1
        side["controllerTimeNanos"] = 2
    return value


REPORTS = [with_focal_cost(report(focal, arena, seat, simulation, reference))
           for focal in MODULE.FOCALS for arena in MODULE.ARENAS for seat in MODULE.SEATS
           for simulation in MODULE.SIMULATIONS for reference in REFERENCES]


def output(reports, passed=1):
    lines = [MODULE.REPORT_PREFIX + json.dumps(value) for value in reports]
    lines.append(f"test result: ok. {passed} passed; 0 failed")
    return "\n".join(lines)


assert len(MODULE.parse_reports(output(REPORTS))) == 192
assert MODULE.summarize(REPORTS)["completeTerminalPairs"] == 96
assert set(MODULE.REFERENCES) == set(REFERENCES)
assert MODULE.summarize(REPORTS)["byFocal"]["search"]["finiteWaitMetrics"]["controllableUpdates"] == 384
assert MODULE.summarize(REPORTS)["byFocal"]["search"]["finiteWaitMetrics"]["longestNonExemptStationarySpan"] == 1
waits = copy.deepcopy(REPORTS)
waits[0]["sides"][0]["finiteWaitMetrics"].update({
    "witnessedWaitUpdates": 1, "unknownWaitUpdates": 1, "witnessedStationaryUpdates": 1,
})
waits[0]["sides"][0]["finiteWaitMetrics"]["sources"]["searchRetainedTail"] = 1
assert len(MODULE.parse_reports(output(waits))) == 192
zero_eligible = copy.deepcopy(REPORTS)
for value in zero_eligible:
    for side in value["sides"]:
        side["finiteWaitMetrics"].update(dict.fromkeys(WAIT_COUNTERS, 0))
        side["finiteWaitMetrics"].update({"frozenAtStartUpdates": 4, "evaluatorClassifications": 4})
assert MODULE.summarize(MODULE.parse_reports(output(zero_eligible)))["byFocal"]["search"]["finiteWaitMetrics"]["unknownWaitFraction"] is None
programs = copy.deepcopy(REPORTS)
programs[0]["sides"][0]["searchProgramDiagnostics"].update({
    "decisionsWithCoreDiagnostics": 2, "selectionPlant": 1,
    "noSelection": 1, "boundEarlyDetonationPredictions": 1,
    "renewalAttempted": 2, "renewalAccepted": 1, "renewalRefused": 1,
    "commandRoot": 1, "commandUnknown": 1,
})
assert len(MODULE.parse_reports(output(programs))) == 192
assert MODULE.summarize(programs)["byFocal"]["search"]["searchProgramDiagnostics"]["selectionPlant"] == 1
classified = copy.deepcopy(REPORTS)
classified[-1]["sides"][0]["refusals"] = 2
classified[-1]["sides"][0]["controllerRefusalReasons"]["strategic"] = 2
assert len(MODULE.parse_reports(output(classified))) == 192

# Opposite per-reference effects must remain visible when the combined score ties.
contrasting = copy.deepcopy(REPORTS)
for value in contrasting:
    own = value["focalSeat"].title()
    other = "Two" if own == "One" else "One"
    if value["referenceIdentity"] == REFERENCES[2]:
        value["roundResult"] = "Draw(Timeout)"
    else:
        search_wins = value["referenceIdentity"] == REFERENCES[0]
        winner = own if (value["focal"] == "search") == search_wins else other
        value["roundResult"] = f"Winner({winner})"
summary = MODULE.summarize(contrasting)
assert summary["mapClustered95Interval"]["mean"] == 0
assert set(summary["byReference"]) == set(REFERENCES)
for reference, expected in zip(REFERENCES, (1.0, -1.0, 0.0)):
    group = summary["byReference"][reference]
    assert group["completeTerminalPairs"] == 32
    assert group["byFocal"]["search"]["episodes"] == 32
    assert group["mapClustered95Interval"]["mean"] == expected
assert "per-seat worker execution" not in summary["byReference"][REFERENCES[2]][
    "promotionGates"]["resourceCost"]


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
rejected(lambda values: values[0]["sides"].append(copy.deepcopy(values[0]["sides"][1])), "sides")
rejected(lambda values: values[0]["sides"].append({"finiteWaitMetrics": {"garbage": True}}), "sides")
for sides in (None, {}, [], [REPORTS[0]["sides"][0]], [None, REPORTS[0]["sides"][1]]):
    rejected(lambda values, sides=sides: values[0].__setitem__("sides", sides), "sides")
rejected(lambda values: values[0].__setitem__("finiteWaitMetricsAvailable", False), "dishonest")
rejected(lambda values: values[0].pop("waitMetricCostCoverage"), "dishonest")
rejected(lambda values: values[0].__setitem__("waitMetricStartCaptureTimeNanos", False), "dishonest")
rejected(lambda values: values[0]["sides"][0].pop("finiteWaitMetrics"), "dishonest")
for name in ("controllableUpdates", "witnessedWaitUpdates", "evaluatorClassifications",
             "nonExemptStationaryUpdates", "currentNonExemptStationarySpan"):
    rejected(lambda values, name=name: values[0]["sides"][0]["finiteWaitMetrics"].__setitem__(name, 8), "dishonest")
for value in (-1, False, 0.5):
    rejected(lambda values, value=value: values[0]["sides"][0]["finiteWaitMetrics"].__setitem__("unknownWaitUpdates", value), "dishonest")
rejected(lambda values: values[0]["sides"][0]["finiteWaitMetrics"]["sources"].__setitem__("certifiedRoute", 1), "dishonest")
rejected(lambda values: values[0]["sides"][0]["finiteWaitMetrics"]["sources"].__setitem__("inventedSource", 0), "dishonest")
rejected(lambda values: values[0]["sides"][0]["finiteWaitMetrics"].update({
    "witnessedWaitUpdates": 1, "unknownWaitUpdates": 1,
    "sources": {"searchRetainedTail": 0, "certifiedRoute": 1, "certifiedPulse": 0, "continuationGrant": 0},
}), "dishonest")
rejected(lambda values: values[0]["sides"][0].pop("searchProgramDiagnostics"), "dishonest")
rejected(lambda values: values[0]["sides"][0]["searchProgramDiagnostics"].pop("selectionPlant"), "dishonest")
for name in ("selectionMove", "renewalAccepted", "commandRoot", "boundEarlyDetonationPredictions"):
    rejected(lambda values, name=name: values[0]["sides"][0]["searchProgramDiagnostics"].__setitem__(name, 1), "dishonest")
for value in (-1, False, 0.5):
    rejected(lambda values, value=value: values[0]["sides"][0]["searchProgramDiagnostics"].__setitem__("selectionMove", value), "dishonest")
rejected(lambda values: values[-1]["sides"][0].__setitem__("searchProgramDiagnostics", None), "dishonest")
rejected(lambda values: values[0]["sides"][1].__setitem__("searchProgramDiagnostics", {}), "dishonest")
rejected(lambda values: values[0]["sides"][0].__setitem__("decisions", 3), "dishonest")
rejected(lambda values: values[-1]["sides"][0].__setitem__("decisions", 3), "dishonest")
rejected(lambda values: values[0]["sides"][0]["searchProgramDiagnostics"].update({
    "decisionsWithCoreDiagnostics": 4, "selectionMove": 4, "commandRoot": 4,
}), "dishonest")
rejected(lambda values: values[0]["sides"][0]["searchProgramDiagnostics"].update({
    "decisionsWithCoreDiagnostics": 1, "noSelection": 1, "commandRoot": 1,
}), "dishonest")
rejected(lambda values: values.__setitem__(-1, copy.deepcopy(values[-2])), "missing or duplicated")
rejected(lambda values: values[-1].__setitem__("focalSeat", "one"), "rotation")
rejected(lambda values: values[-1]["controllerIdentities"].__setitem__(0, "wrong"), "profile")
rejected(lambda values: values[-1].__setitem__("replayExact", False), "evidence")
rejected(lambda values: values[-1].__setitem__("censored", True), "evidence")
rejected(lambda values: values[-1]["sides"][0].__setitem__("controllerWork", None), "dishonest")
rejected(lambda values: values[-1]["schedule"][0].pop("earliestMailboxTick"), "evidence")
rejected(lambda values: values[-1]["schedule"].pop(), "schedule")
rejected(lambda values: values[-1]["schedule"][1].__setitem__("seat", "one"), "schedule")
rejected(lambda values: values[-1]["schedule"][1].__setitem__("observedTick", 181), "schedule")
rejected(lambda values: values[-1].__setitem__("runningUpdates", 7), "schedule")
rejected(lambda values: values[-1]["schedule"][2].update({
    "publicationTick": 184, "observedTick": 184, "earliestMailboxTick": 185,
}), "schedule")
rejected(lambda values: values[-1].__setitem__("referenceDelaysAreIntrinsic", True), "dishonest")
rejected(lambda values: values[-1]["controllerRngFingerprints"].__setitem__(0, 31), "RNG")
rejected(lambda values: values[-1]["sides"][0].update({
    "plannerJobsDequeued": 1, "plannerJobsTimed": 1,
}), "dishonest")
rejected(lambda values: values[-1]["sides"][0].__setitem__("rngDraws", 7), "dishonest")
rejected(lambda values: values[-1]["sides"][0].pop("controllerRefusalReasons"), "dishonest")
rejected(lambda values: values[-1]["sides"][0]["controllerRefusalReasons"].pop("strategic"), "dishonest")
rejected(lambda values: values[-1]["sides"][0]["controllerRefusalReasons"].__setitem__("strategic", 1), "dishonest")
rejected(lambda values: values[-1]["sides"][0]["controllerRefusalReasons"].__setitem__("strategic", -1), "dishonest")
rejected(lambda values: values[-1]["sides"][0]["controllerRefusalReasons"].__setitem__("strategic", False), "dishonest")
rejected(lambda values: values[-1]["sides"][0].__setitem__("refusals", False), "dishonest")
rejected(lambda values: values[-2]["sides"][0].__setitem__("controllerRefusalReasons", {
    "unsupportedScene": 0, "strategic": 0, "workExhausted": 0, "boundaryOther": 0,
}), "dishonest")
rejected(lambda values: values[-2]["sides"][0].__setitem__("controllerRefusalReasons", None), "dishonest")
for name in ("continuationFirstAdmissionTick", "continuationFirstMovementTick",
             "continuationFirstCompletionTick", "continuationCumulativeRenewalCommits",
             "continuationCumulativeMaximumRenewalWork", "continuationCumulativeCommandCommits",
             "continuationLaterAdmissionObserved"):
    rejected(lambda values, name=name: values[-1]["sides"][0].__setitem__(name, 7), "dishonest")
rejected(lambda values: values[-2]["sides"][0].update({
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


with tempfile.TemporaryDirectory(prefix="cpu-league-source-") as temporary:
    root = Path(temporary)
    paths = ("core/src/lib.rs", "server/src/lib.rs", "Cargo.toml", "Cargo.lock",
             "core/Cargo.toml", "server/Cargo.toml", "rust-toolchain.toml",
             "scripts/measure-cpu-league.py", "scripts/cpu_league_contract.py",
             "scripts/cpu_league_programs.py", "scripts/cpu_league_waits.py")
    for name in paths:
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("frozen input\n")

    def git_output(command):
        return "a" * 40 if command[1] == "rev-parse" else ""

    with patch.object(MODULE, "ROOT", root), patch.object(MODULE, "checked_output", git_output):
        frozen = MODULE.source_identity()
        MODULE.require_frozen_source(frozen)
        assert frozen["dirty"] is False
        assert set(frozen["rustFiles"]) == {"core/src/lib.rs", "server/src/lib.rs"}
        for name in ("core/src/lib.rs", "Cargo.lock", "scripts/measure-cpu-league.py",
                     "scripts/cpu_league_contract.py", "scripts/cpu_league_programs.py",
                     "scripts/cpu_league_waits.py"):
            path = root / name
            path.write_text("mutated input\n")
            try:
                MODULE.require_frozen_source(frozen)
            except ValueError as error:
                assert "changed during measurement" in str(error)
            else:
                raise AssertionError(f"changed {name} was accepted as frozen")
            path.write_text("frozen input\n")
        (root / "server/src/added.rs").write_text("new source\n")
        try:
            MODULE.require_frozen_source(frozen)
        except ValueError as error:
            assert "changed during measurement" in str(error)
        else:
            raise AssertionError("new Rust source was accepted as frozen")
    with patch.object(MODULE, "ROOT", root), patch.object(
        MODULE, "checked_output", lambda command: "a" * 40 if command[1] == "rev-parse" else " M Cargo.lock",
    ):
        try:
            MODULE.source_identity()
        except ValueError as error:
            assert "must be committed" in str(error)
        else:
            raise AssertionError("dirty source was accepted for comparative measurement")
