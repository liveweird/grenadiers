# Projected approach-and-turn acceptance — 2026-12-05

## Scope and review

Source `3ee70ec053ad0ae6370ea5c6d7c9d00c6239a873` adds a non-plant movement fallback after
supported baseline planning has no returnable candidate. Reuse the selected goal, built scenario,
terrain/scenario caches, scoring and movement hypotheses. Unsupported inputs, active-renewal
failure and successful baseline choices retain their existing paths. The shared allowance stays
65,536, forecast horizon 224 and generation at most sixteen variants.

Only the actual three-update prefix is admitted, then planning runs again. Junction turns use
native motion and cadence; no position snapping, invented residual, persistent bomb anchor or
retained-wait exemption is introduced. Validate all required branch prefixes and own survival
through offset 222, including hazards after a predicted rival death.

Independent review reproduced an immediate-turn publication mismatch and duplicate zero-switch
choices suppressing East/South. Fix proposal direction from the modeled initial intent, deduplicate
equivalent immediate turns and track completed choices in a bounded four-direction set.
Also add an explicit progress check across every returned branch. The latter closes a missing
invariant; an authentic blocked full-candidate reproduction was not established. Synthetic
branch rejection coverage supplements the real accepted-candidate tests.

Authored cases cover mirrored junctions, three speeds with nonzero residuals, cadence boundaries,
native assisted turns, zero-switch selection, persistent direction tracking, failed active-renewal
non-entry, budget limits, late hazards after rival death and repeated held-three decisions through
an actual turn and blast. Existing chain/continuation regressions pass unchanged.

## Frozen results

`target/cpu-league-turn55-development.json` is 614,313,986 bytes, SHA-256
`09b601a8d86634c230dbe5d7c5689ef784b97f50a45c39bc3d0a586e6fa13c7b`.
Binary SHA-256: `24d06d18e76306b3dd3267c6801b87f02f03c72b161fa2264b9e8e893d1e86f8`.
The unchanged wrapper is `8c959d3f171e28b9032373ab9311697f881e41823c68d85dcd4eb9943d6b9c9b`.
All 1,588 Rust files, all nine required build inputs and the binary match the pinned source.
The run took 139.959 seconds without competing heavy builds. Held-out maps were not run.

All 192 reports validate, and the complete compact summary is recomputed from raw evidence.
The 96 Hard70-focal episodes contain no Search controller: every field, including finite-wait
counters, matches v1.3.54 outside four strictly typed timing fields (`controllerTimeNanos`,
`timeNanos`, `evaluatorTimeNanos`, `waitMetricStartCaptureTimeNanos`). Reference manifests, wrapper,
case order and initial spawns remain fixed. This is report equivalence, not input-tape byte equality.

| Focal | Before W/D/L | After W/D/L |
| --- | ---: | ---: |
| Search | 10/82/4 | 10/84/2 |
| Hard70 | 30/56/10 | 30/56/10 |

Eight Search entries change physical trajectory, representing four distinct trajectories repeated
under both simulation seeds. Only the rotated map-37 Hard-reference outcome changes: the original
loss becomes a timeout draw under both seeds. These are one physical case, not two independent
successes. Unlike the earlier fixed tape, these runs use ordinary closed-loop Search decisions
against the unchanged Hard70 controller responding to the evolving game. Other changed entries
remain wins/draws as before.

Search's combined score rises from 0.53125 to 0.541667; Hard70 remains 0.604167. The exploratory
development difference is -0.0625, clustered interval [-0.1242643, -0.0007357]. Known development
maps cannot establish held-out strength. Search still trails the baseline; no promotion is justified.

Physical bombs rise 1,632→1,678; pickups remain 174. Search's known directional stationary count
rises 66,336→69,908 while its controllable denominator grows; unknown waits remain 8.985%.
Partial coverage cannot establish a universal stall gate or complete resource accounting.
Evidence: `target/cpu-turn55-evidence.json`, `cpu-turn55-metadata.json` and `cpu-turn55-identity.json`.

## Runtime acceptance

Native experimental suites pass 150/150 in debug/release; server challenger passes 76/7 each.
Default workspace check, strict feature/all-target Clippy, rustfmt, repository gates, diff and
Python regressions pass. Pinned Rust 1.99.1 Linux repeats experimental 150, challenger 76/7 and
wait-witness 7. Independent source, corrective and evidence-tool review is clear.

Accepted Linux/arm64 image:
`sha256:3fa51cf759e91e356251bc010c89175af429a85f736c23da879992338a7a1976`;
server SHA-256 `814d47049074d2a316acab3e31634049cdc8f16a5928a61e17650e0b2f9bf6f1`.
Both native browser cases, JSON API health/readiness, Kubernetes Ready/zero restarts, eleven
unchanged assets and pinned Trivy 0.74.0 with zero HIGH/CRITICAL findings pass. Exported config,
actual running binary and inspected/scanned RootFS match independently. Proof:
`target/cpu-turn55-acceptance.json`.

Live Hard70 is unchanged. The remaining map-29 loss, bounded death-intervention evidence and
complete isolated cost measurement remain separate; status belongs in the [backlog](../../BACKLOG.md).
