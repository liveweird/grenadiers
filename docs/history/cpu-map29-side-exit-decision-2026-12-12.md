# Retained Search map-29 side-exit decision

The [side-exit experiment](cpu-map29-side-exit-2026-12-12.md) tried one
southbound alternative to the original northbound escape on map 29 against
Hard70. An observer recorded the completed comparison at observed tick 8556,
for execution at tick 8557. It used the original seat assignment and arena,
simulation, focal and opponent seeds (29, 101, 47 and 31).

## Why Search kept north

Both plans moved east, planted a range-three bomb at column 6, row 3 at
tick 8557 and turned at tick 8587. North ended at tick 8617 and south extended
to tick 8629. The same-plant check passed. The alternate used 8,793 units of
work, bringing the decision from 48,792 to 57,585 units.

| Score component in comparison order | North | South |
| --- | ---: | ---: |
| Worst terminal result | 0 | 0 |
| Winning hypotheses | 2 | 2 |
| Demolition | 0 | 0 |
| Minimum projected upgrades | 1 | 0 |
| Worst committed progress | 154 | 154 |
| Final approach | −8,615 | −6,158 |

Both independent win checks passed. The comparison of the first five score
components rejected south at minimum projected upgrades, the first unequal
component. The minimum is taken across evaluated rollouts and counts pickups
that increase the simulated player's stats. The replacement rule excludes
final approach, where south scored higher.

The [pickup provenance replay](cpu-map29-pickup-provenance-2026-12-12.md)
identifies an extra bomb that every north rollout credited and verifies its
collection in the native match. The [paired replay](cpu-map29-south-replay-2026-12-12.md)
measures the effect of taking south.

## Verification

The observer captured one completed comparison without rerunning evaluation
or charging game work. The native match reproduced the original candidate's
loss, fingerprint `15be4c82bdf5436c` and 8,827 running updates. Shadow and
Replay43 were exact, with 5,083 accepted ordinary actions, zero CPU actions,
an empty input queue and zero outstanding controllers. The full report,
including all 5,886 schedule entries, matched the saved candidate run after
excluding only `controllerTimeNanos`, `timeNanos`, `evaluatorTimeNanos` and
`waitMetricStartCaptureTimeNanos`.

Apply the [side-exit fixture](fixtures/retained-search-side-exit.patch) and
then the [decision observer delta](fixtures/retained-search-side-exit-decision.patch)
to a clean archive of `606cae9c2edea940b260d541197559b386d262a5`. Both patches
apply without fuzz. The observer delta reproduced seven changed files byte
for byte, with 2,792 files unchanged from the side-exit fixture.
Build the archived Core and server release libraries with `cpu-experiments`
under the [offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the server test below with `--exact --ignored --nocapture --test-threads=1`.

```text
game::rooms::roster_owner::cpu_challenger::league::side_exit_decision_tests::selected_map_29_side_exit_replacement_witness
```

The native test and 158 release experimental Core tests passed. The raw
`GRENADIERS_CPU_MAP29_REPLACEMENT=` record uses the table's score order and
reports alternate-only work. Local evidence is under
`target/cpu-map29-side-exit-decision/`. The server executable SHA-256 is
`34d79d25c34ac7c2688e5a78e53e027b416d11f459ff43f277da683cb8a288b4`.
The checked assessment SHA-256 is
`6db2bbcce1822334bf92c326bdf0bca258b8d687b236071223f627f59698c3ed`.
