import unittest
from pathlib import Path
from unittest.mock import patch

from cpu_learning.budget import PilotBudget
from cpu_learning.control import BudgetedEnv, BudgetStop
from cpu_learning.environment import GrenadiersEnv, ProtocolError
from cpu_learning.evidence import EvidenceEnv
from cpu_learning.native_task_factory import NativeOwnedBombTaskFactory
from cpu_learning.owned_bomb_skill_env import OwnedBombSkillEnv
from cpu_learning.program_environment import ProgramEnvironment


EXPECTED_BINARY = "e4be65bd709faa81056e868b1368e5979c2a3c5c7ebf3bf5febef970dfb0d4fa"


class Process:
    def __init__(self, returncode=0):
        self.returncode = returncode


class FakeEngine:
    created = []
    broken_on_close = False
    returncode_on_close = 0
    close_errors = 0

    def __init__(self, command):
        self.command = tuple(command)
        self.closed = False
        self.broken = False
        self.process = Process(None)
        self.close_calls = 0
        type(self).created.append(self)

    def exchange(self, _command):
        raise AssertionError("factory tests must not start a native episode")

    def close(self):
        self.close_calls += 1
        if type(self).close_errors:
            type(self).close_errors -= 1
            raise RuntimeError("delegated engine close failed")
        self.closed = True
        self.broken = type(self).broken_on_close
        self.process.returncode = type(self).returncode_on_close


def budget(max_samples=20):
    return PilotBudget(
        seconds=30, max_samples=max_samples,
        clock=lambda: 0.0, wall_clock=lambda: 0.0,
    )


