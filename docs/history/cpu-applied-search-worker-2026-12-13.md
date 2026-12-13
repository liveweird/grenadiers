# Controlled Search application from native workers

This test runs Search against Hard70 on map 17, with Search in seat One,
simulation seed 101 and controller seeds 47 and 31. It uses the supported
two-seat laboratory rules and the saved sideways development policy. Search
runs on two native worker threads on a dedicated planner. The test waits for
each result before advancing the driver. Hard70 uses the deterministic
laboratory queue in both arms. These conditions isolate input admission and
controller state from queue contention and elapsed time.

## Slot and authority

Search prepares from the recipient-filtered observation and the current
accepted history. Its receipt binds the world, round attempt, seat,
input generation, request serial, observation update and exact next
execution update. The driver validates the receipt before the ordinary
human action boundary applies movement and any required manual action.
A partial plant retains the accepted movement as factual history. Search
commits the chosen decision only after all required inputs are accepted.

A late result releases only its own pending request. It cannot revoke an
earlier accepted lease, extend it or retry a manual action. Changes of
input generation invalidate pending authority. A due Core refusal can
clear obsolete continuation state without recording an accepted decision.

## Results

The paired episode ends in the same timeout draw at 10,800 running
updates, with fingerprint `77976103425d73bd`. Both runs have exact shadow
and Replay43. The 7,075 typed admitted input operations match in order.
All report fields match after removing four elapsed-time fields, including
the focal 44,834,284 units of charged controller work. All 3,599 dispatched
results completed at their exact slot under the barrier. Search admitted
84 bomb inputs and 3,271 retained renewals.

| Fault at a known execution slot | Observed behavior in the 420-update window |
| --- | --- |
| Late first plant | The result admits no bomb at the original or next slot. |
| Input fence before first plant | The ready result fails generation validation. The fence is present in replay. |
| First bomb rejected after movement | Movement is accepted. The bomb and Search decision have no admission. |
| Late first renewal | The established lease expires on schedule and submits its ordinary Stop. Both players are alive at the two observed detonations. |

All four fault episodes reproduce in shadow and Replay43. A separate
fixture shows a real `Driver::resume` in the same round and update
invalidating a ready receipt for the old input generation. The resume
fixture verifies the driver's generation check directly. The replayed
generation case uses the explicit input fence.

The 96 inactive development reports match the earlier corpus outside
the four elapsed-time fields. Five focused controller tests pass,
including exact due refusal and stale result handling. The full episode
and fault fixtures run as two opt-in tests. This run establishes neither
paced delivery nor resource acceptance. It measures one supported case.

## Reproduction

Materialize the [native shadow fixture](cpu-native-search-shadow-2026-12-13.md#reproduction)
and apply the [controlled application delta](fixtures/retained-search-applied-worker.patch).
The delta changes or adds 12 files and preserves 2,843 files byte for byte.
Build the release server library tests with Rust 1.99.1 and `cpu-experiments`.

- `applied_worker_ --ignored --nocapture --test-threads=2`
- `actual_same_round_resume_invalidates_a_ready_search_receipt`
- `search::applied::tests`
- `selected_lateral_recovery_development_map_ --ignored --nocapture --test-threads=8`

Evidence is recorded in `target/cpu-applied-search-worker/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-applied-search-refusal` | `25af4268b95005b65885f8cf6b6f36022edf696930039cf7a00c7c2afabfb3e2` |
| `source-proof.json` | `3b8ed891b61836dced52450656206d140603919e4cfcb8ba9768cace51b2e768` |
| `refusal-build.stdout.json` | `26458047f7b035ad5bdc0569da5c06eb253b40fab0d8b060f9eb64eeaf902010` |
| `refusal-applied.log` | `731a916439f920ebb1ae3cb6e165333a13ff0d6212ce6877968576081062a16c` |
| `refusal-resume.log` | `bf01ee1122bbf95027b1a8c1abebbaf9b75b2b1fc387b31dcc1573913cea460b` |
| `refusal-focused-tests.stdout.log` | `6c6940bd3f68ca8b4d5efe6fb37931379e7d9138f317b74a25bba8e75e8b39d0` |
| `refusal-inactive96.log` | `368fe3e7c13e6063d77642af47bfe28d2148c0dd9a4b3bdead382afe252586a5` |
