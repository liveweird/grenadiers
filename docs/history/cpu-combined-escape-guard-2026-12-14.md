# Testing both CPU escape fixes together

Two distinct losses remained after qualifying the opening route. On
Map 31, Search abandoned a completed East escape. On Map 43, Search
planted into a lane the rival could contest. This screen combines the
[straight escape with the side-exit check](cpu-corridor-side-exit-2026-12-14.md)
and the [early veto for a lethal rival turn](cpu-map43-early-lethal-2026-12-14.md)
using the same 96 development cases.

## Matched outcomes

| Policy | Wins | Draws | Losses | Points out of 96 | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Qualified route | 18 | 74 | 4 | 55 | 1.222% |
| Qualified route with the Map 31 escape fix | 18 | 76 | 2 | 56 | 1.210% |
| Both escape fixes | 18 | 78 | 0 | 57 | 1.193% |
| Earlier plant-first archive | 22 | 74 | 0 | 59 | 0.932% |
| Earlier Hard70 archive | 30 | 56 | 10 | 58 | 0.087% |

The Map 31 Seat Two match against Standard62 retains its draw
fingerprint `6b6a6e96b91adb6e`. The Map 43 Seat Two match against
Hard70 changes to draw `d63e4dbb0e3b3477`. The other 94 replays
keep their outcomes and physical fingerprints from the Map 31 screen.
Each pair of simulation seed labels reproduces the same trajectory.

The straight escape checks bind twice and decline two geometrically
eligible cases with open side exits. The rival turn guard attempts
22 proofs across the cohort and vetoes 14 plants, all in the two
Map 43 seed replicas against Hard70. The added guard spends 137,460
work units. There are 11,576 non-exempt stationary updates, the same
count as before the combined run, across the larger denominator of
970,296 controllable updates.

The combined route now avoids both losses. Plant-first still leads by
two points and has the lower stationary rate. Keep it as the development
control and prioritize creating wins in qualified-route draws.

## Reproduction

Apply the [combined fixture](fixtures/retained-search-combined-escape-guard.patch)
after the [side-exit fixture](cpu-corridor-side-exit-2026-12-14.md#reproduction).
The combined fixture includes the code for the rival-turn arm.
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_combined_escape_guard_development --ignored --nocapture --test-threads=8`.
The report pins both recovered draws and checks the cap, queue, work
and exact accepted-input replay for each development case.

All eight development selectors and 211 core CPU experiment tests passed.
The fixture changes or adds 17 files and preserves 2,884 files. Local
evidence is under `target/cpu-combined-escape-guard/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-combined-escape-pinned` | `7abb4e1e5ff9398499cd31173d6d8be2b571cdf7b358c904b2247b790bcf3f50` |
| `source-proof.json` | `8af657fb6a1a204f74f0bec3bcfb5612662b71f5a37192332033c69feae124ab` |
| `build-pinned.jsonl` | `a775aa6e53079e592532560bdd928279590e3a8b1e23fdb71dacc6fd8c656d00` |
| `pinned.stdout` | `801d46bcdc2795b62f57a92b82459c4e05ccf0a112f9d9fbdae01bacb3d981d0` |
| `core-pinned.stdout` | `267569a3b9a1d96a344ac518a764cf8529d07358d509205d8abeaa3a8b869cfd` |
| `development-summary-pinned.json` | `100a89d3cee4aaec42b66bdf53ffa6dfcb1f47b68e232d9fa827b17f9017dcd1` |
