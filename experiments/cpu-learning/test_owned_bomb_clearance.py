import unittest

import numpy as np

from cpu_learning.environment import ProtocolError
from cpu_learning.owned_bomb_clearance import ClearanceController, decode_clearance


def history(x: int, y: int, *, alive=True) -> np.ndarray:
    frame = np.zeros(1576, dtype=np.float32)
    frame[1560] = np.float32(x) / np.float32(15 * 1024)
    frame[1561] = np.float32(y) / np.float32(13 * 1024)
    if alive:
        frame[975 + (y // 1024) * 15 + x // 1024] = 1
    return np.concatenate((frame, frame, np.zeros(25, dtype=np.float32)))


class ClearanceDecoderTests(unittest.TestCase):
    def test_every_integer_coordinate_round_trips_under_frozen_float32_encoder(self):
        for x in range(320, 15 * 1024 - 319):
            self.assertEqual(decode_clearance(history(x, 1536), "south-bomb").x, x)
        for y in range(320, 13 * 1024 - 319):
            self.assertEqual(decode_clearance(history(1536, y), "east-bomb").y, y)

    def test_tangency_retained_endpoint_and_mirrors(self):
        self.assertFalse(decode_clearance(history(1536, 2292), "east-bomb").clear)
        self.assertFalse(decode_clearance(history(1536, 2367), "east-bomb").clear)
        self.assertTrue(decode_clearance(history(1536, 2368), "east-bomb").clear)
        self.assertFalse(decode_clearance(history(2292, 1536), "south-bomb").clear)
        self.assertFalse(decode_clearance(history(2367, 1536), "south-bomb").clear)
        self.assertTrue(decode_clearance(history(2368, 1536), "south-bomb").clear)

    def test_corridor_boundaries_are_inclusive(self):
        for orthogonal in (1344, 1728):
            self.assertTrue(decode_clearance(history(orthogonal, 2368), "east-bomb").clear)
            self.assertTrue(decode_clearance(history(2368, orthogonal), "south-bomb").clear)
        for orthogonal in (1343, 1729):
            self.assertFalse(decode_clearance(history(orthogonal, 2368), "east-bomb").clear)
            self.assertFalse(decode_clearance(history(2368, orthogonal), "south-bomb").clear)

    def test_rejects_malformed_quantization_body_plane_and_history(self):
        malformed = history(1536, 2368)
        malformed[1576 + 1560] = np.nextafter(
            malformed[1576 + 1560], np.float32(1), dtype=np.float32
        )
        wrong_plane = history(1536, 2368)
        wrong_plane[1576 + 975:1576 + 1170] = 0
        wrong_plane[1576 + 975 + 1 * 15 + 1] = 1
        cases = (
            malformed, history(319, 1536), history(1536, 13 * 1024 - 319),
            wrong_plane, np.zeros(3176), np.full(3177, np.nan),
        )
        for index, value in enumerate(cases):
            with self.subTest(index=index), self.assertRaises(ProtocolError):
                decode_clearance(value, "east-bomb")

    def test_only_current_history_half_governs_clearance_and_validation(self):
        previous_unclear = history(1536, 1536)[:1576]
        current_clear = history(1536, 2368)[1576:3152]
        combined = np.concatenate((
            previous_unclear, current_clear, np.zeros(25, dtype=np.float32),
        ))
        self.assertTrue(decode_clearance(combined, "east-bomb").clear)

        malformed_current = current_clear.copy()
        malformed_current[975:1170] = 0
        malformed = np.concatenate((
            history(1536, 2368)[:1576], malformed_current,
            np.zeros(25, dtype=np.float32),
        ))
        with self.assertRaises(ProtocolError):
            decode_clearance(malformed, "east-bomb")


class ClearanceControllerTests(unittest.TestCase):
    def test_positive_controller_escapes_until_clear_then_idles(self):
        controller = ClearanceController("east-bomb", positive=True)
        decisions = [controller.reset(history(1536, 1536), 72)]
        decisions.append(controller.advance(history(1536, 1900), 84, native_ending=False))
        decisions.append(controller.advance(history(1536, 2292), 96, native_ending=False))
        decisions.append(controller.advance(history(1536, 2368), 108, native_ending=False))
        self.assertEqual([item.action for item in decisions], [3, 3, 3, 0])
        self.assertEqual([item.escape_count for item in decisions], [1, 2, 3, 3])
        self.assertTrue(decisions[-1].clearance.clear)

    def test_three_failed_escapes_stop_without_requesting_a_fourth(self):
        controller = ClearanceController("south-bomb", positive=True)
        controller.reset(history(1536, 1536), 72)
        controller.advance(history(1800, 1536), 84, native_ending=False)
        controller.advance(history(2292, 1536), 96, native_ending=False)
        with self.assertRaises(ProtocolError):
            controller.advance(history(2292, 1536), 108, native_ending=False)
        self.assertEqual(controller.escape_count, 3)

    def test_lost_clearance_ending_and_nonfull_boundaries_fail_closed(self):
        controller = ClearanceController("east-bomb", positive=True)
        controller.reset(history(1536, 2368), 72)
        with self.assertRaises(ProtocolError):
            controller.advance(history(1536, 2367), 84, native_ending=False)
        for ending, updates in ((True, 84), (False, 81)):
            controller = ClearanceController("east-bomb", positive=True)
            controller.reset(history(1536, 1536), 72)
            with self.subTest(ending=ending, updates=updates), self.assertRaises(ProtocolError):
                controller.advance(history(1536, 1900), updates, native_ending=ending)

    def test_controller_rejects_corridor_departure_before_dispatch(self):
        controller = ClearanceController("east-bomb", positive=True)
        with self.assertRaises(ProtocolError):
            controller.reset(history(1343, 1536), 72)

    def test_negative_controller_always_idles_without_escape_credit(self):
        controller = ClearanceController("south-bomb", positive=False)
        first = controller.reset(history(1536, 1536), 72)
        second = controller.advance(history(2368, 1536), 84, native_ending=False)
        self.assertEqual((first.action, second.action), (0, 0))
        self.assertEqual(controller.escape_count, 0)
        self.assertFalse(first.clearance_witnessed)


if __name__ == "__main__":
    unittest.main()
