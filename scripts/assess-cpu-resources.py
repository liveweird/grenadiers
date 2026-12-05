#!/usr/bin/env python3
"""Assess accepted CPU resource evidence without running measurement workloads."""

import argparse
import json
import os
from pathlib import Path
import sys

import cpu_resource_assessment as assessment


ROOT = Path(__file__).resolve().parent.parent
MANIFEST_PATH = ROOT / "docs/history/cpu-resource68-evidence.json"


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise assessment.AssessmentError(message)


def publish(path, report):
    path = path.resolve()
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_name(".{}.{}.tmp".format(path.name, os.getpid()))
    try:
        with temporary.open("x", encoding="utf-8") as stream:
            json.dump(report, stream, indent=2, sort_keys=True, allow_nan=False)
            stream.write("\n")
        os.link(temporary, path)
    finally:
        temporary.unlink(missing_ok=True)


def main(argv=None, *, manifest_path=MANIFEST_PATH):
    try:
        if not __debug__:
            raise assessment.AssessmentError("assessment validation requires non-optimized Python")
        parser = Parser(description=__doc__)
        parser.add_argument("--update-cost", type=Path)
        parser.add_argument("--process-memory", type=Path)
        parser.add_argument("--output", type=Path, required=True)
        args = parser.parse_args(argv)
        manifest_bytes = manifest_path.read_bytes()
        manifest = assessment.strict_json(manifest_bytes, "manifest")
        evidence = assessment._validate_manifest(manifest)
        update_path = args.update_cost or ROOT / evidence["updateCost"]["pathHint"]
        memory_path = args.process_memory or ROOT / evidence["processMemory"]["pathHint"]
        report = assessment.assess(
            manifest,
            manifest_bytes,
            update_path.read_bytes(),
            memory_path.read_bytes(),
        )
        publish(args.output, report)
        return 2
    except (assessment.AssessmentError, OSError) as error:
        print("error: {}".format(error), file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
