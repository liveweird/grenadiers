# Control exit timing at two retained contacts

The [stall audit](cpu-frontier-lane-stalls-2026-12-13.md) identified retained
movement against a soft block on map 17 Seat Two and map 41 Seat One.
This capture follows the existing Frontier-preference controls against
Hard70 from each contact through the anchor blast and the first departure
from the origin tile.

| Matchup | Anchor detonation | Observed chain flames clear | First movement after the contact | First different tile |
| --- | ---: | ---: | ---: | --- |
| Map 17 Seat Two | 4219 | 4249 | East at 4252 | `(5,11)` at 4359 |
| Map 41 Seat One | 4228 | 4258 | North at 4261 | `(11,1)` at 4274 |

Both controls first move three updates after the flames clear. On map 17,
the actor makes further in-tile moves before eventually leaving south.
On map 41, the first North motion leads to the first tile exit. Both
destination tiles appear in the observed flame footprint on the detonation
update.
These are control trajectories for comparing a future timed alternative.

The exact fingerprints are `649e98570df82c28` and `ce3eebcb170a6181`.
Both matches end in a 10,800-update timeout with ordinary input admission
and exact shadow and Replay43. The capture computes the later map 17 exit
from the full native trace and emits its position in the first-exit record.

## Reproduction

Apply the [control capture delta](fixtures/retained-search-timed-contact-later-controls.patch)
after the [native contact stage](cpu-retained-contact-native-2026-12-13.md#reproduction).
Build with Rust 1.99.1 and `cpu-experiments`. The selector
`selected_timed_contact_later_controls --ignored --nocapture` passes with
both cases. Local evidence is under `target/cpu-timed-contact-later-controls/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-test` | `b6cedb4db90804c04e57158ec51bf742d6d618d0a5ee69b055ea2f9aae825c0f` |
| `focused.stdout` | `59646291aa84f0c85adf339e6feeb1c6e4b4d8065b900745bfce2958b2e5ee0f` |
| `build.jsonl` | `a4765b6521db86c56e360e59979336e5f25c9988ed0b625dc118a7c8e81e599e` |
| `summary.jsonl` | `5b7e882d5fe7865988e611acaf148ab0c5b2d4e5e8607a8b13f242f7e28765e8` |
| `source-proof.json` | `cd9e83a19c11cf95af6249be2db0421f6bdb7badf55afa8132168597b28c6cda` |
