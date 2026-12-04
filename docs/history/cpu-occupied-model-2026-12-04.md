# Occupied-board model candidate — 2026-12-04

Source `cdad03cf143f59f403ac666d6f0cdb357d512549`, prepared as candidate 1.3.48, adds a joint
foreign-bomb/flame model and planting experiment behind nondefault `cpu-experiments`.
The playing-strength comparison rejects this policy. Live Hard70 remains unchanged; the
75-test source tag remains the best measured search variant. This is candidate evidence,
not a published release or promotion record.

## Model and review

At most two supported foreign bombs and two hypothetical placements share one blast simulation.
Existing own bombs and actor footprints overlapping old bombs retain recovery. Historical range,
phase shielding, chain timing and visible flame expiry stay explicit. E0 preserves old occupancy,
swept old-flame damage, pre-pickup/pre-explosion placement, newborn endpoint damage, pickups and
same-tick terminal results. Failed rival Counter placements retain movement. Marginal demolition
subtracts the old-hazard baseline rather than claiming kill/block ownership.

Review resolved uncharged hypothesis-ID and placement-block scans, lost completed fallback and
an extra update after E0 terminal results. Exact budget boundaries and real-engine cases cover
those paths. Integration exposed a later body-block trap after a new bomb blocked retreat;
occupied planting now completes Continue/Counter/Stationary under both priorities, within the
same 65,536-unit allowance. Fresh-board hypotheses remain unchanged. Nominal model correctness
and unit survival do not establish strength against adaptive references.

## Engineering acceptance

- Full feature core debug/release: 2,201 passed, two intentional ignores, each.
- Strict workspace all-target feature Clippy, formatting, source-size and repository gates pass.
- Native server experiment tests: 37 passed, five opt-in ignores.
- Distinct Linux: 90 experimental model tests, 10 occupied-forecast tests, 37 server tests pass.
- Accepted local candidate image:
  `sha256:1e749c8b22c3aad4513bc67211c6990fe4ef7626727942c48818b94c0f27df1f`.
- Server SHA-256: `0cac3541ecea3264df5df36a376514e225b189298cf9d567059469a7279fd89d`.
- Exact-image native multiplayer 2/2; health/readiness and isolated Kubernetes probes/image/
  binary identity pass. Owned previews, namespace and scan export removed.
- Pinned Trivy: zero fixable HIGH/CRITICAL findings. Ten web assets equal v1.3.47; unchanged
  frontend/browser, default gameplay and dependency evidence is reused.

The [development record](cpu-search-development-2026-12-04.md) retains the negative 128-episode
result and source/binary identity. Artifacts remain under `target/cpu-occupied48-*` and
`target/cpu-league-occupied48-*`. The candidate image was built and accepted locally; it does
not replace the released localhost image or claim hosted distribution.

## Exact early-loss diagnostic

An isolated copy of the committed source changed only the diagnostic fixture to map 17,
simulation 101, Search seat one versus Hard70 seat two. It reproduced fingerprint
`56dd5a289d9f6b4b`, Winner(Two), 460 running updates and exact shadow/replay.
Search placed own bomb 5 at tick 460, cell `(1,3)`, range two, then moved South against visible
block `(1,4)`. It stalled at `[1536,3776]`, lost its continuation and repeatedly refused until its
own bomb detonated at tick 640. Remote rival flames stayed far away; no chain was observed.

This establishes the own-bomb cul-de-sac and refusal failure. The trace does not expose the
certifying rollout branches. Whether early modeled rival termination or a phase detail admitted
the plant remains unproven; changing movement/damage order on that inference would be unjustified.
The public tick-459 snapshot and exact candidate branches are the necessary next reproduction.
The diagnostic executable SHA-256 is
`b415c351ab1333050da34d5d247ab9d21eb0e1bf2d084c90668022afb4f85f04`;
log, fixture-only source delta and hash remain under `target/cpu-league-map17-occupied48-*`.
