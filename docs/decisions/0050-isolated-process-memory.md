# ADR 0050: Measure an isolated episode's whole-process peak RSS

Status: accepted within the approved CPU resource-measurement work.

## Context

Elapsed phase distributions do not establish memory use. Existing compact probes retain many
reports in one process, mixing episodes with allocator history. The workspace forbids unsafe code;
a custom global allocator would conflict with that policy and still require an attribution contract
for observations/results that cross submission, worker execution and controller polling.

## Decision

Add an opt-in test-and-feature-only probe executing one fixed development episode through ordinary
`league::run`, with explicit cost collection disabled. Preserve existing reports, timing probes,
policies, public APIs and production code. Allow only the four native and six laboratory cases from
the existing compact schedule, fixed seeds and 1,200-update cap; reject missing/unknown selectors.

Launch a fresh release-test process for each episode. Run one host-cache warmup pass and five
alternating measured passes, serially: sixty children, at most 72,000 updates. A fresh child has no
warm allocator/controller state. Build and freeze first; keep measurement free of competing builds.

Launch a fresh, small interpreter helper for each episode, keeping baseline/report parsing in the
outer runner. The helper uses standard-library `os.posix_spawn` and `os.wait4` for the exact Rust
child PID, with exclusive reaping and raw stdout/stderr logs. Discard outer launcher resource
usage; preserve distinct launcher and measured-child identities. Never use cumulative `RUSAGE_CHILDREN` accounting. The
[Python process API](https://docs.python.org/3.9/library/os.html#os.wait4) returns the selected child's
resource usage. Preserve raw `ru_maxrss` and units: [Darwin bytes](https://raw.githubusercontent.com/apple-oss-distributions/xnu/main/bsd/man/man2/getrusage.2)
and [Linux KiB](https://man7.org/linux/man-pages/man2/getrusage.2.html). Normalize with checked integer
arithmetic and reject unsupported systems/backends or invalid values.

Linux spawn/exec accounting can retain the spawning address space's high-water RSS, even after
its allocations are released. A fresh exec separates the large outer runner's baseline/report heap
from the helper's small address space. The Rust child may still include the clean helper's pre-exec
RSS floor; disclose and retain it without subtraction. See [Linux exec accounting](https://raw.githubusercontent.com/torvalds/linux/v6.12/fs/exec.c)
and [process creation](https://raw.githubusercontent.com/torvalds/linux/master/kernel/fork.c). Use the
same isolated helper path on Darwin and Linux.

The scope is the entire child lifetime: startup/libtest, fixture, both controllers, engine,
evaluation trace, shadow/Replay43 verification, report serialization and teardown. It includes
allocator caching, stacks and mapped/shared pages. It measures neither controller heap nor retained
allocations or allocation traffic. Do not divide by seats/phases, subtract startup peaks to invent
controller bytes, infer leaks from high-water marks or compare operating systems from normalized
units alone. Existing ordinary decision/evaluator instrumentation remains within this process.

Emit a distinct `league-process-peak-rss-v1` artifact. Retain all repetitions, exact commands,
sanitized environment, raw logs, source/build/capture hashes, immutable executable and hardware/
OS/kernel/page-size/toolchain identity. Require one exact passing test and one versioned envelope;
validate fixed case/mode/cap, absent cost sidecars, replay, queue and prior untimed behavior.
Summarize each case separately with median/min/max over five measured repetitions; no tail claim.
Reject failed/signalled/timed-out children and changed provenance. Never replace prior evidence.
Keep controller/seat/phase heap, retained allocations and allocation volume explicitly unmeasured,
complete controller compute false and resource acceptance pending-threshold.

## Acceptance and consequences

Test exact selectors/catalog, disabled sidecars and ordinary parity across controller combinations;
unit-test OS units/overflow, exact-PID waiting, interrupted calls, spawn/wait/timeout/signal/nonzero
failures and cleanup. Losing child ownership must never signal a possibly reused PID. Redirect logs
correctly even when parent standard descriptors are closed. Exercise real platform RSS and an
independent large/small child sanity check without fragile exact-byte assertions. A separate
large-outer-parent test must preserve tiny-child measurements before, during and after retained
then released memory pressure; ordinary child-history tests do not establish that isolation.

Mutation-test envelopes, schedules, raw logs, metadata and source/binary/code identity, preserving
optimized-Python rejection. Run focused host/Linux checks and independently recompute frozen data.
No full league, training or held-out input is needed. This process envelope does not finish
controller-memory attribution or numerical resource acceptance. Work status belongs only in the
[backlog](../../BACKLOG.md#single-player).
