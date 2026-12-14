# Immutable walls at Hard71 plant contact refusals

The [earlier plant feasibility screen](cpu-hard71-mob-plant-feasibility-2026-12-14.md)
found ordinary blast-safe routes that failed contact authorization. This
follow-up captures the exact ordinary East-first route and contact sources
at each of the eight genuine Hard71 worker decisions. Each replay uses
released `v1.3.83`, default mechanics and the original seed and script.
Each plant and contact check fits inside that worker's remaining budget.

The [offline checker](fixtures/cpu-hard71-mob-plant-terrain-clearance.py)
reproduces the first refused move or stationary interval from the captured
positions. It then asks whether a mob can reach the same contact region
while respecting immutable walls expanded by its footprint. The checker
combines a lower bound from mandatory axis crossings with a search for a
concrete path made of collision-clear axis-aligned segments. Distances
use fixed-point movement units and each limit is the existing mob travel
bound through the refused update.

| Map | Basis | First refusal | Mob | Wall-clear path | Travel bound |
| --- | ---: | --- | ---: | ---: | ---: |
| 67 | 792 | Sweep at 848 | 11 | 1,398 | 1,434 |
| 67 | 807 | Terminal stop at 1023 | 10 | 4,787 | 5,530 |
| 67 | 822 | Terminal stop at 1038 | 11 | 4,275 | 5,530 |
| 41 | 837 | Intermediate stop at 867 | 11 | 334 | 768 |
| 41 | 846 | Intermediate stop at 867 | 11 | 104 | 538 |
| 29 | 1641 | Sweep at 1657 | 9 | 372 | 410 |
| 29 | 1644 | Sweep at 1659 | 9 | 346 | 384 |
| 29 | 1647 | Sweep at 1661 | 9 | 321 | 359 |

The first refusal survives the immutable-wall check in every tested route.
Two Map 67 paths go around wall corners and all six others are straight.
The result applies to these eight route/source pairs under the relaxed
model, which permits arbitrary headings and ignores mutable obstacles,
spike states and actual mob choices. It supplies no execution authority.
The next route search can focus on earlier movement or a different
refuge instead of refining the wall model for these particular refusals.

## Reproduction

Apply the [terrain-trace fixture](fixtures/cpu-hard71-mob-plant-terrain.patch)
after the [Map 67 fixed-refuge fixture](cpu-hard71-map67-fixed-refuge-2026-12-15.md#verification).
Build the core and server release library tests with Rust 1.100.1, the
lockfile and `cpu-experiments`. Capture the server test executable's output
from `hard71_mob_plant_feasibility_tests::selected_hard71_ --ignored --nocapture`
and pass the log to `fixtures/cpu-hard71-mob-plant-terrain-clearance.py` using
Python 3. Both native tests
passed. The accepted operations, final simulation, round reports, shadow,
Replay44 and earlier audit metrics match the archived runs.

Local evidence is under `target/cpu-hard71-mob-plant-terrain/`.

| Artifact | SHA-256 |
| --- | --- |
| `native-terrain.log` | `8ba5c1e4ae5543932abaf5db84924f3f19086c4936a346d361cce430fd968d7d` |
| `first-refusals.jsonl` | `4d38a7663d4912221cb38ead42c80bd820757d14d0846ec3c06536415449074c` |
