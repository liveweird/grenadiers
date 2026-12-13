# Search retirement across a real roster-owner lifecycle

The [occupied-mailbox experiment](cpu-search-renewal-occupied-mailbox-2026-12-13.md)
drives the Driver directly. This follow-up attaches that Search controller to
a real `PreparedRosterOwner` through a test-only hook. The fixture uses two
human-configured seats and gives Search control of Seat One. Seat Two plays
one scripted bomb through the ordinary owner handle.

The owner projects the fair Seat One view on eligible running publications
and services Search before the next simulation step. Non-running lifecycle
transitions invalidate the current authority. The laboratory controller
cancels and drops its current slot when the owner exits. A retired worker
receiver can still be drained without admitting any result from it.

## Resume, the next round and shutdown

A real native worker takes the first Search job and waits on a test gate.
The owner advances through the missed pre-step and two further planning
cadences while the worker keeps its sender open. Both arms observe these
checkpoints.

| Checkpoint | Physical tick | Round | Input generation | Worker submissions | Committed worker results |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retired worker, two blocked cadences | 189 | 1 | 1 | 1 | 0 |
| Same-round resume | 189 | 1 | 2 | 1 | 0 |
| Next generated round running | 731 | 2 | 2 | 1 | 0 |

The same-round resume updates the input fence. The second round originates
from ordinary bomb damage and the normal result hold and countdown.
Neither world can apply a late result or a fallback from the open retired
sender. The tests cover both ways the sender can finish.

- Release before shutdown. The owner drains one cancelled job, submits a
  fresh job in round two and commits its result. Both jobs finish and the
  owner closes with its mailbox drained.
- Release after shutdown. The owner publishes closure and invokes its
  cleanup callback exactly once while the retired sender remains open.
  The shared planner stays alive until the test releases and joins the
  worker. Its sole job finishes cancelled.

These are paused-clock lifecycle tests with real worker threads. They
exercise one fixed v21 room and this generated next-round transition.
The separate [paced reports](cpu-search-renewal-repeated-load-2026-12-13.md)
cover elapsed timing and exact Replay43 in their test-owned Drivers.

## Reproduction

Materialize the [occupied mailbox fixture](cpu-search-renewal-occupied-mailbox-2026-12-13.md#verification)
and apply the [native-owner lifecycle delta](fixtures/retained-search-renewal-native-owner.patch).
The delta changes or adds 14 files and preserves 2,856 byte for byte.
Build with Rust 1.99.1 and `cpu-experiments`.

- `selected_real_owner --nocapture`
- `paced_driver::boundary_tests`
- `worker::search_shadow_tests`

The two owner tests, two Driver boundary tests and seven native worker tests
pass. Local evidence is in `target/cpu-renewal-native-owner/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-native-owner-final` | `eeefdbf6bd972910d5422d4d7916d37f8ec98c40d44b99b00b986b5cf69f98bf` |
| `source-proof.json` | `14a60e29519b231bf30e48d52b24d39bc358ed2576c30a1fa96db0a76f301a53` |
| `native-owner-bounded-build.jsonl` | `6dd28d1e22ccaba7f03bd3070813539b1301a2a3267646fa86bf761d2bde1c15` |
| `native-owner-focused-final.log` | `7f2f6334a12c529edf518e1c1b643b66c75b2a535d931037e4a2707daca3cc20` |
| `native-owner-boundary-final.log` | `a46587b5abeb63f7d95374803a923579bf732d8a204163e5d80df9a706092317` |
| `native-owner-worker-final.log` | `b09fe89808976d8ab9f7561d1f20570dca267d16c7f09046c8e51543a4bb2bbc` |
