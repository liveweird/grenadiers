# Retained Search map-29 candidate rejections — 2026-12-12

The [retained map-37 replay](cpu-map37-retained-2026-12-12.md) locates the
only remaining losing trajectory in the v1.3.55 Search matrix on map 29.
The [earlier exact inspection](cpu-candidate-coverage-2026-12-06.md)
recorded that all eight roots and both generated approaches failed at
observed tick 8814, before the rival placed its actual bomb. It did not
identify where the planner rejected them.

The extended observer kept one rejection per independently evaluated
candidate. At tick 8814, all ten first failing branches survived the three
updates Search would commit. Each first failed with modeled damage at
offset 180, execution tick 8995.

| Candidates | First failing branch | Only modeled bomb placement |
| --- | --- | --- |
| Four move roots | Counter, own movement first | Rival bomb at column 7, row 3, range 4 |
| Two approach programs | Counter, own movement first | Rival bomb at column 7, row 3, range 4 |
| Four plant roots | Continue, own movement first | Search bomb at column 7, row 2, range 3 |

Each listed bomb was modeled as starting at tick 8815 and detonating at
8995. Both approaches switched immediately from their nominal east root
to north or south, leaving the modeled actor in column 7. The earlier
[public trace](cpu-earlier-movement-2026-12-06.md) records walls beside the
actor's row-2 cell and soft blocks beside the north junction at row 1.
The result narrows the next experiment to a route that can reach a side
exit before the corridor closes. Any such route still requires exact
closed-loop validation and the protected Reactive win.

The native map-29 match reproduced fingerprint `15be4c82bdf5436c` and
death at tick 9007, with exact shadow, Replay43 and full-inspection control
replay. At the two earlier samples, the repeated decisions still selected
West and East in order. The observer retains the original work budget and
required forecasts. Each explanatory row has a fresh 65,536-unit budget,
so successful explanation setup does not establish additional work
available to the ordinary decision.

## Reproduction

Apply the [exact candidate fixture](fixtures/retained-search-candidate-explanation.patch)
and then the [rejection witness delta](fixtures/retained-search-map29-rejections.patch)
to a fresh archive of `606cae9c2edea940b260d541197559b386d262a5`.
Follow the [offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the same ignored `selected_map_29_exact_candidate_explanation_probe`
test. The record for observed tick 8814 includes the ten structured
rejection rows. When a precheck collapses stationary survival and early
death, the witness reports prefix survival as unknown.

The final release build passed 153 experimental Core tests and the selected
native server probe. Both historical patches reproduce the six modified
files byte for byte, with 2,791 files identical to the accepted explanation
fixture. The repository and formatting checks passed.

Local evidence is in `target/cpu-map29-rejection-audit/`. The final
observer executable SHA-256 is
`bcaba5d3d0547a1dd11cc9bb75e7ecbe45c40bb7c1b43cff432f8580990fcbc1`.
The structured `checked-rejections.json` SHA-256 is
`035540cc9e968cab0b5caafbc474e8a337ef609c77af1513845a0b2fa0f50f53`.
