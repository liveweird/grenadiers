# Hard74 attack opportunities on Map 67

Hard74 Seat Four plants once in the 13×11 Map 67 Bomb Retreat round.
It stays alive for 1,102 updates and crosses 22 tiles. The round ends
at 1,103 running updates with Seat Three winning. The bot's repeated
opponent intent identifies an approach target. It does not establish a
clear blast at a legal placement, an escape or an accepted plant.

## Normal plant and two attempted attack windows

| Worker basis | Observed choice and ordinary checks |
| --- | --- |
| 198 | The bot has its one bomb available and range 2. A bomb at `(11,8)` reaches the targeted block at `(11,6)`. Ordinary planning certifies a North–South–West escape through update 415, including contact checks. The owner accepts Bomb at 204. |
| 705 | The bot has capacity and targets Seat Three at `(4,9)`. All five tested first moves would plant at `(7,6)`, outside the rival's current blast alignment. A visible rival bomb also triggers `TeleporterSupport(VisibleBombs)`. The work count is 2,559 out of 65,536. |
| 780 | The same rival remains outside blast alignment. Two mobs are visible and the ordinary planner finds neither a certified pulse nor a pickup handoff. It stops before evaluating plant candidates, with 3,441 work units used. |

Basis 705 is the first of 25 capacity-free opponent-target observations
in the sampled pre-mob interval. Basis 780 is the first of ten in the
sampled interval with mobs. Neither sample contains an overlooked safe
attack. The positive control confirms that the bot plants when a useful
target and a certified escape coincide. The sampled refusal totals
reproduce the worker's actual charged work.

## Full-round census

The reporting-only census recorded all 170 paid worker observations for
the living bot. It had available bomb capacity at 152 and visible rivals
at all 170. Of 111 opponent-target observations, only three overlap the
selected rival with a blast from the current origin. A blast from that
origin overlaps any rival at 54 observations and a soft block at 36.
Those groups overlap. Of the 87 observations with either kind of overlap,
86 had no plant and 32 of those chose Stop. Overlap uses current public
geometry. It does not predict where a rival will be at detonation or
establish that the bot has a safe escape.

- At 462, the blast reaches soft block `(9,8)` while the bot targets
  Seat Three. A rival bomb has 16 updates left. The equivalent ordinary
  diagnostic reproduces West and the exact 3,716 work units. Its plant
  candidates fail `TeleporterSupport(VisibleBombs)`.
- At 588 and 594, the blast reaches selected rival Seat Three. Seat Three
  planted a bomb at 583 in `(5,7)`. The bot interrupts its attack approach
  and takes two certified three-update North moves while evading.
- At 1,149, the blast reaches Seat Three and no bombs remain visible.
  Two mobs share the actor's row. The bot keeps its attack approach and
  takes a certified 12-update South move with 65,535 work units spent.
- At 666, the blast reaches Seat Two while the selected rival remains
  Seat Three. Live planning resumes the approach with North.

At 588 and 666 the older diagnostic chooses Stop while live Hard74
chooses North, so its refusal does not establish a cause for the live
decisions. The bot has room to plant at all three selected-rival overlaps
and takes a certified move at each. The census finds no stationary
selected-rival firing window in this round. Whether a safe plant could
replace one of those moves remains untested.

## Reproduction

Apply the [reporting-only fixture](fixtures/cpu-hard74-map67-pressure.patch)
to the v1.3.86 source. Run the same 13×11 native case against its own
unobserved control. The fixture checks accepted inputs, final simulation,
reports, exact replay and zero failed, dropped or outstanding jobs.

```sh
cargo +1.100.1 test --release --locked -p grenadiers-server --lib \
  game::rooms::roster_owner::hard74_map67_pressure_tests::hard74_map67_seat_four_pressure_audit_is_reporting_only \
  -- --exact --nocapture
```

The Replay47 case uses arena seed 67, simulation root 113, CPU seed
label 71 and the Bomb Retreat human script.

For the full census, apply the [follow-up fixture](fixtures/cpu-hard74-map67-pressure-census.patch)
after the reporting fixture, then run the exact test
`game::rooms::roster_owner::hard74_map67_pressure_tests::hard74_map67_seat_four_pressure_census_is_reporting_only`
with the same Cargo arguments. The instrumented round again matches the
control inputs, final simulation and reports exactly and finishes with
zero failed, dropped or outstanding jobs.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-hard74-map67-pressure/native-map67-pressure-audit.log` | `e7fede185b12308901cec764ecff029b74e8ad6a71fb27d6613d36009280da9d` |
| `cpu-hard74-map67-pressure/map67-pressure-audit.patch` | `357c0e14bb08a489f1afef3217c80499e8281da374e72a6758959cd56a9754de` |
| `cpu-hard74-map67-pressure-census/native-map67-pressure-census.log` | `a99de45a2d7a7944e80d106592e5a66eb4298588dc1145bfe529db0accec1d51` |
| [Archived census fixture](fixtures/cpu-hard74-map67-pressure-census.patch) | `9e636d39e3abe6f843236e6e1b77a8f9439a78c60cc49df58d58c1aff46175d7` |
