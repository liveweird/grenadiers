# Exact replay of the real roster-owner renewal lifecycle

The [native-owner lifecycle proof](cpu-search-native-owner-lifecycle-2026-12-13.md)
drives Search through two actual joins, a same-round Seat One replacement, an
ordinary Ready/Bomb round, a naturally generated second round and owner
shutdown. This follow-up records the accepted operations directly from those
owner events.

A selected test-only owner mode enables the existing bounded evaluation trace
and drains it after every real owner mutation. Admissions and interrupts are
typed operations alongside the existing human/CPU actions, input fences,
settles and publication flushes. The selected owner feeds a Replay43
`RecordingRosterRuntime`. The owner drains the trace after each mutation
within the existing 128-operation buffer. The recorder
first matches its shadow runtime to the final real `RosterRuntimeInspection`,
then performs exact Replay43 playback against that same inspection.

Both lifecycle arms pass from the immutable release libtest:

- Releasing the retired sender before shutdown drains the cancelled job,
  admits a fresh round-two worker result and closes with the mailbox drained.
- Holding the retired sender through shutdown closes the owner first. The
  test then releases and joins the cancelled worker.

The retained log directly observes the same lifecycle checkpoints as the
original proof: tick 189 in round one, the same-round input generation change,
and round two running at tick 731. The fresh arm reports two dequeued native
jobs, one delivery and one cancellation. The held-sender arm reports one
dequeued job and one cancellation. Both exact recording checks complete inside
the passing owner tests. The shutdown trace covers the ordinary interrupt
path for this room.

## Reproduction

Materialize the [native-owner archive](cpu-search-native-owner-lifecycle-2026-12-13.md)
and apply the
[native-owner replay delta](fixtures/retained-search-renewal-native-owner-replay.patch).
The zero-context freezer starts from source `606cae9c2edea940b260d541197559b386d262a5`,
applies the complete retained fixture chain through `renewal-native-owner`, then
applies this delta. It reconstructs all source bytes exactly, changes or adds 18
files, preserves 2,853 files byte for byte and enforces the 400-line source cap.

Build the library test executable with Rust 1.99.1.

```text
CARGO_TARGET_DIR=<outside-source-target> cargo +1.99.1 test --lib --no-run \
  --release --locked --offline --features cpu-experiments \
  -p grenadiers-server --message-format json-render-diagnostics
```

Run the immutable executable directly.

```text
grenadiers-server-native-owner-replay-libtest selected_real_owner --nocapture
grenadiers-server-native-owner-replay-libtest roster_runtime::evaluation_trace_tests --nocapture
```

The focused owner selector passes 2/2 tests. The typed evaluation-trace selector
passes 4/4 tests. Local evidence is retained in
`target/cpu-renewal-native-owner-replay/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-native-owner-replay-libtest` | `7c15722617db90e0b3d64e3a55a911db63ce0a466112d39a0a69ddc489bec999` |
| `source-proof.json` | `6cd160b77124c9cb2f2d0828685b03ef684178689df11e47aec5dd9f81d3c7c4` |
| `native-owner-replay-build.jsonl` | `6aaf3aaeebb1d2d7084a80f24b522b864df579fecda12cb692f12fcb20ec4a25` |
| `native-owner-replay-focused.log` | `47da262fcb494f7f302e1c39440abfeab57917bcab1b483c2617531fc10e94dc` |
| `native-owner-replay-trace.log` | `70ccfd11b8dabb3280fb7c371779d373838ee9b71d9237cf9f8d97c69ead11dc` |
| `retained-search-renewal-native-owner-replay.patch` | `439fd66336dd51253af5babe7174a2b0ef1c16bea0fafcfd10fce282154d407a` |
