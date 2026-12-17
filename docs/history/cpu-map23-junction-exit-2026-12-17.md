# Map 23 early east turn

The [native escape comparison](cpu-map23-next-escape-2026-12-17.md#what-the-controllers-actually-did)
identified a wait at `(1,5)` after the fourth frontier decision. This replay
starts from the arm that kept the fourth bomb. At observation 4806,
Search has executed Stop and is at `(1536,5489)`, 143 fixed-point
units from the row center. Its retained escape expects the chain
detonation at 4909 and retires at 4939.

The evaluator replaces the Stop at execution 4807 with a fresh east route.
It preserves the observed bomb identity and chain forecast and uses the
ordinary movement model and both collision orders. The modeled route
advances east until 4830 and then stops at `(2570,5632)` in `(2,5)`
through flame expiry at 4939. The original decision used 5,380 units.
The complete decision with the extra proof used 11,325 of 65,536.

At the next observation, the replacement is a continuation for an older
bomb. The ordinary renewal guard therefore requires proof through the
latest visible bomb's nominal fuse and flames. Bomb 42's nominal fuse
ends at 4924, which gives a deadline of 4954. The first experiment
covers the actual chain but its continuation clears before the next
renewal. At 4810 the controller chooses South, then plants while
turning east at 4813.

The second arm extends the stopped proof to 4954 using the same two
movement orders and exact chain forecast. It costs 11,477 units and
the renewal accepts at 4810. The controller keeps East and selects
a fresh plant then, superseding the proposed stopped suffix.

| Native result | Retained Stop | Proof through chain expiry | Proof through nominal expiry |
| --- | ---: | ---: | ---: |
| First eastward movement | 4944 | 4809 | 4809 |
| Search tile at chain detonation 4909 | `(1,5)` | `(4,5)` | `(4,5)` |
| Search alive at 4939 | Yes | Yes | Yes |
| Full round | Timeout draw | Timeout draw | Timeout draw |

Both experiments preserve accepted inputs and physical steps through the
observation at 4806. The early eastward movement saves 135 updates.
The later position in `(4,5)` includes the responsive controller's
subsequent bomb plan. All three rounds time out at 10,800 running
updates, and exact shadow and accepted-input replay pass.

## Reproduction

Start from the [native exit trace stage](cpu-map23-next-escape-2026-12-17.md#reproduction).
Apply the [junction exit fixture](fixtures/retained-search-map23-junction-exit.patch)
with `git apply --unidiff-zero`. Build the server library tests with Rust
1.99.1 and run the native paired comparison.

```sh
cargo test -p grenadiers-server --features cpu-experiments --lib --release \
  selected_map23_frontier_lane_prefix_boundary -- --ignored --nocapture --test-threads=1
```

The test pins the bomb identity, both deadlines, the accepted prefix,
first eastward movement and both timeout fingerprints. Local output
`target/challenger-map23-junction-exit/final.log` has SHA-256
`f830a8a077f69e008b1dc3582dbfd46409c63a8670b7c057d36c27107ea0aea1`.
