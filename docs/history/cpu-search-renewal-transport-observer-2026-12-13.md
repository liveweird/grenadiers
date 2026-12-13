# Native Search transport timing observer

The [repeated shared-load experiment](cpu-search-renewal-repeated-load-2026-12-13.md)
timed only results ready at the owner boundary. This archive-only follow-up correlates every
accepted Search receipt with pre-submit, worker dequeue, worker exit and exact owner pre-step
service instants. Raw `Instant` values and game state stay in the test. The report
contains bounded durations, counts and typed terminal dispositions. Per-receipt
timing ends at transport readiness. Application and commit appear in aggregate counts.

## Controlled comparison

Four fresh release processes ran combined renewal mode on eight rooms, two Tokio threads and two
native workers, in fixed synchronized/staggered/staggered/synchronized order. Every room received
an independent 30-second running window. Synchronizing the clocks concentrates arrivals at
the publication boundary. The staggered arm spreads the room epochs evenly across the existing
three-tick publication cadence. Both are controlled workloads.

| Observation | Sync 1 | Stagger 1 | Stagger 2 | Sync 2 |
| --- | ---: | ---: | ---: | ---: |
| Submitted / dequeued / worker-exited | 4,792 | 4,792 | 4,792 | 4,792 |
| Ready / cancelled | 4,787 / 5 | 4,792 / 0 | 4,792 / 0 | 4,771 / 21 |
| Empty dequeue timing before/during/after/absent | 0/0/5/0 | 0/0/0/0 | 0/0/0/0 | 0/0/21/0 |
| Queue incl. submission p99, ms | 11.166 | 0.030 | 0.039 | 12.496 |
| Worker-to-exit p99, ms | 0.511 | 0.500 | 0.655 | 0.681 |
| Submit-to-owner-service p99, ms | 18.199 | 17.946 | 18.054 | 17.759 |
| Owner pre-step lateness p99, ms | 3.180 | 2.370 | 2.706 | 3.420 |
| Replay verification, ms | 379 | 373 | 363 | 360 |

All arms have 4,800 owner publication-preparation samples and 14,400 owner-service samples.
Across rooms, preparation p50/p99 ranges were 0.047–0.058/0.136–0.171 ms,
0.052–0.055/0.130–0.147 ms, 0.075–0.079/0.157–0.179 ms and
0.083–0.094/0.192–0.217 ms. Service p50/p99 ranges were
0.00033–0.00033/0.022–0.023 ms, 0.00038–0.00042/0.017–0.020 ms,
0.00029–0.00033/0.017–0.021 ms and 0.00033–0.00038/0.024–0.031 ms.

Every arm reconciles `submitted = dequeued = worker-exited = delivered + cancelled`.
All 32 rooms reach the cutoff with exact shadow and Replay43. Worker cleanup
rounds to 0 ms. All Ready results record their dequeue before the `try_recv`
poll. All 26 synchronized Empty results record their dequeue after that poll.
Both staggered samples observe zero misses. Operational acceptance requires
an agreed reference workload and limits.

An independent review found that the preliminary observer classified dequeue visibility at owner
service entry, before the poll, and could miss a dequeue timestamp logged later by the worker. The
corrected observer records the instants immediately before and after `try_recv`, retains worker
timestamps until join, then classifies dequeue as before, during, after or absent. The preliminary
four captures and binary remain under evidence names `01`–`04` for audit.
The table uses the four corrected captures.

## Verification and reproduction

Focused release tests cover delayed dequeue logging with a timestamp before the owner poll, a
dequeue timestamp inside the poll interval, cancellation before and after a real dequeue gate,
bounded-queue rejection without ledger pollution, and the unchanged combined queue-full/disconnect
action and Replay43 fixture. The two ledger tests, seven native Search transport tests and two paced
boundary tests pass.

Apply the [zero-context delta](fixtures/retained-search-renewal-transport-observer.patch) after the
repeated-load stage, build Rust 1.99.1 with `cpu-experiments`, and run the exact ignored selectors
`selected_combined_load_eight_rooms` and
`selected_transport_staggered_combined_eight_rooms`. Local immutable evidence is under
`target/cpu-renewal-transport-observer/`.

| Evidence | SHA-256 |
| --- | --- |
| Corrected release test executable | `6d39db097505f9ef0a83598160416deeac4ffe30a3190a8c8cb3e9d919619fcf` |
| Corrected Sync 1 stdout | `7c56e9edd01afb8ce7fbdaf14dfbf3092c418b16167e68134f432f35960822bc` |
| Corrected Stagger 1 stdout | `93c1227d2859e316dfa7f7e4377fdf53abdfa748dbbe82ef70d71e22dd5b2a11` |
| Corrected Stagger 2 stdout | `b3ab5ae55f6d273f15e49d91d2c18d33b355b052ca7857f2f363abd1bef12b7e` |
| Corrected Sync 2 stdout | `02cbabd103b5edc818f36747b43381f0ec16df5ec4f4ee342e69b91dd6824108` |
| Corrected source proof | `049343d97c948ee6e26963018c6a029348f3ebe02831500452f9a7f319625bf6` |
| Corrected frozen delta | `54b479c2acff6bd1b4bfd20cae1e9c6f0fa7b5f6ae8bd5ea364cbb86a414118a` |
| Preliminary executable | `4712a7ab907b51e8a7c8da88995beb9689ffb34f11b87b9cfa2b4c9041109348` |
| Preliminary Sync 1 / Stagger 1 stdout | `c90486593b0502ef09541630a1ab3030253a41541a81c0ef3c969ad729c519e8` / `5ae80c5192d4b1ebfd1860eff9e61c5a7dbd32e7bc99ff75b8317ea10daf2535` |
| Preliminary Stagger 2 / Sync 2 stdout | `4fbf32d44aa0f38d32e2a45d24b65ff42b95523bb8622a4063cefc2533781359` / `b33c1339ee82da24491a4998b92ffe7df4afd9c4689b7f297dc198930d34f43f` |

All eight stderr files are empty (`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`).
