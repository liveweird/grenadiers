#!/usr/bin/env python3
"""Pure validation and assessment of accepted CPU resource evidence."""

import hashlib
import json
import math


SCOPE = "cpu-resource-assessment-v1"
UPDATE_SCOPE = "partial-update-resource-distributions"
MEMORY_SCOPE = "league-process-peak-rss-v1"
LIMITS = {
    "planningLogicalUnitsPerDecision": 65536,
    "historyLogicalUnitsAllowance": 8192,
    "rootPrograms": 8,
    "beamWidth": 4,
    "freshResponseHypotheses": 2,
    "physicsUpdates": 256,
    "source": "docs/game/cpu-challenger.md#search-and-resource-contract",
}
THRESHOLDS = {
    "phaseElapsedNanos": None,
    "processPeakResidentBytes": None,
    "controllerHeapBytes": None,
}


class AssessmentError(ValueError):
    """The manifest or one of its pinned evidence inputs is invalid."""


def _reject_constant(value):
    raise AssessmentError("non-finite JSON number: {}".format(value))


def _finite_float(value):
    result = float(value)
    if not math.isfinite(result):
        raise AssessmentError("non-finite JSON number: {}".format(value))
    return result


def _unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise AssessmentError("duplicate JSON key: {}".format(key))
        result[key] = value
    return result


def strict_json(data, label):
    """Decode strict JSON bytes, rejecting duplicates and non-finite numbers."""
    if not isinstance(data, bytes):
        raise AssessmentError("{} must be bytes".format(label))
    try:
        return json.loads(
            data.decode("utf-8"),
            object_pairs_hook=_unique_pairs,
            parse_constant=_reject_constant,
            parse_float=_finite_float,
        )
    except AssessmentError:
        raise
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise AssessmentError("invalid {} JSON: {}".format(label, error)) from error


def _object(value, label):
    if not isinstance(value, dict):
        raise AssessmentError("{} must be an object".format(label))
    return value


def _list(value, label):
    if not isinstance(value, list):
        raise AssessmentError("{} must be an array".format(label))
    return value


def _integer(value, label):
    if isinstance(value, bool) or not isinstance(value, int):
        raise AssessmentError("{} must be an integer".format(label))
    return value


def _string(value, label):
    if not isinstance(value, str):
        raise AssessmentError("{} must be a string".format(label))
    return value


def _exact_keys(value, expected, label):
    _object(value, label)
    actual = set(value)
    expected = set(expected)
    if actual != expected:
        raise AssessmentError(
            "{} keys differ (missing {}, unknown {})".format(
                label, sorted(expected - actual), sorted(actual - expected)
            )
        )


def _require(value, expected, label):
    if type(value) is not type(expected) or value != expected:
        raise AssessmentError("{} must equal {!r}".format(label, expected))


def _digest(data):
    return hashlib.sha256(data).hexdigest()


def _hex_string(value, length, label):
    value = _string(value, label)
    if len(value) != length or any(character not in "0123456789abcdef" for character in value):
        raise AssessmentError("{} must be {} lowercase hexadecimal characters".format(label, length))
    return value


def _validate_manifest(manifest):
    _exact_keys(
        manifest,
        ["schemaVersion", "scope", "evidence", "existingLimits",
         "approvedThresholds", "acceptanceCriteriaApproved"],
        "manifest",
    )
    _require(manifest["schemaVersion"], 1, "manifest.schemaVersion")
    _require(manifest["scope"], "cpu-resource-evidence-manifest-v1", "manifest.scope")
    limits = manifest["existingLimits"]
    _exact_keys(limits, LIMITS, "manifest.existingLimits")
    for name, expected in LIMITS.items():
        _require(limits[name], expected, "manifest.existingLimits.{}".format(name))
    _require(manifest["approvedThresholds"], THRESHOLDS, "manifest.approvedThresholds")
    _require(
        manifest["acceptanceCriteriaApproved"], False,
        "manifest.acceptanceCriteriaApproved",
    )
    evidence = manifest["evidence"]
    _exact_keys(evidence, ["updateCost", "processMemory"], "manifest.evidence")
    expected_scopes = {"updateCost": UPDATE_SCOPE, "processMemory": MEMORY_SCOPE}
    for name, scope in expected_scopes.items():
        entry = evidence[name]
        _exact_keys(
            entry,
            ["pathHint", "sha256", "bytes", "sourceCommit", "binarySha256", "artifactScope"],
            "manifest.evidence.{}".format(name),
        )
        _string(entry["pathHint"], "{}.pathHint".format(name))
        _hex_string(entry["sha256"], 64, "{}.sha256".format(name))
        if _integer(entry["bytes"], "{}.bytes".format(name)) <= 0:
            raise AssessmentError("{}.bytes must be positive".format(name))
        _hex_string(entry["sourceCommit"], 40, "{}.sourceCommit".format(name))
        _hex_string(entry["binarySha256"], 64, "{}.binarySha256".format(name))
        _require(entry["artifactScope"], scope, "{}.artifactScope".format(name))
    return evidence


