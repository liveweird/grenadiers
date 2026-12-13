# An isolated Search miss that breaks an escape

In the [eight-room paced sample](cpu-paced-search-room-load-2026-12-13.md),
three Search jobs miss their pre-step and one match ends in a Hard70
win. This follow-up uses the same map 17, physical seats and seeds. It
steps the real Driver deterministically with separate manually driven
Search and Hard70 queues, so withholding Search leaves Hard70's delivery
schedule intact. The unchanged arm reproduces the one-room paced physical
fingerprint `fb0934a87dc74b13` and the count of 1,066 admitted human actions.

Each fault withholds one Search job for its exact pre-step and follows
ordinary admission and lease expiry. The test services subsequent jobs
normally. The missed worker is cancelled and never submits a late input.
Both sides receive the resulting live observations and can change their
later decisions. All four final inspections match shadow and Replay43.

| Observation → execution | Control movement | Movement after the miss | Observed outcome |
| --- | --- | --- | --- |
| 423 → 424 | North | Stop | Both alive at update 1,800 |
| 1,290 → 1,291 | West | Stop | Both alive at update 1,800 |
| 1,779 → 1,780 | West | Stop | Hard70 wins at update 1,711 |

## The decisive lease expiry

Search accepts West at observation 1776 in both arms. At 1779 the
control accepts another West and the treatment admits the Stop from the
expiring lease. The treatment has no focal admission in the sampled
1782–1800 window. The two Search bombs at `(5,1)` and `(4,1)`, ids 13
and 15, are already on the board before the miss. They chain at physical
tick 1891. The treatment's focal actor stands at `(3316,1536)`, in
column 3, row 1. Its cell has no previous flame and lies in the resulting
blast. Both actors survive that chain in the control.

The isolated miss produces the same result and elimination tick as the
eight-room loss. Its physical fingerprint is `1a3d2b5a1ec9152b`, while
the loaded room records `1e9765fc0aaced20`. The proof identifies a
sufficient cause in the controlled schedule. Full loaded-schedule
attribution and survival under a bounded fallback remain open.

## Reproduction

Materialize the [paced room-load fixture](cpu-paced-search-room-load-2026-12-13.md#reproduction)
and apply the [single-slot diagnosis delta](fixtures/retained-search-paced-miss-diagnosis.patch).
It changes or adds two files and preserves 2,859 files byte for byte.
Build the release server library tests with Rust 1.99.1 and `cpu-experiments`.
Resolve `selected_paced_missed_slot_consequences` using `--list` and pass
`--exact --ignored --nocapture`. Both existing paced boundary tests also
pass. Local evidence is in `target/cpu-paced-miss-diagnosis/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-paced-miss-final` | `3e1695376dde5d28a383e3029b173044355edce726a461c29ad4194274c5426d` |
| `source-proof.json` | `0c743dfb57892af559946ceb431cf995566a2f52dc0e0e18da26dc29ef59ce96` |
| `paced-miss-final-build.jsonl` | `469b604359ef5dffd65ce7c2797077acf91741ec077712c7c16678c8e1af03ce` |
| `paced-miss-final.log` | `86a616e79d738d0ed7cfbd9593bccfc60af3feb7c9befa9860e025a1dd4277ce` |
| `paced-miss-boundary-regressions.log` | `081403860b914de6ea98ba67fac8ed5056102880be38705d955f40a942cc71a9` |
