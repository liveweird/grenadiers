"""Fixed development catalog and validation for whole-process peak-RSS captures."""
from __future__ import annotations

import importlib.util
import json
import math
from pathlib import Path
import re
import statistics

from cpu_memory_capture import normalize_peak_rss

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location('memory_league_support', HERE / 'measure-cpu-league.py')
LEAGUE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(LEAGUE)
HARD = 'hard-v70-authentic-driver'
STANDARD = 'standard-v62-authentic-driver'
REACTIVE = 'aggressive-reactive-v2'
EPISODE_SCOPE = 'league-process-memory-episode-v1'
PREFIX = 'GRENADIERS_CPU_PROCESS_MEMORY_SUMMARY='
TEST_NAME = ('game::rooms::roster_owner::cpu_challenger::league::memory_probe_tests::'
             'isolated_process_memory_episode')
TEST_FLAGS = ['--exact', '--ignored', '--nocapture', '--test-threads=1', '--format=terse']
UPDATE_CAP = 1200
BASELINE_SHA = '15705a52a95dfeea3ed900f3a9fcd7b57dc12f24224dea458fd1a151252e9a61'
COST_FIELDS = {'authenticSubmissionCost', 'authenticProjectionCost', 'authenticObservationCost',
               'authenticServiceCost', 'authenticWorkerCost', 'laboratoryProjectionCost',
               'laboratoryControlCost', 'updateCost'}
NATIVE_COST_FIELDS = {'submissionCost', 'projectionCost', 'observationCost', 'serviceCost', 'workerCost'}
CASES = {}
for i, (arena, simulation, seat) in enumerate([(11,101,'one'), (17,211,'two'),
                                             (29,211,'one'), (31,101,'two')]):
    CASES[f'native-{i}'] = dict(focal='hard70', referenceIdentity=STANDARD, focalSeat=seat,
                                arenaSeed=arena, simulationSeed=simulation)
for i, (focal, reference, seat, arena, simulation) in enumerate([
        ('search', HARD, 'one', 11,101), ('search', HARD, 'two', 17,211),
        ('search', REACTIVE, 'one', 29,101), ('search', REACTIVE, 'two', 31,211),
        ('hard70', REACTIVE, 'one', 11,211), ('hard70', REACTIVE, 'two', 17,101)]):
    CASES[f'laboratory-{i}'] = dict(focal=focal, referenceIdentity=reference, focalSeat=seat,
                                    arenaSeed=arena, simulationSeed=simulation)


def case_for(selector):
    if selector not in CASES:
        raise ValueError('unknown fixed process-memory case')
    return dict(CASES[selector])


def schedule():
    return [dict(selector=selector, passIndex=pass_index, order=order, measured=pass_index != 0)
            for pass_index in range(6)
            for order, selector in enumerate(reversed(CASES) if pass_index and pass_index % 2 == 0
                                              else CASES)]


def strict_json(text):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError('duplicate JSON key')
            result[key] = value
        return result
    def invalid_constant(value):
        raise ValueError('non-finite JSON number: ' + value)
    return json.loads(text, object_pairs_hook=pairs, parse_constant=invalid_constant)


def parse_episode(text, selector):
    passing = re.findall(r'^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; '
                         r'\d+ filtered out; finished in [^\n]+$', text, re.MULTILINE)
    results = re.findall(r'^test result:', text, re.MULTILINE)
    payloads = [line[len(PREFIX):] for line in text.splitlines() if line.startswith(PREFIX)]
    if len(passing) != 1 or len(results) != 1 or len(payloads) != 1:
        raise ValueError('memory child must run exactly one passing test and emit one envelope')
    value = strict_json(payloads[0])
    if (not isinstance(value, dict) or set(value) != {'scope', 'selector', 'updateCap', 'costMode', 'report'}
            or value['scope'] != EPISODE_SCOPE or value['selector'] != selector
            or type(value['updateCap']) is not int or value['updateCap'] != UPDATE_CAP
            or value['costMode'] != 'disabled'):
        raise ValueError('memory child envelope drifted')
    report = value['report']
    expected = case_for(selector)
    if (not isinstance(report, dict) or any(report.get(k) != v for k,v in expected.items())
            or COST_FIELDS.intersection(report)
            or type(report.get('runningUpdates')) is not int or report['runningUpdates'] != UPDATE_CAP
            or report.get('terminal') is not False or report.get('censored') is not True
            or report.get('shadowExact') is not True or report.get('replayExact') is not True
            or report.get('pendingQueueAfterDrain') != 0 or report.get('outstandingControllers') != 0):
        raise ValueError('memory child case, cost mode or operational evidence drifted')
    LEAGUE.validate_report(report)
    return value