def _validate_identity(artifact, entry, scope_key):
    source = _object(artifact.get("source"), "{}.source".format(scope_key))
    _require(source.get("commit"), entry["sourceCommit"], "{}.source.commit".format(scope_key))
    _require(source.get("dirty"), False, "{}.source.dirty".format(scope_key))
    binary = _object(artifact.get("testBinary"), "{}.testBinary".format(scope_key))
    _require(
        binary.get("sha256"), entry["binarySha256"],
        "{}.testBinary.sha256".format(scope_key),
    )
    return _object(artifact.get("machine"), "{}.machine".format(scope_key))


def _validate_update(artifact, entry):
    _object(artifact, "updateCost")
    _require(artifact.get("schemaVersion"), 1, "updateCost.schemaVersion")
    _require(artifact.get("kind"), UPDATE_SCOPE, "updateCost.kind")
    machine = _validate_identity(artifact, entry, "updateCost")
    summary = _object(artifact.get("summary"), "updateCost.summary")
    native = _object(artifact.get("nativeV6"), "updateCost.nativeV6")
    native_summary = _object(native.get("summary"), "updateCost.nativeV6.summary")
    claims = [(summary, "laboratory-projection-partial-v1", 36),
              (native_summary, "authentic-partial-cost-v6", 24)]
    for value, scope, episodes in claims:
        _require(value.get("scope"), scope, "updateCost summary scope")
        _require(value.get("completeControllerCompute"), False, "completeControllerCompute")
        _require(value.get("memory"), "unmeasured", "updateCost memory")
        _require(value.get("resourceAcceptance"), "pending-threshold", "resourceAcceptance")
        if len(_list(value.get("episodes"), "updateCost episodes")) != episodes:
            raise AssessmentError("updateCost episode coverage changed")
    derived = _list(artifact.get("derived"), "updateCost.derived")
    if len(derived) != 60:
        raise AssessmentError("updateCost must retain 60 derived episode rows")
    phase_series = 0
    worker_rows = 0
    for index, row in enumerate(derived):
        phases = _list(_object(row, "derived row").get("phases"), "derived phases")
        phase_series += len(phases)
        names = {_object(phase, "derived phase").get("phase") for phase in phases}
        if names & {"authenticWorkerDequeue", "authenticWorkerExecution"}:
            worker_rows += 1
    series = phase_series + worker_rows * 2
    if (phase_series, worker_rows, series) != (696, 48, 792):
        raise AssessmentError("updateCost declared series coverage changed")
    return machine, len(derived), series


def _validate_memory(artifact, entry):
    _object(artifact, "processMemory")
    _require(artifact.get("schemaVersion"), 1, "processMemory.schemaVersion")
    _require(artifact.get("scope"), MEMORY_SCOPE, "processMemory.scope")
    machine = _validate_identity(artifact, entry, "processMemory")
    coverage = _object(artifact.get("coverage"), "processMemory.coverage")
    required = {
        "controllerHeap": "unmeasured", "retainedHeap": "unmeasured",
        "allocationVolume": "unmeasured", "perSeatMemory": "unmeasured",
        "perPhaseMemory": "unmeasured", "completeControllerCompute": False,
        "resourceAcceptance": "pending-threshold", "costMode": "disabled",
        "crossPlatformComparison": False, "baselineSubtraction": False,
        "isolation": "fresh-exec-launcher-v1", "orchestratorHeapExcluded": True,
        "launcherFloorSubtracted": False,
    }
    if not isinstance(coverage.get("processPeakRss"), str) or not coverage["processPeakRss"]:
        raise AssessmentError("process RSS scope is required")
    for key, expected in required.items():
        _require(coverage.get(key), expected, "processMemory.coverage.{}".format(key))
    episodes = len(_list(artifact.get("episodes"), "processMemory.episodes"))
    summaries = len(_list(artifact.get("summaries"), "processMemory.summaries"))
    if (episodes, summaries) != (60, 10):
        raise AssessmentError("processMemory coverage counts changed")
    return machine, episodes, summaries


