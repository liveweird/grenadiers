# Bounded death interventions

This opt-in evaluator tests movement alternatives under recorded opponent inputs. It does not
run in the live controller or change normal league reports. Follow the [experiment contract](cpu-challenger.md).

## Supported scope

Two players, current rules, 60 updates/second, ordinary unpaused standard bombs, fuse 180 and
flames 30. Expanded items, active equipment/effects and dynamic environment are excluded;
basic upgrades are allowed. An explicit scope check rejects unsupported configurations and
active mechanics before capture/evaluation. Failures are diagnostic and leave the original run intact.

## Capture and replay

Keep two rotating native-runtime checkpoints at publication boundaries 60 updates apart.
Retain at most 120 updates of ordered operations under a 32,768-operation cap. The first focal
death selects a checkpoint normally 60–119 updates earlier; early deaths disclose shorter lead.
Only the stored fair observation enters movement-tape generation.

First replay the unaltered suffix and require exact death and full runtime-inspection equality.
The original run separately retains its shadow/Replay43 checks. The counterfactual fork is not a
standalone Replay43 journal.

Try at most 21 unique tapes: Stop, four straight movements and bounded approach-turn variants.
Replace only focal movement, at cadence three; preserve both players' manual requests, inherited
queue, opponent actions, input fences, settlement and publication order. Stop is an ordinary
movement action. At the first new cadence slot at/after the original death boundary, stop the
opponent and issue no further manual requests; queued requests retain native behavior.

Validate through checkpoint +360, unless a natural terminal result occurs earlier. A nonterminal
rescue requires the focal alive and no bombs/flames remaining. A natural terminal rescue requires
the focal alive. Surviving only the original death tick is insufficient.

## Outcomes and commands

`NoFocalDeath` means the original case had no focal elimination. `Rescue` identifies one tested
surviving tape. `NoRescue` means the completed tested tapes did
not demonstrate rescue; `Unsupported` records scope, control or admission failure. None establishes
intrinsic unavoidability, safety against a responsive opponent, or which bomb caused the death.
Reports retain full tape segments, endpoints, moved-update counts, coverage and separate evaluator
timings. These timings do not establish controller resource acceptance.

Run the focused contract tests:

```sh
cargo test -p grenadiers-server --locked --features cpu-experiments --lib intervention_
```

The selected development probe is intentionally opt-in:

```sh
DEATH_PROBE_TEST='game::rooms::roster_owner::cpu_challenger::league::intervention_replay_tests::selected_map_29_death_intervention_probe'
cargo test -p grenadiers-server --release --locked --features cpu-experiments --lib "$DEATH_PROBE_TEST" -- --exact --ignored --show-output --test-threads=1
```

Use the [absolute shared-cache convention](../../CONTRIBUTING.md#local-first-verification) in worktrees.
The probe prints `GRENADIERS_CPU_DEATH_INTERVENTION=`. Freeze source/executable identity with
recorded results; see [ADR 0039](../decisions/0039-bounded-death-interventions.md) and the
[dated acceptance](../history/cpu-death-interventions-2026-12-05.md).

Separate [historical earlier-window](../history/cpu-earlier-movement-2026-12-06.md) and
[exact candidate-inspection](../history/cpu-candidate-coverage-2026-12-06.md) records retain their
overlays and results against the retained best Search source. They do not change the default
capture/evaluation contract above.
The [approach-competition experiment](../history/cpu-approach-competition-2026-12-06.md) separately
records its native movement witness and fixed development comparison.
