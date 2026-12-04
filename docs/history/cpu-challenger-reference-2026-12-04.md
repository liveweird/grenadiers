# CPU challenger reference harness — 2026-12-04

The approved AI experiment needs a fair, replay-checked measurement boundary before search or
learning results can be trusted. This release adds that reference harness behind nondefault
`cpu-experiments`. It does not replace or strengthen the live CPU. The partial tactical model
and learning adapter under development are excluded from this candidate.

## Behavior and limitations

Eight frozen generated 15x13 duels run a reference human-seat controller against the real queued
Hard70 owner. The reference controller is deliberately simple; its outcomes are not a difficulty
ranking. It samples every three running updates and submits ordinary commands for the next
physical tick. Movement leases expire with a recorded Stop; fresh proposals may supersede them.
Exhaustion triggers an ordinary fallback Stop. Controller identity belongs in the sidecar, not
invented Hard70 CPU provenance.

Reports distinguish proposed/admitted/physically placed/detonated bombs, natural results and
censoring. Position metrics are raw, with non-exempt stall availability explicitly false.
`aliveAtDetonation` describes only that update; it does not assert flame-window survival.
Block destruction remains unattributed. Human-seat versus CPU delivery asymmetry is explicit;
these cases establish harness capability, not a held-out league or promotion evidence.

Independent review found and resolved physical-clock mismatch, ignored leases, missing Stop on
exhaustion, hard-coded controller provenance, discarded reports, and overstated metric names.
Targeted regressions cover these behaviors. The wrapper builds/selects exactly one test binary,
rejects empty or incomplete runs and retains eight reports with source/dirty identity, toolchain
and binary SHA-256. One case repeats deterministically. Every episode checks its retained shadow
and exact accepted-input Replay43 reconstruction.

## Clean-source acceptance

Candidate: `99efb7a850db8b96658e91a609a9521ccc149330`. A temporary clean detached checkout isolates
this source from concurrent unfinished experiments. Later changes add dated documentation only.

- Focused feature debug: 8/8; release: 8/8; strict feature Clippy with warnings denied: pass.
- Real release measurement: eight distinct reports, clean source, exact shadow/replay throughout.
  Test binary SHA-256: `fca4ecf8649c51a6550d787c023d8895a182ad1e98825061d8938ca44b286641`.
- Python wrapper regression tests and repository gate: pass. Distinct Linux Docker stage runs
  the eight feature cases successfully; unchanged workspace/platform evidence is reused.
- Production image: `sha256:cac13d3218e2154b965eaf306241d4a1b43e1577868d327d65d69c0288ec953c`.
  Server SHA-256: `efcdc7814a706d2263cec9f7d403c7f8d7e67df6ff85dd3990d4f42e7be243c8`.
- Native multiplayer: 2/2 on the exact image. Isolated Kubernetes probes, image, server binary
  and served JS/CSS/JSON identity checks pass. Runtime previews and namespace are removed.
- Pinned Trivy 0.74.0 scan of that image reports zero fixable HIGH/CRITICAL vulnerabilities.
  Host CLI was absent; the existing pinned scanner container completed the check successfully.
- All web assets are byte-identical to accepted v1.3.39. Reuse its 7,473 frontend cases, coverage,
  EN/PL mobile/desktop browsers and contract/bundle gates; Rust/npm dependency inputs are unchanged.
  Default production behavior and all policy/protocol/replay identities remain unchanged.

Artifacts are retained locally under `target/cpu-benchmark40-review/`. This is source/release-note
and locally accepted image distribution, with no hosted deployment claim. Follow the existing
single-replica restart/rollback rules when promoting the image.
