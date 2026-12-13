# Fresh Search renewals while a cancelled job is still pending

The [workerless renewal](cpu-search-renewal-workerless-2026-12-13.md)
covers a denied submission or a dropped reply. The
[consecutive renewal comparison](cpu-search-renewal-consecutive-2026-12-13.md)
covers adjacent missed deadlines after each job releases its reply sender.
Here, the original cancelled job stays in the queue through two following
cadences. That keeps its reply receiver open and prevents another worker
submission.

The test-owned Driver separates the retired worker receiver from current
admission authority. A retired receiver can only be drained. The owner can
stage a new receiver-less token while it waits for cancellation, provided
that a fresh fair observation and an immediately preceding accepted fallback
pass the existing consecutive renewal checks. The current token goes through
the ordinary world, round, tick and input-generation checks and uses the
same planning allowance. No second worker job is submitted while the retired
receiver remains open. Missing renewal evidence leaves the prior occupancy
restriction in effect.

## Controlled results

The fixture skips Search queue service from 1779 through 1785. It resumes
queue service at 1786 and observes one cancelled worker job in both arms.
Hard70's separate queue continues to receive service.

| Arm through the 1,800-update window | Fallback executions | Admitted actions | Physical result |
| --- | --- | ---: | --- |
| Ordinary on-time control | None | 1,066 | Both survive, `fb0934a87dc74b13` |
| Older mailbox rule | 1780 | 962 | Hard70 wins at update 1,711 |
| Fresh owner-only renewals | 1780, 1783, 1786 | 1,066 | Exact control trajectory |
| Same-tick input fence at 1782 | 1780 | 962 | Pending generation rejected |
| Early ineligible missed slot | None | 1,060 | Both survive |

The recovered arm admits the same 1,066 typed inputs in order and preserves
the 9,897,840-unit focal controller total. The three renewals cost 6,493,
6,400 and 6,298 units. The last two use fresh owner-only tokens with no
additional worker job. Search submits 597 jobs versus 599 in the control,
with zero queue denials. The input fence prevents a focal admission at 1782.
In the early-miss arm, both occupied cadence slots lack prior renewal
authority and admit no fallback. Shadow and Replay43 agree in every arm.

The fixture exercises deterministic queue service in one match. It leaves
concurrent load and round or world changes with an open retired sender for
separate evidence. The shipped CPU remains Hard70.

## Verification

Materialize the [workerless archive](cpu-search-renewal-workerless-2026-12-13.md)
and apply the [occupied mailbox delta](fixtures/retained-search-renewal-occupied-mailbox.patch).
The delta changes or adds seven files and preserves 2,861 files byte for byte.
Build with Rust 1.99.1 and `cpu-experiments`.

- `selected_paced_retiring_mailbox --ignored --nocapture`
- `selected_paced_workerless_renewal --ignored --nocapture`
- `selected_paced_retained_renewal_fallback --ignored --nocapture`
- `paced_driver::boundary_tests`

Each selector passes both tests. Local evidence is in
`target/cpu-renewal-occupied-mailbox/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-occupied-mailbox` | `7795647f0b5d3111fa665ff19d0469805daddadd32ebcb0831ae38171cabca29` |
| `source-proof.json` | `41ea37dff8a7e750e76e5438afdba463775d5b370f8e8dce3bdc8f1930e2598d` |
| `occupied-build.jsonl` | `db96798ac4b34b7674b6cf22cab7c8c89d5134419080b315740129c346a72fa6` |
| `occupied-focused.log` | `09a8d44bf4aab9d229d6425fae9c01b1beb9c72173bf42d633fde7d28794148b` |
| `occupied-boundary.log` | `f0dabf220e571f66e082f6e53786a010f9738c8711d1c3733a65bd5468855143` |
| `occupied-previous-renewal.log` | `daf8074cf2ad9ea6628248a66b94e5a720635ba3c9c448192b35878a1286895a` |
| `occupied-previous-workerless.log` | `ed2cf2c9a3d27ffc669f96df5de9d2bf3a63f27c8ce7481275bef49ff6c5ae99` |
