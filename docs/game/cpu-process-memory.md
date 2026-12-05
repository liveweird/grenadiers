# CPU process-memory capture

This opt-in experiment measures an isolated development episode's **whole-process peak resident
set size (RSS)**. It does not measure controller heap, retained allocations or allocation traffic.
See [ADR 0050](../decisions/0050-isolated-process-memory.md) for the scope and rationale, and the
[CPU challenger contract](cpu-challenger.md) for the promotion boundary.

## Run locally

Use Python 3.9 or newer on Darwin or Linux with `posix_spawn`/`wait4`. Keep the accepted v1.3.66
artifact at `target/cpu-update-distributions66-measurement.json`, or supply its path with `--baseline`.
The runner requires its fixed accepted hash; another file is not a compatible baseline.

Use the primary checkout, commit the candidate first, then run without competing builds or
measurements:

```sh
/Library/Developer/CommandLineTools/usr/bin/python3 -B scripts/measure-cpu-memory.py \
  --output target/cpu-process-memory67-measurement.json
```

That interpreter is the local macOS reference; use an explicit supported interpreter on Linux.
The runner measures its own checkout and uses its absolute shared Cargo target, builds a release test
executable and freezes a content-addressed copy. It rejects optimized Python and existing output
or raw-log directories. Choose fresh paths for another run; preserve the previous evidence.

## Fixed schedule and output

The ten selectors (`native-0`–`native-3`, `laboratory-0`–`laboratory-5`) reproduce the four native
and six laboratory development cases, seeds and physical seat orientations. Maps and the
1,200-update cap cannot be overridden. Each of sixty fresh Rust child processes, spawned by its own fresh helper, runs exactly one case:
one warmup pass and five measured passes, reversing order on even measured passes. Warmup warms
host caches; every child starts with fresh allocator and controller state.

Each child runs ordinary `league::run`, with explicit cost collection disabled. Existing timing
probes and reports are unchanged. The parent requires the exact passing test and a single
`league-process-memory-episode-v1` envelope, validates absent cost sidecars, replay/queue evidence
and untimed parity with v1.3.66, then retains raw logs and per-child resource usage.

The separate `league-process-peak-rss-v1` artifact records raw OS `ru_maxrss`, its unit, normalized
`peakResidentBytes`, PID, arguments, sanitized environment, source/capture/build/binary/log hashes
and machine/toolchain identity. Rust output and launcher response logs are separate; outer
launcher RSS is discarded. Cases retain all repetitions and separate median/min/max summaries
for their five measured children. Source, executable, scripts and logs must remain unchanged;
failed or incomplete captures are never published as accepted samples.

## Interpretation and limitations

RSS covers the entire child lifetime, including startup/libtest, fixture construction, both
controllers, simulation, evaluation trace, recording shadow/Replay43, reporting and teardown.
It includes allocator caching, stacks and mapped/shared pages. The large outer runner's baseline/report heap is excluded by a freshly executed small helper.
On Linux the result may still include that clean helper's pre-exec address-space high-water floor;
retain it without subtraction. Existing ordinary decision and evaluator bookkeeping is included.

Darwin reports bytes; Linux reports KiB. Preserve these raw units even after conversion. Normalized
units do not make results directly comparable across operating systems. Do not subtract a startup
peak, divide by players/phases, infer a leak from a high-water mark or call RSS controller memory.
Five repetitions do not support tail-percentile claims. Controller heap, retained allocations,
allocation volume and full compute remain unmeasured; numerical resource acceptance and promotion
remain pending. Current work status belongs only in the [backlog](../../BACKLOG.md#single-player).

## Verification

```sh
/Library/Developer/CommandLineTools/usr/bin/python3 -B scripts/cpu_memory_capture.test.py
/Library/Developer/CommandLineTools/usr/bin/python3 -B scripts/measure-cpu-memory.test.py
/Library/Developer/CommandLineTools/usr/bin/python3 -B scripts/cpu_memory_isolation.test.py
CARGO_TARGET_DIR="$(pwd)/target/cpu-occupied48-cargo" cargo test \
  -p grenadiers-server --locked --features cpu-experiments memory_probe
```

The Rust tests validate the fixed catalog, rejection paths, sidecar omission and bounded ordinary
parity. Python tests cover exact-child lifecycle/reaping, RSS units, failures, closed descriptors,
fresh scheduling, envelopes, provenance checks and publication without replacing prior evidence.
The isolation tests put memory pressure on the outer runner, covering a Linux accounting hazard
that separate large-child/small-child tests alone cannot detect.
The full ignored probe is exercised only through the isolated runner for resource measurement.
