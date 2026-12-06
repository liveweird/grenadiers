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

The canonical release record is [v1.3.75 release](releases.md#v1375--2026-12-06).
The [clearance-control record](history/cpu-clearance-control-2026-12-06.md) documents the
separate observation-conditioned reference control and all four passing development cases.
All 131 optional Python tests, repository gates and independent source/data reviews pass.
Public-trace reconstruction verifies full-footprint decisions, lifecycle state, rewards and
accounting. The prior v1.3.74 failure remains frozen under its original identity. Fresh
image/Compose/security checks pass with eleven unchanged assets; unchanged Rust/Linux,
dependency, frontend/browser and Kubernetes evidence is explicitly reused. This establishes
fixed-fixture task conformance, without training-cohort support, optimizer allowance,
learned strength/resource acceptance or a live Hard70 change.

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
