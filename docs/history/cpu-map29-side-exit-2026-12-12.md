# Retained Search map-29 bomb escape experiment — 2026-12-12

## Earlier route commitment

Two bounded observer runs on the v1.3.55-equivalent source
`606cae9c2edea940b260d541197559b386d262a5` captured 160 decisions at observed
ticks 8280–8757. Both prefixes ended at their declared caps, with exact shadow
and Replay43. The
[terminal baseline](cpu-map29-rejections-2026-12-12.md) remains the native
loss at tick 9007.

At observed tick 8556, Search chose to plant while moving east at position
`(6233, 3584)`. It planted at physical tick 8557 and kept moving east until
the junction at column 7, row 3. Its bound escape turned north at tick 8587
and stopped at tick 8617. The north arm has walls or soft blocks on both sides
and ends at the arena wall. The south arm opens onto another junction at
column 7, row 5. This commitment precedes the horizontal reversals and refusal
documented in the [later window](cpu-earlier-movement-2026-12-06.md).

## Candidate and comparison

Refine only the completed, fresh bent plant selected by ordinary Search on
a clear board. When visible terrain proves its chosen arm is a short dead
end and the opposite arm leads to an open side exit within two cells, try
one escape toward that exit. Reuse the initial movement, bomb placement,
forecast and continuation binding. Extend the second leg when needed, to
at most 120 updates. Keep the original result if the alternate fails
evaluation, cannot bind the same plant, lowers predicted wins or loses the
lexicographic comparison on the first five score components. The evaluation
uses the work remaining after ordinary
ranking, within the same 65,536-unit decision ceiling.

The fresh-plant forecast advances through the extended movement before it
skips the stationary interval. The historical 60-update bent plant retains
its old settle point. Occupied scenarios already advance on every update.

The comparison uses maps 17, 29, 37 and 43 against Hard70 and Aggressive
Reactive under the existing fixed seat assignments and seeds. Acceptance
requires an improvement on map 29 against Hard70, retention of the
map-29 Reactive win and no other score regression in the eight cases.
Every episode requires ordinary inputs and exact shadow and replay.

## Result

| Case | Retained Search | Candidate |
| --- | --- | --- |
| Map 29 against Hard70 | Loss | Loss |
| Map 29 against Aggressive Reactive | Win | Win |
| Other six cases | Six timeout draws | Six timeout draws |

Both map-29 physical fingerprints match the retained runs. At tick 8556,
the alternate brought the completed-candidate count from six to seven and
charged work from 48,792 to 57,585 units. The final choice remained the
original north turn. The
[one-decision replay](cpu-map29-side-exit-decision-2026-12-12.md) traces the
rejection to the lower minimum projected upgrade count on the south route.
All 160 recorded focal positions, proposals, visible bombs and selected
programs match across the two pre-stall windows.

Six of eight physical fingerprints match. The two map-37 trajectories
changed without changing their timeout results. Against Hard70, map 37
increased non-exempt stationary updates from 973 to 1,626. Paired score
remained 4.0 out of 8. The candidate missed the required map-29 improvement,
so v1.3.55 remains the retained Search baseline.

## Reproduction and verification

Apply the [side-exit experiment fixture](fixtures/retained-search-side-exit.patch)
to a fresh archive of the exact source above and follow the
[offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the ignored `selected_map_29_pre_stall_windows` and
`selected_eight_case_approach_comparison` tests with exact filters. The
eight-case manifest test and 156 experimental Core tests passed in release.
Independent review found a skipped interval in the initial extended
forecast. The corrected build includes a regression for the full hold.

Local evidence is in `target/cpu-map29-side-exit/`. The comparison was
frozen before execution. The measured executable SHA-256 is
`b9c7be6f2c87676e662cb70c246a7ee0414ba3e499abcb1479a002bd3d712a58`.
The paired assessment SHA-256 is
`0874f8d31079f042c4d7e5403787de97718307e3f9f0a2acee1cd3b59f5c54ab`.
