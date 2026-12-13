# Qualifying Search's opening breach route

On Map 29, Seat One against Reactive, the plant-first controller wins.
Recomputing a route through soft blocks turns that same case into a loss.
The recomputing policy also creates the opening that lets the board-derived
junction turn win on Map 31. This comparison tests whether Search can keep
both wins using the opening board to choose its routing policy.
[Junction development screen](cpu-junction-recovery-development-2026-12-13.md)

## The qualification rule

At the first quiet Frontier decision, Search compares the ranked route
toward the rival with the best route starting from its ordinary Frontier
approach. It uses the same weighted terrain search for both. The guard
enables recomputing only when the ranked route starts from a different
approach and requires strictly fewer soft blocks to be cleared. Walking
distance and coordinate order still break route ties within the search.
The opening decision applies to the rest of the replay for that actor.
Search pays for the scan within the existing decision budget.

## The Map 29 loss

At update 183 both policies choose `(2, 1)` as the opening approach.
Search clears `(3, 1)` at update 376 and `(3, 3)` at 1045 in both
replays. The inputs and physical steps continue to match until the next
route recomputation at update 1509. Search is near the center of `(1, 4)`
in both. Plant-first admits West for execution 1510 toward the ordinary
target `(1, 4)`. Recomputing admits North toward `(5, 2)` to reach the
barrier at `(5, 3)`. This is the first accepted input and physical
divergence in both seed labels.

The recomputing replay later takes refuge at `(11, 2)`. Reactive plants
at `(11, 3)` at 6679 and wins when the bomb detonates at 6859. The
plant-first replay also uses `(11, 2)` as a refuge. Search leaves it and
later wins when its bomb at `(10, 7)` detonates at update 9130.
The timelines show the result of changing the routing
policy and the opponent's subsequent responses. [Earlier Map 29 refuge comparison](cpu-map29-protected-2026-12-13.md)

## Focused guard results

| Replay | Ordinary opening route | Ranked opening route | Guard decision | Guarded result |
| --- | --- | --- | --- | --- |
| Map 29, Seat One vs. Reactive | `(2, 1)`, 8 breaches, 22 steps | `(2, 1)`, 8 breaches, 22 steps | Keep ordinary routing | Win `413fecd6f0132214` |
| Map 31, Seat One vs. Reactive | `(2, 1)`, 11 breaches, 22 steps | `(1, 3)`, 10 breaches, 22 steps | Enable recomputing | Win `1a3c24a0d1e07dca` |

The opening guard preserves Map 29's plant-first inputs and physical
steps. On Map 31 it preserves the combined policy's inputs and physical
steps, including the West turn at the junction. Both seed labels produce
the same result on each map. The opening scans use 1,257 work units on
Map 29 and 1,323 on Map 31.

## Full development comparison

The guarded policy runs all 96 existing development case keys. It admits
recomputing in 56 cases and declines it in 40. The comparisons use the
recorded controls from earlier native experiments and match on map,
seat, simulation seed and opponent. Replay and admission checks apply to
each guarded run. [Earlier matched baselines](cpu-plant-first-hard70-2026-12-13.md)

| Policy | Wins | Draws | Losses | Points out of 96 | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Recomputing route with junction recovery | 16 | 74 | 6 | 53 | 1.097% |
| Qualified opening with junction recovery | 18 | 74 | 4 | 55 | 1.222% |
| Earlier plant-first archive | 22 | 74 | 0 | 59 | 0.932% |
| Earlier Hard70 archive | 30 | 56 | 10 | 58 | 0.087% |

The four remaining losses are Map 31 Seat Two against Standard62 and
Map 43 Seat Two against Hard70, both seed labels in each case. The
guarded policy records 11,568 non-exempt stationary updates out of
946,684 controllable updates. The plant-first archive records 8,920
out of 957,262. The qualified route raises the stationary rate by about
31% relative to plant-first. Keep plant-first as the development
control. The opening scan estimates demolition cost. The opponent's
response and Search's survival depend on the decisions that follow.

## Reproduction

Apply the [opening guard fixture](fixtures/retained-search-map29-route-guard.patch)
after the [junction development stage](cpu-junction-recovery-development-2026-12-13.md#reproduction).
The reconstruction changes or adds nine files and preserves 2,874 files.
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.

- `selected_map29_route_regression_native_diagnostic --ignored --nocapture`
  pins the original Map 29 divergence and outcomes.
- `selected_map29_map31_qualified_opening_native_comparison --ignored --nocapture`
  pins both guarded wins and the accepted-input and physical equality with
  their respective winning controls.
- `selected_route_guard_development --ignored --nocapture --test-threads=8`
  runs the eight development maps.

All ten native server selectors and 202 core CPU experiment tests passed.
The native runs had exact shadow and accepted-input replay with zero
rejections. Repository checks passed. Local evidence is under
`target/cpu-map29-route-guard/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-route-pinned` | `59007c6ca8e454c23d71d84a8e3c1100497924d7e3faa7ca350763166f3226a7` |
| `source-proof.json` | `18bc84ca5211f1d4c969167759a118c8fc6616982f71a369b42dca68a27f9706` |
| `build-pinned.jsonl` | `53534de82b68c0010009c08b73943aaab0551d0a4279c40f7fd9fff21f82b994` |
| `diagnostic-pinned.stdout` | `914108b5e5e8103f8ccbd113f30ff6f8713a23ac471fda0a0a2cf3848a0150ae` |
| `guard-pinned.stdout` | `168b4c58b6eb51a6d8ee80e01f82d32b4a1ac75b808d511e7af3cc2279f1ad7a` |
| `development.stdout` | `60f3d7c216068a2c0694b2750593b475e255b90b2acb2f5fafb67913ca9f1670` |
| `core-pinned.stdout` | `d2b347312ef733f38e3f2c8fee3888404205668637f75e64c01d9a81145a3dcb` |
