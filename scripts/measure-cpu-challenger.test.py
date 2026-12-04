#!/usr/bin/env python3
import importlib.util
import json
import subprocess
import tempfile
from pathlib import Path


HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location(
    "measure_cpu_challenger", HERE / "measure-cpu-challenger.py"
)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class FixtureRunner:
    def __init__(self, binary: Path) -> None:
        self.binary = binary
        self.commands: list[list[str]] = []

    def __call__(self, command: list[str]) -> subprocess.CompletedProcess[str]:
        self.commands.append(command)
        if command[0] == "cargo":
            artifact = {
                "reason": "compiler-artifact",
                "target": {"name": "grenadiers_server", "kind": ["lib"]},
                "profile": {"test": True},
                "executable": str(self.binary),
            }
            return subprocess.CompletedProcess(command, 0, stdout=json.dumps(artifact) + "\n")
        if command[0] == str(self.binary.resolve()):
            reports = "".join(
                MODULE.REPORT_PREFIX
                + json.dumps({
                    "caseLabel": f"smoke-{index:02}",
                    "experimentIdentity": "reference-controller-v1",
                    "shadowExact": True,
                    "replayExact": True,
                    "schedule": [{"sampledRunningUpdate": 0,
                                  "observedTick": 180, "executionTick": 181}],
                })
                + "\n"
                for index in range(1, 9)
            )
            return subprocess.CompletedProcess(
                command,
                0,
                stdout=reports + "test result: ok. 1 passed; 0 failed; 0 ignored\n",
            )
        if command == ["git", "rev-parse", "HEAD"]:
            return subprocess.CompletedProcess(command, 0, stdout="a" * 40 + "\n")
        if command == ["git", "status", "--porcelain"]:
            return subprocess.CompletedProcess(command, 0, stdout="?? owned-file\n")
        if command == ["rustc", "--version", "--verbose"]:
            return subprocess.CompletedProcess(command, 0, stdout="rustc fixture\n")
        raise AssertionError(f"unexpected command: {command}")


with tempfile.TemporaryDirectory(prefix="cpu-challenger-script-") as temporary:
    root = Path(temporary)
    binary = root / "server-test"
    binary.write_bytes(b"fixture binary")
    binary.chmod(0o755)
    output = root / "measurement.json"
    runner = FixtureRunner(binary)
    MODULE.main(["--output", str(output)], run=runner)
    measurement = json.loads(output.read_text())
    assert measurement["schemaVersion"] == 1
    assert measurement["suite"] == "smoke"
    assert measurement["source"] == {"commit": "a" * 40, "dirty": True}
    assert measurement["toolchain"] == "rustc fixture"
    assert measurement["testBinary"]["path"] == str(binary.resolve())
    assert len(measurement["testBinary"]["sha256"]) == 64
    assert len(measurement["reports"]) == 8
    assert runner.commands[0] == [
        "cargo", "test", "-p", "grenadiers-server", "--locked",
        "--features", "cpu-experiments", "--lib", "--no-run",
        "--message-format=json",
    ]
    assert runner.commands[1] == [
        str(binary.resolve()), MODULE.TEST_NAME, "--exact", "--show-output",
        "--test-threads=1",
    ]

    release_runner = FixtureRunner(binary)
    MODULE.main(["--release", "--output", str(output)], run=release_runner)
    assert "--release" in release_runner.commands[0]

try:
    MODULE.parse_test_output("test result: ok. 0 passed; 0 failed\n")
except ValueError as error:
    assert "exactly one" in str(error)
else:
    raise AssertionError("zero-test result was accepted")

try:
    MODULE.main(["--suite", "development"], run=lambda _command: None)
except SystemExit as error:
    assert error.code == 2
else:
    raise AssertionError("unimplemented development suite was accepted")
