# Hard74 compares junction sightlines during pursuit

The [controlled Map 41 exit](cpu-hard73-map41-west-exit-2026-12-15.md)
continued West at update 900 and reached the next northbound corridor.
The experimental selector reproduced that choice with current public
observations alone. When the actor is in the turning band and a mob is
close behind on a clear ray, it compares the ordinary turn's next
junction with the next junction straight ahead. It can choose straight
when that junction is no farther in tiles and avoids the nearby mob
sightline on the ordinary route.

The first version treated any fork with three open edges as a
junction. It also chose a fork in the 13×11 Map 53 case. Only two
neighbors of that fork belong to the full 2-core, so the existing
graph continuation rejects it as a junction. The revised selector
peels a bounded crop using the same public blockers. A waypoint and
three adjacent cells must remain. Every retained cell in that crop
also belongs to the full graph's 2-core. This proves the topology
required by the later turn check. It charges 32 work units per
inspected crop cell and counts every failed attempt in the existing
child budget. A new move still needs the ordinary contact, blast,
pit, rival and progress proofs and the existing owner admission.

## Paired development comparison

The final opt-in experiment compares 72 cases at all three board
sizes with released Hard73. Seventy have identical accepted inputs,
final simulation and reports. The changed pairs are the same Map 41
Bomb Retreat case under CPU seed labels 71 and 91. The smaller
Map 53 cases remain exact. No winner changes across the screen.

| Map 41 focal result | Hard73 | Junction rule |
| --- | ---: | ---: |
| Seat Two alive updates | 813 | 1,322 |
| Seat Two tile transitions | 19 | 30 |
| Running updates | 896 | 1,323 |

The bot continues West from update 900 and turns North at update
1,002 in the next corridor. Seat Three wins both arms. Aggregate
logical work rises from 674,029,301 to 674,594,895 units (+0.084%).
Maximum decision work remains 65,536. Both arms have exact shadow
and replay with zero failed, dropped or outstanding worker jobs.

The production Hard74 build matches all 72 opt-in tapes, including
accepted inputs, final simulations and reports. All 72 historical
Hard73 tapes also match v1.3.85 exactly. Private Replay47 binds the
new planner to the same arena, navigation and reward rules.

The [Map 67 plant audit](cpu-hard74-map67-pressure-2026-12-15.md)
records current blast alignment across a full round with one accepted
bomb. The [Map 11 admission audit](cpu-hard74-map11-stale-plant-2026-12-15.md)
records a useful farm plant whose forecast became stale before admission.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-hard73-junction-sightline/paired-charged.log` | `965ad8fffaadaef431accd207fb8a6b3287f3296427b5030ef0ca11dc9d2fa9d` |
| `cpu-hard73-junction-sightline/public-grid-capture.log` | `90227e60a17d9b3976e0cae985ed9e992bed24c695b2b67db6c53e8bd2b79a2f` |
| `cpu-hard73-junction-core/paired-paid.log` | `6b1bbfffdea6dbeac7aa268083155de6b482c6bda29e546b7fb9a5fe573b6299` |

## Release verification

The v1.3.86 tag points to `8654f3064ba4a11583e9e9b3f0ce7c1695706ea4`.
Its Git tree matches the tested candidate `d0d9b4a265bd8479b9b7322c33a28e6c94d3743a`.
The promoted local Linux arm64 image is `grenadiers-app:v1.3.86` with image ID
`sha256:520b40c894ace557c1912db41d1daff251f36938d5a0f38e7da621bbde746d7f`.
[GitHub source release](https://github.com/liveweird/grenadiers/releases/tag/v1.3.86)

- `scripts/gates.sh server-parallel` passed the 4,194,304 item configurations
  in 32 partitions per profile in debug, release and instrumented coverage.
  Line coverage was 93.09% against the 90% floor. The separate Linux job
  passed its debug and release unit tests and doctests. [Linux job](https://github.com/liveweird/grenadiers/actions/runs/49452831142/job/152230298028)
- The repository check passed. The web, static E2E, dependency audit and strict
  Kubernetes schema checks reuse verified v1.3.85 inputs. Cargo lockfile changes
  only update the two workspace package versions. The new image passed the
  configured Trivy gate with zero fixable HIGH or CRITICAL findings.
- Isolated Compose passed all 28 real browser scenarios. Isolated OrbStack
  Kubernetes passed both browser smokes. Both ran the same tested image and
  passed health, readiness and a WebSocket upgrade.
- The integrated Hard74 planner matched all 72 opt-in development tapes. The
  historical Hard73 planner also matched all 72 v1.3.85 tapes. Both comparisons
  include accepted inputs, final states and reports.