class FactoryTests(unittest.TestCase):
    def setUp(self):
        FakeEngine.created = []
        FakeEngine.broken_on_close = False
        FakeEngine.returncode_on_close = 0
        FakeEngine.close_errors = 0
        self.validate = patch(
            "cpu_learning.native_task_factory.validate_engine",
            return_value=(["frozen-engine"], {"binarySha256": EXPECTED_BINARY}),
        )
        self.cohorts = patch(
            "cpu_learning.native_task_factory.load_cohorts",
            return_value={"trainingMaps": [80, 83, 89], "developmentMaps": [11, 17, 23]},
        )
        self.engine = patch("cpu_learning.native_task_factory.RustEngine", FakeEngine)
        self.validate.start()
        self.cohorts.start()
        self.engine.start()
        self.addCleanup(self.validate.stop)
        self.addCleanup(self.cohorts.stop)
        self.addCleanup(self.engine.stop)

    def make_factory(self, shared_budget=None):
        return NativeOwnedBombTaskFactory(
            Path("engine"), Path("provenance.json"), shared_budget or budget()
        )

    def test_validates_before_deferred_spawn_and_builds_exact_real_wrapper_chain(self):
        shared = budget()
        factory = self.make_factory(shared)
        self.assertEqual(FakeEngine.created, [])
        child = factory("east-bomb")
        self.assertEqual(len(FakeEngine.created), 1)
        self.assertIsInstance(child.env, OwnedBombSkillEnv)
        program = child.env.program_env
        self.assertIsInstance(program, ProgramEnvironment)
        budgeted = program.inner_env
        self.assertIsInstance(budgeted, BudgetedEnv)
        self.assertIs(budgeted.budget, shared)
        evidence = budgeted.env
        self.assertIsInstance(evidence, EvidenceEnv)
        base = evidence.env
        self.assertIsInstance(base, GrenadiersEnv)
        self.assertEqual(base.arena_seeds, (80,))
        self.assertEqual(base.update_cap, 10_800)
        self.assertEqual(base.engine.case, {
            "arenaSeed": 80, "simulationSeed": 101, "opponentSeed": 31,
        })
        child.close()
        self.assertEqual(FakeEngine.created[0].close_calls, 1)

    def test_explicit_development_factory_uses_only_canonical_first_map(self):
        factory = NativeOwnedBombTaskFactory.for_development(
            Path("engine"), Path("provenance.json"), budget(),
        )
        child = factory("south-bomb")
        base = child.env.program_env.inner_env.env.env
        self.assertEqual(base.arena_seeds, (11,))
        self.assertEqual(base.engine.case, {
            "arenaSeed": 11, "simulationSeed": 101, "opponentSeed": 31,
        })
        child.close()

        with patch(
            "cpu_learning.native_task_factory.load_cohorts",
            return_value={"trainingMaps": [80], "developmentMaps": [17, 11]},
        ), self.assertRaisesRegex(ValueError, "developmentMaps"):
            NativeOwnedBombTaskFactory.for_development(
                Path("engine"), Path("provenance.json"), budget(),
            )

    def test_cumulative_accounting_includes_active_and_failed_children(self):
        factory = self.make_factory()
        self.assertEqual(factory.accounting(), {
            "reservations": 0, "primitiveExchanges": 0, "nativeRunningUpdates": 0,
            "childrenStarted": 0, "childrenFinalized": 0,
            "allChildrenFinalized": True,
        })
        child = factory("east-bomb")
        budgeted = child.env.program_env.inner_env
        evidence = budgeted.env
        budgeted.reserved = 2
        evidence.decisions = 1
        evidence.physics_updates = 3
        self.assertEqual(factory.accounting()["childrenStarted"], 1)
        self.assertEqual(factory.accounting()["reservations"], 2)
        self.assertFalse(factory.accounting()["allChildrenFinalized"])
        child.close()
        self.assertEqual(factory.accounting(), {
            "reservations": 2, "primitiveExchanges": 1, "nativeRunningUpdates": 3,
            "childrenStarted": 1, "childrenFinalized": 1,
            "allChildrenFinalized": True,
        })

        FakeEngine.broken_on_close = True
        failed = factory("south-bomb")
        failed.env.program_env.inner_env.reserved = 1
        with self.assertRaises(ProtocolError):
            failed.close()
        self.assertEqual(factory.accounting()["reservations"], 3)
        self.assertEqual(factory.accounting()["childrenStarted"], 2)
        self.assertEqual(factory.accounting()["childrenFinalized"], 1)
        self.assertFalse(factory.accounting()["allChildrenFinalized"])

    def test_invalid_cohort_or_native_identity_fails_before_launch(self):
        with patch("cpu_learning.native_task_factory.load_cohorts",
                   return_value={"trainingMaps": [81]}), self.assertRaises(ValueError):
            self.make_factory()
        with patch("cpu_learning.native_task_factory.validate_engine",
                   return_value=(["bad"], {"binarySha256": "0" * 64})), \
                self.assertRaises(ValueError):
            self.make_factory()
        self.assertEqual(FakeEngine.created, [])

    def test_one_active_child_invalid_prelude_and_clean_release(self):
        factory = self.make_factory()
        first = factory("east-bomb")
        with self.assertRaises(RuntimeError):
            factory("south-bomb")
        with self.assertRaises(ValueError):
            factory("wrong")
        self.assertEqual(len(FakeEngine.created), 1)
        first.close()
        first.close()
        second = factory("south-bomb")
        self.assertEqual(len(FakeEngine.created), 2)
        second.close()

    def test_exhausted_shared_budget_is_rejected_before_spawn(self):
        shared = budget(max_samples=1)
        shared.record_sample()
        factory = self.make_factory(shared)
        with self.assertRaises(BudgetStop):
            factory("east-bomb")
        self.assertEqual(FakeEngine.created, [])
        self.assertEqual(shared.samples, 1)

    def test_dirty_or_failed_finalization_poison_and_block_future_engine(self):
        scenarios = (
            {"broken_on_close": True},
            {"returncode_on_close": 9},
            {"close_errors": 1},
        )
        for settings in scenarios:
            with self.subTest(settings=settings):
                FakeEngine.created = []
                FakeEngine.broken_on_close = settings.get("broken_on_close", False)
                FakeEngine.returncode_on_close = settings.get("returncode_on_close", 0)
                FakeEngine.close_errors = settings.get("close_errors", 0)
                factory = self.make_factory()
                child = factory("east-bomb")
                with self.assertRaises(RuntimeError):
                    child.close()
                created = len(FakeEngine.created)
                with self.assertRaises(RuntimeError):
                    factory("south-bomb")
                self.assertEqual(len(FakeEngine.created), created)

        FakeEngine.created = []
        factory = self.make_factory()
        child = factory("east-bomb")
        child.env.close = lambda: None
        with self.assertRaises(RuntimeError):
            child.close()
        self.assertTrue(FakeEngine.created[0].closed)
        with self.assertRaises(RuntimeError):
            factory("south-bomb")

    def test_construction_failure_closes_raw_engine_and_double_failure_is_visible(self):
        factory = self.make_factory()
        with patch(
            "cpu_learning.native_task_factory.OwnedBombSkillEnv",
            side_effect=RuntimeError("skill construction failed"),
        ), self.assertRaises(RuntimeError):
            factory("east-bomb")
        self.assertTrue(FakeEngine.created[0].closed)
        self.assertEqual(factory.accounting()["childrenStarted"], 1)
        self.assertEqual(factory.accounting()["childrenFinalized"], 1)
        self.assertTrue(factory.accounting()["allChildrenFinalized"])

        FakeEngine.created = []
        factory = self.make_factory()
        with patch(
            "cpu_learning.native_task_factory._ManagedOwnedBombTask",
            side_effect=RuntimeError("managed ownership failed"),
        ), self.assertRaises(RuntimeError):
            factory("south-bomb")
        self.assertTrue(FakeEngine.created[0].closed)

        FakeEngine.created = []
        FakeEngine.close_errors = 2
        factory = self.make_factory()
        with patch(
            "cpu_learning.native_task_factory.OwnedBombSkillEnv",
            side_effect=RuntimeError("skill construction failed"),
        ), self.assertRaises(ExceptionGroup):
            factory("south-bomb")
        self.assertEqual(FakeEngine.created[0].close_calls, 2)
        with self.assertRaises(RuntimeError):
            factory("east-bomb")

    def test_cancellation_and_cleanup_failure_preserve_both_causes_and_poison(self):
        factory = self.make_factory()
        child = factory("east-bomb")
        child.env.close = lambda: (_ for _ in ()).throw(KeyboardInterrupt("cancelled"))
        FakeEngine.close_errors = 1
        with self.assertRaises(BaseExceptionGroup) as managed:
            child.close()
        self.assertEqual(
            {type(error) for error in managed.exception.exceptions},
            {KeyboardInterrupt, RuntimeError, ProtocolError},
        )
        created = len(FakeEngine.created)
        with self.assertRaises(RuntimeError):
            factory("south-bomb")
        self.assertEqual(len(FakeEngine.created), created)

        FakeEngine.created = []
        FakeEngine.close_errors = 2
        factory = self.make_factory()
        with patch(
            "cpu_learning.native_task_factory.OwnedBombSkillEnv",
            side_effect=KeyboardInterrupt("construction cancelled"),
        ), self.assertRaises(BaseExceptionGroup) as construction:
            factory("east-bomb")
        self.assertIn(KeyboardInterrupt, {
            type(error) for error in construction.exception.exceptions
        })
        self.assertGreaterEqual(sum(
            isinstance(error, RuntimeError)
            for error in construction.exception.exceptions
        ), 2)
        with self.assertRaises(RuntimeError):
            factory("south-bomb")


if __name__ == "__main__":
    unittest.main()
