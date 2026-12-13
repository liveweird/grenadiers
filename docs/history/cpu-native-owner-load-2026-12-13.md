# Hard70 under real roster owner load

This reference exercise uses native Hard70 with three active CPU seats and
one human seat per room. It starts real roster owners on Tokio with two
executor threads and shares the normal two planning threads across the
owners. The current gameplay21 room setup uses 15×13 arenas, all items,
the default extra-bomb weight, storm clouds, lairs and spikes. Arena,
simulation and CPU seeds are fixed. The human sends a North movement refresh
every 100 ms while the room is running.

## Measurement scope

The 30-second window starts after every room has entered play. A watch
observer measures when it receives a running publication against the
owner's absolute tick deadline. Watch values can coalesce. Reporting keeps
observed frame sizes and room-level lag distributions. A room still running
at the end must be within six ticks of its clock. A legal refresh refusal,
an overload interruption or failed cleanup fails the fixture. The test
recognizes a refresh that crosses a normal round boundary separately.

The worker trace measures planning for jobs recorded during the window.
It captures completed work on real planning threads. Queue delay,
result-to-admission age, owner tick execution duration, HTTP/WebSocket
traffic, and browser behavior are outside this fixture. Whole-process peak
RSS includes the Rust harness and trace storage. Shutdown closes each owner,
joins both workers and reconciles the final job ledger. Worker delivery
counts results sent to their channel. Use the separate accepted-input replay
fixtures to verify physical application.

## Observed load

Each load ran once in a fresh macOS arm64 release subprocess after a smoke
run. The two measured runs completed in about 33 seconds each, including
countdown. The 8-room load configured 24 CPU seats on the same pair of
planning threads.

| Rooms | Observed running publications | Publication lag p99 | Planner time p99 | Jobs delivered | Human refreshes accepted | Largest observed frame | Peak RSS |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 480 | 4.322 ms | 7.361 ms | 379 | 239 | 8,023 bytes | 13,385,728 bytes |
| 8 | 4,082 | 4.747 ms | 6.550 ms | 2,962 | 2,032 | 8,375 bytes | 23,789,568 bytes |

Both runs met the existing owner publication budget of 50 ms p99 and the
65,536-byte frame limit. Every dequeued job was recorded as delivered
within the window, and every attempted refresh was accepted. Owner and
worker cleanup took under two milliseconds at the recorded granularity.
The load varied naturally with individual rounds and AI decisions. Each row
is one observation of its own workload. An in-flight cancellation case and
the experimental Search candidate's native worker behavior remain open.

## Reproduction

Apply the [native owner load fixture](fixtures/native-hard70-owner-load.patch)
to a fresh archive of `94bda7161801391ef144053c19deceaa1aabb1e1`. Four
files change or are added and 3,041 remain byte-identical. Build standard
release server library tests with Rust 1.100.1, then run each selector under
`game::rooms::roster_owner::native_cpu_load_tests::` with
`--exact --ignored --nocapture --test-threads=1`.

- `native_hard70_one_room_30s_measurement`
- `native_hard70_eight_rooms_30s_measurement`

Use the [fresh-process launcher](../../scripts/cpu_memory_isolation.py) for
each load. Local proof and measurements are in `target/cpu-native-owner-load/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `159f5f3de34fc1427ce149349742fc4b8b79f9f106d0fc94eaffa39e40abb223` |
| Source proof | `3ab9283408263e750957b16d51d4c08630e1029000cb90d5ad092343adbc20cf` |
| Capture script | `a46c7eac774a481d12e34653695bb3c57a50ad1d7e7b312871668bf0f69f45df` |
| Measurement and raw sample index | `dc0b4ac4dd452a972586664f43e9eb3a6bb4bec03faed35e1c10bc6c8d8e2ca5` |
