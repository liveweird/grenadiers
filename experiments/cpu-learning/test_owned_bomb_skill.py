from __future__ import annotations

from dataclasses import FrozenInstanceError, fields
import unittest

import numpy as np

from cpu_learning.environment import FEATURE_SIZE
from cpu_learning.owned_bomb_skill import (
    OwnedBombFacts,
    OwnedBombSkill,
    SkillObservationError,
    SkillProgress,
    decode_own_bomb_facts,
)


OWN_PLANE = slice(975, 1170)
OWN_COUNT = 1574


def feature_frame(*, own_bombs: int = 0, own_cell: int | None = 0):
    frame = np.zeros(FEATURE_SIZE, dtype=np.float32)
    frame[OWN_COUNT] = own_bombs / 8
    if own_cell is not None:
        frame[OWN_PLANE.start + own_cell] = 1
    return frame


def observe(
    skill: OwnedBombSkill,
    updates: int,
    bombs: int,
    *,
    generation: int = 7,
    alive: bool = True,
    requested: bool = False,
    terminated: bool = False,
    truncated: bool = False,
) -> None:
    skill.observe(
        generation=generation,
        running_updates=updates,
        facts=OwnedBombFacts(bombs, alive),
        bomb_requested=requested,
        native_terminated=terminated,
        native_truncated=truncated,
    )


class OwnedBombFactsTests(unittest.TestCase):
    def test_decode_reads_the_normalized_count_and_single_living_cell(self):
        self.assertEqual(
            decode_own_bomb_facts(feature_frame(own_bombs=3, own_cell=194)),
            OwnedBombFacts(own_bombs=3, own_alive=True),
        )
        self.assertEqual(
            decode_own_bomb_facts(feature_frame(own_bombs=0, own_cell=None)),
            OwnedBombFacts(own_bombs=0, own_alive=False),
        )

    def test_decode_rejects_malformed_shape_values_quantization_and_own_plane(self):
        malformed = [
            np.zeros(FEATURE_SIZE - 1, dtype=np.float32),
            feature_frame(),
            feature_frame(),
            feature_frame(),
            feature_frame(),
            feature_frame(),
        ]
        malformed[1][12] = np.nan
        malformed[2][OWN_COUNT] = 0.2
        malformed[3][OWN_COUNT] = -0.125
        malformed[4][OWN_PLANE.start] = 0.5
        malformed[5][OWN_PLANE.start + 1] = 1

        for frame in malformed:
            with self.subTest(frame=frame):
                with self.assertRaises(SkillObservationError):
                    decode_own_bomb_facts(frame)

    def test_facts_require_exact_supported_field_types_and_are_immutable(self):
        for own_bombs, own_alive in ((True, True), (1.0, True), (-1, True), (9, True), (1, 1)):
            with self.subTest(own_bombs=own_bombs, own_alive=own_alive):
                with self.assertRaises(ValueError):
                    OwnedBombFacts(own_bombs, own_alive)

        facts = OwnedBombFacts(1, True)
        with self.assertRaises(FrozenInstanceError):
            facts.own_bombs = 0


