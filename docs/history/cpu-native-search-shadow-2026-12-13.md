# Search shadow delivery on native planning workers

This experiment replays three frozen, recipient-visible Search decisions
on the real two-worker planning pool alongside Hard70. The tape comes
from map 17, seat One versus Standard62, using simulation seed 101 and
controller seeds 47 and 31. It captures the first completed fresh plant,
the first accepted retained renewal, and the published sideways choice
at execution 1273. Each decision carries its observed inputs, pre-decision
history and expected result. The worker runs the frozen Search policy
configuration inside its own thread and returns the complete decision.

## The execution slot

The tape's source clock and the real owner clock have separate roles. The
worker computes for the source observation plus one update, exactly as
the synchronous controller does. The owner submits at an actual running
publication and checks the result before stepping the next live update.
It retires pending work when the round changes or that exact slot passes.
The real owner clock supplies the scheduled deadline and the observed
pre-step service point. A result can meet the service point after the
scheduled deadline, so the two counts are reported separately.

Hard70 provides all applied CPU movement and manual actions. The lab tape
supplies supported Search observations while the four-player native load
exercises environment and equipment outside the Search model. The owner
records Search results as timing and equality data alongside the live CPU
workload.

Report preparation, enqueue-to-dequeue time, worker execution and
result-to-service delay separately. Those distributions cover timely
results. The report also counts missed slots, cancellation and drained
mailboxes. An isolated child includes tape preparation, countdown, both
controllers, the real owner, shutdown and test-only trace storage.

## Observed delivery

Each load ran once in an isolated macOS arm64 release subprocess with a
30-second active measurement window. Each room has one human seat,
three Hard70 seats and an additional replayed Search workload. Job counts
span the first running publication through owner shutdown. Publication
lag comes from the observation window. Every timely result matches the
frozen decision and charged work.

| Rooms | Search jobs | Available at exact pre-step | Completed by scheduled deadline | Missed pre-step | Cancelled before slot | Owner lag p99 | Peak RSS |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 481 | 481 | 481 | 0 | 0 | 4.131 ms | 22,691,840 bytes |
| 8 | 3,925 | 3,897 | 3,844 | 25 | 3 | 4.483 ms | 42,221,568 bytes |

At eight rooms, 53 results complete after the scheduled deadline and
before the actual pre-step. The owner discards two results arriving after
their slots. Misses span all three tape decisions. The queue accepts all
submissions in both loads. Native Hard70 delivers 379 and 2,981 jobs
respectively, with reconciled shutdown and worker join. The largest
observed frame is 8,383 bytes.

Among timely decisions, p99 queue time is 4.781 ms in one room and
13.721 ms in eight. Worker execution p99 is 0.682 and 0.608 ms
respectively. These distributions describe successful arrivals and
leave the latency of missed decisions unmeasured. The results show
how often this fixed replay workload reached the next live update on
one host. The [controlled application follow-up](cpu-applied-search-worker-2026-12-13.md)
verifies ordinary Search admission separately.

## Verification

The tape fixture verifies all three complete decisions and their charged
work against the synchronous controller. Seven worker tests cover exact
output, independent progress on the two native threads, cancellation after
queueing and dequeue, receipt validation, bounded submission and a closed
result channel. Owner tests cover an already-expired result, a result from
an older round, and a running publication after a round clock offset.
Nineteen existing native worker regressions pass. The 96 inactive-shadow
development reports reproduce the saved cohort outside four elapsed-time
fields, with exact shadow and Replay43. A default-feature build also passes.

## Reproduction

Materialize the archive through the [sideways development screen](cpu-map17-structural-stalls-2026-12-13.md#the-sideways-preference-across-the-development-league)
and apply the [native Search shadow delta](fixtures/retained-search-native-shadow.patch).
It changes or adds 19 files and preserves 2,832 source files byte for byte.
Build the release server library tests with Rust 1.99.1 and
`cpu-experiments`. Use `--list` to resolve the full test selector, then
`--exact --ignored --nocapture --test-threads=1` for the tape and two
fresh-process load tests.

- `league::selected_search_snapshot_tape_fixture`
- `native_search_shadow_load_tests::native_search_shadow_one_room`
- `native_search_shadow_load_tests::native_search_shadow_eight_rooms`

Local evidence is in `target/cpu-native-search-shadow/`. Use the
[fresh-process launcher](../../scripts/cpu_memory_isolation.py) for the load
measurements, one child per workload.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `05bff195e676d80dc7d70f30fa40519cc04550133ce1444c7f9d32be603b7e21` |
| Source proof | `d3da574e9151d364e81cfb73a3411b3e40d620aa31b912c51846a7fbbaf91d11` |
| Cargo artifacts | `16654848b4be5f6957e16241809f2cb3edfb9839027b36c92d3471e5160bc992` |
| Capture script | `63c7be5e994728c06ae5ca995da131db41f74590a31838f9b67422298b15b632` |
| Inactive development reports | `e1d91b95760bf2cafc81972be0d2f4b609dca72b7239a7c0d78c3dfb6be8f054` |
| One-room measurement | `bad147d61406d3c43b0a7c6370bf7439b1350f6a7471732ca3ec157f067869af` |
| Eight-room measurement | `4bebd673889f923af6aa13fde52929ff38e4b21381fdd192c4f1a4275facdae3` |
