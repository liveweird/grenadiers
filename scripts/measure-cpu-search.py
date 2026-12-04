#!/usr/bin/env python3
"""Build and retain strict opt-in CPU search measurements."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import time
from collections.abc import Sequence
from pathlib import Path
from typing import Any


ROOT = Path(__file__).resolve().parent.parent
REPORT_PREFIX = "GRENADIERS_CPU_SEARCH_REPORT="
TESTS = {
    "smoke": (
        "game::rooms::roster_owner::cpu_challenger::search_tests::"
        "cpu_challenger_search_smoke",
        8,
    ),
    "development": (
        "game::rooms::roster_owner::cpu_challenger::search_tests::"
        "cpu_challenger_search_development",
        16,
    ),
}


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


def checked_output(command: list[str]) -> str:
    completed = execute(command)
    if completed.returncode != 0:
        raise subprocess.CalledProcessError(
            completed.returncode, command, completed.stdout
        )
    return completed.stdout or ""


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def materialize_binary(source: Path, directory: Path) -> Path:
    digest = sha256(source)
    directory.mkdir(parents=True, exist_ok=True)
    copied = (directory / digest).resolve()
    if copied.exists():
        if copied.is_symlink() or not copied.is_file() or sha256(copied) != digest:
            raise ValueError("content-addressed test binary is unsafe")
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
        raise ValueError("copied test binary identity changed")
    return copied


def select_binary(output: str) -> Path:
    candidates: list[Path] = []
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        target = message.get("target")
        profile = message.get("profile")
        if (
            message.get("reason") == "compiler-artifact"
            and message.get("executable")
            and isinstance(target, dict)
            and target.get("name") == "grenadiers_server"
            and isinstance(profile, dict)
            and profile.get("test") is True
        ):
            candidates.append(Path(message["executable"]).resolve())
    if len(candidates) != 1:
        raise ValueError("Cargo did not identify exactly one server test binary")
    binary = candidates[0]
    if binary.is_symlink() or not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError("server test binary is missing or unsafe")
    return binary


def parse_reports(output: str, suite: str) -> list[dict[str, Any]]:
    if "test result: ok. 1 passed; 0 failed" not in output:
        raise ValueError("search measurement did not execute exactly one passing test")
    reports: list[dict[str, Any]] = []
    for line in output.splitlines():
        if line.startswith(REPORT_PREFIX):
            report = json.loads(line[len(REPORT_PREFIX):])
            if not isinstance(report, dict):
                raise ValueError("search report is not a JSON object")
            reports.append(report)
    expected = TESTS[suite][1]
    labels = [report.get("episode", {}).get("caseLabel") for report in reports]
    if len(reports) != expected or len(set(labels)) != expected or None in labels:
        raise ValueError(f"{suite} did not emit {expected} distinct reports")
    for report in reports:
        episode = report.get("episode", {})
        search = report.get("search", {})
        if (
            episode.get("experimentIdentity") != "experiment-search-v1"
            or episode.get("shadowExact") is not True
            or episode.get("replayExact") is not True
            or not episode.get("schedule")
            or not isinstance(search.get("planningDecisions"), int)
            or search["planningDecisions"] <= 0
            or not report.get("limitation")
        ):
            raise ValueError("search report evidence is incomplete")
    if suite == "development":
        expected_pairs = {(seed, simulation) for seed in
                          (11, 17, 23, 29, 31, 37, 41, 43)
                          for simulation in (101, 211)}
        actual_pairs = {(report["episode"]["arenaSeed"],
                         report["episode"]["simulationSeed"])
                        for report in reports}
        if actual_pairs != expected_pairs:
            raise ValueError("development map/simulation matrix drifted")
    return reports


def main(argv: Sequence[str] | None = None) -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite", choices=tuple(TESTS), default="smoke")
    parser.add_argument("--release", action="store_true")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args(argv)
    output = (args.output or ROOT / f"target/cpu-search-{args.suite}.json").resolve()

    build = ["cargo", "test", "-p", "grenadiers-server", "--locked"]
    if args.release:
        build.append("--release")
    build.extend([
        "--features", "cpu-experiments", "--lib", "--no-run",
        "--message-format=json",
    ])
    compiled = select_binary(checked_output(build))
    binary = materialize_binary(compiled, output.parent / "cpu-search-binaries")
    binary_hash = sha256(binary)
    test_name = TESTS[args.suite][0]
    command = [str(binary), test_name, "--exact", "--show-output", "--test-threads=1"]
    if args.suite == "development":
        command.append("--ignored")
    started = time.monotonic()
    reports = parse_reports(checked_output(command), args.suite)
    test_elapsed_seconds = time.monotonic() - started
    if sha256(binary) != binary_hash:
        raise ValueError("test binary changed during measurement")
    commit = checked_output(["git", "rev-parse", "HEAD"]).strip()
    if re.fullmatch(r"[0-9a-f]{40}", commit) is None:
        raise ValueError("Git source identity is invalid")
    measurement = {
        "schemaVersion": 1,
        "suite": args.suite,
        "candidate": "experiment-search-v1",
        "profile": "release" if args.release else "debug",
        "source": {
            "commit": commit,
            "dirty": bool(checked_output(["git", "status", "--porcelain"]).strip()),
        },
        "wrapper": {"path": str(Path(__file__).resolve()),
                    "sha256": sha256(Path(__file__).resolve())},
        "toolchain": {
            "cargo": checked_output(["cargo", "--version"]).strip(),
            "rustc": checked_output(["rustc", "--version", "--verbose"]).strip(),
        },
        "testBinary": {"path": str(binary), "sha256": binary_hash},
        "testName": test_name,
        "testElapsedSeconds": test_elapsed_seconds,
        "fixedAsymmetry": "seat-one human challenger versus queued Hard70 seat two",
        "coverage": "candidate-only; no rotations, opponent mix, heldout, or league claim",
        "reports": reports,
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(measurement, indent=2, sort_keys=True) + "\n")
    print(output)


if __name__ == "__main__":
    main()
