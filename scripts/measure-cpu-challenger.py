#!/usr/bin/env python3
"""Build and retain the opt-in CPU challenger smoke measurement."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
from collections.abc import Callable, Sequence
from pathlib import Path
from typing import Any


ROOT = Path(__file__).resolve().parent.parent
TEST_NAME = "game::rooms::roster_owner::cpu_challenger::tests::cpu_challenger_smoke"
REPORT_PREFIX = "GRENADIERS_CPU_CHALLENGER_REPORT="
Run = Callable[[list[str]], subprocess.CompletedProcess[str]]


def execute(command: list[str]) -> subprocess.CompletedProcess[str]:
    print("+", " ".join(command), flush=True)
    return subprocess.run(
        command,
        cwd=ROOT,
        check=True,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )


def select_binary(output: str) -> Path:
    candidates: list[Path] = []
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if message.get("reason") != "compiler-artifact" or not message.get("executable"):
            continue
        target, profile = message.get("target"), message.get("profile")
        if isinstance(target, dict) and isinstance(profile, dict) \
                and target.get("name") == "grenadiers_server" \
                and profile.get("test") is True:
            candidates.append(Path(message["executable"]).resolve())
    if len(candidates) != 1:
        raise ValueError("Cargo did not identify exactly one server test binary")
    binary = candidates[0]
    if binary.is_symlink() or not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError("server test binary is missing or unsafe")
    return binary


def parse_test_output(output: str) -> list[dict[str, Any]]:
    if "test result: ok. 1 passed; 0 failed" not in output:
        raise ValueError("challenger smoke did not execute exactly one passing test")
    reports = [
        json.loads(line[len(REPORT_PREFIX):])
        for line in output.splitlines()
        if line.startswith(REPORT_PREFIX)
    ]
    labels = [report.get("caseLabel") for report in reports]
    if len(reports) != 8 or len(set(labels)) != 8:
        raise ValueError("challenger smoke did not emit eight distinct reports")
    for report in reports:
        schedule = report.get("schedule")
        if report.get("shadowExact") is not True or report.get("replayExact") is not True \
                or not isinstance(schedule, list) or not schedule:
            raise ValueError("challenger report evidence is incomplete")
    return reports


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def checked_output(run: Run, command: list[str]) -> str:
    completed = run(command)
    if completed.returncode != 0:
        raise subprocess.CalledProcessError(completed.returncode, command, completed.stdout)
    return completed.stdout or ""


def main(argv: Sequence[str] | None = None, *, run: Run = execute) -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--release", action="store_true")
    parser.add_argument(
        "--output",
        type=Path,
        default=ROOT / "target/cpu-challenger-smoke.json",
    )
    args = parser.parse_args(argv)

    build = ["cargo", "test", "-p", "grenadiers-server", "--locked"]
    if args.release:
        build.append("--release")
    build.extend([
        "--features", "cpu-experiments", "--lib", "--no-run",
        "--message-format=json",
    ])
    binary = select_binary(checked_output(run, build))
    test_output = checked_output(run, [
        str(binary), TEST_NAME, "--exact", "--show-output", "--test-threads=1",
    ])
    reports = parse_test_output(test_output)
    commit = checked_output(run, ["git", "rev-parse", "HEAD"]).strip()
    if re.fullmatch(r"[0-9a-f]{40}", commit) is None:
        raise ValueError("Git source identity is invalid")
    dirty = bool(checked_output(run, ["git", "status", "--porcelain"]).strip())
    toolchain = checked_output(run, ["rustc", "--version", "--verbose"]).strip()
    measurement = {
        "schemaVersion": 1,
        "suite": "smoke",
        "profile": "release" if args.release else "debug",
        "source": {"commit": commit, "dirty": dirty},
        "toolchain": toolchain,
        "testBinary": {"path": str(binary), "sha256": sha256(binary)},
        "testName": TEST_NAME,
        "reports": reports,
    }
    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(measurement, indent=2, sort_keys=True) + "\n")
    print(output)


if __name__ == "__main__":
    main()
