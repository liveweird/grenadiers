from __future__ import annotations

import unittest

from check_owned_bomb_skill import (
    EXPECTED_BINARY_SHA256,
    SOURCE_FILES,
    build_report,
    case_manifest,
    failure_record,
)


def checker_trace(count: int) -> list[dict]:
    return [{
        "generation": 0, "action": 0,
        "runningUpdates": 3 * (index + 1),
        "physicalTick": 183 + 3 * index, "elapsedUpdates": 3,
        "ownBombs": int(index < 30), "ownAlive": True,
        "requestedBomb": False, "nativeTerminated": False,
        "nativeTruncated": False, "ownX": 1536.0, "ownY": 1536.0,
    } for index in range(count)]


def valid_identity() -> dict:
    return {
        "nativeEngine": {
            "acceptedBinarySha256": EXPECTED_BINARY_SHA256,
            "provenanceSha256": "b" * 64,
        },
        "pythonSources": {name: "a" * 64 for name in SOURCE_FILES},
    }


def checker_policy_steps(positive: bool) -> list[dict]:
    count = 3 if positive else 24
    steps = []
    for index in range(1, count + 1):
        succeeded = positive and index == count
        progress = {
            "generation": 0, "phase": "zero-window", "last_updates": 72 + 12 * index,
            "zero_since": 75, "owned_bomb_observed": True,
            "valid": True, "ended": False,
        }
        steps.append({
            "action": 0,
            "reward": 0.995 ** 3 if succeeded else 0.0,
            "returnedTerminated": succeeded,
            "returnedTruncated": False,
            "taskTerminated": succeeded,
            "taskSucceeded": succeeded,
            "taskOutcome": "success" if succeeded else None,
            "rawTaskReward": 1.0 if succeeded else 0.0,
            "nativeTerminated": False,
            "nativeTruncated": False,
            "nativeOutcome": None,
            "nativeRunningUpdates": 72 + 12 * index,
            "nativePhysicalTick": 180 + 72 + 12 * index,
            "policyElapsedUpdates": 12 * index,
            "observerProgress": progress,
        })
    return steps


def valid_rows() -> list[dict]:
    rows = []
    for case in case_manifest():
        positive = case["control"] == "positive"
        exchanges = 36 if positive else 120
        updates = 108 if positive else 360
        policy_steps = checker_policy_steps(positive)
        final = policy_steps[-1]
        rows.append({
            **case,
            "arenaSeed": 11, "simulationSeed": 101, "opponentSeed": 31,
            "updateCap": 10_800, "nativeUpdates": updates,
            "primitiveExchanges": exchanges, "reservations": exchanges,
            "taskSucceeded": positive,
            "taskOutcome": "success" if positive else None,
            "taskTerminated": final["taskTerminated"],
            "rawTaskReward": final["rawTaskReward"],
            "reward": final["reward"],
            "policyElapsedUpdates": final["policyElapsedUpdates"],
            "observerProgress": final["observerProgress"],
            "nativeOutcome": None, "nativeTerminated": False,
            "nativeTruncated": False, "targetCellEntered": positive,
            "ownBombLifecycleWitnessed": positive, "ownAlive": True,
            "nativeFinalized": True,
            "nativeFinalization": {
                "closed": True, "broken": False, "returncode": 0,
            },
            "prefixWitness": {
                "preludeId": case["preludeId"],
                "expectedBombCell": [2, 1] if case["preludeId"] == "east-bomb" else [1, 2],
                "actualBombValue": 0.75,
            },
            "initialPublicFacts": {
                "generation": 0, "runningUpdates": 0, "physicalTick": 180,
                "ownBombs": 0, "ownAlive": True,
                "ownX": 1536.0, "ownY": 1536.0,
            },
            "publicTrace": checker_trace(exchanges),
            "engineEvidence": {
                "decisions": exchanges, "physicsUpdates": updates, "resets": 1,
                "wins": 0, "losses": 0, "draws": 0, "censored": 0,
                "bombRequests": 1,
            },
            "policySteps": policy_steps,
        })
    return rows


