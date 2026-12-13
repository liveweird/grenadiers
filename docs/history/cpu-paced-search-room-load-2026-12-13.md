# Paced Search application under shared room load

This experiment runs one or eight test-owned Drivers in the same release
executable. Each process runs one load with two Tokio threads and one
shared two-thread CPU planner. Each Driver plays the supported map-17
Search versus Hard70 case with the same settings, physical seats and
seeds as the [single-Driver proof](cpu-paced-search-worker-2026-12-13.md).
Drivers have distinct internal registry serials. They share an absolute
60 Hz clock and start together after a 100 ms setup lead.

Search receives the actual fair seat view and validates worker results
against the exact next update. Hard70 uses the same pool through its
native controller. Each Driver records accepted operations as it runs.
After all Drivers stop, the harness cancels pending work, joins the
planner and then verifies each runtime inspection against shadow and
Replay43. Registry serials bind live receipts. The replay inspection
compares the lifecycle, accepted inputs, reports and simulation state. The timed loop
includes test instrumentation. Production owner command routing, socket
delivery and registry load are separate measurements.

## Measurement

Each load has one fresh-process sample. Peak RSS covers the entire isolated child, including setup, native workers,
recording, cleanup and replay. The group elapsed time includes the 100 ms
start lead. Per-room time starts when each Driver begins pacing. Reported
pre-step lag and `Driver::tick` p99 values are the largest individual
room p99 for each arm. Queue and worker durations pool timely Search
results. The result count distinguishes exact pre-step arrival from
worker completion by the scheduled deadline.

| Observation | One room | Eight rooms |
| --- | ---: | ---: |
| Running updates | 1,800 | 14,311 |
| Search submitted | 599 | 4,763 |
| Search ready at the exact pre-step | 599 | 4,760 |
| Timely Search completed by the scheduled deadline | 599 | 4,753 |
| Search misses | 0 | 3 |
| Native Hard70 worker results delivered | 220 | 1,772 |
| Search queue p99 | 0.032 ms | 8.295 ms |
| Search worker p99 | 0.616 ms | 0.514 ms |
| Largest room pre-step lag p99 | 3.642 ms | 4.217 ms |
| Largest room `Driver::tick` p99 | 0.310 ms | 0.238 ms |
| Largest frame | 6,080 bytes | 6,107 bytes |
| Peak RSS | 20,889,600 bytes | 53,018,624 bytes |

At eight rooms, seven results complete after the scheduled deadline and
arrive before the actual pre-step. Three distinct rooms miss one Search
slot each, cancel the job and reap its sender. Both loads leave all
mailboxes drained and reconcile every native worker job. Search commits
484 retained renewals and plants 11 bombs in one room. It commits 3,907
retained renewals and plants 80 bombs across eight rooms. Replay43
verifies all 1,066 and 8,586 typed admitted actions respectively.

Seven of the eight rooms still run at the cutoff. Hard70 wins the other
match at running update 1,711. Some rooms with zero missed Search slots
also diverge from the one-room trajectory. The [controlled miss follow-up](cpu-paced-miss-diagnosis-2026-12-13.md)
isolates a Search result omission that causes a loss on the same update.
Resource acceptance still needs a frozen candidate, production workload
and approved limits.

## Reproduction

Materialize the [paced Driver fixture](cpu-paced-search-worker-2026-12-13.md#reproduction)
and apply the [room-load delta](fixtures/retained-search-paced-room-load.patch).
The delta changes or adds four files and preserves 2,856 byte for byte.
Build the release server library tests with Rust 1.99.1 and `cpu-experiments`.
Run each load separately in a [fresh isolated process](../../scripts/cpu_memory_isolation.py).
Use the full test name from `--list` and pass
`--exact --ignored --nocapture --test-threads=1`.

- `paced_driver::cohort::selected_native_load_one_room`
- `paced_driver::cohort::selected_native_load_eight_rooms`
- `paced_driver::boundary_tests` for deterministic missed-slot and ready-fence cases

Local evidence is in `target/cpu-paced-search-room-load/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-paced-room-load` | `1aa034f152dc35f35e173aa6057a6140bfb411507376a49ae8ac43f5e285198e` |
| `source-proof.json` | `e6b077865f7fb561b87fb2cd20e0e708b45a65fb3aa47a654deea8d872bdce77` |
| `final-build.stdout.json` | `e10269471a18be679750b3a30eea00d06d0e9c616350fa66325bad811c32741e` |
| `boundary-tests.stdout.log` | `7f131cef0152738201f199740103f62ecda6c89453341a4af8cdc80689c74591` |
| `paced-load-one.json` | `a47d3228d0a4d5a2833729735b99bed462d1423ef0d5d48368d11cc740cbb817` |
| `paced-load-one.log` | `b31af1a893bc77caff62423eb6cfe34d943efda5fb144aed5ed3b6ce93bb371d` |
| `paced-load-eight.json` | `3b3a8efa6aa477545623300ef5f92a0cd4e73b452d56f4d052ea690c83862515` |
| `paced-load-eight.log` | `44dc0cfe21ece4eaf2e82217e3d8b151e4b39b8141e6efa7c9da50f890ca7e5c` |
