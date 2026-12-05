"""Validate paired publication and laboratory-only controller evidence."""
from typing import Any


def validate_schedule(report: dict[str, Any]) -> None:
    schedule = report.get("schedule")
    updates = report.get("runningUpdates")
    if (not isinstance(updates, int) or not 1 <= updates <= 10_800
            or not isinstance(schedule, list) or len(schedule) != 2 * ((updates + 2) // 3)
            or not all(isinstance(item, dict) for item in schedule)):
        raise ValueError("league paired schedule evidence is incomplete")
    first = schedule[0].get("publicationTick")
    if not isinstance(first, int) or first < 0:
        raise ValueError("league paired schedule evidence has an invalid clock")
    for offset in range(0, len(schedule), 2):
        pair = schedule[offset:offset + 2]
        tick = first + 3 * (offset // 2)
        if ({item.get("seat") for item in pair} != {"one", "two"}
                or any(item.get("publicationTick") != tick
                       or item.get("observedTick") != tick
                       or item.get("earliestMailboxTick") != tick + 1
                       or "executionTick" in item for item in pair)):
            raise ValueError("league paired schedule evidence drifted")


def validate_reactive_side(side: dict[str, Any], *, publication_count: int) -> None:
    reasons = side.get("controllerRefusalReasons")
    if (type(side.get("refusals")) is not int or side["refusals"] > publication_count
            or type(side.get("decisions")) is not int or side["decisions"] != publication_count
            or not isinstance(reasons, dict)
            or set(reasons) != {"unsupportedScene", "strategic", "workExhausted", "boundaryOther"}
            or any(type(value) is not int or value < 0 for value in reasons.values())
            or sum(reasons.values()) != side.get("refusals")):
        raise ValueError("reactive refusal-reason attribution is dishonest")
    if (any(side.get(name) != 0 for name in (
            "rngDraws", "plannerJobsDequeued", "plannerJobsTimed",
            "continuationCumulativeRenewalCommits", "continuationCumulativeMaximumRenewalWork",
            "continuationCumulativeCommandCommits"))
            or any(side.get(name) is not None for name in (
                "continuationFirstAdmissionTick", "continuationFirstMovementTick",
                "continuationFirstCompletionTick"))
            or side.get("continuationLaterAdmissionObserved") is not False
            or side.get("routeTiming") != []):
        raise ValueError("reactive RNG, worker or continuation attribution is dishonest")