class OwnedBombSkillTests(unittest.TestCase):
    def setUp(self):
        self.skill = OwnedBombSkill()
        self.skill.reset(7)

    def finish_zero_window(self, *, first_zero: int = 2) -> None:
        observe(self.skill, 0, 0)
        observe(self.skill, 1, 1)
        observe(self.skill, first_zero, 0)
        clock = first_zero
        while clock < first_zero + 30:
            clock += min(3, first_zero + 30 - clock)
            observe(self.skill, clock, 0)

    def test_success_requires_observed_owned_bomb_and_thirty_actual_zero_updates(self):
        observe(self.skill, 0, 0)
        for clock in range(3, 34, 3):
            observe(self.skill, clock, 0)
        self.assertFalse(self.skill.succeeded_at_boundary(completed=True))

        self.skill.reset(7)
        observe(self.skill, 0, 0)
        observe(self.skill, 1, 1)
        observe(self.skill, 3, 0)
        for clock in range(6, 33, 3):
            observe(self.skill, clock, 0)
        self.assertFalse(self.skill.succeeded_at_boundary(completed=True))
        observe(self.skill, 33, 0)
        self.assertTrue(self.skill.succeeded_at_boundary(completed=True))

    def test_success_is_queried_only_at_a_completed_macro_boundary(self):
        self.finish_zero_window()

        self.assertFalse(self.skill.succeeded_at_boundary(completed=False))
        self.assertTrue(self.skill.succeeded_at_boundary(completed=True))
        self.assertFalse(self.skill.succeeded_at_boundary(completed=False))

    def test_requests_without_a_positive_observation_never_arm_the_skill(self):
        observe(self.skill, 0, 0)
        observe(self.skill, 3, 0, requested=True)
        for clock in range(6, 36, 3):
            observe(self.skill, clock, 0)

        self.assertFalse(self.skill.progress().owned_bomb_observed)
        self.assertFalse(self.skill.succeeded_at_boundary(completed=True))

    def test_any_request_cancels_the_window_but_same_response_may_rearm(self):
        observe(self.skill, 0, 0)
        observe(self.skill, 1, 1)
        observe(self.skill, 2, 0)
        for clock in range(5, 32, 3):
            observe(self.skill, clock, 0)
        observe(self.skill, 32, 0, requested=True)
        self.assertFalse(self.skill.succeeded_at_boundary(completed=True))
        self.assertFalse(self.skill.progress().owned_bomb_observed)

        observe(self.skill, 33, 1, requested=True)
        self.assertEqual(self.skill.progress().phase, "owned")
        observe(self.skill, 34, 0)
        for clock in range(37, 65, 3):
            observe(self.skill, clock, 0)
        self.assertTrue(self.skill.succeeded_at_boundary(completed=True))

    def test_renewed_owned_count_cancels_and_restarts_the_zero_window(self):
        observe(self.skill, 0, 0)
        observe(self.skill, 1, 1)
        observe(self.skill, 2, 0)
        for clock in range(5, 30, 3):
            observe(self.skill, clock, 0)
        observe(self.skill, 30, 2)
        observe(self.skill, 31, 0)
        observe(self.skill, 34, 0)

        self.assertFalse(self.skill.succeeded_at_boundary(completed=True))
        self.assertEqual(self.skill.progress().zero_since, 31)
        for clock in range(37, 62, 3):
            observe(self.skill, clock, 0)
        self.assertTrue(self.skill.succeeded_at_boundary(completed=True))

    def test_ending_or_nonliving_fresh_views_cannot_receive_credit(self):
        for ending in ("terminated", "truncated", "dead"):
            with self.subTest(ending=ending):
                self.skill.reset(7)
                self.finish_zero_window()
                clock = self.skill.progress().last_updates + 1
                observe(
                    self.skill,
                    clock,
                    0,
                    alive=ending != "dead",
                    terminated=ending == "terminated",
                    truncated=ending == "truncated",
                )
                self.assertFalse(self.skill.succeeded_at_boundary(completed=True))

    def test_clock_generation_and_type_errors_poison_until_reset(self):
        invalid_calls = (
            lambda skill: observe(skill, 1, 0),
            lambda skill: (observe(skill, 0, 0), observe(skill, 0, 0)),
            lambda skill: (observe(skill, 0, 0), observe(skill, 4, 0)),
            lambda skill: (observe(skill, 0, 0), observe(skill, -1, 0)),
            lambda skill: observe(skill, 0, 0, generation=8),
            lambda skill: skill.observe(
                generation=7,
                running_updates=True,
                facts=OwnedBombFacts(0, True),
                bomb_requested=False,
                native_terminated=False,
                native_truncated=False,
            ),
        )
        for invalid_call in invalid_calls:
            with self.subTest(invalid_call=invalid_call):
                skill = OwnedBombSkill()
                skill.reset(7)
                with self.assertRaises(SkillObservationError):
                    invalid_call(skill)
                self.assertFalse(skill.progress().valid)
                with self.assertRaises(SkillObservationError):
                    observe(skill, 0, 0)
                skill.reset(9)
                observe(skill, 0, 0, generation=9)
                self.assertTrue(skill.progress().valid)

    def test_equal_relevant_public_histories_have_equal_outcomes(self):
        first, second = OwnedBombSkill(), OwnedBombSkill()
        for skill in (first, second):
            skill.reset(12)
            for clock, bombs in ((0, 0), (3, 1), (6, 0), (9, 0), (12, 0),
                                 (15, 0), (18, 0), (21, 0), (24, 0), (27, 0),
                                 (30, 0), (33, 0), (36, 0)):
                observe(skill, clock, bombs, generation=12)

        self.assertEqual(first.progress(), second.progress())
        self.assertEqual(
            first.succeeded_at_boundary(completed=True),
            second.succeeded_at_boundary(completed=True),
        )

    def test_progress_has_the_frozen_immutable_diagnostic_shape(self):
        progress = self.skill.progress()
        self.assertEqual(
            [item.name for item in fields(SkillProgress)],
            ["generation", "phase", "last_updates", "zero_since",
             "owned_bomb_observed", "valid", "ended"],
        )
        self.assertEqual(progress.phase, "unobserved")
        with self.assertRaises(FrozenInstanceError):
            progress.valid = False

        self.skill.reset(-2)
        observe(self.skill, 0, 0, generation=-2)
        self.assertEqual(self.skill.progress().generation, -2)


if __name__ == "__main__":
    unittest.main()
