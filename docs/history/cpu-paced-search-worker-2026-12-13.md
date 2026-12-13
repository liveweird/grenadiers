# Paced Search and Hard70 on shared native workers

One test-owned `Driver` applies Search in seat One and Hard70 in seat Two on
the same native two-worker pool. It uses map 17, simulation seed 101 and
controller seeds 47 and 31. The 15×13 laboratory board uses ordinary bombs,
walls and basic upgrades. Optional items, weather, lairs and pits are
disabled. Both seats use ordinary human input admission for exact replay,
with controller identities recorded in the experiment.

## Clock and input authority

The 30-second running window uses the owner's absolute 60 Hz deadlines.
The countdown completes before the clock starts. At the 20 Hz observation
cadence, Search takes the fair v21 recipient view of the current driver
publication and queues work for the next physical update. Immediately
before the step it polls once without waiting. The original slot and
receipt must still match. Search then services its movement lease, and
`Driver::tick` services native Hard70 before physics.

A missed slot cancels the prepared request and preserves the existing
lease expiry. It keeps the expired mailbox until it can reap the result
or sender. A replacement observation cannot queue behind that mailbox.
A generation fence clears stale authority even when the result is ready.
The driver records the bounded typed operations during pacing and replays
them afterward, keeping duplicate simulation out of the measured loop.

## Measurement

The sample measures one test-owned Driver on macOS arm64. The captured
frame size comes from its own publications. Driver execution, Search
pre-step service, observation preparation and trace append have separate
scopes. Queue latency starts just before submission, so it includes part
of the submission call. Result-to-service includes time waiting for the
next physical step. Timely result distributions exclude cancelled or
unseen results. Whole-process peak RSS includes the harness, worker traces
and deferred replay.

| Observation | Result |
| --- | ---: |
| Running updates in 30.003 seconds | 1,800 |
| Search available at exact pre-step | 599 / 599 |
| Search completed by the scheduled deadline | 599 / 599 |
| Native Hard70 worker results delivered | 220 / 221 |
| Search worker charge, all dequeued jobs | 9,231,512 units |
| Search worker latency p99 among timely results | 0.794 ms |
| Queue latency p99 among timely results | 0.037 ms |
| Result-to-service latency p99 among timely results | 18.968 ms |
| Search pre-step service p99 | 0.032 ms |
| `Driver::tick` p99 | 0.338 ms |
| Actual pre-step lag p99 | 3.674 ms |
| Publication observed by the harness, lag p99 | 3.641 ms |
| Largest observed frame | 6,080 bytes |
| Whole-process peak RSS | 20,889,600 bytes |

No Search queue denial or missed slot occurred. One native Hard70 job
cancelled during cleanup. Search committed 484 retained escape renewals
and placed 11 bombs. Hard70 placed five. The match was still running when
the window ended. Its inspection matches the shadow and Replay43 after
all 1,066 typed admitted input operations. This scope covers neither
socket or registry load nor multidriver contention.

Two deterministic boundary tests force an empty exact-slot mailbox and
a ready result invalidated by an input fence. The first preserves the
scheduled lease Stop and blocks a second request until cancellation is
reaped. The second discards the ready result and clears the old lease.
Both recorded traces reproduce exactly. The controlled full and fault
tests pass, and all 96 inactive development reports match outside the
four elapsed fields.

## Reproduction

Materialize the [controlled native application fixture](cpu-applied-search-worker-2026-12-13.md#reproduction)
and apply the [paced Driver delta](fixtures/retained-search-paced-worker.patch).
The delta changes or adds nine files and preserves 2,850 byte for byte.
Build the release server library tests with Rust 1.99.1 and `cpu-experiments`.
Use `--list` to resolve the full ignored test name and run it using
`--exact --ignored --nocapture --test-threads=1` in a fresh process.

- `paced_driver::selected_paced_applied_search_and_hard70`
- `paced_driver::boundary_tests` for the two deterministic fault fixtures
- `applied_worker_ --ignored --nocapture --test-threads=2` for controlled application regressions
- `selected_lateral_recovery_development_map_ --ignored --nocapture --test-threads=8` for inactive development regressions

Use the [isolated child launcher](../../scripts/cpu_memory_isolation.py)
to measure peak RSS. Local evidence is in `target/cpu-paced-search-worker/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-paced-verified` | `d1a7bfc23df04bb1c05686b0c850ff729d140234d9c501324c6d9bce88f4f092` |
| `source-proof.json` | `3c298a1b0bb180b242e35aa48c919d51aaf1a866d13693305502f5397a9b1d83` |
| `paced-verified-build.jsonl` | `b5000aa5d1eb086de8e64347b28e419cf422f85121d630c52ecb1237d11eafcd` |
| `paced-one-verified.json` | `40e2bfe3dda01f8d760456409e1dc5647b42e6824132380331c1c5ad2ea7ea2f` |
| `paced-one-verified.log` | `ed2274be5045ef9fca644b31a94d9056323cfccd0b986fddb3d4b5a1190eae5f` |
| `paced-final-boundaries.log` | `7c2c75c535c727d093bf313d0749f2b28aa0fc980d9f142e0258bd0064d5d1c4` |
| `verified-controlled.log` | `fa8bb6592837fa76367ba18214579cb339df96aaffcf6fcb1a3c3d0ce13663bc` |
| `verified-inactive96.log` | `f3a9a3a758d0d0bb554e8ea2ed866d539dd2a8b65c826c7813bdd4dc1b203567` |