def untimed(value):
    if isinstance(value, dict):
        return {k: untimed(v) for k,v in value.items() if not k.endswith('Nanos')}
    if isinstance(value, list):
        return [untimed(v) for v in value]
    return value


def require_parity(current, prior, *, native):
    if native:
        excluded = NATIVE_COST_FIELDS | {'updateCost', 'measured', 'pass', 'order', 'focal', 'reference'}
        before = {k:v for k,v in prior.items() if k not in excluded}
        after = {k:current.get(k) for k in before}
        if prior.get('reference') != current.get('referenceIdentity') or prior.get('focal') != HARD:
            raise ValueError('native baseline policy identity drifted')
    else:
        before = {k:v for k,v in prior.items() if k not in COST_FIELDS}
        after = current
    if json.dumps(untimed(after), sort_keys=True, allow_nan=False) != json.dumps(
            untimed(before), sort_keys=True, allow_nan=False):
        raise ValueError('untimed report differs from the frozen v66 case')


def prior_for(baseline, selector):
    expected = case_for(selector)
    native = selector.startswith('native-')
    rows = (baseline['nativeV6']['summary']['episodes'] if native else
            [row['report'] for row in baseline['summary']['episodes']])
    matches = [row for row in rows if all(row.get(k) == v for k,v in expected.items()
                                         if not native or k not in {'focal','referenceIdentity'})]
    if len(matches) != 6:
        raise ValueError('frozen baseline lacks six repetitions of the declared case')
    return matches[0]


def validate_rows(rows, *, system):
    plan = schedule()
    if len(rows) != len(plan):
        raise ValueError('memory capture does not contain all 60 fresh-process rows')
    for row, expected in zip(rows, plan):
        if any(type(row.get(k)) is not type(v) or row.get(k) != v for k,v in expected.items()):
            raise ValueError('memory capture repetition order drifted')
        memory = row['memory']
        unit, normalized = normalize_peak_rss(memory['rawMaxRss'], system)
        command = memory.get('command')
        if (type(memory.get('pid')) is not int or memory['pid'] <= 0
                or memory.get('isolationScope') != 'fresh-exec-launcher-v1'
                or type(memory.get('launcherPid')) is not int or memory['launcherPid'] <= 0
                or memory['launcherPid'] == memory['pid']
                or not isinstance(memory.get('launcherCommand'),list)
                or not memory['launcherCommand']
                or not all(isinstance(arg,str) for arg in memory['launcherCommand'])
                or not Path(memory['launcherCommand'][0]).is_absolute()
                or type(memory.get('exitCode')) is not int or memory['exitCode'] != 0
                or type(memory.get('peakResidentBytes')) is not int
                or memory['peakResidentBytes'] != normalized or memory.get('rawMaxRssUnit') != unit
                or type(memory.get('wallSeconds')) not in (int,float)
                or not math.isfinite(memory['wallSeconds']) or memory['wallSeconds'] < 0
                or not isinstance(command,list) or command[1:] != [TEST_NAME, *TEST_FLAGS]
                or not command or not isinstance(command[0],str) or not Path(command[0]).is_absolute()):
            raise ValueError('memory child metadata is invalid')


def summarize(rows):
    return [dict(selector=selector, measuredRepetitions=5,
                 peakResidentBytes=dict(median=statistics.median(values), min=min(values), max=max(values)))
            for selector in CASES
            for values in [[row['memory']['peakResidentBytes'] for row in rows
                            if row['selector'] == selector and row['measured']]]]
