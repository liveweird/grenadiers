import copy
import unittest

import numpy as np

from cpu_learning.owned_bomb_clearance import ClearanceController, decision_evidence
from cpu_learning.owned_bomb_clearance_check import (
    CONTROL_ID, GEOMETRY_PROFILE_ID, SOURCE_FILES, build_report, case_manifest,
    control_contract,
)
from test_owned_bomb_clearance import history
from test_owned_bomb_skill_check import valid_identity as old_identity
from test_owned_bomb_skill_check import valid_rows as old_rows


def identity():
    value = old_identity()
    value.update({
        "pythonSources": {name: "a" * 64 for name in SOURCE_FILES},
        "fixedCases": case_manifest(),
        "controlId": CONTROL_ID,
        "geometryProfileId": GEOMETRY_PROFILE_ID,
        "contract": control_contract(),
    })
    return value


def rows():
    values = old_rows()
    for row, case in zip(values, case_manifest()):
        row.update(case)
        row.update({"controlId": CONTROL_ID, "geometryProfileId": GEOMETRY_PROFILE_ID})
        positive = case["control"] == "clearance-positive"
        controller = ClearanceController(case["preludeId"], positive=positive)
        boundary = controller.reset(
            history(1536, 2368) if case["preludeId"] == "east-bomb"
            else history(2368, 1536), 72,
        )
        evidence = [decision_evidence(boundary)]
        # Existing fixture has one or two policy steps. Add genuine 12-update boundaries.
        while len(evidence) <= len(row["policySteps"]):
            update = 72 + 12 * len(evidence)
            evidence.append(decision_evidence(controller.advance(
                history(1536, 2368) if case["preludeId"] == "east-bomb"
                else history(2368, 1536), update, native_ending=False,
            )))
        for index, item in enumerate(evidence):
            if index < len(row["policySteps"]):
                row["policySteps"][index]["action"] = item["action"]
            trace_item = next(
                entry for entry in row["publicTrace"]
                if entry["runningUpdates"] == item["native_running_updates"]
            )
            trace_item["ownX"] = item["normalized_x"] * 15 * 1024
            trace_item["ownY"] = item["normalized_y"] * 13 * 1024
        row["clearanceBoundaries"] = evidence
        row["clearanceWitnessed"] = positive
    return values


class ClearanceReportTests(unittest.TestCase):
    def test_manifest_freezes_new_identity_and_four_case_order(self):
        self.assertEqual(CONTROL_ID, "owned-bomb-clearance-control-v1")
        self.assertEqual(GEOMETRY_PROFILE_ID, "m1-public-footprint-v1")
        self.assertEqual([case["caseId"] for case in case_manifest()], [
            "east-clearance-positive", "east-clearance-negative",
            "south-clearance-positive", "south-clearance-negative",
        ])
        self.assertEqual(control_contract(), {
            "objectiveId": "owned-bomb-survival-v1",
            "preludeIds": ["east-bomb", "south-bomb"],
            "historyId": "program12-history-v1", "actionSpaceId": "program12-v1",
            "observationAbi": {
                "featureVersion": 1, "baseFeatures": 1576,
                "inputFeatures": 3177, "actions": 25,
            },
            "temporalTaskReward": {
                "primitiveGamma": 0.995, "successPrimitiveOffset": 3,
                "nativeLoss": "negative gamma^actual-terminal-primitive-offset",
                "interruption": 0.0, "censor": 0.0,
            },
            "geometry": {
                "cellSize": 1024, "halfFootprint": 320,
                "boardColumns": 15, "boardRows": 13,
            },
        })

    def test_report_requires_auditable_clearance_geometry_and_decisions(self):
        valid = rows()
        self.assertTrue(build_report(valid, [], identity())["complete"])
        mutations = []
        for key, value in (
            ("clearance_margin", -1), ("observed_own_cell", [9, 9]),
            ("action", 3), ("escape_count", 4), ("clearance_witnessed", False),
        ):
            damaged = copy.deepcopy(valid)
            damaged[0]["clearanceBoundaries"][0][key] = value
            mutations.append((key, damaged))
        for name, damaged in mutations:
            with self.subTest(name=name):
                self.assertFalse(build_report(damaged, [], identity())["complete"])
        invented = copy.deepcopy(valid)
        boundary = invented[0]["clearanceBoundaries"][0]
        boundary.update({
            "normalized_y": float(np.float32(2400) / np.float32(13 * 1024)),
            "y": 2400, "observed_own_cell": [1, 2], "clearance_margin": 32,
        })
        self.assertFalse(build_report(invented, [], identity())["complete"])

    def test_report_rejects_self_consistent_corridor_departure_before_later_clearance(self):
        damaged = rows()
        row = damaged[0]
        first = row["clearanceBoundaries"][0]
        normalized_x = float(np.float32(1343) / np.float32(15 * 1024))
        first.update({
            "action": 3, "decision": "escape", "escape_count": 1,
            "clearance_witnessed": False, "normalized_x": normalized_x,
            "x": 1343, "observed_own_cell": [1, 2],
            "corridor_low_margin": -1, "corridor_high_margin": 385,
            "clear": False,
        })
        row["policySteps"][0]["action"] = 3
        trace_item = next(
            item for item in row["publicTrace"] if item["runningUpdates"] == 72
        )
        trace_item["ownX"] = normalized_x * 15 * 1024
        for boundary in row["clearanceBoundaries"][1:]:
            boundary["escape_count"] = 1
            boundary["clearance_witnessed"] = True
        self.assertFalse(build_report(damaged, [], identity())["complete"])

    def test_report_rejects_old_identity_failures_and_false_negative_credit(self):
        valid = rows()
        stale = identity()
        stale["controlId"] = "owned-bomb-control-v74"
        negative_credit = copy.deepcopy(valid)
        negative_credit[1]["taskSucceeded"] = True
        for name, candidate_rows, failures, candidate_identity in (
            ("identity", valid, [], stale),
            ("failure", valid, [{"error": "stopped"}], identity()),
            ("negative", negative_credit, [], identity()),
        ):
            with self.subTest(name=name):
                self.assertFalse(build_report(
                    candidate_rows, failures, candidate_identity
                )["complete"])


if __name__ == "__main__":
    unittest.main()
