"""Exercise the local bridge against real short-lived child processes."""
from __future__ import annotations

import sys
import time
import unittest

from cpu_learning.environment import ProtocolError
from cpu_learning.transport import RustEngine


class TransportTests(unittest.TestCase):
    def engine(self, program, timeout=1.0):
        engine = RustEngine([sys.executable, "-u", "-c", program], timeout=timeout)
        self.addCleanup(engine.close)
        return engine

    def test_roundtrip_ignores_harness_noise_and_matches_request_identity(self):
        engine = self.engine('''import sys,json
print("running 1 test")
for line in sys.stdin:
 request=json.loads(line)
 if request["op"]=="close": break
 print("CPU_LAB_V1 "+json.dumps({"id":request["id"],"op":request["op"],"value":42}),flush=True)
''')
        self.assertEqual(engine.exchange({"op": "reset"})["value"], 42)
        self.assertEqual(engine.exchange({"op": "step", "action": 4})["id"], 2)

    def test_wrong_identity_and_malformed_json_are_not_accepted(self):
        for response in ['{"id":99,"op":"reset"}', '{broken', '[]']:
            with self.subTest(response=response):
                engine = self.engine(f'import sys;sys.stdin.readline();print({("CPU_LAB_V1 "+response)!r},flush=True)')
                with self.assertRaises(ProtocolError):
                    engine.exchange({"op": "reset"})

    def test_graceful_close_reports_engine_verification_failure(self):
        engine = self.engine('''import sys,json
request=json.loads(sys.stdin.readline())
print("CPU_LAB_V1 "+json.dumps({"id":request["id"],"op":request["op"]}),flush=True)
sys.stdin.readline()
sys.exit(7)
''')
        engine.exchange({"op": "reset"})
        with self.assertRaises(ProtocolError):
            engine.close()

    def test_dead_process_is_reported_instead_of_waiting_for_a_sample(self):
        engine = self.engine('import sys;sys.stdin.readline();sys.exit(3)')
        with self.assertRaises(ProtocolError):
            engine.exchange({"op": "reset"})

    def test_deadline_is_bounded_and_close_reaps_blocked_engine(self):
        engine = self.engine('import time;time.sleep(30)', timeout=0.1)
        start = time.monotonic()
        with self.assertRaises(TimeoutError):
            engine.exchange({"op": "reset"})
        engine.close()
        self.assertLess(time.monotonic() - start, 3.0)
        self.assertIsNotNone(engine.process.poll())

    def test_oversized_lines_fail_closed(self):
        engine = self.engine('import sys;sys.stdin.readline();print("x"*70000,flush=True)')
        with self.assertRaises(ProtocolError):
            engine.exchange({"op": "reset"})

    def test_engine_error_is_reported_and_close_is_idempotent(self):
        engine = self.engine('''import sys,json
request=json.loads(sys.stdin.readline())
print("CPU_LAB_V1 "+json.dumps({"id":request["id"],"op":"error","error":"invalidAction"}),flush=True)
''')
        with self.assertRaisesRegex(ProtocolError, "invalidAction"):
            engine.exchange({"op": "reset"})
        engine.close()
        engine.close()
        with self.assertRaises(RuntimeError):
            engine.exchange({"op": "reset"})


if __name__ == "__main__":
    unittest.main()
