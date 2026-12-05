# Map-37 escape investigation — 2026-12-05

Investigated frozen source `bd909146523c182684be851e2051518ad99c0c04`, arena 37, rotated Search
seat, through private test instrumentation. The original trace reproduces physical fingerprint
`417caf4384d98b50` and exact shadow/replay. No product policy or frozen reference was edited.
Artifacts and privately instrumented source remain under `target/cpu-map37-investigation/`.

At observed tick 6924 Search's East move completes. At 6927 the rival's first modeled update
crosses a row boundary: y=11192→11243 changes its Counter bomb placement from `(13,10)` to
`(13,11)`. Every straight movement root then rejects during survival rollout, rather than
admission, binding, scoring, unsupported mechanics or budget exhaustion. East reaches
`(10049,11776)` after three modeled updates but dies at 7108 under Counter/OwnFirst.

The real rival bomb is born later, at 6964 in `(13,11)`, range five; it kills the original
actor at 7144. Search remains in place after its repeated refusals. The current movement
language offers straight roots and early/adjacent plant-bound turns; it cannot express the
longer non-plant East approach followed by North.

A separate fixed ordinary-input tape publishes every three updates. East reaches x=11893 at
6966; North uses real assisted turning to align x=11776 by 6969. The actor reaches
`(11776,9589)`, survives the real 7144 hazard window, and preserves shadow/replay exactness.
Its deliberately changed physical fingerprint is `29b685bf4170af24`.

A public Observation plus accepted History probe at confirmed-stop tick 7143 matches the real
endpoint/alive result under both movement priorities. The earlier moving-basis probe at 6987
correctly refuses `UnconfirmedStop`; no residual was invented. The both-order check holds the
rival stationary and validates only that confirmed-stop hazard boundary.

This establishes a physically representable escape for one fixed tape, not robust policy
avoidability or an unavoidable-death label. The next bounded experiment should test non-plant
approach-then-turn candidates through existing rollout, admission, scoring and work limits.
Pinned Rust 1.99.1 Docker probes pass 1/1 for original-case diagnostics and 1/1 for the fixed-tape
model test. No host Cargo build or held-out evaluation was used.
