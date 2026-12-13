# Search renewal preparation under shared load

This compares the [fresh renewal fallback](cpu-search-renewal-prefix-2026-12-13.md)
enabled and disabled in one release executable. Separate fresh macOS
arm64 processes run one or eight supported map-17 Search/Hard70 matches
on two Tokio threads and two shared native planning workers. Each room
starts on the synchronized 60 Hz clock and runs for 30 seconds. The
order is one disabled, one enabled, eight enabled, then eight disabled.
There is one sample per arm.

| Observation | 1 disabled | 1 enabled | 8 disabled | 8 enabled |
| --- | ---: | ---: | ---: | ---: |
| Search submitted | 599 | 599 | 4,792 | 4,792 |
| Search ready at the exact pre-step | 599 | 599 | 4,780 | 4,766 |
| Timely results completed by the scheduled deadline | 599 | 599 | 4,741 | 4,735 |
| Search misses | 0 | 0 | 12 | 26 |
| Committed fallback inputs | 0 | 0 | 0 | 6 |
| Search queue p99 | 0.035 ms | 0.033 ms | 12.694 ms | 13.227 ms |
| Search worker p99 | 0.804 ms | 0.764 ms | 0.697 ms | 0.661 ms |
| Owner renewal prefix p99 | — | 0.190 ms | — | 0.148 ms |
| Largest room pre-step lag p99 | 3.868 ms | 3.646 ms | 3.867 ms | 3.757 ms |
| Process peak RSS | 21,348,352 bytes | 21,774,336 bytes | 54,165,504 bytes | 56,573,952 bytes |

All 18 matches reach the capture cutoff after 1,800 running updates, and
each matches shadow and Replay43. The one-room pair has the same physical
fingerprint and admitted-action count. The eight-room runs have timing
and trajectory variation. There are no queue denials in these samples.

The enabled owner prepares 493 renewal prefixes in one room and 3,798
across eight rooms. These cost 3,133,138 and 24,444,726 logical work units
respectively. The prefix timer covers Core scene and renewal preparation,
including construction of the opaque token. The queue and worker latency
distributions cover timely results. The owner spends the prefix work
before it submits. The worker only spends the remaining allowance.

Six exact-slot fallback renewals supply ordinary movement in the enabled
eight-room sample. That sample also has 14 more worker misses than the
disabled arm. These captures demonstrate use under load and leave the
cause of the miss-rate difference open. They supply neither a deadline
guarantee nor a performance acceptance result. Repeat misses and queue
denial remain separate behavior tests.

## Reproduction

Materialize the [fresh renewal proof](cpu-search-renewal-prefix-2026-12-13.md#verification)
and apply the [prefix load delta](fixtures/retained-search-renewal-prefix-load.patch).
It changes three files and preserves 2,863 byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`. Resolve the full names with `--list`
and run each in an [isolated child](../../scripts/cpu_memory_isolation.py)
using `--exact --ignored --nocapture --test-threads=1`.

- `selected_native_load_one_room` and `selected_native_load_eight_rooms` for disabled
- `selected_renewal_load_one_room` and `selected_renewal_load_eight_rooms` for enabled

Local evidence is in `target/cpu-renewal-prefix-load/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-renewal-prefix-load` | `cb6475a8c180dc9c58189ed3dc2f793886c0def36c50fc45780df0d02d667313` |
| `source-proof.json` | `da689bc4b2f376c6a554490862e83c5664774e3b9f4de17b4f664cd9d268533c` |
| `renewal-load-build.jsonl` | `ce0f9c690d8f59a71feb9fe01d9bd0221759dd17afcf5173c61bf0b324678179` |
| `capture.py` | `975b6c148aed58867f38763e2bdb42130ae0bf40899c81f649590b63359c198b` |
| `one-disabled.json` | `c6b384720098264c1c724ce00b3385613403f1596c978ffababa75adf7c44f3b` |
| `one-enabled.json` | `d7bedc750fee87f31ea2ab9e6eb6cc2c5c18b54698158b6c44a83acee3e78292` |
| `eight-disabled.json` | `361f631eac1e6c370c0166b3b8c4cdd5fda1c6fcf698ae5dc0f2438024513050` |
| `eight-enabled.json` | `e71134296d783c33be13a3114af09d34ce54595a9bade5ea3e590a089c750da3` |
