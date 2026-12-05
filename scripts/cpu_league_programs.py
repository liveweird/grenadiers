"""Validate and aggregate observational Search program counters."""
from typing import Any

FIELD = "searchProgramDiagnostics"
COUNTERS = (
    "decisionsWithCoreDiagnostics", "selectionMove", "selectionPlant",
    "selectionObservedRecovery", "selectionRetained", "noSelection",
    "boundEarlyDetonationPredictions", "renewalAttempted", "renewalAccepted", "renewalRefused",
    "commandRoot", "commandTurn", "commandStopTail", "commandUnknown",
)


def validate_program_side(side: dict[str, Any], *, expected: bool, publication_count: int) -> None:
    if not expected:
        if FIELD in side:
            raise ValueError("non-Search program attribution is dishonest")
        return
    counters = side.get(FIELD)
    if (not isinstance(counters, dict) or set(counters) != set(COUNTERS)
            or any(type(value) is not int or value < 0 for value in counters.values())
            or type(side.get("decisions")) is not int or side["decisions"] != publication_count):
        raise ValueError("Search program counter shape is dishonest")
    decisions = counters["decisionsWithCoreDiagnostics"]
    selections = sum(counters[name] for name in (
        "selectionMove", "selectionPlant", "selectionObservedRecovery", "selectionRetained"))
    phases = sum(counters[name] for name in (
        "commandRoot", "commandTurn", "commandStopTail", "commandUnknown"))
    if (selections + counters["noSelection"] != decisions or phases != decisions
            or counters["renewalAccepted"] + counters["renewalRefused"] != counters["renewalAttempted"]
            or counters["renewalAttempted"] > decisions or decisions > side["decisions"]
            or counters["boundEarlyDetonationPredictions"] > selections
            or counters["commandUnknown"] < counters["noSelection"]):
        raise ValueError("Search selection, renewal or phase attribution is dishonest")


def program_totals(sides: list[dict[str, Any]]) -> dict[str, int]:
    return {name: sum(side[FIELD][name] for side in sides) for name in COUNTERS}
