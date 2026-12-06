# Fixed program exploration — 2026-12-06

## Representation and acceptance

v1.3.72 adds the inactive `program12-v1` vocabulary and a bounded exploration screen. Twenty-five
programs compile through the existing command compiler into four ordinary exchanges: idle,
straight movement or one perpendicular turn, optionally with one initial Bomb, then Stop.
The vocabulary digest is `00d07c7b858bf92b18ec838268d033b5fd565d15c12a17c3ffab6797e19faa02`.
The adapter records every primitive, validates clocks, stops on either ending flag and closes
permanently after an error. It changes no legacy checkpoint, trainer or live CPU behavior.

Frozen Python source: `69a33e1f75bf860d7a26f65b58c70cb9300adfbd`. The preserved native bridge
is separately identified by source `402bf31131093332566cf51907a2d88553e83e78` and executable
SHA-256 `e4be65bd709faa81056e868b1368e5979c2a3c5c7ebf3bf5febef970dfb0d4fa`.
All twelve executed Python file hashes match the frozen Git blobs. Native provenance content,
file hash and executable bytes agree; the current Python commit is not the native build source.

Independent review closed incorrect position/cell counting, malformed-case acceptance, forced
cleanup acceptance, fake completion semantics and fabricated reset observations. Final validation
checks the exact seed-derived primitive/program prefixes, completions, Stop exposure and wrapper
counters. Both arms have separate summaries; additive cell totals are labeled episode sums.
All 75 isolated Python tests, repository gates, line limits and diff checks pass. The exploration
screen performs no optimization or PPO training. The full suite retains the existing scalar SGD
deadline-guard test; it does not train a policy.

## One fixed development screen

Compare uniform primitive10 and uniform program25 sampling on maps 11/17/23/29/31/37/41/43,
simulation 101, opponent 31 and policy RNG 1001 reset per episode. Each arm has the same
1200-update cap. The learning seat is human-controlled in the harness, against actual queued
Hard70; no rotation or production timing equivalence is claimed.

The single sixteen-episode run finishes naturally in every case. The parent watchdog records
1.155216916 seconds, exit 0, no timeout and no forced descendant cleanup. All native sessions
finalize successfully; progress, worker and parent case rows agree.

| Recorded measure | Primitive10 | Program25 |
| --- | ---: | ---: |
| Wins / losses / draws / censored | 0 / 8 / 0 / 0 | 0 / 8 / 0 / 0 |
| Actual engine updates | 1,520 | 1,544 |
| Primitive exchanges / reservations | 512 / 512 | 520 / 520 |
| Bomb requests | 256 | 88 |
| Eligible three-update observation samples | 504 | 512 |
| Sampled raw-position changes | 400 | 348 |
| Sum of per-episode distinct observed cells | 8 | 16 |
| Program selections / completions | — | 136 / 128 |
| Mandatory final-Stop requests | — | 128 |

Program rows report two observed cells per case versus one for primitives, with fewer Bomb
requests. Both arms still lose every case. This establishes neither strength, useful bombing,
stall avoidance nor a reason to extend PPO. Action priors and observation/command frequencies
differ deliberately; endpoint movement is not goal-directed progress.

Independent Python 3.12.14 arithmetic verifies row totals, wrapper evidence and seed-derived
command frequencies without importing the producer's report builder. Primitive rows share one
counter-summary group; program rows form six-map and two-map groups. No event-level observation
vectors or trajectory hashes are retained, so these groups do not establish identical trajectories.
Position/cell facts are source-inspected and row-summed, not independently reconstructed from
raw vectors. No placements, death-causality trace, held-out data or confidence intervals are claimed.

Artifacts under `target/cpu-program12-72/measurement/`:

- Parent report SHA-256: `6bd6119b128883bff8cc88660e0812ca75662500d3326efcfb7ca33dfec93e63`.
- Worker report SHA-256: `5b488fbcc4a440b131531167fecdab5311875161dd8c113e3cc41fb2e0ecdf68`.
- Accepted progress SHA-256: `e6d140024edbec1b77608ce8eb1072f957310dc98b6ecc96c4c941c5aef5ea56`.

## Runtime acceptance

Accepted Linux arm64 image:
`sha256:451a5c68696b0a4831dfec97f7fd4f9730ed781a4956d15bf7399f117c245b99`.
Server SHA-256: `7044736bf9425c3a9a2bc620cb19ef967b3d40544153157c0a53c98008476b49`.
The non-root, read-only preview passes health/readiness and resource/security constraints.
All eleven served assets match the image and v1.3.71 byte-for-byte. Pinned Trivy passes zero
fixable HIGH/CRITICAL; the separate full scan retains sixteen HIGH and one CRITICAL unfixed
vulnerabilities and zero secrets. Full-scan exit 0 does not mean zero vulnerabilities.
Compose on localhost:8085 now uses the exact accepted image with diagnostics enabled. Deployed
image, binary, health/readiness JSON and all eleven asset hashes match; v1.3.71 remains available
for rollback. The owned preview is removed.

Rust behavior, feature tests, frontend, APIs and third-party dependency graphs are unchanged
apart from local product versions. Reuse v1.3.71's Rust/Linux, dependency, frontend/browser and
Kubernetes evidence. New optional tooling is verified in its supported macOS Python 3.12
environment; this does not establish a Linux Gymnasium/PyTorch environment. Fresh production
build, preview and scan artifacts are under `target/cpu-program12-72-runtime/`.
Current priorities remain only in [BACKLOG.md](../../BACKLOG.md#single-player).
