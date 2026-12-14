# Hard70 passive refuge across development maps

The [Map 11 trial](cpu-map11-passive-refuge-2026-12-14.md)
lets the focal UtilityV70 planner pass Bomb Capacity and Blast
Range pickups when seeking refuge and checking short pulses.
This screen enables that rule from the start in the 96 retained
development cases, with eight maps, both focal seats, two seed
labels and three archived opponents. Each case uses the authentic
queued planner and native owner. The opponent is unchanged.

| Focal policy | Wins | Draws | Losses | Points / 96 | Planner work | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Hard70 | 30 | 56 | 10 | 58 | 452,033,348 | 0.0869% |
| Hard70 with passive refuge | 28 | 64 | 4 | 60 | 468,522,522 | 0.0854% |
| Plant-first Search | 22 | 74 | 0 | 59 | 6,044,986,382 | 0.9318% |

Six Hard70 losses become draws. These are Map 11 Seat One
against Hard70 and Standard62, and Map 37 Seat Two against
Hard70, each under both seed labels. The Map 43 Seat One
win against Reactive becomes a draw under both seed labels.
Another four cases change trajectory while retaining their results.

The paired map interval is −4.09 to +8.26 percentage points
against Hard70 and −7.64 to +9.73 against Search. Both cross
zero. The candidate uses 3.65% more measured work than Hard70
and stays experimental. The retained maps have lairs disabled.
The next native screen uses the current default lairs, items and
hazards, and the Map 43 audit will trace the lost win separately.

The planner considered 56 passive pickup contacts across 12
cases. This counter measures refuge search consideration. Actual
pickup collection is established separately in the Map 11 trial.

## Reproduction

Apply the [development fixture](fixtures/retained-search-hard70-passive-refuge-development.patch)
after the [passive refuge fixture](cpu-map11-passive-refuge-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_hard70_passive_refuge_development_map_ --ignored --nocapture`.
All eight native shards and 213 core experiment tests pass.
All 96 native cases terminate with exact replay and shadow
agreement, with no failed or dropped planner jobs or rejected
actions. The fixture changes or adds two files and preserves
2,924. Local evidence is under
`target/cpu-hard70-passive-refuge-development/`.

| Local evidence | SHA-256 |
| --- | --- |
| `source-proof.json` | `5d52141ad3a880b542c0bc0ba8b4ed513714428dec8676698c95d49cff570898` |
| `development-summary.json` | `08b1a1bd226f2fbf625d5a161ad4ad09b8a2e9e46d31a24268e7c3e7847bb976` |
| `development-preview.log` | `f4345c762a862ac7646d79ff8240efcaf9cb7352166b61028530f1665a137fb0` |
| `core-preview.log` | `53527b604f5a10bc72815d38263fb4da5390879a327f70416dc6eac6a408d41d` |
| `build-probe.jsonl` | `c56d6e208a37d2d0d97e8910a728eb06efa2288b18b1d98b43c9669b63b16229` |
| `grenadiers-core-hard70-passive-refuge-preview` | `473a4ae9d7a1fcdc2c50d1c0923dbec0256fb533aed0c24f26f17488b2e1ac2b` |
| `grenadiers-server-hard70-passive-refuge-preview` | `09caa6ba71fd725daf92a66b913b54ba31a9619def784e952b7d593e382796db` |
