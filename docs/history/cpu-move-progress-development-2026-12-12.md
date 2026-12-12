# Retained Search displacement guard across the development league

The [eight-case screen](cpu-map29-move-progress-2026-12-12.md) found that
the committed-displacement guard reduced stalls while preserving score.
This run evaluates the same frozen guard from the start of all 96
ordinary Search development matches. The controls are the saved v1.3.55
episodes from source `3ee70ec053ad0ae6370ea5c6d7c9d00c6239a873`.
The cohort uses eight maps, two Search seats, simulation seeds 101 and
211, and three opponents. All 96 pairs reached a natural result.

## Outcomes and survival

| Opponent | Retained W/D/L | Guard W/D/L | Retained score | Guard score |
| --- | ---: | ---: | ---: | ---: |
| Hard70 | 2/28/2 | 6/24/2 | 16/32 | 18/32 |
| Standard62 | 4/28/0 | 6/26/0 | 18/32 | 19/32 |
| Aggressive Reactive | 4/28/0 | 4/28/0 | 18/32 | 18/32 |
| Total | 10/84/2 | 16/78/2 | 52/96 | 55/96 |

Six timeouts became wins, with no case losing points. The protected
map-29 Reactive win held. Gains came from Search in seat Two on map 29
against Hard70, and seat One on map 43 against Hard70 and Standard62.
Both simulation labels gave the same physical fingerprint in each of
these settings. The score gain is 3.125 percentage points. The
development map-clustered 95% interval is −2.06 to +8.31 points.

Survival at the end went from 94/96 to 92/96. On map 41, Search in seat
Two against Standard62 changed from a timeout to mutual elimination at
running update 9,820. Both seed labels reproduced that trajectory. The
score remained a draw, while the focal actor died. The terminal result
alone leaves the cause and avoidability unresolved.
The [native replay](cpu-map41-survival-2026-12-12.md) traces the elimination
to a fresh Search bomb whose tile still overlapped both actors when Search
needed its next escape decision.

## Movement and work

Non-exempt stationary time fell from 69,908 / 1,012,896 (6.90%) to
23,676 / 989,960 (2.39%). No paired case's stationary rate increased.
The longest reported non-exempt span fell from 51 to 24 updates.
Thirty-four of 96 physical fingerprints changed. Both seed labels share a
fingerprint in every map/seat/opponent setting. Each contender has 46 unique
fingerprint labels across its 48 settings. Hard70 and Standard62 share the
same label on maps 31 and 37 with Search in seat One.

Focal controller work totals fell from 10,957,773,606 to 10,685,503,302
units. Work per decision fell from 32,454 to 32,380, while refusals rose
from 6.19% to 6.58% of decisions. The guard keeps the existing 65,536-unit
planning allowance. This comparison measures charged work and movement
under the development harness.

## Verification and reproduction

Materialize the six-patch archive in the
[guard experiment](cpu-map29-move-progress-2026-12-12.md#verification-and-reproduction)
at base `606cae9c2edea940b260d541197559b386d262a5`, then apply the
[development harness delta](fixtures/retained-search-map29-move-progress-development.patch).
The delta reproduces two harness files and leaves 2,808 archive files
unchanged.

Build the archive's release server test executable with `cpu-experiments`,
Rust 1.99.1 and the [offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the eight ignored tests named
`game::rooms::roster_owner::cpu_challenger::league::move_progress_development_tests::selected_move_progress_development_map_<seed>`
with `--exact --ignored --nocapture --test-threads=1`. Each emits 12
`GRENADIERS_CPU_MOVE_PROGRESS_DEVELOPMENT` records. The eight seeds
are 11, 17, 23, 29, 31, 37, 41 and 43.

The full-cohort manifest passed. Every native episode had ordinary roster
inputs, exact shadow and Replay43, and drained queues. The eight reports
from the earlier candidate screen matched after excluding only the four
elapsed-time fields. Local evidence is in
`target/cpu-map29-move-progress-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen comparison scope | `71445ac937afed7e01226da273ae073896a6f20d3b429ef881e39eeee0dae5b2` |
| Retained report | `09b601a8d86634c230dbe5d7c5689ef784b97f50a45c39bc3d0a586e6fa13c7b` |
| Candidate server executable | `3bc622164f478097948f369faad5ed80581cfc3ff5e844c0f11358e1e19bc07d` |
| Full assessment | `91beb8ea74bf691a4054beeb7d70d9dd6660f912338a384026fa02750145ce6b` |
| Cross-opponent fingerprint assessment | `ca614de9876db01f4eeb8a152062522a4060a11a2dca7514facd6527dfbf74ec` |
