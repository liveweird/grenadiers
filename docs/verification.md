# Repository verification

## Current verification policy

Follow the [local-first testing policy](testing.md#verification-policy) and
[release verification policy](releases.md#release-verification-policy). Local results are primary;
remote checks must add distinct coverage. Run independent work in parallel, reuse verified
artifacts, and repeat only checks affected by changes or failures. Keep results concise and
honest about the source and environment actually tested.

The records below are historical evidence. Their repeated CI runs, receipt graphs and sealing
procedures do not impose additional requirements on future changes.

The complete record is preserved in the [verification history](history/verification.md).

## Latest release verification

The v1.3.86 tag points to `8654f3064ba4a11583e9e9b3f0ce7c1695706ea4`.
Its Git tree matches the tested candidate `d0d9b4a265bd8479b9b7322c33a28e6c94d3743a`.
The promoted local Linux arm64 image is `grenadiers-app:v1.3.86` with image ID
`sha256:520b40c894ace557c1912db41d1daff251f36938d5a0f38e7da621bbde746d7f`.
[GitHub source release](https://github.com/liveweird/grenadiers/releases/tag/v1.3.86)

- `scripts/gates.sh server-parallel` passed the 4,194,304 item configurations
  in 32 partitions per profile in debug, release and instrumented coverage.
  Line coverage was 93.09% against the 90% floor. The separate Linux job
  passed its debug and release unit tests and doctests. [Linux job](https://github.com/liveweird/grenadiers/actions/runs/49452831142/job/152230298028)
- The repository check passed. The web, static E2E, dependency audit and strict
  Kubernetes schema checks reuse verified v1.3.85 inputs. Cargo lockfile changes
  only update the two workspace package versions. The new image passed the
  configured Trivy gate with zero fixable HIGH or CRITICAL findings.
- Isolated Compose passed all 28 real browser scenarios. Isolated OrbStack
  Kubernetes passed both browser smokes. Both ran the same tested image and
  passed health, readiness and a WebSocket upgrade.
- The integrated Hard74 planner matched all 72 opt-in development tapes. The
  historical Hard73 planner also matched all 72 v1.3.85 tapes. Both comparisons
  include accepted inputs, final states and reports. [Hard74 pursuit evidence](history/cpu-hard74-junction-sightline-2026-12-15.md)

The [v1.3.85 pursuit record](history/cpu-hard73-retained-pursuit-2026-12-15.md#release-verification),
[v1.3.84 pursuit record](history/cpu-hard72-corridor-2026-12-15.md#release-verification)
and [v1.3.83 pursuit record](history/cpu-hard71-pursuit-2026-12-14.md#release-verification)
retain their release evidence. The [v1.3.82 pilot runner record](history/cpu-program12-runner-2026-12-12.md)
contains fixture and preview evidence. The
[v1.3.81 native integration record](history/cpu-native-integration-2026-12-12.md) retains the frozen
scripted run and Linux preview acceptance. The [v1.3.80 builder refresh](history/rust-builder-refresh-2026-12-12.md)
contains the builder and linkage evidence. The [v1.3.79 dependency refresh](history/dependency-refresh-2026-12-12.md)
retains the full frontend and Rust checks. The earlier
[native task factory record](history/cpu-native-task-factory-2026-12-06.md) retains the v1.3.78
Python verification and limits.

## Historical fragment compatibility

Six frequently referenced historical fragments remain available through archive aliases:

- <a id="v0349-gameplay-atlas-acceptance--2026-10-25"></a>[v0.3.49 gameplay atlas acceptance](history/verification.md#v0349-gameplay-atlas-acceptance--2026-10-25)
- <a id="v0348-artist-handoff-acceptance--2026-10-24"></a>[v0.3.48 artist handoff acceptance](history/verification.md#v0348-artist-handoff-acceptance--2026-10-24)
- <a id="v0341-post-merge-startup-investigation--2026-10-23"></a>[v0.3.41 post-merge startup investigation](history/verification.md#v0341-post-merge-startup-investigation--2026-10-23)
- <a id="v0345-punch-native-accepted-checkpoint--2026-10-24--27-cases"></a>[v0.3.45 Punch native-accepted checkpoint](history/verification.md#v0345-punch-native-accepted-checkpoint--2026-10-24--27-cases)
- <a id="current-v0347-oil-barrel-acceptance--2026-10-24"></a>[v0.3.47 Oil Barrel acceptance](history/verification.md#current-v0347-oil-barrel-acceptance--2026-10-24)
- <a id="current-v0345-published-delivery--2026-10-24"></a>[v0.3.45 published delivery](history/verification.md#current-v0345-published-delivery--2026-10-24)

Other historical headings remain in the archive under their generated GitHub Markdown fragments;
unknown external links to old fragments are not individually aliased here.
