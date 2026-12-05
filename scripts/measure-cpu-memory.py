#!/usr/bin/env python3
"""Freeze isolated whole-process peak RSS for the fixed development CPU cases."""
if not __debug__:
    raise RuntimeError('memory measurement validation requires Python assertions; disable optimization')

import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
CAPTURE_FILES = [ROOT / 'scripts' / name for name in [
    'measure-cpu-memory.py', 'cpu_memory_capture.py', 'cpu_memory_contract.py',
    'cpu_memory_isolation.py', 'cpu_memory_isolation.test.py',
    'measure-cpu-memory.test.py', 'cpu_memory_capture.test.py', 'measure-cpu-league.py',
    'cpu_league_contract.py', 'cpu_league_programs.py', 'cpu_league_waits.py']]
FROZEN_CAPTURE_SCRIPTS = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest()
                          for p in CAPTURE_FILES}

import cpu_memory_contract as C
from cpu_memory_capture import normalize_peak_rss
from cpu_memory_isolation import capture_isolated_child

M = C.LEAGUE
SCOPE = 'league-process-peak-rss-v1'
SHARED_TARGET = ROOT / 'target/cpu-occupied48-cargo'


def require_capture_code():
    current = {str(p.relative_to(ROOT)): M.sha256(p) for p in CAPTURE_FILES}
    if current != FROZEN_CAPTURE_SCRIPTS:
        raise ValueError('capture or validation code changed during measurement')


require_capture_code()


def machine_identity():
    system = platform.system()
    normalize_peak_rss(1, system)
    if system == 'Darwin':
        model = subprocess.check_output(['/usr/sbin/sysctl', '-n', 'machdep.cpu.brand_string'],
                                        text=True).strip()
    else:
        entries = [line.split(':',1) for line in Path('/proc/cpuinfo').read_text().splitlines()
                   if ':' in line]
        model = next((v.strip() for k,v in entries if k.strip() in {'model name','Hardware','cpu model'}), '')
    if not model:
        raise ValueError('CPU hardware identity is required')
    return dict(system=system, platform=platform.platform(), kernel=platform.release(),
                architecture=platform.machine(), logicalCpus=os.cpu_count(), cpuModel=model,
                pageSizeBytes=os.sysconf('SC_PAGE_SIZE'))


def child_environment(selector):
    C.case_for(selector)
    return dict(PATH=os.defpath, LC_ALL='C', RUST_BACKTRACE='0', RUST_TEST_THREADS='1',
                GRENADIERS_CPU_MEMORY_CASE=selector)


def run_episodes(binary, raw_directory, baseline, *, collector=None, system=None):
    collector = capture_isolated_child if collector is None else collector
    system = platform.system() if system is None else system
    command = [str(binary), C.TEST_NAME, *C.TEST_FLAGS]
    rows = []
    for plan in C.schedule():
        selector = plan['selector']
        log = raw_directory / f"pass-{plan['passIndex']}-{plan['order']:02d}-{selector}.log"
        environment = child_environment(selector)
        memory = collector(command, log, env=environment)
        memory['launcherLogSha256'] = M.sha256(Path(memory['launcherLogPath']))
        if memory.get('command') != command:
            raise ValueError('child command identity changed')
        envelope = C.parse_episode(log.read_text(), selector)
        C.require_parity(envelope['report'], C.prior_for(baseline, selector),
                         native=selector.startswith('native-'))
        rows.append(dict(plan, memory=memory, environment=environment,
                         rawLog=str(log), rawLogSha256=M.sha256(log), envelope=envelope))
        print(json.dumps(dict(plan, peakResidentBytes=memory['peakResidentBytes'])), flush=True)
    C.validate_rows(rows, system=system)
    return rows


def verify_logs(rows):
    for row in rows:
        log = Path(row['rawLog'])
        if M.sha256(log) != row['rawLogSha256']:
            raise ValueError('raw child log changed during measurement')
        if C.parse_episode(log.read_text(), row['selector']) != row['envelope']:
            raise ValueError('raw child envelope changed during measurement')
        if M.sha256(Path(row['memory']['launcherLogPath'])) != row['memory']['launcherLogSha256']:
            raise ValueError('raw launcher log changed during measurement')
        if row['environment'] != child_environment(row['selector']):
            raise ValueError('child environment drifted')


