# Repeated shared-load samples for Search renewal

The [first paired run](cpu-search-renewal-prefix-load-2026-12-13.md)
observed more worker misses with the optional single-slot renewal enabled.
This follow-up samples the disabled, single-slot and
[combined consecutive and workerless](cpu-search-renewal-occupied-mailbox-2026-12-13.md)
modes from one release executable. Separate fresh macOS arm64 processes
run the same map-17 Search/Hard70 workload on two Tokio threads and two
shared native workers. Each room uses the synchronized 60 Hz clock
with a 30-second running window.

The one-room control and combined arm both admit 1,066 typed inputs and
reach 1,800 updates with fingerprint `fb0934a87dc74b13`. Both have 599
submissions and no misses.

## Eight-room results

Each cell lists the result from blocks 1, 2 and 3. Within each block,
the three modes rotate through the first, second and third positions.

| Observation | Disabled | Single-slot | Combined |
| --- | ---: | ---: | ---: |
| Submitted Search jobs | 4,763 / 4,792 / 4,792 | 4,792 / 4,792 / 4,792 | 4,792 / 4,792 / 4,792 |
| Exact pre-step misses | 17 / 7 / 2 | 6 / 21 / 1 | 2 / 8 / 6 |
| Committed fallback inputs | 0 / 0 / 0 | 1 / 0 / 0 | 2 / 0 / 0 |
| Queue p99 among timely results, ms | 9.778 / 7.700 / 8.235 | 9.840 / 10.958 / 7.465 | 9.240 / 4.965 / 12.688 |
| Owner renewal prefix p99, ms | — | 0.142 / 0.157 / 0.122 | 0.129 / 0.162 / 0.149 |
| Process peak RSS, bytes | 55,115,776 / 51,494,912 / 52,330,496 | 54,362,112 / 54,018,048 / 51,150,848 | 51,838,976 / 55,476,224 / 52,297,728 |

All 74 rooms match shadow and Replay43. One disabled room ends with a
Hard70 win at running update 1,711. The other 73 rooms reach 1,800.
No process reports a queue denial, a disconnected due reply or a
publication blocked by an occupied mailbox. Combined mode applies one
fallback each in two rooms after an empty reply at pre-step. The combined-only consecutive
and workerless paths have no observed use in this batch.

The combined mode has the fewest misses in the first block, falls between
the other modes in the second and has the most in the third. Queue and
worker p99 cover timely results only. Queue timing begins before submission.
The prefix timer covers owner-side
continuation preparation and the existing job shares the remaining work.
These synchronized samples do not establish expected production traffic,
a causal timing effect or operational acceptance.

## Reproduction

Materialize the [occupied mailbox fixture](cpu-search-renewal-occupied-mailbox-2026-12-13.md#verification)
and apply the [repeated load delta](fixtures/retained-search-renewal-repeated-load.patch).
The delta changes the cohort fixture and preserves 2,867 files byte for byte.
Build with Rust 1.99.1 and `cpu-experiments`. Resolve the full names with
`--list` and run each in an [isolated child](../../scripts/cpu_memory_isolation.py)
with `--exact --ignored --nocapture --test-threads=1`.

- Run `selected_native_load_one_room`, then `selected_combined_load_one_room`.
- Use the eight-room selectors `selected_native_load_eight_rooms`,
  `selected_renewal_load_eight_rooms` and `selected_combined_load_eight_rooms`.
  The block order is disabled/single/combined, single/combined/disabled,
  combined/disabled/single.

Local evidence is in `target/cpu-renewal-repeated-load/`. The summary
includes the raw capture digest for each of the 11 processes.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-repeated-load` | `3220cf944ba201895e6b26a42e90004d56d0650de2640018f93ef66427deb651` |
| `repeated-load-build.jsonl` | `1365b36407ff5040905e845350daaed210267a6f6e2dae9bf258c8467eea603e` |
| `source-proof.json` | `64a780c3a82168cfee65353e53ec88eb2dced12174b7a5ec5116771d042d1a47` |
| `repeated-load-summary.json` | `aa88935b7c51966e98919f5eccfc1fadd7766351450b8682e56fa93677eb3093` |
| `capture.py` | `1e6ce294c18057340f7f78002d906bf99aea8a74adf0066490554d290580c8bc` |
| `summarize.py` | `7d37c7fe3f9aef62342ecce30671fd9474022eb4aeb30ffe4e2bbad7420207e9` |
| `sequence.txt` | `b0c8245cbab9b41cebcc77899f89be12ee83984b859a7b133330059043cd964e` |
