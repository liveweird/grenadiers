# Death-intervention acceptance — 2026-12-05

## Scope and correctness

Source `606cae9c2edea940b260d541197559b386d262a5` adds opt-in bounded native checkpoints,
operation capture, exact control replay and movement-only alternatives under a frozen opponent
tape. Normal `run` and report schema remain unchanged. Two rotating checkpoints and a capped
120-update suffix avoid growing state histories; the generator receives only fair observations.
Inherited and recorded manuals, fences and input order retain native semantics. Native Stop
does not clear pending manuals. Early terminal outcomes and hazards after the original death
are checked explicitly.

Independent review required an explicit supported-scope validator and complete serialized
on/off report equality. Both are implemented. The scope pins current rules and mechanics,
including actual actor effects and bomb state, at capture and direct-fork evaluation. Tests cover
unsupported drift, queued/relocated and accepted-but-unplaced bombs, fence order, EOF alignment,
early win/death, late death, overflow, checkpoint rotation and full non-timing parity.

Current-policy authored scenes use replay-v43. The test installer no longer hardcodes legacy
TimedEscapeV3: exact complete rules equality and every original actor/clock/epoch/board guard
remain. It makes no generated-world or replay-journal claim for an installed authored scene.

## Frozen ordinary-run parity

`target/cpu-league-death56-development.json` is 614,315,582 bytes, SHA-256
`213c390f9360e7cf2489726bf0b7ddc2c9d967bd89af223ed016b4e31d525c11`.
Binary SHA-256: `15e944f8e4cf425bbcb596278cbfd2c85e06b71294fa5211c766d8084e38c7f2`.
The unchanged wrapper is `8c959d3f171e28b9032373ab9311697f881e41823c68d85dcd4eb9943d6b9c9b`.
All 1,598 Rust files and nine required inputs match pinned Git; Core source matches v1.3.55.
The run took 138.842 seconds with heavy builds deferred until completion.

All 192 complete ordinary reports match frozen v1.3.55 after normalizing only four typed timing
values. There is no field projection or Search exception. The complete compact summary is
recomputed from raw reports. Work, RNG, schedules, actions, outcomes, diagnostics, waits and
physical fingerprints remain exact. This is report equivalence, not cross-version input-tape byte
equality. Search remains 10/84/2 W/D/L; Hard70 remains 30/56/10. Held-out maps were not run.
Proofs: `target/cpu-death56-evidence.json`, `cpu-death56-metadata.json` and `cpu-death56-identity.json`.

## Selected map-29 probe

The same immutable executable runs the exact ignored map-29 test: Search seat one, simulation
101, Hard70 reference seed 31 and focal seed 47. Original physical fingerprint
`15be4c82bdf5436c` and death tick 9007 are asserted by the test. The original run verifies its
shadow and retained Replay43 before returning; the unaltered native fork also matches exactly.

Checkpoint tick 8940 gives 67 updates of lead and a validation endpoint of 9300. Eleven tapes
are generated/completed, none unsupported, and none demonstrates rescue. All end in focal death
at 9007. Ten actually move the focal (4–30 moved updates), so this is not eleven copies of an
unapplied Stop. Each moving tape ends away from the Stop endpoint; several share an endpoint.
These results do not prove the death unavoidable or
attribute it to a bomb; earlier choices and untested actions remain outside this probe.

`target/cpu-death56-probe-frozen.json` has SHA-256
`395fddf5e88bb45c6ffcf122cf2d460dd7a565168aa57cf88155e7d84e86e76a`.
`cpu-death56-probe-validated.json` records tape/endpoint/count checks and explicit opponent EOF
Stop/manual-preservation semantics. Capture/replay counters are separate evaluator timings,
not complete controller cost. No counterfactual standalone Replay43 journal is claimed.

## Runtime acceptance

Native server challenger debug/release passes 99 each, eight intentional opt-in ignores.
Focused intervention tests pass 23, one opt-in ignore. Default workspace, strict workspace
feature/all-target Clippy, rustfmt, repository/source-size, diff and Python checks pass.
Pinned Rust 1.99.1 Linux passes core experimental 150, challenger 99/8 and wait-witness 7.

Accepted Linux/arm64 image:
`sha256:164eca1582faa33a1aa850eb122ef117b8fde7e8cf8616dfce83127e99d6556b`;
server SHA-256 `d16b7f8a16ed7502198bc9726f166ce8bc826fb9db373cb7da63b5829fe1cd20`.
Both native browser cases, JSON API health/readiness, Kubernetes Ready/zero restarts, eleven
unchanged assets and pinned Trivy 0.74.0 with zero HIGH/CRITICAL findings pass. Actual image,
binary, exported config and scanned/inspected RootFS match independently. Temporary resources
and export were removed; accepted 56 and rollback 55 images remain. Proof:
`target/cpu-death56-acceptance.json`.

An accidental relative target path created a duplicate 4.2 GB host cache during early tests.
It was removed after all Cargo processes exited; four logs were preserved byte-for-byte in the
primary checkout. The absolute cache/log convention is now in CONTRIBUTING.md. One host cache
and one Cargo owner remain the working convention.

Live Hard70 is unchanged. Current priorities and unresolved limits belong only in the
[backlog](../../BACKLOG.md#single-player).
