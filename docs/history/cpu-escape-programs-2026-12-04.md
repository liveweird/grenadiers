# Retained escape programs — 2026-12-04

Candidate `4b174eafe5cf50e20bb1e5dee0d3f3c03c63aa9e` adds retained escape programs to the
nondefault tactical model. Its core tree matches reviewed source
`55e438549aac030599fe7b69d7d8f419209546e6`. Live Hard70, gameplay and Replay43 remain unchanged.

## Behavior

When a straight plant escape fails, a bounded two-leg program must complete both rival-response
hypotheses and movement priorities. Matching admission and a public owned bomb bind the proposal;
absolute clocks preserve its turn and stop tail through flame expiry. Placement/range disagreement,
speed change, missed cadence or unmatched admission invalidates reuse.

Already visible timed hazards can also anchor movement recovery. A separate program-start clock
prevents using the foreign bomb's historical placement tick as the actor's residual basis. Every
decision rebuilds the forecast from current public hazards. A stationary rival is checked over
the actual three-update command prefix; both Continue priorities cover the hazard lifetime.
This remains a named partial response model, not worst-case future safety. Occupied boards still
use movement recovery rather than new planting.

Independent review closed two additional defects: later prefix/bend exhaustion discarded an
earlier completed candidate, and repeated hazard-anchor scans were uncharged. Boundary and
exact-charge regressions now cover both. Corrected real-engine fixtures use measured rival
heading/speed and explicit Clear input: both die on the old 72-test model and survive with this
candidate. Earlier reduced fixtures had only established the missing continuation capability;
the corrected characterization establishes physical failure and recovery.

## Acceptance

- Feature debug/release: 75/75 each; strict all-targets feature Clippy, formatting and repository
  gates pass. Changed source files remain at or below 400 lines.
- Distinct Linux: core 75/75; companion bridge 22/22, with one intentional interactive ignore.
- Accepted production image:
  `sha256:5047f2b05abd0bf05a0ceea164b4ae214705b40d0ded5c427db936f64ef53434`.
- Server SHA-256: `cd8debad768228fde180303a0aa33e7d3efa5fce9b2aeb9af6988754cd31540d`.
- Exact-image native multiplayer 2/2; health/readiness and isolated Kubernetes probes/image/
  binary identity pass. Preview and namespace removed after verification.
- Pinned Trivy 0.74.0 reports zero fixable HIGH/CRITICAL vulnerabilities.
- Ten web assets equal v1.3.45; unchanged default gameplay, frontend/browser and dependency
  evidence is reused. Normal production code changes only product version metadata.

Artifacts: `target/cpu-escape46-*` and `target/cpu-foreign75-old72-characterisation.*`.
This source/local-image release makes no hosted deployment or live AI-promotion claim.
