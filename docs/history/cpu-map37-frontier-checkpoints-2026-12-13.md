# Map-37 frontier checkpoint diagnosis

The quiet-frontier experiment documented in
[the earlier history](cpu-search-quiet-frontier-2026-12-13.md) moved East once
at execution 1969, then retired as `candidateMissing` at 1972. A bounded
diagnostic captured the already-modelled East branches at rollout offsets
2, 5, 8 and 11. It did not add rollouts, change selection or inspect hidden
state.

## The continuation remains valid

At 1969 all four combinations of rival hypothesis (`continue` or `counter`)
and simulation order keep both actors alive. The focal x coordinates are
8819, 8972, 9126 and 9280; the final checkpoint enters column 9.

After the native East admission, all four modeled branches of the East root
complete again at 1972.
Their focal x coordinates are 8972, 9126, 9280 and 9433. Both actors remain
alive in every branch, and the East score `[0,2,0,0,-153,-729]` preserves the
ordinary winner's first four fields `[0,2,0,0,77,-192]`. All eight roots were
attempted: each movement root completed and each plant root was rejected at
`branch_rejected`. Work was not exhausted.

The direction filter removes East before the selection can compare its
completed branches. On renewal, the rule assigns the committed East direction to `axis`
and then filters candidates to directions perpendicular to that axis. The
valid East continuation is excluded by construction, producing
`candidateMissing`. The successful fixed witness at executions 10744, 10747,
10750 and 10753 shows four live, monotonic East branches. Search physically
enters column 9 on update 10754. The next decision records `originExited`
and releases the witness for execution 10756.

Retain the initial perpendicular selection and require the committed direction
during an active renewal in the next focused experiment. This fixture covers
one quiet, fully visible trajectory. Promotion still requires the protected
cases and the wider frozen cohort.

## Reproduction

Apply the [checkpoint diagnostic patch](fixtures/retained-search-map37-checkpoints.patch)
to `target/cpu-map37-quiet-frontier-development/source`. The delta changes or
adds nine files and preserves 2,850 files byte for byte. Build the server
library tests in release mode with Rust 1.99.1 and `cpu-experiments`, then run
the ignored exact selector ending in
`map37_checkpoint_diagnosis::selected_map37_checkpoint_diagnosis`. The same
binary's inactive `map37_frontier_ranking` selector is the control.

The three diagnostic arms preserve exact shadow and Replay43, empty pending
queues and no outstanding controllers. Their physical fingerprints are
`339a128376c058e0` (inactive control), `750ca0e7ff350474` (one-pulse quiet
experiment) and `30aab40601067d45` (four-pulse fixed witness).

| Evidence | SHA-256 |
| --- | --- |
| Archive patch | `524a44d2f5a3cfe2bfb27a5e4e01dbaa1806ad23d7176a36452b0cd607eb3d4f` |
| Source proof | `277e7499af98c2d1cbcdd9d26490c2f97f01d0318700eeeddb7276d69d990920` |
| Source manifest | `7dfd17a12995bb6a187777d1f2b55fb70df2a336a2860cd90f099b2058fb37af` |
| Release build record | `4f177b8bc8619899af4b2858e84d3726303598bd96214d635998534799235dca` |
| Immutable server executable | `3302a6c7fb2b22f6ae2cb75044697f2a9b1395563dea484c53e1cadd02b85baf` |
| Focused release log | `c291eb0be92939432cd1a3555163d7edce0591597ee16967457f80f0cca969a7` |
| Inactive release log | `ae70e9735dc2deed20b9dde08eea3f4edf6aeed76565ef3163a8354ac5875334` |
| Compact checkpoint evidence | `ce0238e9fc9a6a057b1308454c203f1f8d6ed11bfc77848a8974ac38e80a6d3d` |
