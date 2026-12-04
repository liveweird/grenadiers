# Authentic reference output sink — 2026-12-04

Candidate `6ed25c197917e9ec5ccb71d54029ff97ebe5a231` isolates the reference-controller output seam
from unfinished tactical-model and league work. The seam is available only under
`cfg(all(test, feature = "cpu-experiments"))` and defaults OFF.

## Boundary

Room configuration requires the creator seat to be human. A two-human laboratory can therefore
rotate contenders between physical seats while recording ordinary HumanAction inputs, with no
invented CPU provenance. The opt-in validates nonempty, distinct human-configured controller
seats and disabled optional items. Authentic controller, worker, route, continuation, certificate
and fence behavior is retained; only its ordinary input sink and manual-ID allocator change.

All nine output paths use the same helper. Normal production execution delegates to the original
CPU-only runtime methods, whose authorization is unchanged. Disabled Equipment attempts fail
before recording; Replay43 validation is unchanged. Laboratory rejection counters reflect actual
runtime failures. Manual IDs are checked, monotonic and separate per physical seat.

Independent review confirmed behavior and visibility before and after the output helper was
moved into its own module. The repository gate caught an oversized Driver during preparation;
packing the laboratory state and extracting output handling restored the 400-line ceiling without
suppressions. This release adds no stronger live policy.

## Acceptance

- Isolated source gate, formatting, normal and feature strict Clippy: pass.
- Default Driver tests: 3/3; feature debug and release parity/authorization tests: 4/4 each.
- Native CPU versus laboratory-output Hard70 uses the same map, simulation and independent
  controller seed. Physical state and input tape match over 180 headless updates; each replays
  exactly. This is a bounded parity case, not every route/equipment scenario.
- Unique Linux feature parity/authorization: 4/4.
- Image: `sha256:776cc918e0c6290c55869cf67d613156f8a7b8edbc71ea40ff9fd965f29a71bd`; server SHA-256: `b390e7465bbe3f6a42da4fd33b94d8da54bd48488faf2ddecca02cfae802ffbb`.
- Exact-image native multiplayer: 2/2; health/readiness and isolated Kubernetes probes/image/
  binary identity pass. Runtime previews and namespace were removed.
- Pinned Trivy 0.74.0 reports zero fixable HIGH/CRITICAL vulnerabilities.
- All ten web assets equal v1.3.43; reuse its referenced unchanged frontend/browser, gameplay,
  dependency and default-policy evidence. Product versions and the equivalent output helper
  change in the normal Rust build; no gameplay or replay contract changes.

Artifacts are retained locally under `target/cpu-sink44-*`. Source/release notes and locally
accepted images do not claim a hosted deployment.
