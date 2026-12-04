#!/usr/bin/env python3
"""Strict parser regressions for measure-cpu-search.py."""
import importlib.util
import json
import tempfile
from pathlib import Path


HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location(
    "measure_cpu_search", HERE / "measure-cpu-search.py"
)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


def report(label: str) -> str:
    value = {
        "episode": {
            "caseLabel": label,
            "experimentIdentity": "experiment-search-v1",
            "shadowExact": True,
            "replayExact": True,
            "schedule": [{"observedTick": 180, "executionTick": 181}],
        },
        "search": {"planningDecisions": 1},
        "limitation": "known pickup limitation",
    }
    return MODULE.REPORT_PREFIX + json.dumps(value)


def output(labels: list[str], passed: int = 1) -> str:
    lines = [report(label) for label in labels]
    lines.append(f"test result: ok. {passed} passed; 0 failed")
    return "\n".join(lines)


labels = [f"smoke-{index:02}" for index in range(1, 9)]
assert len(MODULE.parse_reports(output(labels), "smoke")) == 8

for invalid, expected in [
    (output(labels, passed=0), "exactly one"),
    (output(labels[:-1]), "8 distinct reports"),
    (output(labels[:-1] + [labels[-2]]), "8 distinct reports"),
]:
    try:
        MODULE.parse_reports(invalid, "smoke")
    except ValueError as error:
        assert expected in str(error), error
    else:
        raise AssertionError(f"invalid measurement was accepted: {expected}")

with tempfile.TemporaryDirectory(prefix="cpu-search-binary-") as temporary:
    root = Path(temporary)
    source = root / "source-test-binary"
    source.write_bytes(b"immutable fixture")
    source.chmod(0o755)
    copied = MODULE.materialize_binary(source, root / "copies")
    assert copied != source
    assert copied.read_bytes() == source.read_bytes()
    assert copied.stat().st_mode & 0o222 == 0
    assert copied.name == MODULE.sha256(source)