class OwnedBombCheckerTests(unittest.TestCase):
    def test_manifest_has_exactly_four_fixed_mirrored_controls(self):
        self.assertEqual(case_manifest(), [
            {"caseId": "east-bomb-positive", "preludeId": "east-bomb",
             "control": "positive", "escapeProgramId": 3, "targetCell": [1, 2]},
            {"caseId": "east-bomb-negative", "preludeId": "east-bomb",
             "control": "negative", "escapeProgramId": None, "targetCell": None},
            {"caseId": "south-bomb-positive", "preludeId": "south-bomb",
             "control": "positive", "escapeProgramId": 2, "targetCell": [2, 1]},
            {"caseId": "south-bomb-negative", "preludeId": "south-bomb",
             "control": "negative", "escapeProgramId": None, "targetCell": None},
        ])

    def test_report_accepts_only_complete_publicly_verified_four_case_evidence(self):
        rows = valid_rows()
        identity = valid_identity()
        self.assertTrue(build_report(rows, [], identity)["complete"])

        for mutation in (
            "missing", "success", "target", "budget", "finalize", "native",
            "trace", "clock", "evidence", "policy", "reward", "observer",
            "flags", "prefix", "hash", "identity",
        ):
            damaged = [dict(row) for row in rows]
            damaged_identity = identity
            if mutation == "missing":
                damaged.pop()
            elif mutation == "success":
                damaged[1]["taskSucceeded"] = True
            elif mutation == "target":
                damaged[0]["targetCellEntered"] = False
            elif mutation == "budget":
                damaged[0]["nativeUpdates"] = 361
            elif mutation == "finalize":
                damaged[0]["nativeFinalized"] = False
            elif mutation == "native":
                damaged[1]["nativeOutcome"] = "loss"
            elif mutation == "trace":
                damaged[0]["publicTrace"] = [{}]
            elif mutation == "clock":
                damaged[0]["publicTrace"] = list(damaged[0]["publicTrace"])
                damaged[0]["publicTrace"][0] = {
                    **damaged[0]["publicTrace"][0], "runningUpdates": "3",
                }
            elif mutation == "evidence":
                damaged[0]["engineEvidence"] = {"resets": 1}
            elif mutation == "policy":
                damaged[0].pop("policySteps")
            elif mutation == "reward":
                damaged[0].pop("reward")
            elif mutation == "observer":
                damaged[0]["policySteps"] = list(damaged[0]["policySteps"])
                damaged[0]["policySteps"][-1] = {
                    **damaged[0]["policySteps"][-1], "observerProgress": {},
                }
            elif mutation == "flags":
                damaged[0]["policySteps"] = list(damaged[0]["policySteps"])
                damaged[0]["policySteps"][-1] = {
                    **damaged[0]["policySteps"][-1], "returnedTerminated": False,
                }
            elif mutation == "prefix":
                damaged[0]["prefixWitness"] = {
                    **damaged[0]["prefixWitness"], "actualBombValue": 0.0,
                }
            elif mutation == "hash":
                damaged_identity = {
                    **identity,
                    "nativeEngine": {**identity["nativeEngine"],
                                     "acceptedBinarySha256": "0" * 64},
                }
            else:
                damaged_identity = {}
            with self.subTest(mutation=mutation):
                self.assertFalse(build_report(damaged, [], damaged_identity)["complete"])

    def test_loss_reward_is_exact_and_early_censor_is_never_complete(self):
        loss_rows = valid_rows()
        loss = loss_rows[1]
        loss_step = {
            **loss["policySteps"][-1],
            "reward": -(0.995 ** 3),
            "returnedTerminated": True,
            "taskTerminated": True,
            "taskOutcome": "nativeLoss",
            "rawTaskReward": -1.0,
            "nativeTerminated": True,
            "nativeOutcome": "loss",
            "observerProgress": {
                **loss["policySteps"][-1]["observerProgress"],
                "phase": "ended", "owned_bomb_observed": False, "ended": True,
            },
        }
        loss["policySteps"] = [*loss["policySteps"][:-1], loss_step]
        loss.update({
            "reward": loss_step["reward"], "taskTerminated": True,
            "taskOutcome": "nativeLoss", "rawTaskReward": -1.0,
            "nativeTerminated": True, "nativeOutcome": "loss",
            "observerProgress": loss_step["observerProgress"],
            "engineEvidence": {**loss["engineEvidence"], "losses": 1},
        })
        loss["publicTrace"] = list(loss["publicTrace"])
        loss["publicTrace"][-1] = {
            **loss["publicTrace"][-1], "nativeTerminated": True,
        }
        self.assertTrue(build_report(loss_rows, [], valid_identity())["complete"])

        wrong_loss = [dict(row) for row in loss_rows]
        wrong_loss[1]["policySteps"] = list(wrong_loss[1]["policySteps"])
        wrong_loss[1]["policySteps"][-1] = {
            **wrong_loss[1]["policySteps"][-1], "reward": -0.5,
        }
        wrong_loss[1]["reward"] = -0.5
        self.assertFalse(build_report(wrong_loss, [], valid_identity())["complete"])

        censored = valid_rows()
        row = censored[1]
        final = {
            **row["policySteps"][-1], "returnedTruncated": True,
            "nativeTruncated": True, "taskOutcome": "censored",
        }
        row["policySteps"] = [*row["policySteps"][:-1], final]
        row.update({
            "nativeTruncated": True, "taskOutcome": "censored",
            "engineEvidence": {**row["engineEvidence"], "censored": 1},
        })
        row["publicTrace"] = list(row["publicTrace"])
        row["publicTrace"][-1] = {
            **row["publicTrace"][-1], "nativeTruncated": True,
        }
        self.assertFalse(build_report(censored, [], valid_identity())["complete"])

    def test_failure_record_merges_reset_diagnostics_and_structured_finalization(self):
        diagnostics = {
            "initialPublicFacts": {"runningUpdates": 0, "ownAlive": True},
            "publicTrace": [{"runningUpdates": 3}, {"runningUpdates": 6}],
            "prefixWitness": {
                "preludeId": "east-bomb", "expectedBombCell": [2, 1],
                "actualBombValue": 0.0,
            },
        }
        finalization = {"closed": True, "broken": False, "returncode": 9}

        failure = failure_record(
            "east-bomb-positive",
            RuntimeError("prefix rejected"),
            None,
            [],
            diagnostics,
            finalization,
        )

        self.assertEqual(failure["initialPublicFacts"], diagnostics["initialPublicFacts"])
        self.assertEqual(failure["publicTrace"], diagnostics["publicTrace"])
        self.assertEqual(failure["prefixWitness"], diagnostics["prefixWitness"])
        self.assertEqual(failure["nativeFinalization"], finalization)


if __name__ == "__main__":
    unittest.main()
