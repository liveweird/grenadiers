#!/usr/bin/env python3
"""Contract regressions for isolated CPU process-memory captures."""
import copy
import json
import contextlib
import importlib.util
import io
import os
import subprocess
import sys
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import cpu_memory_contract as C


def report(selector='laboratory-0'):
    case = C.case_for(selector)
    focal_index = ['one', 'two'].index(case['focalSeat'])
    identities = [case['referenceIdentity']] * 2
    identities[focal_index] = 'experiment-search-v1' if case['focal'] == 'search' else C.HARD
    return dict(case, caseLabel='development-laboratory-projection' if selector.startswith('laboratory-')
                else 'development-authentic-partial-cost', controllerIdentities=identities,
                runningUpdates=1200, terminal=False, censored=True, shadowExact=True,
                replayExact=True, physicalSubsetFingerprint='0123456789abcdef',
                pendingQueueAfterDrain=0, outstandingControllers=0,
                queue=dict(dequeued=1, delivered=1, cancelled=0, failed=0, dropped=0, timeNanos=4),
                sides=[dict(controllerTimeNanos=4), dict(controllerTimeNanos=5)])


def output(value=None, selector='laboratory-0'):
    envelope = dict(scope=C.EPISODE_SCOPE, selector=selector, updateCap=1200,
                    costMode='disabled', report=report(selector)) if value is None else value
    return ('running 1 test\n' + C.PREFIX + json.dumps(envelope) + '\n.\n'
            'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 900 filtered out; finished in 0.1s\n')


class ContractTests(unittest.TestCase):
    def setUp(self):
        self.validator = patch.object(C.LEAGUE, 'validate_report')
        self.validator.start()
        self.addCleanup(self.validator.stop)

    def test_catalog_and_alternating_fresh_process_schedule(self):
        self.assertEqual(len(C.CASES), 10)
        plan = C.schedule()
        self.assertEqual(len(plan), 60)
        self.assertEqual([x['selector'] for x in plan[:10]], list(C.CASES))
        self.assertEqual([x['selector'] for x in plan[20:30]], list(reversed(C.CASES)))
        self.assertEqual(sum(x['measured'] for x in plan), 50)
        for selector in ['', 'native-4', 'laboratory-6', 'native-00', ' native-0']:
            with self.assertRaises(ValueError):
                C.case_for(selector)

    def test_exact_single_passing_episode_and_envelope(self):
        result = C.parse_episode(output(), 'laboratory-0')
        self.assertEqual(result['report']['runningUpdates'], 1200)
        C.LEAGUE.validate_report.assert_called_once()
        for text in [output()+output(), output().replace(C.PREFIX, 'OTHER='),
                     output().replace('1 passed', '0 passed'), output().replace('0 failed', '1 failed'),
                     output().replace('0 ignored', '1 ignored')]:
            with self.assertRaises(ValueError):
                C.parse_episode(text, 'laboratory-0')

    def test_rejects_case_mode_cap_sidecars_and_operational_failures(self):
        original = json.loads(output().split(C.PREFIX)[1].splitlines()[0])
        mutations = [lambda e: e.update(selector='laboratory-1'),
                     lambda e: e.update(scope='other'), lambda e: e.update(updateCap=1199),
                     lambda e: e.update(costMode='enabled'), lambda e: e.update(extra=True),
                     lambda e: e['report'].update(arenaSeed=29),
                     lambda e: e['report'].update(runningUpdates=1199),
                     lambda e: e['report'].update(replayExact=False),
                     lambda e: e['report'].update(pendingQueueAfterDrain=1),
                     lambda e: e['report'].update(updateCost={}),
                     lambda e: e['report'].update(authenticWorkerCost={})]
        for mutate in mutations:
            bad = copy.deepcopy(original)
            mutate(bad)
            with self.assertRaises(ValueError):
                C.parse_episode(output(bad), 'laboratory-0')

    def test_baseline_parity_ignores_only_timing_and_declared_sidecars(self):
        current = report()
        prior = copy.deepcopy(current)
        prior['updateCost'] = {'valuesNanos': [1]}
        prior['sides'][0]['controllerTimeNanos'] = 999
        C.require_parity(current, prior, native=False)
        prior['physicalSubsetFingerprint'] = 'fedcba9876543210'
        with self.assertRaises(ValueError):
            C.require_parity(current, prior, native=False)

    def test_untimed_parity_preserves_json_numeric_types(self):
        current = report()
        prior = copy.deepcopy(current)
        prior['queue']['delivered'] = True
        with self.assertRaises(ValueError):
            C.require_parity(current, prior, native=False)

    def test_native_baseline_projection_preserves_every_available_field(self):
        current = report('native-0')
        keys = ['arenaSeed', 'simulationSeed', 'focalSeat', 'runningUpdates', 'queue',
                'shadowExact', 'replayExact', 'physicalSubsetFingerprint',
                'pendingQueueAfterDrain', 'outstandingControllers', 'terminal']
        prior = {k: copy.deepcopy(current[k]) for k in keys}
        prior.update(focal=C.HARD, reference=C.STANDARD, submissionCost={}, updateCost={})
        C.require_parity(current, prior, native=True)
        prior['queue']['delivered'] = 0
        with self.assertRaises(ValueError):
            C.require_parity(current, prior, native=True)

    def test_schedule_and_child_metadata_must_match(self):
        plan = C.schedule()
        rows = [dict(p, memory=dict(pid=100+i, launcherPid=1000+i, isolationScope='fresh-exec-launcher-v1',
                    launcherCommand=['/python','-B','/worker.py'], exitCode=0, rawMaxRss=1,
                    rawMaxRssUnit='KiB', peakResidentBytes=1024, wallSeconds=0.1,
                    command=['/frozen', C.TEST_NAME, *C.TEST_FLAGS])) for i, p in enumerate(plan)]
        C.validate_rows(rows, system='Linux')
        for mutate in [lambda r: r.pop(), lambda r: r.reverse(),
                       lambda r: r[1]['memory'].update(pid=True),
                       lambda r: r[1]['memory'].update(isolationScope='direct-spawn'),
                       lambda r: r[1]['memory'].update(launcherPid=r[1]['memory']['pid']),
                       lambda r: r[0]['memory'].update(exitCode=1),
                       lambda r: r[0]['memory'].update(peakResidentBytes=1),
                       lambda r: r[0]['memory'].update(command=['/frozen','wrong']),
                       lambda r: r[0]['memory'].update(wallSeconds=float('nan')),
                       lambda r: r[0].update(measured=True)]:
            bad = copy.deepcopy(rows)
            mutate(bad)
            with self.assertRaises(ValueError):
                C.validate_rows(bad, system='Linux')

    def test_summaries_keep_cases_separate_and_exclude_warmup(self):
        rows = [dict(p, memory=dict(peakResidentBytes=999 if not p['measured'] else 100+p['passIndex']))
                for p in C.schedule()]
        summaries = C.summarize(rows)
        self.assertEqual(len(summaries), 10)
        self.assertEqual(summaries[0]['peakResidentBytes'], dict(median=103, min=101, max=105))
        self.assertEqual(summaries[0]['measuredRepetitions'], 5)


class RunnerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        path = Path(__file__).with_name('measure-cpu-memory.py')
        spec = importlib.util.spec_from_file_location('memory_runner_tested', path)
        cls.runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.runner)

    def setUp(self):
        validator = patch.object(C.LEAGUE, 'validate_report')
        validator.start()
        self.addCleanup(validator.stop)

    def test_child_environment_does_not_inherit_measurement_injection(self):
        with patch.dict(os.environ, {'LD_PRELOAD':'bad', 'DYLD_INSERT_LIBRARIES':'bad',
                                    'RUST_TEST_THREADS':'80'}):
            env = self.runner.child_environment('native-0')
        self.assertEqual(set(env), {'PATH','LC_ALL','RUST_BACKTRACE','RUST_TEST_THREADS',
                                   'GRENADIERS_CPU_MEMORY_CASE'})
        self.assertEqual(env['RUST_TEST_THREADS'], '1')
        self.assertEqual(env['PATH'], os.defpath)

    def baseline(self):
        lab = []
        native = []
        for selector in C.CASES:
            for _ in range(6):
                value = report(selector)
                if selector.startswith('native-'):
                    keys = ['arenaSeed','simulationSeed','focalSeat','runningUpdates','queue',
                            'shadowExact','replayExact','physicalSubsetFingerprint',
                            'pendingQueueAfterDrain','outstandingControllers','terminal']
                    value = {k:value[k] for k in keys}
                    value.update(focal=C.HARD, reference=C.STANDARD, submissionCost={})
                    native.append(value)
                else:
                    lab.append(dict(report=value))
        return dict(summary=dict(episodes=lab), nativeV6=dict(summary=dict(episodes=native)))

    def test_runner_launches_every_row_separately_and_checks_raw_identity(self):
        calls = []
        def collect(command, log, *, env):
            calls.append(dict(env))
            log.write_text(output(selector=env['GRENADIERS_CPU_MEMORY_CASE']))
            launcher=log.with_suffix('.launcher.log')
            launcher.write_text('isolated launcher response')
            return dict(pid=100+len(calls),launcherPid=1000+len(calls),
                        isolationScope='fresh-exec-launcher-v1',launcherLogPath=str(launcher),
                        launcherCommand=['/python','-B','/worker.py'],exitCode=0,rawMaxRss=1,rawMaxRssUnit='KiB',
                        peakResidentBytes=1024,wallSeconds=0.1,command=list(command))
        with tempfile.TemporaryDirectory() as temporary, contextlib.redirect_stdout(io.StringIO()):
            rows = self.runner.run_episodes(Path('/frozen'),Path(temporary),self.baseline(),
                                            collector=collect,system='Linux')
            self.assertEqual(len(calls),60)
            self.assertEqual([x['GRENADIERS_CPU_MEMORY_CASE'] for x in calls],
                             [x['selector'] for x in C.schedule()])
            self.assertEqual(len(set(x['rawLog'] for x in rows)),60)
            self.runner.verify_logs(rows)
            Path(rows[0]['rawLog']).write_text('changed')
            with self.assertRaises(ValueError):
                self.runner.verify_logs(rows)

    def test_invalid_child_stops_before_another_launch(self):
        calls=[]
        def collect(command,log,*,env):
            calls.append(command)
            log.write_text(output(selector='native-1'))
            launcher=log.with_suffix('.launcher.log')
            launcher.write_text('failed isolated response')
            return dict(command=command,launcherLogPath=str(launcher))
        with tempfile.TemporaryDirectory() as temporary:
            with self.assertRaises(ValueError):
                self.runner.run_episodes(Path('/frozen'),Path(temporary),self.baseline(),
                                         collector=collect,system='Linux')
        self.assertEqual(len(calls),1)

    def test_publication_is_atomic_and_never_replaces_prior_evidence(self):
        with tempfile.TemporaryDirectory() as temporary:
            path=Path(temporary)/'measurement.json'
            self.runner.publish_artifact(path,dict(scope='test'))
            before=path.read_bytes()
            with self.assertRaises(FileExistsError):
                self.runner.publish_artifact(path,dict(scope='changed'))
            self.assertEqual(path.read_bytes(),before)
            self.assertEqual(list(Path(temporary).glob('.*.tmp')),[])
            with self.assertRaises(ValueError):
                self.runner.publish_artifact(Path(temporary)/'invalid.json',dict(value=float('nan')))
            self.assertFalse((Path(temporary)/'invalid.json').exists())

    def test_wrong_baseline_and_existing_output_fail_before_build_or_hardware(self):
        with tempfile.TemporaryDirectory() as temporary:
            output_path=Path(temporary)/'out.json'
            baseline=Path(temporary)/'baseline.json'
            baseline.write_text('{}')
            with patch.object(self.runner,'machine_identity') as machine, patch.object(
                    self.runner.M,'checked_output') as command:
                with self.assertRaises(ValueError):
                    self.runner.main(['--output',str(output_path),'--baseline',str(baseline)])
                machine.assert_not_called()
                command.assert_not_called()
                output_path.write_text('prior')
                with self.assertRaises(ValueError):
                    self.runner.main(['--output',str(output_path)])
                self.assertEqual(output_path.read_text(),'prior')

    def test_capture_code_mutation_and_optimized_python_are_rejected(self):
        with patch.dict(self.runner.FROZEN_CAPTURE_SCRIPTS, {'scripts/cpu_memory_contract.py':'bad'}):
            with self.assertRaises(ValueError):
                self.runner.require_capture_code()
        child = subprocess.run([sys.executable,'-O','-B',str(Path(__file__).with_name(
            'measure-cpu-memory.py')),'--help'],capture_output=True,text=True)
        self.assertNotEqual(child.returncode,0)
        self.assertIn('requires Python assertions',child.stderr)
        self.assertNotIn('usage:',child.stdout)


if __name__ == '__main__':
    unittest.main()
