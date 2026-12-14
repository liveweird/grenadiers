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

The [v1.3.83 source release](https://github.com/liveweird/grenadiers/releases/tag/v1.3.83)
tags `853b392064d35f2440724d2c1627642ecfbc3dba`. Its Git tree matches the tested
candidate `de0cdfbf04bd4496fef82fbe4d0e42c8744b844e`. The promoted local Linux arm64
image is `grenadiers-app:v1.3.83` with image ID
`sha256:12bf87e72b0909862034a166ec4529846db705ef38f9c00e9888373daefb6d28`.

- `scripts/gates.sh server-parallel` passed the 4,194,304 item configurations
  in 32 partitions per profile in debug, release and instrumented coverage.
  The configured 90% line floor passed. The separate [Linux job](https://github.com/liveweird/grenadiers/actions/runs/49220508807/job/151420812316)
  passed its debug and release unit tests and doctests.
- The repository, web, static E2E, dependency security and strict Kubernetes schema
  checks passed. The image passed the configured Trivy gate with zero fixable
  HIGH or CRITICAL findings.
- Isolated Compose passed all 28 real browser scenarios. Isolated OrbStack
  Kubernetes passed both browser smokes. Both ran the same tested image and
  passed health, readiness and a WebSocket upgrade.

The [v1.3.82 pilot runner record](history/cpu-program12-runner-2026-12-12.md)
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
