# Quiet-frontier exit trigger does not generalize

The fixed map-37 witness in [the pressure audit](cpu-map37-offense-2026-12-13.md#four-checked-commands-open-the-east-tile)
shows that four validated East commands can leave a late North/South loop,
reach `(9,11)` and let ordinary Search bomb the newly reached frontier. This
follow-up tested whether an observed reversal pattern could initiate the same
bounded exit without map, tick, seat or opponent keys.

The opt-in rule required four consecutive accepted three-update directions
`A,B,A,B`, with `A` and `B` opposite, and five fair observations of the same
actor in the same cell. The view had to expose no bombs or flames, both
neighbors on the reversal axis had to be blocked and the ordinary result had
to remain a Frontier move without a continuation. All eight ordinary root
slots had to be attempted without exhaustion. A perpendicular move qualified
only when all four existing modeled branches reached the same adjacent open
cell after 12 updates, exposed a previously non-adjacent soft block and
preserved the ordinary winner's first four score fields. Each accepted pulse
was revalidated and the attempt retired permanently on a missing candidate,
hazard, plant, failed admission, failed progress, speed change, cell entry or
four-pulse cap.

## The first qualifying history is too early

The hypothesis was incorrect: the known late loop is not the first qualifying
quiet residence. At observations 1956, 1959, 1962, 1965 and 1968, actor 2 is
already in `(8,11)` with visible actors, no bombs, no flames and no ordinary
input rejection. Accepted executions 1957, 1960, 1963 and 1966 are
North, South, North and South; none accepts a bomb. The East tile `(9,11)` is
open and its northern neighbor `(9,10)` contains a visible soft block.

At execution 1969 all eight root slots are attempted without exhaustion. The
ordinary North and candidate East scores are respectively
`[0,2,0,0,-76,-192]` and `[0,2,0,0,-76,-576]`, so East exactly preserves the
four tactical fields. Native motion changes `x` from 8704 at tick 1968 to 8819
at tick 1971 but remains in column 8. At execution 1972 all eight roots are
again attempted, but no perpendicular candidate satisfies the fixed endpoint
and exposure contract. The witness retires as `candidateMissing`; ordinary
movement returns the actor toward `x=8704` and the rule cannot retry during
that uninterrupted residence.

| Arm | Substitutions | Entered `(9,11)` from 10744 | Own bomb from 10744 | Result | Fingerprint |
| --- | ---: | --- | --- | --- | --- |
| Inactive control | 0 | No | No | Timeout draw | `339a128376c058e0` |
| Quiet-frontier rule | 1 | No | No | Timeout draw | `750ca0e7ff350474` |

Both reports retain 70 non-exempt stationary updates, exact shadow and
Replay43, with an empty pending queue and no outstanding controller. The test
therefore rejects this trigger rather than weakening the fixed gates after the
result. No protected or 96-case screen was run.

## Reproduction

Materialize the direct root-ranking archive documented in
[the pressure audit](cpu-map37-offense-2026-12-13.md#why-east-loses-the-ordinary-comparison)
and apply the [quiet-frontier delta](fixtures/retained-search-quiet-frontier.patch).
The patch changes or adds ten files and preserves 2,846 files byte for byte.
Applying it to `target/cpu-map37-frontier-ranking/source` reproduces the frozen
source manifest with empty recursive and per-file hash diffs. The largest
changed fixture source is 400 lines.

Build the server library tests in release mode with Rust 1.99.1 and
`cpu-experiments`. Resolve and run the ignored test ending in
`map37_quiet_frontier::selected_map37_quiet_frontier_development` with
`--exact --ignored --nocapture`. The same immutable binary's inactive
`map37_frontier_ranking::selected_map37_frontier_ranking` test reproduces the
ranking witness. Local evidence is in
`target/cpu-map37-quiet-frontier-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Archive patch | `706b2253b7c649d09475c82cbdfaad3edbadef595341486aa4f35a843d6278e6` |
| Source proof | `c6c158aa160005076777e8ffb1986418f5fd0e19ee74590257bea86e4ea751c2` |
| Source manifest | `bc5ca9bc59300e1a436146be90c43b55a63063aa8568c9b902e6069964d10125` |
| Release build | `2a8dea4a5ac922d611761e5590488910fc98af7626ea2bd2da8338e5ddbca2b8` |
| Server executable | `7ed5e5cea1b35b94e2665749830e012796e2f9faea184d99661e5674c8385573` |
| Paired native log | `5c4a6704bb42c1ed6a389197de7072dd9962a161426aa88350822e0543337fb3` |
| Inactive ranking log | `24b0d33a3e185c61bc5e056bd7bd11dd8194389600c8552a6aaa254dfdfeef55` |
| Compact evidence | `9df06d323358e758904f29bb657d24fc7719e085c3195bc92d2bd52f23c53a71` |
