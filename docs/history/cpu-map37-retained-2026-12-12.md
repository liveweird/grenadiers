# Retained Search map-37 corridor replay — 2026-12-12

The preserved v1.3.55 development report contains 192 episodes. All 12 Search cases
on map 37 end in timeout draws. The only two Search losses in the full matrix both
come from map 29, seat one against Hard70. Seeds 101 and 211 share physical
fingerprint `15be4c82bdf5436c`, so they represent one observed losing trajectory.

The exact retained v1.3.55 executable reproduced the rotated map-37 case against
Hard70 with simulation 101, Search seed 47 and reference seed 31. It ended at
10,800 running updates, physical fingerprint `ac8a26020778b1c0`. Shadow and
Replay43 were exact, the queue drained, and all actions used ordinary admission.

## Corridor decision

A release build of historical source `3ee70ec053ad0ae6370ea5c6d7c9d00c6239a873`
with one added observer test recorded 80 decisions at ticks 6918–7155. It
stopped at 6,978 running updates with exact shadow and replay. The full draw
above supplies the terminal result.

At the first different decision in the 76 overlapping rows, both builds saw
Search at `(9896, 11776)` and the rival at `(13824, 11243)`. The older v1.3.53
policy refused at tick 6927. Retained Search selected a bomb-free east-to-north
route with a modeled switch at 6964. Subsequent ordinary replanning planted a
bomb at physical tick 6937 and turned north at 6967. Search survived past the older
death tick 7144. Hard70 responded to the changed trajectory, so the two cases
had different bomb placements after the divergence.

This confirms the existing [approach-and-turn improvement](cpu-approach-turn-2026-12-05.md)
in the ordinary game. The map-37 Hard70 draw still records 973 non-exempt
stationary updates, with a longest span of 51. The captured corridor escape
does not identify the cause of those remaining stalls.

## Reproduction and evidence

Apply the [observer test fixture](fixtures/retained-search-map37-window.patch)
to a fresh archive of the exact source above and follow the
[offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the ignored test
`game::rooms::roster_owner::cpu_challenger::league::diagnostics_tests::selected_map_37_retained_corridor_window`
with `--exact --ignored --nocapture --test-threads=1`. Its single JSON record
begins with `GRENADIERS_CPU_MAP37_WINDOW=`. The replay checks and scope
assertions are part of the test.

All 2,782 other tracked archive files match the original Git blobs. The pinned
v1.3.55 executable SHA-256 is
`24d06d18e76306b3dd3267c6801b87f02f03c72b161fa2264b9e8e893d1e86f8`.
The observer executable SHA-256 is
`75757c59dd07f5ae38705f38400a15871974e158f4954e35570ba91cc5782469`.
Local records in `target/cpu-map37-retained-audit/` include `outcome.json`
and `window.json` with SHA-256 values
`15eb44ea10f204ed70b3404ba9636cc09bfd7c762d80c705034050ca149ab2a2` and
`e5c44e793ebdfe26f8fafba10fe57a81874bb968db8a8cf4f71a37ca384f2929`, respectively.
