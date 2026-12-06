from __future__ import annotations

from dataclasses import FrozenInstanceError
import json
from pathlib import Path
import unittest

from cpu_learning.action_program import ActionProgram, Movement, Segment


CASES_PATH = (
    Path(__file__).resolve().parents[2]
    / "server/src/game/rooms/roster_owner/cpu_challenger_action_program_cases.json"
)


class ActionProgramTests(unittest.TestCase):
    def test_shared_cases_compile_to_declared_primitive_actions(self):
        cases = json.loads(CASES_PATH.read_text(encoding="utf-8"))["cases"]
        movement_by_name = {movement.name.lower(): movement for movement in Movement}

        compiled = {}
        for case in cases:
            segments = tuple(
                Segment(movement_by_name[item["movement"]], item["chunks"])
                for item in case["segments"]
            )
            compiled[case["name"]] = ActionProgram(
                segments, bomb_on_start=case["bombOnStart"]
            ).compile()

        self.assertEqual(
            compiled,
            {case["name"]: tuple(case["actions"]) for case in cases},
        )
        self.assertEqual({actions[0] for actions in compiled.values()}, set(range(10)))

    def test_segment_rejects_non_movement_values(self):
        for movement in (0, 1, True, "east", None):
            with self.subTest(movement=movement):
                with self.assertRaises(ValueError):
                    Segment(movement, 1)

    def test_segment_rejects_invalid_chunk_values(self):
        for chunks in (True, False, 0, 4, -1, 1.0, 2.5, "1", None):
            with self.subTest(chunks=chunks):
                with self.assertRaises(ValueError):
                    Segment(Movement.EAST, chunks)

    def test_program_requires_one_to_three_real_segments_in_a_tuple(self):
        segment = Segment(Movement.NORTH, 1)
        invalid_collections = (
            [],
            [segment],
            (),
            (segment, segment, segment, segment),
            (segment, object()),
        )
        for segments in invalid_collections:
            with self.subTest(segments=segments):
                with self.assertRaises(ValueError):
                    ActionProgram(segments)

    def test_program_rejects_more_than_three_total_chunks(self):
        with self.assertRaises(ValueError):
            ActionProgram((Segment(Movement.EAST, 2), Segment(Movement.SOUTH, 2)))

    def test_program_requires_a_boolean_bomb_flag(self):
        segments = (Segment(Movement.WEST, 1),)
        for flag in (0, 1, "true", None, 1.0):
            with self.subTest(flag=flag):
                with self.assertRaises(ValueError):
                    ActionProgram(segments, bomb_on_start=flag)

    def test_program_and_segments_are_deeply_immutable(self):
        segment = Segment(Movement.SOUTH, 1)
        program = ActionProgram((segment,), bomb_on_start=True)

        with self.assertRaises(FrozenInstanceError):
            segment.chunks = 2
        with self.assertRaises(FrozenInstanceError):
            program.segments = (Segment(Movement.NORTH, 1),)
        with self.assertRaises(FrozenInstanceError):
            program.bomb_on_start = False

        self.assertIsInstance(program.segments, tuple)
        self.assertEqual(program.compile(), (8, 0))

    def test_compile_is_deterministic_for_equal_distinct_programs(self):
        first = ActionProgram((Segment(Movement.EAST, 2),), bomb_on_start=True)
        second = ActionProgram((Segment(Movement.EAST, 2),), bomb_on_start=True)

        self.assertIsNot(first, second)
        self.assertIsNot(first.segments[0], second.segments[0])
        self.assertEqual(first.compile(), second.compile())
        self.assertEqual(first.compile(), (7, 2, 0))


if __name__ == "__main__":
    unittest.main()
