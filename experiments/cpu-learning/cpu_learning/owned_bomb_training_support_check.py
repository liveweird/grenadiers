"""Evidence contract for the first canonical training-fixture support preflight."""
from __future__ import annotations

from typing import Any

from .owned_bomb_clearance_check import (
    CONTROL_ID, GEOMETRY_PROFILE_ID, _build_report, control_contract,
)


EXPERIMENT_ID = "owned-bomb-training-support-v1"
ARENA_SEED = 80
COHORTS_SHA256 = "bc231d1f0dcde53fd775a7157af3ef28a4ee4bb827793e6f15767f109607b525"
PREREQUISITE = {
    "acceptedSource": "00f8eea95c85033ff932f3d03aa3afbaaa938fa3",
    "acceptedReportSha256": "02ea65ecf92699f3c1791bbc0d8e670ecfe583932deef16e9e3a914a46f2eed0",
    "acceptedAuditSha256": "9b10f88474796ad48ec46b8aab43047e13cd7d24c40168092723ea8cd6dcb32a",
}
SOURCE_FILES = (
    "check_owned_bomb_training_support.py",
    "check_owned_bomb_clearance.py",
    "check_owned_bomb_skill.py",
    "cpu_learning/owned_bomb_training_support_check.py",
    "cpu_learning/owned_bomb_clearance_check.py",
    "cpu_learning/owned_bomb_clearance.py",
    "cpu_learning/owned_bomb_skill_check.py",
    "cpu_learning/owned_bomb_skill_env.py",
    "cpu_learning/owned_bomb_skill.py",
    "cpu_learning/program_environment.py",
    "cpu_learning/program_transition.py",
    "cpu_learning/action_program.py",
    "cpu_learning/environment.py",
    "cpu_learning/evidence.py",
    "cpu_learning/control.py",
    "cpu_learning/budget.py",
    "cpu_learning/transport.py",
    "cpu_learning/supervision.py",
    "cpu_learning/config.py",
    "screen_programs.py",
    "cpu_learning/program_screen_metrics.py",
    "cpu_learning/program_screen_report.py",
)


def case_manifest() -> list[dict[str, Any]]:
    return [
        {"caseId": "training80-east-positive", "preludeId": "east-bomb",
         "control": "clearance-positive", "escapeProgramId": 3},
        {"caseId": "training80-east-negative", "preludeId": "east-bomb",
         "control": "idle-negative", "escapeProgramId": None},
        {"caseId": "training80-south-positive", "preludeId": "south-bomb",
         "control": "clearance-positive", "escapeProgramId": 2},
        {"caseId": "training80-south-negative", "preludeId": "south-bomb",
         "control": "idle-negative", "escapeProgramId": None},
    ]


def build_report(rows: list[dict], failures: list[dict], identity: dict) -> dict:
    return _build_report(
        rows, failures, identity, manifest=case_manifest(), arena_seed=ARENA_SEED,
        source_files=SOURCE_FILES, experiment_id=EXPERIMENT_ID,
        required_identity={"cohortsSha256": COHORTS_SHA256,
                           "prerequisite": PREREQUISITE},
        scope="fixed canonical training-map support only; no training or strength claim",
    )


def experiment_contract() -> dict[str, Any]:
    return {
        "experimentId": EXPERIMENT_ID,
        "controlId": CONTROL_ID,
        "geometryProfileId": GEOMETRY_PROFILE_ID,
        "clearanceContract": control_contract(),
        "arenaSeed": ARENA_SEED,
        "simulationSeed": 101,
        "opponentSeed": 31,
        "cohortsSha256": COHORTS_SHA256,
        "prerequisite": dict(PREREQUISITE),
    }
