# Reaching a firing lane after the rival dodges

## Map 29 matched starting point

The [native interception](cpu-interception-development-2026-12-17.md#matched-native-trials)
places bomb 36 at `(5,4)` on update 9907. Standard62 changes its path at
9925. On update 9937, Search is crossing into row three and the retained
escape turns West. It stops at `(4,3)`. The rival stops at `(7,2)` and
remains there at detonation 10087. The bomb's flames expire at 10117.
Column seven offers a potential firing lane from `(7,3)`. There are no
visible pickups in the sampled window after the dodge.

## Checked eastward routes

Each pair retains the same bomb and accepted inputs through observation
9936. The alternate route uses the existing continuation proof. It
rebuilds the observed hazard forecast, checks both collision orders
against rival Continue and requires the destination to be safe through
continuation retirement at 10129. A refused proof keeps the normal lease.

| Trial | Native result |
| --- | --- |
| East toward `(6,3)`, ordinary replanning | The initial proof completed. Search replanted from `(5,3)` at 9940 and retreated. Both Search bombs chained at 10087 while the rival was at `(9,2)`. |
| East directly toward `(7,3)` or `(8,3)` | Both proofs refused. The existing West lease and physical trajectory held. |
| Prioritize renewed East toward `(6,3)` | Search entered `(6,3)` with its whole footprint at 9955 and stayed safe. The next bomb was still placed at 10774, the same tick and tile as in the control. |
| Recheck `(7,3)` at 9961 with 18 or 31 updates to move | Both proofs stopped short of the firing tile. The native trajectory matched the arm that stopped at `(6,3)`. |
| Recheck `(7,3)` with a 36-update bound and a fresh stop proof on arrival | Search entered `(7,3)` with its whole footprint at 9975 and safely stopped at 9976. Its next bomb was placed at 10870 in `(8,3)`, 96 updates later than the control's second bomb. The round ended before its fuse expired. |

The staging route's initial decision used 13,028 of 65,536 units. Seven
following accepted renewals prioritized the certified East movement over
the opportunity to replan or plant. The preference applies while the
original bomb is the only observed hazard and renewal accepts. The
18- and 31-update second legs end at `(7040,3584)` and `(7296,3584)`
in the model, short of full entry into `(7,3)`. The accepted 36-update
proof and arrival stop used 12,023 and 11,330 total decision units.
All arms time out at 10,800 running updates, and exact shadow and
accepted-input replay pass. Search reaches the firing lane early in the
final arm and still leaves without placing there.

At 9979 and 9982, all tested plant branches at the firing lane reject
because a fresh bomb would overlap the other actor's footprint at publication
in the model. At 10120 and 10123, after expiry, the modeled placements
never materialize in any tested direction. The diagnostic uses the ordinary
proof and queue, and no rejected plant is injected into the native replay.

## Map 37 comparison for the next trial

In the matched Map 37 Seat One replay against Hard70, Search already
heads East from `(9,5)` at 8896 after the first flames clear. It reaches
`(11,6)` and reverses between North and South while Hard70 stays in
`(12,7)`. At 9019, for example, Search is at fixed-point position
`(11776,6361)` with no visible bombs or fire, and the ordinary move is
North. Continuing South for one tile would reach the firing lane at
`(11,7)`. This is a separate movement decision in a quiet observation.

## Reproduction

Start from the [interception fixture](cpu-interception-development-2026-12-17.md#reproduction)
and apply the [follow-up fixture](fixtures/retained-search-interception-follow-up.patch)
using `git apply --unidiff-zero`. Run the following selectors with Rust
1.99.1 in the resulting source tree.

```sh
cargo test -p grenadiers-server --features cpu-experiments --lib -- \
  selected_interception_follow_up_ selected_interception_native_ \
  --ignored --nocapture --test-threads=5
```

The five selectors passed. Local output
`target/challenger-interception-follow-up/verified.log` has SHA-256
`c25c535d90afbda995ce08f22298b08ced7ab68cbd59a68943563d2ff1708d92`.
