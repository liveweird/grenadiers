# Pickup plant ranking with matched movement schedules

The [pickup move experiment](cpu-pickup-move-development-2026-12-13.md)
compares ordinary Moves and Plants built from different movement schedules.
This diagnostic adds a no-bomb model branch with the same 60-update direction,
stop and late reengagement schedule as an ordinary straight Plant. It probes
four fixed Pickup decisions after final arbitration and returns the original
decision.

| Map | Execution tick | Ordinary Move approach | Matched Move approach | Plant approach | Audit work |
| --- | ---: | ---: | ---: | ---: | ---: |
| 11 | 2617 | −6439 | −6336 | −6336 | 8,330 |
| 11 | 10924 | −6413 | −6336 | −6336 | 8,332 |
| 31 | 2650 | −2676 | −602 | −602 | 8,397 |
| 31 | 10840 | −5386 | −5312 | −5312 | 8,355 |

The first five score fields are `[0,0,0,0,153]` for all three choices in
each sampled decision. The completed no-bomb movement model ties the Plant
across every score field in these samples. The original difference comes
from the scripted approach duration.

Each audit starts from the original decision's remaining 65,536-unit
allowance and records its additional work separately. The original decision's
measured work ranges from 50,385 to 53,452 units, and every combined audit
stays within the cap. The audited and inactive baseline reports preserve
the expected fingerprints, exact shadow and Replay43. The earlier active
move preference also reproduces its focused reports outside case labels and
elapsed fields.

Run this diagnostic on its own. The extra model branch shares the thread-local
program observer, so nesting it inside a stall-candidate capture would include
the additional branch in that capture's program list and work accounting.

## Reproduction

Materialize the [pickup move fixture](cpu-pickup-move-development-2026-12-13.md#reproduction)
and apply the [matched movement diagnostic delta](fixtures/retained-search-matched-pickup-approach.patch).
It changes or adds 11 files and preserves 2,845 byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`.

- `selected_pickup_approach_map --ignored --nocapture`
- `pickup_plant_ranking --ignored --nocapture`
- `selected_pickup_move_map --ignored --nocapture`

Local evidence is in `target/cpu-matched-pickup-approach/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-matched-approach-final` | `44122aa5d252f829b9560c66947cc81ba58aa80bd206f2790d5b3f6abe8c6ad7` |
| `source-proof.json` | `c6a71dce7aca7abd4304807b5f427590ea260df81ce7d0fb5b2a15e964716d6b` |
| `matched-approach-frozen-build.jsonl` | `48c36e0f8591cec0d71aaa323f25212e869d42189a23b4034a5bd23f21784ea7` |
| `matched-approach-pair-final.log` | `04bcad4ab76713c2014c85bbb309a598246e034ae2fe449cd1b84ae57d1f6687` |
| `matched-approach-inactive-final.log` | `86c9948309943c392b6c625b9ed2f763f5151983cadaa6738fa73191ac1f4171` |
| `matched-approach-preference-final.log` | `27c4a1134ef8427598e5debfb363c91b2b4cd2f7ea36afc9b84bbb8752e82544` |