def _bind_input(name, entry, data, machine):
    if len(data) != entry["bytes"] or _digest(data) != entry["sha256"]:
        raise AssessmentError("{} bytes or SHA-256 differ from the accepted manifest".format(name))
    return {
        "pathHint": entry["pathHint"],
        "sha256": entry["sha256"],
        "bytes": entry["bytes"],
        "artifactScope": entry["artifactScope"],
        "sourceCommit": entry["sourceCommit"],
        "binarySha256": entry["binarySha256"],
        "machine": machine,
    }


def assess(manifest, manifest_bytes, update_bytes, memory_bytes,
           update_path=None, memory_path=None):
    """Validate pinned evidence bytes and return a deterministic pending report."""
    del update_path, memory_path
    parsed_manifest = strict_json(manifest_bytes, "manifest")
    try:
        same_manifest = json.dumps(parsed_manifest, sort_keys=True, allow_nan=False) == json.dumps(
            manifest, sort_keys=True, allow_nan=False
        )
    except (TypeError, ValueError) as error:
        raise AssessmentError("parsed manifest is not strict JSON data") from error
    if not same_manifest:
        raise AssessmentError("parsed manifest does not match manifest bytes")
    evidence = _validate_manifest(manifest)
    update_entry, memory_entry = evidence["updateCost"], evidence["processMemory"]
    if len(update_bytes) != update_entry["bytes"] or _digest(update_bytes) != update_entry["sha256"]:
        raise AssessmentError("updateCost bytes or SHA-256 differ from the accepted manifest")
    if len(memory_bytes) != memory_entry["bytes"] or _digest(memory_bytes) != memory_entry["sha256"]:
        raise AssessmentError("processMemory bytes or SHA-256 differ from the accepted manifest")
    update = strict_json(update_bytes, "updateCost")
    memory = strict_json(memory_bytes, "processMemory")
    update_machine, update_episodes, series = _validate_update(update, update_entry)
    memory_machine, memory_episodes, summaries = _validate_memory(memory, memory_entry)
    coverage = [
        {"category": "partialElapsedDistributions", "status": "measured-partial",
         "evidence": "updateCost", "episodes": update_episodes, "series": series,
         "establishesCompleteCpu": False, "phaseSumsAreCpuTime": False},
        {"category": "processPeakResidentBytes", "status": "measured-whole-process",
         "evidence": "processMemory", "episodes": memory_episodes, "summaries": summaries,
         "establishesControllerHeap": False, "perSeatOrPhase": False},
        {"category": "completeControllerCpu", "status": "unmeasured"},
        {"category": "selectedControllerRetainedPayload", "status": "unmeasured"},
        {"category": "controllerHeap", "status": "unmeasured", "perSeatOrPhase": False},
        {"category": "retainedAllocations", "status": "unmeasured", "perSeatOrPhase": False},
        {"category": "allocationVolume", "status": "unmeasured", "perSeatOrPhase": False},
        {"category": "perDecisionLogicalLimitProof", "status": "not-established-by-episode-aggregates",
         "existingClausesRemainApplicable": True},
    ]
    return {
        "schemaVersion": 1,
        "scope": SCOPE,
        "manifestSha256": _digest(manifest_bytes),
        "inputs": {
            "updateCost": _bind_input("updateCost", update_entry, update_bytes, update_machine),
            "processMemory": _bind_input("processMemory", memory_entry, memory_bytes, memory_machine),
        },
        "coverage": coverage,
        "existingLimits": dict(LIMITS),
        "existingLimitClausesIndependentlyProvenByAggregates": False,
        "approvedThresholds": dict(THRESHOLDS),
        "acceptanceCriteriaApproved": False,
        "resourceAcceptance": "pending",
        "promotionEligible": False,
        "additionalProfilingMandatedByAssessment": False,
        "pendingReasons": [
            "acceptance-criteria-not-approved",
            "numeric-thresholds-not-approved",
            "qualifying-candidate-subject-not-established",
        ],
    }
