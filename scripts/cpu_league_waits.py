"""Conservative finite-wait evidence, deliberately separate from a stall gate."""
from typing import Any

FIELD = "finiteWaitMetrics"
COUNTERS = (
    "controllableUpdates", "deadAtStartUpdates", "frozenAtStartUpdates",
    "witnessedWaitUpdates", "knownDirectionalUpdates", "unknownWaitUpdates",
    "witnessedStationaryUpdates", "nonExemptStationaryUpdates", "unknownStationaryUpdates",
    "currentNonExemptStationarySpan", "longestNonExemptStationarySpan",
    "evaluatorClassifications", "evaluatorTimeNanos",
)
SOURCES = ("searchRetainedTail", "certifiedRoute", "certifiedPulse", "continuationGrant")
SPAN_FIELDS = {"currentNonExemptStationarySpan", "longestNonExemptStationarySpan"}


def nonnegative_integer(value: Any) -> bool:
    return type(value) is int and value >= 0


def report_sides(report: dict[str, Any]) -> list[dict[str, Any]]:
    sides = report.get("sides")
    if not isinstance(sides, list) or len(sides) != 2 or not all(isinstance(side, dict) for side in sides):
        raise ValueError("league sides must contain exactly two objects")
    return sides


def validate_wait_report(report: dict[str, Any]) -> None:
    coverage = report.get("waitMetricCostCoverage")
    if (report.get("finiteWaitMetricsAvailable") is not True
            or not nonnegative_integer(report.get("waitMetricStartCaptureTimeNanos"))
            or not isinstance(coverage, str)
            or not all(word in coverage for word in ("excludes", "admission", "authority", "controller"))):
        raise ValueError("finite-wait availability or cost coverage is dishonest")
    for identity, side in zip(report["controllerIdentities"], report_sides(report)):
        validate_side(side, identity, report["runningUpdates"])


def validate_side(side: dict[str, Any], identity: str, updates: int) -> None:
    metrics = side.get(FIELD)
    if (not isinstance(metrics, dict) or set(metrics) != set(COUNTERS) | {"sources"}
            or any(not nonnegative_integer(metrics[name]) for name in COUNTERS)):
        raise ValueError("finite-wait counter shape is dishonest")
    sources = metrics["sources"]
    if (not isinstance(sources, dict) or set(sources) != set(SOURCES)
            or any(not nonnegative_integer(value) for value in sources.values())):
        raise ValueError("finite-wait source shape is dishonest")
    eligible = metrics["controllableUpdates"]
    if (eligible + metrics["deadAtStartUpdates"] + metrics["frozenAtStartUpdates"] != updates
            or metrics["evaluatorClassifications"] != updates
            or sum(metrics[name] for name in ("witnessedWaitUpdates", "knownDirectionalUpdates", "unknownWaitUpdates")) != eligible
            or sum(sources.values()) != metrics["witnessedWaitUpdates"]
            or metrics["witnessedStationaryUpdates"] > metrics["witnessedWaitUpdates"]
            or metrics["nonExemptStationaryUpdates"] > metrics["knownDirectionalUpdates"]
            or metrics["unknownStationaryUpdates"] > metrics["unknownWaitUpdates"]
            or not metrics["currentNonExemptStationarySpan"] <= metrics["longestNonExemptStationarySpan"] <= metrics["nonExemptStationaryUpdates"]):
        raise ValueError("finite-wait eligibility, stationary or span attribution is dishonest")
    allowed = ({"searchRetainedTail"} if identity == "experiment-search-v1" else
               set(SOURCES) - {"searchRetainedTail"} if "authentic-driver" in identity else set())
    if any(value and name not in allowed for name, value in sources.items()):
        raise ValueError("finite-wait source policy attribution is dishonest")


def wait_totals(sides: list[dict[str, Any]]) -> dict[str, Any]:
    result = {
        name: (max((side[FIELD][name] for side in sides), default=0) if name in SPAN_FIELDS
               else sum(side[FIELD][name] for side in sides))
        for name in COUNTERS
    }
    result["sources"] = {name: sum(side[FIELD]["sources"][name] for side in sides) for name in SOURCES}
    eligible = result["controllableUpdates"]
    result["unknownWaitFraction"] = result["unknownWaitUpdates"] / eligible if eligible else None
    return result