def publish_artifact(path, artifact):
    temporary = path.with_name('.'+path.name+f'.{os.getpid()}.tmp')
    try:
        with temporary.open('x') as stream:
            json.dump(artifact, stream, indent=2, sort_keys=True, allow_nan=False)
            stream.write('\n')
        # Same-directory hard link publishes atomically without replacing prior evidence.
        os.link(temporary, path)
    finally:
        temporary.unlink(missing_ok=True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--baseline', type=Path,
                        default=ROOT/'target/cpu-update-distributions66-measurement.json')
    parser.add_argument('--raw-directory', type=Path)
    args = parser.parse_args(argv)
    output = args.output.resolve()
    if output.exists():
        raise ValueError('output already exists; preserve the prior frozen artifact')
    output.parent.mkdir(parents=True, exist_ok=True)
    raw_directory = (args.raw_directory or output.with_name(output.stem+'-raw')).resolve()
    baseline_path = args.baseline.resolve()
    if M.sha256(baseline_path) != C.BASELINE_SHA:
        raise ValueError('expected the accepted v1.3.66 baseline artifact')
    baseline = C.strict_json(baseline_path.read_text())
    for selector in C.CASES:
        C.prior_for(baseline, selector)
    machine = machine_identity()
    source = M.source_identity()
    require_capture_code()
    raw_directory.mkdir(parents=True, exist_ok=False)
    os.environ['CARGO_TARGET_DIR'] = str(SHARED_TARGET)
    command = ['cargo','test','-p','grenadiers-server','--locked','--release','--features',
               'cpu-experiments','--lib','--no-run','--message-format=json']
    build = M.checked_output(command)
    (raw_directory/'build.log').write_text(build)
    binary = M.materialize_binary(M.select_binary(build), ROOT/'target/cpu-resource-binaries')
    binary_sha = M.sha256(binary)
    M.require_frozen_source(source)
    require_capture_code()
    rows = run_episodes(binary, raw_directory, baseline, system=machine['system'])
    artifact = dict(schemaVersion=1, scope=SCOPE, capturedAtUtc=datetime.now(timezone.utc).isoformat(),
        source=source, captureScripts=FROZEN_CAPTURE_SCRIPTS, machine=machine,
        testBinary=dict(path=str(binary), sha256=binary_sha), build=dict(command=command,
            targetDirectory=str(SHARED_TARGET), profile='release', features=['cpu-experiments'],
            rawLog=str(raw_directory/'build.log'), rawLogSha256=M.sha256(raw_directory/'build.log')),
        toolchain=dict(cargo=M.checked_output(['cargo','--version']).strip(),
            rustc=M.checked_output(['rustc','--version','--verbose']).strip(),
            python=sys.version, pythonExecutable=sys.executable),
        baseline=dict(path=str(baseline_path), sha256=C.BASELINE_SHA),
        updateCap=C.UPDATE_CAP, warmupPasses=1, measuredPasses=5, alternatingOrder=True,
        freshProcessEachEpisode=True, freshLauncherEachEpisode=True, testName=C.TEST_NAME,
        coverage=dict(processPeakRss='whole child lifetime including startup, fixture, both controllers, '
            'engine, evaluation trace, shadow/replay, report serialization and teardown; Linux may '
            'include the clean launcher pre-exec address-space high-water floor',
            controllerHeap='unmeasured', retainedHeap='unmeasured', allocationVolume='unmeasured',
            perSeatMemory='unmeasured', perPhaseMemory='unmeasured', completeControllerCompute=False,
            resourceAcceptance='pending-threshold', costMode='disabled',
            crossPlatformComparison=False, baselineSubtraction=False, isolation='fresh-exec-launcher-v1',
            orchestratorHeapExcluded=True, launcherFloorSubtracted=False),
        episodes=rows, summaries=C.summarize(rows))
    M.require_frozen_source(source)
    require_capture_code()
    verify_logs(rows)
    if (M.sha256(binary) != binary_sha or M.sha256(baseline_path) != C.BASELINE_SHA
            or M.sha256(raw_directory/'build.log') != artifact['build']['rawLogSha256']):
        raise ValueError('binary, baseline or build-log identity changed during measurement')
    publish_artifact(output, artifact)
    print(json.dumps(dict(output=str(output), sha256=M.sha256(output), bytes=output.stat().st_size,
                          episodes=len(rows), source=source['commit'], binary=binary_sha)), flush=True)


if __name__ == '__main__':
    try:
        main()
    except subprocess.CalledProcessError as error:
        if error.stdout:
            print(error.stdout, file=sys.stderr)
        raise
